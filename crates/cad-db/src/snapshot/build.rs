//! Building a snapshot from a database, and hydrating a database from one.
//!
//! This is the only place that knows both sides: element rows and table rows in,
//! [`super::DocumentSnapshot`] out (and back). The store never sees a database
//! and the database never sees an archive, per ADR-0037 D1.
//!
//! # What the header may not say
//!
//! [`DrawingDatabase::snapshot`] takes the unit context, the document identity,
//! the resource keys and the revision from its caller, but it takes the database
//! id and the nine identifier counters from `self`. A header that disagreed with
//! the rows it describes would make a later load either refuse (a counter below
//! the row high-water mark) or mint an id that aliases a row — so the caller is
//! never allowed to supply them.
//!
//! # Models (D7)
//!
//! Models are derived from the in-memory spaces, not allocated: model space, one
//! `PaperSpace` per stored layout (never `LayoutId(0)`, which is synthetic model
//! space), one `BlockModel` per stored block. v1 emits **no** definition model:
//! style/layer/linetype/scale/layout/block rows are table rows (D7's explicit
//! storage deviation), so a `Definitions` model would be empty.
//!
//! # Hydration order
//!
//! Rows go in dependency order (layers before layer attributes, blocks before
//! their metadata, layouts before plot settings) and every refusal is surfaced:
//! a row that does not decode, or a reference that dangles, fails the load with
//! [`SnapshotError::invalid`] instead of dropping the row. `finish()` is the last
//! word on referential integrity; the header variables are applied after it
//! because they are document scalars, not rows.
#![allow(unused_imports, unused_macros)]
use super::bim;
use super::configurations;
use super::elements;
use super::features;
use super::groups;
use super::parameters;
use super::relations;
use super::relations_in_context;
use super::resources;
use super::tables;
use super::variables;
use super::views;
use super::{
    table_entry, DocumentSnapshot, ElementSnapshot, ModelKind, ModelRecord, ShardSnapshot,
    SnapshotError,
};
use crate::drawing::DrawingDatabase;
use crate::scope::TableKind;
use crate::DrawingDatabaseBuilder;
use cad_domain::ymodel::{shard_of, DocumentHeader, ModelKey, PersistentIdOf, Shard};
use cad_domain::{CadResult, DocumentIdentity, Revision, SpaceId, UnitContext};
use std::collections::{BTreeMap, BTreeSet};
#[cfg(test)]
mod tests {
    use super::*;
    use crate::dim_style::DimStyle;
    use crate::entity::{
        DbEntity, DbObject, EntityColor, EntityLineWeight, EntityRenderAttributes,
    };
    use crate::mleader_style::MLeaderStyle;
    use crate::tables::{
        BlockDefinition, Layer, LayerAttributes, LayerColor, LayerLineWeight, Layout, LineType,
        PaperViewport, PlotMargins, PlotPaperUnits, PlotProvenance, PlotRotation,
        PlotSettingsRecord, PlotType, Scale as ScaleRow, Style,
    };
    use crate::xref::{ExternalReference, ExternalReferenceStatus};
    use crate::LinetypePattern;
    use cad_domain::{
        BlockId, Completeness, DatabaseId, DimStyleId, EntityId, LayerId, LayoutId, LinetypeId,
        MLeaderStyleId, ObjectId, Point3, ScaleId, SemanticGeometry, StyleId, TransactionId,
        Transform3,
    };
    use serde_json::Value;

    fn point(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    fn units() -> UnitContext {
        UnitContext::drawing_units()
    }

    fn identity() -> DocumentIdentity {
        DocumentIdentity::Temporary(1)
    }

    fn resource_keys() -> Vec<String> {
        vec!["arial.ttf".into()]
    }

    fn line(id: u128, layer: u128, space: SpaceId) -> DbEntity {
        DbEntity {
            object: DbObject {
                id: ObjectId(id),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: Some(format!("{id:X}")),
            },
            id: EntityId(id),
            layer: LayerId(layer),
            space,
            geometry: SemanticGeometry::Line {
                start: point(0.0, 0.0, 0.0),
                end: point(10.0, 0.0, 0.0),
            },
            draw_order: 0,
        }
    }

    /// A database that touches every persisted surface: all ten tables, both
    /// non-default layer attributes, a block registered out of id order, two
    /// viewports, and header variables including a non-finite `$PDSIZE`.
    fn fixture() -> DrawingDatabase {
        let mut b = DrawingDatabaseBuilder::new(DatabaseId(7));
        b.insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
        b.insert_layer(Layer {
            id: LayerId(1),
            name: "Walls".into(),
            visible: false,
        })
        .unwrap();
        b.set_layer_attributes(
            LayerId(1),
            LayerAttributes {
                off: true,
                frozen: true,
                color: LayerColor {
                    aci: Some(1),
                    rgb: [255, 0, 0],
                },
                linetype: "DASHED".into(),
                lineweight: LayerLineWeight::Hundredths(35),
                opacity: 0.5,
                plot_style: Some("Normal".into()),
                ..LayerAttributes::default()
            },
        )
        .unwrap();
        b.insert_layer(Layer {
            id: LayerId(2),
            name: "Scratch".into(),
            visible: true,
        })
        .unwrap();

        b.insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(3)],
            dynamic_visibility: None,
        })
        .unwrap();
        b.insert_block(BlockDefinition {
            id: BlockId(2),
            entities: vec![],
            dynamic_visibility: None,
        })
        .unwrap();
        // Registered out of id order: last-duplicate-wins lookup is order-dependent.
        b.set_block_metadata(BlockId(2), "Window", point(0.0, 0.0, 0.0))
            .unwrap();
        b.set_block_metadata(BlockId(1), "Door", point(1.5, 2.5, 0.0))
            .unwrap();
        b.set_block_source_handle(BlockId(1), 42);

        b.insert_layout(Layout {
            id: LayoutId(0),
            name: "Model".into(),
            viewports: vec![],
        })
        .unwrap();
        let viewport = |overrides: BTreeMap<LayerId, bool>| PaperViewport {
            clip: vec![
                point(0.0, 0.0, 0.0),
                point(100.0, 0.0, 0.0),
                point(100.0, 50.0, 0.0),
                point(0.0, 50.0, 0.0),
            ],
            model_to_paper: Transform3::translation(point(5.0, 7.0, 0.0)),
            completeness: Completeness::Partial(vec!["viewport.clip_partial".into()]),
            layer_overrides: overrides,
            frame: None,
            source_handle: None,
            locked: false,
            hide_plot: false,
            off: false,
        };
        b.insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet".into(),
            viewports: vec![
                viewport(BTreeMap::new()),
                viewport(BTreeMap::from([(LayerId(1), true)])),
            ],
        })
        .unwrap();
        b.set_plot_settings(PlotSettingsRecord {
            layout: LayoutId(1),
            paper_size_name: "ISO_A3".into(),
            paper_width: 297.0,
            paper_height: 420.0,
            margins: PlotMargins::uniform(12.0),
            rotation: PlotRotation::Degrees90,
            scale_numerator: 1.0,
            scale_denominator: 100.0,
            plot_type: PlotType::Layout,
            paper_units: PlotPaperUnits::Millimeters,
            device_name: None,
            plot_style_sheet: None,
            page_setup_name: None,
            provenance: PlotProvenance::DefaultPage {
                reason: "plot.default_page".into(),
            },
        })
        .unwrap();

        b.insert_style(Style {
            id: StyleId(1),
            name: "Notes".into(),
            resource_keys: vec!["arial.ttf".into()],
        })
        .unwrap();
        let mut dim = DimStyle::standard_metric(DimStyleId(3));
        dim.name = "Fancy".into();
        dim.text_height = 3.5;
        b.insert_dim_style(dim).unwrap();
        let mut mleader = MLeaderStyle::standard_metric(MLeaderStyleId(4));
        mleader.name = "Callout".into();
        mleader.left_attachment = 3;
        b.insert_mleader_style(mleader).unwrap();
        b.insert_linetype(LineType {
            id: LinetypeId(1),
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([0.5, -0.25]),
            complex: false,
        })
        .unwrap();
        b.insert_scale(ScaleRow {
            id: ScaleId(1),
            name: "1:100".into(),
            paper_units: 1.0,
            drawing_units: 100.0,
        })
        .unwrap();
        b.insert_external_reference(ExternalReference {
            name: "Site".into(),
            raw_path: "site.dwg".into(),
            resolved_path: Some("site.dwg".into()),
            block: Some(BlockId(2)),
            overlay: false,
            depth: 0,
            status: ExternalReferenceStatus::Missing,
            reason: Some("xref.missing".into()),
            path_type: None,
        })
        .unwrap();

        // One entity in each space; the block member is on the second layer.
        b.insert_entity(line(1, 0, SpaceId::Model)).unwrap();
        b.insert_entity(line(2, 0, SpaceId::Paper(LayoutId(1))))
            .unwrap();
        b.insert_entity(line(3, 1, SpaceId::Block(BlockId(1))))
            .unwrap();
        let mut attributes = EntityRenderAttributes {
            color: EntityColor::Explicit([10, 20, 30]),
            lineweight: EntityLineWeight::Explicit(0.25),
            ..EntityRenderAttributes::default()
        };
        attributes.linetype_scale = f64::NAN;
        b.set_entity_render_attributes(EntityId(1), attributes)
            .unwrap();
        b.set_hidden_entities([EntityId(2)]).unwrap();

        b.set_linetype_scale(2.5).unwrap();
        b.set_point_display_mode(3);
        b.set_point_display_size(f64::NAN);
        b.set_code_page(Some("ANSI_936"));
        b.set_active_annotation_scale("1:100", 0.01).unwrap();

        let mut db = b.finish().unwrap();
        db.set_insertion_base(point(5.0, 6.0, 0.0), TransactionId(1), "test")
            .unwrap();
        db.set_model_limits(
            Some([0.0, 0.0]),
            Some([420.0, 297.0]),
            TransactionId(2),
            "test",
        )
        .unwrap();
        db
    }

    fn snapshot_of(db: &DrawingDatabase, revision: Revision) -> DocumentSnapshot {
        db.snapshot(units(), identity(), resource_keys(), revision)
            .expect("snapshot")
    }

    #[test]
    fn document_times_round_trip_and_a_pre_timestamp_archive_stays_absent() {
        let mut db = fixture();
        let old = snapshot_of(&db, Revision(7));
        assert!(
            !old.header
                .variables
                .as_object()
                .expect("variables object")
                .contains_key("document_times"),
            "an unsaved document writes no timestamp key"
        );
        let loaded = DrawingDatabase::from_snapshot(&old).expect("old header hydrates");
        assert_eq!(loaded.document_times(), crate::DocumentTimes::default());

        // One save stamps both; a later save only moves `updated_at`.
        db.record_document_saved_at(100);
        let stamped = db
            .snapshot_at(units(), identity(), resource_keys(), Revision(7), Some(250))
            .expect("stamped snapshot");
        let variables = stamped
            .header
            .variables
            .as_object()
            .expect("variables object");
        assert_eq!(
            variables["document_times"],
            serde_json::json!({"created_at": 100, "updated_at": 250})
        );
        let reloaded = DrawingDatabase::from_snapshot(&stamped).expect("hydrate stamped");
        assert_eq!(
            reloaded.document_times(),
            crate::DocumentTimes {
                created_at: Some(100),
                updated_at: Some(250),
            }
        );
        // A snapshot without a new save instant keeps the stored values.
        let fixed = snapshot_of(&reloaded, Revision(7));
        assert_eq!(
            fixed.header.variables["document_times"],
            variables["document_times"]
        );
    }

    #[test]
    fn snapshot_round_trip_is_a_fixed_point() {
        let db = fixture();
        let a = snapshot_of(&db, Revision(7));
        assert_eq!(
            a.header.next,
            db.id_counters(),
            "the header counters are the database's own"
        );

        let loaded = DrawingDatabase::from_snapshot(&a).expect("hydrate a");
        assert_eq!(loaded.revision(), Revision(7));
        let b = snapshot_of(&loaded, Revision(7));
        assert_eq!(a, b, "snapshot -> database -> snapshot is a fixed point");
        assert!(
            a.bytes_equal(&b),
            "the fixed point holds for the payload bytes too, not just their lengths"
        );

        // Spot-check the values a lenient codec could have flattened.
        assert!(loaded.point_display_size.is_nan());
        assert_eq!(loaded.linetype_scale, 2.5);
        assert_eq!(loaded.point_display_mode, 3);
        assert_eq!(loaded.insertion_base, Some(point(5.0, 6.0, 0.0)));
        assert_eq!(loaded.limits_min, Some([0.0, 0.0]));
        assert_eq!(loaded.limits_max, Some([420.0, 297.0]));
        assert_eq!(loaded.code_page.as_deref(), Some("ANSI_936"));
        let active = loaded
            .active_annotation_scale
            .as_ref()
            .expect("the active annotation scale survives");
        assert_eq!(active.name, "1:100");
        assert!(active.named);
        assert!(loaded.render_attributes[&EntityId(1)]
            .linetype_scale
            .is_nan());
        assert!(loaded.hidden_entities.contains(&EntityId(2)));
        assert!(loaded.block_source_handles.contains_key(&42));
    }

    #[test]
    fn a_deleted_high_water_id_is_never_reused_after_reopen() {
        let mut db = fixture();
        // `Scratch` is the highest layer id and no entity references it.
        db.delete_layer(LayerId(2), TransactionId(3), "test")
            .expect("delete the highest layer");
        let a = snapshot_of(&db, Revision(7));

        let mut loaded = DrawingDatabase::from_snapshot(&a).expect("hydrate");
        assert_eq!(loaded.id_counters(), a.header.next);
        let (id, _) = loaded
            .create_layer("After", TransactionId(4), "test")
            .expect("create a layer after reopen");
        assert_eq!(id, LayerId(3), "the counter kept its high-water mark");
        assert_ne!(id, LayerId(2), "the deleted id must not be reused");
    }

    #[test]
    fn block_name_order_survives_in_registration_order() {
        let loaded =
            DrawingDatabase::from_snapshot(&snapshot_of(&fixture(), Revision(7))).expect("hydrate");
        assert_eq!(
            loaded.block_name_order,
            vec![
                ("Window".to_string(), BlockId(2)),
                ("Door".to_string(), BlockId(1)),
            ],
            "the order is state: last-duplicate-wins depends on it"
        );
    }
    #[test]
    fn header_variables_are_strict_in_both_directions() {
        let a = snapshot_of(&fixture(), Revision(7));
        let mut unknown = a.clone();
        unknown.header.variables["future_variable"] = Value::from(1);
        let error = DrawingDatabase::from_snapshot(&unknown).expect_err("unknown variable");
        assert_eq!(error.marker, cad_domain::ymodel::markers::INVALID_DOCUMENT);
        assert!(error.detail.contains("future_variable"), "{}", error.detail);
        let mut missing = a.clone();
        missing.header.variables = match &missing.header.variables {
            Value::Object(map) => {
                let mut map = map.clone();
                map.remove("code_page");
                Value::Object(map)
            }
            other => other.clone(),
        };
        let error = DrawingDatabase::from_snapshot(&missing).expect_err("missing variable");
        assert!(error.detail.contains("code_page"), "{}", error.detail);
        let mut wrong_type = a.clone();
        wrong_type.header.variables["linetype_scale"] = Value::from("2.5");
        let error = DrawingDatabase::from_snapshot(&wrong_type).expect_err("wrong type");
        assert!(error.detail.contains("linetype_scale"), "{}", error.detail);
    }
    #[test]
    fn file_settings_and_named_ucs_round_trip_and_are_opt_in() {
        let empty = DrawingDatabaseBuilder::new(DatabaseId(9))
            .finish()
            .expect("an empty database");
        let default_snapshot = snapshot_of(&empty, Revision(0));
        let variables = default_snapshot
            .header
            .variables
            .as_object()
            .expect("variables object");
        assert!(
            !variables.contains_key("file_settings"),
            "a default document writes no file_settings block"
        );
        assert!(
            !variables.contains_key("named_ucs"),
            "an empty named UCS table writes no block"
        );
        let loaded = DrawingDatabase::from_snapshot(&default_snapshot).expect("default decode");
        assert_eq!(
            loaded.file_settings(),
            &crate::DocumentFileSettings::default()
        );
        assert!(loaded.named_ucs().is_empty());

        let mut settings = crate::DocumentFileSettings {
            snap_unit: 2.5,
            grid: true,
            snap: true,
            ortho: true,
            text_size: 4.0,
            wipeout_frame: 2,
            elev: 12.5,
            current_color: 1,
            current_linetype: "DASHED".into(),
            current_lineweight: "0.35".into(),
            current_transparency: "40".into(),
            current_text_style: "Title".into(),
            ..Default::default()
        };
        settings.cvport.insert(LayoutId(1), 1);
        settings.cvport.insert(LayoutId(2), 0);
        let plane = cad_domain::WorkPlane::world_xy(3.0)
            .rotated_local(cad_domain::WorldAxis::Z, std::f64::consts::FRAC_PI_2)
            .expect("rotated plane");
        let rows = vec![crate::NamedUcsEntry {
            name: "Wall".into(),
            plane,
        }];
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
        builder
            .set_file_settings(settings.clone())
            .expect("settings seed");
        builder.set_named_ucs(rows.clone()).expect("named UCS seed");
        let database = builder.finish().expect("database");
        let snapshot = snapshot_of(&database, Revision(3));
        let variables = snapshot
            .header
            .variables
            .as_object()
            .expect("variables object");
        let block = variables
            .get("file_settings")
            .and_then(Value::as_object)
            .expect("file_settings object");
        assert_eq!(block["snap_unit"], encode_f64_value(2.5));
        assert_eq!(block["grid"], Value::Bool(true));
        assert_eq!(block["wipeout_frame"], Value::from(2u8));
        let cvport = block["cvport"].as_array().expect("cvport rows");
        assert_eq!(cvport.len(), 2);
        assert_eq!(block["elev"], encode_f64_value(12.5));
        assert_eq!(block["cecolor"], Value::from(1i16));
        assert_eq!(block["celtype"], Value::from("DASHED"));
        assert_eq!(block["textstyle"], Value::from("Title"));
        let named = variables
            .get("named_ucs")
            .and_then(Value::as_array)
            .expect("named_ucs rows");
        assert_eq!(named.len(), 1);
        assert_eq!(named[0]["name"], Value::from("Wall"));
        assert!(named[0].get("z_axis").is_some());

        let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("hydrate");
        assert_eq!(loaded.file_settings(), &settings);
        assert_eq!(loaded.named_ucs(), rows.as_slice());
    }

    fn encode_f64_value(value: f64) -> Value {
        cad_domain::ymodel::json::encode_f64(value)
    }

    #[test]
    fn multiline_styles_round_trip_and_are_opt_in() {
        let database = DrawingDatabaseBuilder::new(DatabaseId(9))
            .finish()
            .expect("an empty database");
        let default_snapshot = snapshot_of(&database, Revision(0));
        let variables = default_snapshot
            .header
            .variables
            .as_object()
            .expect("variables object");
        assert!(
            !variables.contains_key("multiline_styles"),
            "the default STANDARD table writes no block"
        );
        let loaded = DrawingDatabase::from_snapshot(&default_snapshot).expect("default decode");
        assert_eq!(
            loaded.multiline_styles(),
            &crate::DocumentMultilineStyles::default()
        );
        assert_eq!(loaded.multiline_styles().current().name, "STANDARD");
        assert_eq!(loaded.multiline_styles().current().spacing, 1.0);

        let table = crate::DocumentMultilineStyles::new(
            vec![
                crate::MultilineStyleEntry {
                    name: "STANDARD".into(),
                    spacing: 1.0,
                },
                crate::MultilineStyleEntry {
                    name: "WALL".into(),
                    spacing: 2.5,
                },
            ],
            1,
        )
        .expect("table");
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
        builder
            .set_multiline_styles(table.clone())
            .expect("style seed");
        let database = builder.finish().expect("database");
        let snapshot = snapshot_of(&database, Revision(2));
        let block = snapshot
            .header
            .variables
            .get("multiline_styles")
            .and_then(Value::as_object)
            .expect("multiline_styles block");
        assert_eq!(block["current"], Value::from("WALL"));
        let rows = block["styles"].as_array().expect("style rows");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["name"], Value::from("STANDARD"));
        assert_eq!(rows[1]["name"], Value::from("WALL"));
        assert_eq!(rows[1]["spacing"], encode_f64_value(2.5));

        let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("hydrate");
        assert_eq!(loaded.multiline_styles(), &table);
        assert_eq!(loaded.multiline_styles().current().name, "WALL");
    }

    #[test]
    fn multiline_styles_decode_strictly_and_default_the_current_row() {
        let mut partial = snapshot_of(&fixture(), Revision(1));
        // No `current` key: the first stored row is the current one.
        partial.header.variables["multiline_styles"] = serde_json::json!({
            "styles": [
                {"name": "STANDARD", "spacing": 1.0},
                {"name": "WALL", "spacing": 2.5}
            ]
        });
        let loaded = DrawingDatabase::from_snapshot(&partial).expect("rows without current");
        assert_eq!(loaded.multiline_styles().styles().len(), 2);
        assert_eq!(loaded.multiline_styles().current().name, "STANDARD");
        // `null` is the same as an absent block (a hand-written archive).
        let mut nulled = snapshot_of(&fixture(), Revision(1));
        nulled.header.variables["multiline_styles"] = Value::Null;
        let loaded = DrawingDatabase::from_snapshot(&nulled).expect("null block");
        assert_eq!(
            loaded.multiline_styles(),
            &crate::DocumentMultilineStyles::default()
        );

        let base = snapshot_of(&fixture(), Revision(1));
        let too_many: Vec<Value> = (0..=crate::MULTILINE_STYLE_CAP)
            .map(|index| serde_json::json!({"name": format!("S{index}"), "spacing": 1.0}))
            .collect();
        let cases: Vec<(&str, Value)> = vec![
            (
                "unknown key in multiline_styles",
                serde_json::json!({
                    "styles": [{"name": "A", "spacing": 1.0}],
                    "future_field": 1
                }),
            ),
            ("empty table", serde_json::json!({"styles": []})),
            ("missing styles", serde_json::json!({"current": "A"})),
            (
                "duplicate name",
                serde_json::json!({
                    "styles": [
                        {"name": "A", "spacing": 1.0},
                        {"name": "a", "spacing": 2.0}
                    ]
                }),
            ),
            (
                "empty name",
                serde_json::json!({"styles": [{"name": "  ", "spacing": 1.0}]}),
            ),
            (
                "untrimmed name",
                serde_json::json!({"styles": [{"name": " A", "spacing": 1.0}]}),
            ),
            (
                "non-positive spacing",
                serde_json::json!({"styles": [{"name": "A", "spacing": 0.0}]}),
            ),
            (
                "unknown current name",
                serde_json::json!({
                    "current": "NONE",
                    "styles": [{"name": "A", "spacing": 1.0}]
                }),
            ),
            ("row is not an object", serde_json::json!({"styles": ["A"]})),
            ("over the cap", serde_json::json!({"styles": too_many})),
        ];
        for (description, block) in cases {
            let mut snapshot = base.clone();
            snapshot.header.variables["multiline_styles"] = block;
            let error = DrawingDatabase::from_snapshot(&snapshot)
                .expect_err(&format!("{description} must be refused"));
            assert_eq!(
                error.marker,
                cad_domain::ymodel::markers::INVALID_DOCUMENT,
                "{description}: {}",
                error.detail
            );
        }
    }

    #[test]
    fn an_absent_field_or_key_inside_the_settings_blocks_is_the_default() {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
        builder
            .set_file_settings(crate::DocumentFileSettings::default())
            .expect("default seed");
        let database = builder.finish().expect("database");
        let mut snapshot = snapshot_of(&database, Revision(1));
        // A hand-written / partial block carries only the non-default field
        // and still decodes with every other field at its default.
        snapshot.header.variables["file_settings"] =
            serde_json::json!({"grid": true, "snap_unit": 2.5});
        snapshot.header.variables["named_ucs"] = Value::Null;
        let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("partial block decodes");
        assert!(loaded.file_settings().grid);
        assert_eq!(loaded.file_settings().snap_unit, 2.5);
        assert_eq!(loaded.file_settings().text_size, crate::DEFAULT_TEXT_SIZE);
        assert_eq!(
            loaded.file_settings().wipeout_frame,
            crate::DEFAULT_WIPEOUT_FRAME
        );
        assert_eq!(loaded.file_settings().current_color, 256);
        assert!(loaded.named_ucs().is_empty());
    }

    #[test]
    fn file_settings_and_named_ucs_are_strict_in_both_directions() {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
        builder
            .set_file_settings(crate::DocumentFileSettings {
                snap_unit: 2.5,
                ..crate::DocumentFileSettings::default()
            })
            .expect("seed");
        let database = builder.finish().expect("database");
        let base = snapshot_of(&database, Revision(1));

        type HeaderMutation = Box<dyn Fn(&mut DocumentHeader)>;
        let cases: Vec<(&str, HeaderMutation)> = vec![
            (
                "unknown key in file_settings",
                Box::new(|header| {
                    header.variables["file_settings"]["future_field"] = Value::from(1);
                }),
            ),
            (
                "wrong type in file_settings",
                Box::new(|header| {
                    header.variables["file_settings"]["grid"] = Value::from("yes");
                }),
            ),
            (
                "invalid snap_unit",
                Box::new(|header| {
                    header.variables["file_settings"]["snap_unit"] = Value::from(0.0);
                }),
            ),
            (
                "invalid wipeout_frame",
                Box::new(|header| {
                    header.variables["file_settings"]["wipeout_frame"] = Value::from(3);
                }),
            ),
            (
                "invalid cecolor",
                Box::new(|header| {
                    header.variables["file_settings"]["cecolor"] = Value::from(300);
                }),
            ),
            (
                "malformed named_ucs plane",
                Box::new(|header| {
                    header.variables["named_ucs"] = serde_json::json!([{
                        "name": "Bad",
                        "origin": {"x": 0.0, "y": 0.0, "z": 0.0},
                        "x_axis": {"x": 1.0, "y": 0.0, "z": 0.0},
                        "y_axis": {"x": 1.0, "y": 0.0, "z": 0.0},
                        "z_axis": {"x": 0.0, "y": 0.0, "z": 1.0}
                    }]);
                }),
            ),
            (
                "named_ucs z_axis mismatch",
                Box::new(|header| {
                    header.variables["named_ucs"] = serde_json::json!([{
                        "name": "Bad",
                        "origin": {"x": 0.0, "y": 0.0, "z": 0.0},
                        "x_axis": {"x": 1.0, "y": 0.0, "z": 0.0},
                        "y_axis": {"x": 0.0, "y": 1.0, "z": 0.0},
                        "z_axis": {"x": 0.0, "y": 0.0, "z": -1.0}
                    }]);
                }),
            ),
            (
                "duplicate named_ucs",
                Box::new(|header| {
                    header.variables["named_ucs"] = serde_json::json!([
                        {
                            "name": "Wall",
                            "origin": {"x": 0.0, "y": 0.0, "z": 0.0},
                            "x_axis": {"x": 1.0, "y": 0.0, "z": 0.0},
                            "y_axis": {"x": 0.0, "y": 1.0, "z": 0.0},
                            "z_axis": {"x": 0.0, "y": 0.0, "z": 1.0}
                        },
                        {
                            "name": "wall",
                            "origin": {"x": 0.0, "y": 0.0, "z": 0.0},
                            "x_axis": {"x": 1.0, "y": 0.0, "z": 0.0},
                            "y_axis": {"x": 0.0, "y": 1.0, "z": 0.0},
                            "z_axis": {"x": 0.0, "y": 0.0, "z": 1.0}
                        }
                    ]);
                }),
            ),
            (
                "flow_layout identifier in cvport",
                Box::new(|header| {
                    header.variables["file_settings"]["cvport"] =
                        serde_json::json!([{"layout": 7, "index": 0}]);
                }),
            ),
        ];
        for (description, mutate) in cases {
            let mut snapshot = base.clone();
            mutate(&mut snapshot.header);
            let error = DrawingDatabase::from_snapshot(&snapshot)
                .expect_err(&format!("{description} must be refused"));
            assert_eq!(
                error.marker,
                cad_domain::ymodel::markers::INVALID_DOCUMENT,
                "{description}: {}",
                error.detail
            );
        }
    }

    #[test]
    fn a_bare_sequence_identifier_is_refused() {
        let mut a = snapshot_of(&fixture(), Revision(7));
        let rows = a
            .tables
            .rows
            .get_mut(&crate::scope::TableKind::Layers)
            .expect("the layer table is written");
        let row = rows
            .iter_mut()
            .find(|row| row["id"].as_i64() == Some(LayerId(1).persistent().raw()))
            .expect("the Walls row");
        // A bare sequence collides across families on disk; the codec refuses it.
        row["id"] = Value::from(1);
        let error = DrawingDatabase::from_snapshot(&a).expect_err("a bare id is not persistent");
        assert_eq!(error.marker, cad_domain::ymodel::markers::INVALID_DOCUMENT);
        assert!(
            error.detail.contains("not a persistent id"),
            "{}",
            error.detail
        );
    }
}
#[path = "build/build_from_snapshot_9.rs"]
mod build_from_snapshot_9;
#[path = "build/build_snapshot_9.rs"]
mod build_snapshot_9;
#[cfg(test)]
#[path = "build/tests_layer_settings.rs"]
mod tests_layer_settings;
#[cfg(test)]
#[path = "build/tests_layer_states.rs"]
mod tests_layer_states;
#[cfg(test)]
#[path = "build/tests_page_setups.rs"]
mod tests_page_setups;
pub(crate) use build_from_snapshot_9::checked;
