//! Round-11 BIM legend data object: `LEGEND <x> <y> [title]`.
//!
//! These contracts build a document with loaded family type definitions
//! (`BimDefinition::Type` rows, as `LOADFAMILY` and the importers store them)
//! and pin the static legend table:
//!
//! * one title TEXT (default `"Legend"` or the trimmed explicit title), then
//!   one `Mesh` swatch and one `"{family}: {type}"` label TEXT per `Type` row;
//! * rows sorted by `(family.to_lowercase(), type_name.to_lowercase(), id)` and
//!   coloured from the fixed eight-colour palette cycled by sorted index;
//! * family display name read from the `Family` pset's `Name` text with the
//!   literal `"Family"` fallback (never from another pset); non-`Type`
//!   definition rows (level/material) skipped;
//! * one BIM element of category `legend`, named by
//!   `auto_name(drawing, "legend", "Legend")`, attached to the first entity,
//!   with `Dimensions`/`Identity Data` psets;
//! * one revision / one undo step with undo removing every table entity and
//!   the BIM block and redo restoring both; the definition table is untouched;
//! * every refusal (`legend.payload`, `legend.origin`, `legend.title`,
//!   `legend.empty`) writes nothing, creates no undo step and never calls the
//!   injected solid modeler (the fake modeler's call log stays empty).
//!
//! Wiring note: this file is declared from `tests/drawing/mod.rs` by the
//! registration change, and reaches `build_legend` through `CommandId::Legend`
//! / `ArchCommand::Legend(LegendInput { x, y, title })`; `app_arch.rs` must
//! declare `mod legend_object;` and the crate root must re-export `LegendInput`.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::undo_depth;
use super::extrude_profile::{with_modeler, ExtrudeCall};
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{
    BimDefinition, BimDefinitions, BimEvidence, BimProperty, BimPropertySet, BimSource, BimValue,
    DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use std::sync::{Arc, Mutex};

/// The fixed eight-colour palette the legend contract expects, cycled by
/// sorted row index.
const PALETTE: [[u8; 3]; 8] = [
    [255, 99, 71],
    [60, 179, 113],
    [65, 105, 225],
    [255, 215, 0],
    [138, 43, 226],
    [0, 206, 209],
    [255, 140, 0],
    [112, 128, 144],
];

/// Declared layout constants (drawing units).
const TITLE_HEIGHT: f64 = 0.8;
const ROW_HEIGHT: f64 = 1.5;
const SWATCH_SIZE: f64 = 0.9;
const SWATCH_GAP: f64 = 0.3;
const ROW_TEXT_HEIGHT: f64 = 0.6;

/// Sorted row labels for `fixture_definitions()`: nine `Type` rows after
/// lowercased `(family, type)` ordering; the level and material rows are not
/// listed.
const EXPECTED_LABELS: [&str; 9] = [
    "alpha: A-0",
    "Alpha: A-1",
    "doors: D-0",
    "Doors: D-1",
    "Family: Basic Wall",
    "Family A: Type A",
    "Family A: Type B",
    "Family B: Type A",
    "Zeta: Z-1",
];

fn text_property(name: &str, value: &str) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Text(value.to_string()),
    }
}

fn pset(name: &str, properties: Vec<BimProperty>) -> BimPropertySet {
    BimPropertySet {
        name: name.to_string(),
        properties,
    }
}

fn type_source(id: &str) -> BimSource {
    BimSource {
        connector: "rvt".into(),
        document_id: None,
        id: Some(id.to_string()),
        native_id: None,
    }
}

/// One `Type` definition with a `Family` pset whose `Name` text is `family`
/// (a `Categories` property precedes `Name` so lookup is by name, not order).
pub(crate) fn type_row(id: &str, name: &str, family: Option<&str>) -> BimDefinition {
    BimDefinition::Type {
        id: id.to_string(),
        name: name.to_string(),
        class: Some("FamilyType".into()),
        category: Some("Generic Models".into()),
        psets: family
            .map(|family| {
                vec![pset(
                    "Family",
                    vec![
                        text_property("Categories", "Generic Models"),
                        text_property("Name", family),
                    ],
                )]
            })
            .unwrap_or_default(),
        source: type_source(id),
        evidence: BimEvidence::Declared,
    }
}

/// A `Type` row with no `Family` pset at all, but with an `Identity Data`
/// `Name` text: the fallback must be the literal `"Family"`, not that value.
fn unset_family_type_row() -> BimDefinition {
    BimDefinition::Type {
        id: "type:ifc:doc-1:wall-1".into(),
        name: "Basic Wall".into(),
        class: Some("IfcWallType".into()),
        category: Some("Walls".into()),
        psets: vec![pset(
            "Identity Data",
            vec![text_property("Name", "Not The Family")],
        )],
        source: BimSource {
            connector: "ifc".into(),
            document_id: Some("doc-1".into()),
            id: Some("wall-1".into()),
            native_id: None,
        },
        evidence: BimEvidence::Declared,
    }
}

pub(crate) fn level_row() -> BimDefinition {
    BimDefinition::Level {
        id: "level:ifc:doc-1:L1".into(),
        name: "Level 1".into(),
        elevation: Some(0.0),
        source: BimSource {
            connector: "ifc".into(),
            document_id: Some("doc-1".into()),
            id: Some("L1".into()),
            native_id: None,
        },
        evidence: BimEvidence::Declared,
    }
}

fn material_row() -> BimDefinition {
    BimDefinition::Material {
        id: "material:ifc:doc-1:M1".into(),
        name: "Concrete".into(),
        source: BimSource {
            connector: "ifc".into(),
            document_id: Some("doc-1".into()),
            id: Some("M1".into()),
            native_id: None,
        },
        evidence: BimEvidence::Declared,
    }
}

/// Nine `Type` rows in deliberately non-sorted insertion order (same type name
/// under two families, families differing only in case, one row without a
/// `Family` pset) plus one level and one material row that must be skipped.
fn fixture_definitions() -> BimDefinitions {
    let rows = vec![
        type_row("type:rvt-family:Zeta:Z-1", "Z-1", Some("Zeta")),
        type_row(
            "type:rvt-family:Family B:Type A",
            "Type A",
            Some("Family B"),
        ),
        type_row(
            "type:rvt-family:Family A:Type B",
            "Type B",
            Some("Family A"),
        ),
        type_row(
            "type:rvt-family:Family A:Type A",
            "Type A",
            Some("Family A"),
        ),
        unset_family_type_row(),
        type_row("type:rvt-family:Doors:D-1", "D-1", Some("Doors")),
        type_row("type:rvt-family:doors:D-0", "D-0", Some("doors")),
        type_row("type:rvt-family:Alpha:A-1", "A-1", Some("Alpha")),
        type_row("type:rvt-family:alpha:A-0", "A-0", Some("alpha")),
        level_row(),
        material_row(),
    ];
    let mut definitions = BimDefinitions::new();
    for row in rows {
        definitions.insert(row).expect("fixture definition row");
    }
    definitions
}

/// Only non-`Type` definition rows.
fn non_type_definitions() -> BimDefinitions {
    let mut definitions = BimDefinitions::new();
    definitions.insert(level_row()).expect("level row");
    definitions.insert(material_row()).expect("material row");
    definitions
}

/// Two `Type` rows whose names sort into `Family A` then `Family B`.
fn two_type_definitions() -> BimDefinitions {
    let mut definitions = BimDefinitions::new();
    definitions
        .insert(type_row(
            "type:rvt-family:Family B:Type A",
            "Type A",
            Some("Family B"),
        ))
        .expect("Family B Type A");
    definitions
        .insert(type_row(
            "type:rvt-family:Family A:Type A",
            "Type A",
            Some("Family A"),
        ))
        .expect("Family A Type A");
    definitions
}

fn legend_payload(x: f64, y: f64, title: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Legend(LegendInput {
        x,
        y,
        title: title.map(str::to_string),
    }))
}

/// Layers 0 and 3, the given definition table, one pre-existing model LINE at
/// draw order 5, and the fake extrude modeler (whose call log must stay empty).
/// The active layer is `LayerId(3)`.
struct Harness {
    app: Application,
    session: SessionState,
    calls: Arc<Mutex<Vec<ExtrudeCall>>>,
}

impl Harness {
    fn with(definitions: BimDefinitions) -> Self {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        builder
            .insert_layer(Layer {
                id: LayerId(3),
                name: "LEGEND".into(),
                visible: true,
            })
            .unwrap();
        builder.set_bim_definitions(definitions).unwrap();
        builder
            .insert_entity(ent(
                900,
                SemanticGeometry::Line {
                    start: p3(0.0, 0.0, 0.0),
                    end: p3(1.0, 0.0, 0.0),
                },
                5,
            ))
            .unwrap();
        let (mut app, mut session, _) = app_from_builder(builder);
        let calls = with_modeler(&mut app);
        session.active_layer = LayerId(3);
        Self {
            app,
            session,
            calls,
        }
    }

    fn drawing(&self) -> &DrawingDatabase {
        &self.app.workspace.documents[&DocumentId(1)].drawing
    }

    fn run(&mut self, payload: CommandPayload) -> CadResult<CommandOutcome> {
        execute(&mut self.app, &mut self.session, CommandId::Legend, payload)
    }

    fn step(&mut self, id: CommandId) {
        execute(&mut self.app, &mut self.session, id, CommandPayload::None).expect("history step");
    }

    fn text(&self, id: EntityId) -> (String, Point3, f64) {
        match &self.drawing().entity(id).expect("text row").geometry {
            SemanticGeometry::Text {
                text,
                position,
                height,
                ..
            } => (text.clone(), *position, *height),
            other => panic!("expected TEXT, got {other:?}"),
        }
    }

    fn mesh(&self, id: EntityId) -> &cad_domain::Mesh {
        match &self.drawing().entity(id).expect("mesh row").geometry {
            SemanticGeometry::Mesh(mesh) => mesh,
            other => panic!("expected Mesh, got {other:?}"),
        }
    }

    fn refuse(&mut self, payload: CommandPayload, marker: &str) {
        let before_revision = revision(&self.app);
        let before_entities: Vec<EntityId> =
            self.drawing().entities().map(|entity| entity.id).collect();
        let before_bims = self.drawing().bim_elements().len();
        let before_definitions = self.drawing().bim_definitions().len();
        let before_undo = undo_depth(&self.app);
        let error = self.run(payload).expect_err("LEGEND must refuse");
        let text = format!("{error:?}");
        assert!(text.contains(marker), "expected `{marker}` in {text}");
        assert_eq!(
            revision(&self.app),
            before_revision,
            "refusal writes no revision"
        );
        assert_eq!(
            self.drawing()
                .entities()
                .map(|entity| entity.id)
                .collect::<Vec<_>>(),
            before_entities,
            "refusal creates and removes no entity"
        );
        assert_eq!(self.drawing().bim_elements().len(), before_bims);
        assert_eq!(self.drawing().bim_definitions().len(), before_definitions);
        assert_eq!(
            undo_depth(&self.app),
            before_undo,
            "refusal records no undo"
        );
        assert!(
            self.calls.lock().unwrap().is_empty(),
            "refusal never calls the solid modeler"
        );
    }
}

#[test]
fn legend_lists_loaded_family_types_with_swatches_texts_and_one_bim_element() {
    let mut h = Harness::with(fixture_definitions());
    let before_revision = revision(&h.app);
    let before_rows = h.drawing().entities().count();
    let before_undo = undo_depth(&h.app);
    assert_eq!(before_rows, 1, "only the fixture LINE");
    let origin_x = 12.5;
    let origin_y = -7.25;

    let outcome = h
        .run(legend_payload(origin_x, origin_y, None))
        .expect("LEGEND");
    assert_eq!(revision(&h.app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&h.app), before_undo + 1);
    assert_eq!(h.drawing().entities().count(), before_rows + 19);
    assert_eq!(
        outcome.objects.len(),
        19,
        "title + 9 rows x (swatch + label)"
    );
    assert!(
        h.calls.lock().unwrap().is_empty(),
        "LEGEND never calls the solid modeler"
    );
    let ids: Vec<EntityId> = outcome.objects.iter().map(|id| EntityId(id.0)).collect();

    // Title TEXT: default "Legend", baseline at (x, y - 0.8), height 0.8.
    let (title, title_position, title_height) = h.text(ids[0]);
    assert_eq!(title, "Legend");
    assert_eq!(title_position, p3(origin_x, origin_y - TITLE_HEIGHT, 0.0));
    assert!((title_height - TITLE_HEIGHT).abs() < 1e-12);

    // One swatch Mesh and one label TEXT per Type row, in sorted order.
    for (index, expected_label) in EXPECTED_LABELS.iter().enumerate() {
        let top = origin_y - ROW_HEIGHT * (index as f64 + 1.0);
        let bottom = top - SWATCH_SIZE;
        let swatch_id = ids[1 + index * 2];
        let label_id = ids[2 + index * 2];
        let mesh = h.mesh(swatch_id);
        assert_eq!(
            mesh.vertices,
            vec![
                p3(origin_x, top, 0.0),
                p3(origin_x + SWATCH_SIZE, top, 0.0),
                p3(origin_x + SWATCH_SIZE, bottom, 0.0),
                p3(origin_x, bottom, 0.0),
            ],
            "row {index} swatch vertices"
        );
        assert_eq!(mesh.triangles, vec![[0, 1, 2], [0, 2, 3]]);
        assert_eq!(
            mesh.colors,
            vec![PALETTE[index % PALETTE.len()]; 4],
            "row {index} cycles the fixed palette"
        );
        assert!(mesh.normals.is_empty() && mesh.face_sources.is_empty());
        assert!(mesh.uvs.is_empty() && mesh.texture.is_none() && mesh.pbr.is_none());
        let (label, label_position, label_height) = h.text(label_id);
        assert_eq!(label, *expected_label, "row {index} label");
        assert_eq!(
            label_position,
            p3(
                origin_x + SWATCH_SIZE + SWATCH_GAP,
                top - ROW_HEIGHT * 0.5,
                0.0
            ),
            "row {index} label position"
        );
        assert!((label_height - ROW_TEXT_HEIGHT).abs() < 1e-12);
    }

    // Every created row: Model space, active layer, consecutive draw_order,
    // title/label TEXTS and swatch Meshes only.
    for (index, id) in ids.iter().enumerate() {
        let entity = h.drawing().entity(*id).expect("created row");
        assert_eq!(entity.space, SpaceId::Model, "row {index} in Model space");
        assert_eq!(
            entity.layer,
            LayerId(3),
            "row {index} on the session active layer"
        );
        assert_eq!(
            entity.draw_order,
            6 + index as i64,
            "row {index} draw_order follows the existing maximum (5)"
        );
        let expected_type_key = if index == 0 || index % 2 == 0 {
            "AcDbText"
        } else {
            crate::app_drawing::MESH_TYPE_KEY
        };
        assert_eq!(
            entity.object.type_key, expected_type_key,
            "row {index} type key"
        );
    }

    // One BIM element of category `legend` on the first entity; auto name
    // (not the title), default title, origin and entry count in the psets.
    let element = h.drawing().bim_element(ids[0]).expect("legend identity");
    assert_eq!(element.category.as_deref(), Some("legend"));
    assert_eq!(element.name.as_deref(), Some("Legend 1"));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
    assert_eq!(
        element.pset_text("Identity Data", "Category"),
        Some("legend")
    );
    assert_eq!(element.pset_text("Identity Data", "Name"), Some("Legend 1"));
    assert_eq!(element.pset_text("Identity Data", "Title"), Some("Legend"));
    assert_eq!(element.pset_real("Dimensions", "OriginX"), Some(origin_x));
    assert_eq!(element.pset_real("Dimensions", "OriginY"), Some(origin_y));
    assert_eq!(
        element.pset_value("Dimensions", "EntryCount"),
        Some(&BimValue::Integer(9)),
        "nine Type rows; level and material rows are skipped"
    );
    let ids_text = ids
        .iter()
        .map(|id| id.0.to_string())
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(
        element.psets,
        vec![
            pset(
                "Dimensions",
                vec![
                    BimProperty {
                        name: "OriginX".into(),
                        value: BimValue::Real {
                            value: origin_x,
                            ifc_type: None,
                            unit: None,
                        },
                    },
                    BimProperty {
                        name: "OriginY".into(),
                        value: BimValue::Real {
                            value: origin_y,
                            ifc_type: None,
                            unit: None,
                        },
                    },
                    BimProperty {
                        name: "EntryCount".into(),
                        value: BimValue::Integer(9),
                    },
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "legend"),
                    text_property("Name", "Legend 1"),
                    text_property("Title", "Legend"),
                ],
            ),
            pset(
                "Legend Data",
                vec![
                    BimProperty {
                        name: "EntityCount".into(),
                        value: BimValue::Integer(19),
                    },
                    text_property("Entities", &ids_text),
                ],
            ),
        ],
        "exact legend psets; the entity record lists every id in insertion order"
    );
    for other in &ids[1..] {
        assert!(
            h.drawing().bim_element(*other).is_none(),
            "{other:?} carries no BIM block"
        );
    }
    assert_eq!(
        h.drawing().bim_definitions().len(),
        11,
        "the definition table is not modified"
    );

    // Diagnostic names the element, title, entry count and origin.
    assert_eq!(outcome.diagnostics.len(), 1);
    let created = &outcome.diagnostics[0];
    assert_eq!(created.code, "legend.created");
    assert_eq!(created.object, outcome.objects.first().copied());
    assert!(created.message.contains("Legend 1"), "{}", created.message);
    assert!(
        created.message.contains("titled `Legend`"),
        "{}",
        created.message
    );
    assert!(created.message.contains("9 entries"), "{}", created.message);
    assert!(
        created.message.contains("at (12.5, -7.25)"),
        "{}",
        created.message
    );

    // One undo step removes every table entity and the BIM block; definitions
    // survive. Redo restores all entities and the identity.
    h.step(CommandId::Undo);
    assert_eq!(h.drawing().entities().count(), before_rows);
    assert!(h.drawing().bim_elements().is_empty());
    assert_eq!(h.drawing().bim_definitions().len(), 11);
    for id in &ids {
        assert!(h.drawing().entity(*id).is_none(), "{id:?} removed by undo");
        assert!(
            h.drawing().bim_element(*id).is_none(),
            "{id:?} BIM block removed by undo"
        );
    }
    assert!(
        h.drawing().bim_element(EntityId(900)).is_none(),
        "the fixture LINE never had a BIM block"
    );
    h.step(CommandId::Redo);
    assert_eq!(h.drawing().entities().count(), before_rows + 19);
    assert_eq!(h.drawing().bim_elements().len(), 1);
    for id in &ids {
        assert!(h.drawing().entity(*id).is_some(), "{id:?} restored by redo");
    }
    let redone = h
        .drawing()
        .bim_element(ids[0])
        .expect("redone legend identity");
    assert_eq!(redone.name.as_deref(), Some("Legend 1"));
    assert_eq!(redone.pset_text("Identity Data", "Title"), Some("Legend"));
    assert_eq!(
        redone.pset_value("Dimensions", "EntryCount"),
        Some(&BimValue::Integer(9))
    );
    assert_eq!(
        redone.pset_value("Legend Data", "EntityCount"),
        Some(&BimValue::Integer(19))
    );
    assert_eq!(
        redone.pset_text("Legend Data", "Entities"),
        Some(ids_text.as_str())
    );
}

#[test]
fn legend_uses_explicit_trimmed_title_default_title_and_auto_names_each_legend() {
    let mut h = Harness::with(two_type_definitions());

    // Explicit title: trimmed, rendered, recorded in Title; Name stays the
    // auto name.
    let outcome = h
        .run(legend_payload(0.0, 0.0, Some("  Room Types  ")))
        .expect("LEGEND with title");
    assert_eq!(outcome.objects.len(), 5, "title + 2 rows x 2");
    let ids: Vec<EntityId> = outcome.objects.iter().map(|id| EntityId(id.0)).collect();
    let (title, title_position, title_height) = h.text(ids[0]);
    assert_eq!(title, "Room Types");
    assert_eq!(title_position, p3(0.0, 0.0 - TITLE_HEIGHT, 0.0));
    assert!((title_height - TITLE_HEIGHT).abs() < 1e-12);
    assert_eq!(h.text(ids[2]).0, "Family A: Type A");
    assert_eq!(h.text(ids[4]).0, "Family B: Type A");
    let element = h.drawing().bim_element(ids[0]).expect("legend identity");
    assert_eq!(element.category.as_deref(), Some("legend"));
    assert_eq!(element.name.as_deref(), Some("Legend 1"));
    assert_eq!(
        element.pset_text("Identity Data", "Category"),
        Some("legend")
    );
    assert_eq!(element.pset_text("Identity Data", "Name"), Some("Legend 1"));
    assert_eq!(
        element.pset_text("Identity Data", "Title"),
        Some("Room Types")
    );
    assert_eq!(
        element.pset_value("Dimensions", "EntryCount"),
        Some(&BimValue::Integer(2))
    );
    let ids_text = ids
        .iter()
        .map(|id| id.0.to_string())
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(
        element
            .psets
            .iter()
            .map(|set| set.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Dimensions", "Identity Data", "Legend Data"]
    );
    assert_eq!(
        element.pset_value("Legend Data", "EntityCount"),
        Some(&BimValue::Integer(5))
    );
    assert_eq!(
        element.pset_text("Legend Data", "Entities"),
        Some(ids_text.as_str())
    );
    let created = &outcome.diagnostics[0];
    assert_eq!(created.code, "legend.created");
    assert!(created.message.contains("Legend 1"), "{}", created.message);
    assert!(
        created.message.contains("titled `Room Types`"),
        "{}",
        created.message
    );
    assert!(created.message.contains("2 entries"), "{}", created.message);
    assert!(created.message.contains("at (0, 0)"), "{}", created.message);

    // Omitted title: default "Legend" is rendered and recorded; the next auto
    // name counts the existing legend element.
    let second = h
        .run(legend_payload(20.0, 0.0, None))
        .expect("LEGEND with default title");
    assert_eq!(second.objects.len(), 5);
    let second_ids: Vec<EntityId> = second.objects.iter().map(|id| EntityId(id.0)).collect();
    let (default_title, default_position, _) = h.text(second_ids[0]);
    assert_eq!(default_title, "Legend");
    assert_eq!(default_position, p3(20.0, 0.0 - TITLE_HEIGHT, 0.0));
    let element = h
        .drawing()
        .bim_element(second_ids[0])
        .expect("second legend identity");
    assert_eq!(element.name.as_deref(), Some("Legend 2"));
    assert_eq!(element.pset_text("Identity Data", "Name"), Some("Legend 2"));
    assert_eq!(element.pset_text("Identity Data", "Title"), Some("Legend"));
    assert_eq!(
        element.pset_value("Dimensions", "EntryCount"),
        Some(&BimValue::Integer(2))
    );
    let second_ids_text = second_ids
        .iter()
        .map(|id| id.0.to_string())
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(
        element.pset_value("Legend Data", "EntityCount"),
        Some(&BimValue::Integer(5))
    );
    assert_eq!(
        element.pset_text("Legend Data", "Entities"),
        Some(second_ids_text.as_str())
    );

    // A 64-character explicit title is the accepted boundary.
    let long_title = "T".repeat(64);
    let third = h
        .run(legend_payload(40.0, 0.0, Some(&long_title)))
        .expect("LEGEND with a 64-character title");
    assert_eq!(third.objects.len(), 5);
    let third_ids: Vec<EntityId> = third.objects.iter().map(|id| EntityId(id.0)).collect();
    assert_eq!(h.text(third_ids[0]).0, long_title);
    let element = h
        .drawing()
        .bim_element(third_ids[0])
        .expect("third legend identity");
    assert_eq!(element.name.as_deref(), Some("Legend 3"));
    assert_eq!(
        element.pset_text("Identity Data", "Title"),
        Some(long_title.as_str())
    );
    let third_ids_text = third_ids
        .iter()
        .map(|id| id.0.to_string())
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(
        element.pset_value("Legend Data", "EntityCount"),
        Some(&BimValue::Integer(5))
    );
    assert_eq!(
        element.pset_text("Legend Data", "Entities"),
        Some(third_ids_text.as_str())
    );
}

#[test]
fn legend_refuses_bad_payloads_origins_titles_and_empty_definitions_without_writing() {
    let mut h = Harness::with(fixture_definitions());
    let long_title = "x".repeat(65);
    let cases = [
        (CommandPayload::None, "legend.payload"),
        (
            CommandPayload::Architecture(ArchCommand::ColorFillLegend(ColorFillLegendInput {
                origin: p3(0.0, 0.0, 0.0),
                title: None,
            })),
            "legend.payload",
        ),
        (legend_payload(f64::NAN, 0.0, None), "legend.origin"),
        (legend_payload(0.0, f64::INFINITY, None), "legend.origin"),
        (legend_payload(1_000_001.0, 0.0, None), "legend.origin"),
        (legend_payload(0.0, -1_000_001.0, None), "legend.origin"),
        (legend_payload(0.0, 0.0, Some("   ")), "legend.title"),
        (legend_payload(0.0, 0.0, Some("A\nB")), "legend.title"),
        (legend_payload(0.0, 0.0, Some("A\u{0007}B")), "legend.title"),
        (legend_payload(0.0, 0.0, Some(&long_title)), "legend.title"),
    ];
    for (payload, marker) in cases {
        h.refuse(payload, marker);
    }

    // Only non-Type definition rows: refused with `legend.empty`.
    let mut empty = Harness::with(non_type_definitions());
    empty.refuse(legend_payload(0.0, 0.0, None), "legend.empty");
    assert_eq!(
        empty.drawing().entities().count(),
        1,
        "only the fixture LINE"
    );
    assert!(empty.drawing().bim_elements().is_empty());
    assert_eq!(revision(&empty.app), Revision(0));
    assert_eq!(undo_depth(&empty.app), 0);

    // An empty definition table behaves the same way.
    let mut no_definitions = Harness::with(BimDefinitions::new());
    no_definitions.refuse(legend_payload(0.0, 0.0, Some("Title")), "legend.empty");
    assert_eq!(no_definitions.drawing().entities().count(), 1);
    assert!(no_definitions.drawing().bim_elements().is_empty());
    assert_eq!(revision(&no_definitions.app), Revision(0));
    assert_eq!(undo_depth(&no_definitions.app), 0);
}
