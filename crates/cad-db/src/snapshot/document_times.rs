    use super::*;
    use crate::dim_style::DimStyle;
    use crate::entity::{
        DbEntity, DbObject, EntityColor, EntityLineWeight, EntityRenderAttributes,
    };
    use crate::mleader_style::MLeaderStyle;
    use crate::tables::{
        BlockDefinition, DynamicBlockParameter, DynamicBlockParameterValue, Layer,
        LayerAttributes, LayerColor, LayerLineWeight, Layout, LineType, PaperViewport, PlotMargins,
        PlotPaperUnits, PlotProvenance, PlotRotation, PlotSettingsRecord, PlotType,
        Scale as ScaleRow, Style,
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
        b.set_block_dynamic_parameters(
            BlockId(1),
            vec![DynamicBlockParameter {
                name: "Radial".into(),
                description: "radius".into(),
                type_code: 1,
                units: 2,
                value: DynamicBlockParameterValue::Real(5.0),
                allowed_values: vec![DynamicBlockParameterValue::Real(5.0)],
                show: true,
                visible: true,
                read_only: true,
                parameter_handle: Some(9001),
                source_unresolved: false,
            }],
        )
        .unwrap();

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
        let parameters = loaded
            .block_dynamic_parameters(BlockId(1))
            .expect("the read-only dynamic parameters survive the round trip");
        assert_eq!(parameters.len(), 1);
        assert_eq!(parameters[0].name, "Radial");
        assert_eq!(parameters[0].value, DynamicBlockParameterValue::Real(5.0));
        assert!(parameters[0].read_only);
        assert!(loaded.block_dynamic_parameters(BlockId(2)).is_none());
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
    fn per_insert_dynamic_parameters_round_trip_beside_the_element() {
        use crate::tables::{DynamicBlockParameter, DynamicBlockParameterValue};
        let mut b = DrawingDatabaseBuilder::new(DatabaseId(7));
        b.insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
        b.insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![],
            dynamic_visibility: None,
        })
        .unwrap();
        b.insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(4),
                type_key: "AcDbBlockReference".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(4),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Insert {
                block: BlockId(1),
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
            draw_order: 0,
        })
        .unwrap();
        let parameters = vec![DynamicBlockParameter {
            name: "Radial".into(),
            description: "radius".into(),
            type_code: 1,
            units: 2,
            value: DynamicBlockParameterValue::Real(20.0),
            allowed_values: vec![DynamicBlockParameterValue::Real(5.0)],
            show: true,
            visible: true,
            read_only: true,
            parameter_handle: Some(9001),
            source_unresolved: false,
        }];
        b.set_entity_dynamic_parameters(EntityId(4), parameters.clone())
            .unwrap();
        let db = b.finish().unwrap();
        let a = snapshot_of(&db, Revision(1));
        assert_eq!(
            a.shards[0].elements[0].payload["dynamic_parameters"][0]["name"],
            Value::from("Radial")
        );
        assert_eq!(
            a.shards[0].elements[0].payload["dynamic_parameters"][0]["value"]["value"],
            Value::from(20.0)
        );
        let loaded = DrawingDatabase::from_snapshot(&a).expect("hydrate");
        assert_eq!(
            loaded.entity_dynamic_parameters(EntityId(4)),
            Some(parameters.as_slice())
        );
        assert!(loaded.entity_dynamic_parameters(EntityId(5)).is_none());
        let b = snapshot_of(&loaded, Revision(1));
        assert_eq!(a, b, "snapshot -> database -> snapshot is a fixed point");
        assert!(a.bytes_equal(&b));
        // No key is written for an element without projected parameters.
        let mut plain = DrawingDatabaseBuilder::new(DatabaseId(7));
        plain
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        plain
            .insert_block(BlockDefinition {
                id: BlockId(1),
                entities: vec![],
                dynamic_visibility: None,
            })
            .unwrap();
        plain
            .insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(4),
                    type_key: "AcDbBlockReference".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: EntityId(4),
                layer: LayerId(0),
                space: SpaceId::Model,
                geometry: SemanticGeometry::Insert {
                    block: BlockId(1),
                    transform: Transform3::identity(),
                    attributes: Vec::new(),
                },
                draw_order: 0,
            })
            .unwrap();
        let plain = snapshot_of(&plain.finish().unwrap(), Revision(1));
        assert!(plain.shards[0].elements[0]
            .payload
            .get("dynamic_parameters")
            .is_none());
    }
