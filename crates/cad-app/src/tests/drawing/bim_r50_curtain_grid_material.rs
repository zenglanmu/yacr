//! Round-50 BIM curtain-grid optional panel material:
//! `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
//! [PANEL <thickness>] [XPOS <p1> <p2> ...] [ZPOS <p1> <p2> ...]
//! [MATERIAL <material tokens...>] [NAME <name tokens...>]`.
//!
//! `MATERIAL <material tokens...>` is the panel material text, placed before
//! the last `NAME` clause. The host receives the already joined string in
//! `CurtainGridInput.material`; only when it is `Some` the host requires a
//! `PANEL` thickness and validates the trimmed text as `1..=64` code points
//! without control characters (`curtaingrid.material`, zero write). Every
//! panel `Identity Data` pset appends `Material = <material>` after `Title`
//! (and after `Group` when `NAME` is also present); frames never receive it.
//! The `curtaingrid.created` diagnostic appends `; material <material>` after
//! the panel tail and before the `; group <name>` suffix. Without `MATERIAL`
//! the legacy psets and diagnostic are byte-for-byte unchanged, and the
//! material still feeds `MATERIALTAKEOFF` (first non-blank `Material` text
//! property) grouped by its resolved name.
//!
//! Wiring note: the registration change adds
//! `mod bim_r50_curtain_grid_material;` to `tests/drawing/mod.rs` and adds
//! `material: Option<String>` to `CurtainGridInput` before `name` (the parser
//! produces the joined material text before `NAME`).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, execute, undo_depth,
};
use super::bim_r45_curtain_grid::{
    app_with, category_ids, host_command, refuse, seed_line, MULLION_LAYER,
};
use super::bim_r47_curtain_panel::assert_panel;
use super::extrude_profile::with_modeler;
use super::*;
use crate::command_payload::CurtainGridInput;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{BimElement, DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, EntityId, LayerId, Revision};
use std::sync::Arc;

/// Fixed 3x3 grid: origin (10, 20, 2), 6x6 with spacing 3, mullion 0.5 and
/// depth 0.25 => 3 vertical + 3 horizontal = 6 frames and 2*2 = 4 panels with
/// clear bay 2.5 x 2.5.
fn grid_payload(
    panel: Option<f64>,
    x_positions: Vec<f64>,
    z_positions: Vec<f64>,
    material: Option<&str>,
    name: Option<&str>,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::CurtainGrid(CurtainGridInput {
        x: 10.0,
        y: 20.0,
        z: 2.0,
        width: 6.0,
        height: 6.0,
        spacing: 3.0,
        mullion: 0.5,
        depth: 0.25,
        panel,
        x_positions,
        z_positions,
        material: material.map(str::to_string),
        name: name.map(str::to_string),
    }))
}

fn identity_property_names(element: &BimElement) -> Vec<&str> {
    let identity = element
        .psets
        .iter()
        .find(|pset| pset.name == "Identity Data")
        .expect("Identity Data pset");
    identity
        .properties
        .iter()
        .map(|property| property.name.as_str())
        .collect()
}

fn pset_names(element: &BimElement) -> Vec<&str> {
    element
        .psets
        .iter()
        .map(|pset| pset.name.as_str())
        .collect()
}

fn has_material(element: &BimElement) -> bool {
    element
        .psets
        .iter()
        .flat_map(|pset| pset.properties.iter())
        .any(|property| property.name == "Material")
}

#[test]
fn curtaingrid_material_marks_panels_only_and_keeps_legacy_fields() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    session.active_layer = MULLION_LAYER;
    let calls = with_modeler(&mut app);
    let before_revision = drawing(&app).revision();
    let before_entities = drawing(&app).entities().count();
    let before_bims = drawing(&app).bim_elements().len();
    let before_undo = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_payload(
            Some(0.1),
            Vec::new(),
            Vec::new(),
            Some("Low E Glass"),
            None,
        ),
    )
    .expect("CURTAINGRID with panel material");
    assert_eq!(outcome.objects.len(), 10, "6 frames + 4 panels");
    let ids: Vec<EntityId> = outcome
        .objects
        .iter()
        .map(|object| EntityId(object.0))
        .collect();
    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(drawing(&app).entities().count(), before_entities + 10);
    assert_eq!(drawing(&app).bim_elements().len(), before_bims + 10);
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(calls.lock().unwrap().len(), 10, "one extrusion per element");
    for (index, &id) in ids.iter().enumerate() {
        let element = drawing(&app).bim_element(id).expect("BIM identity");
        if index < 6 {
            let name = format!("Mullion {}", index + 1);
            assert_native_element(element, "mullion", &name);
            assert_text(element, "Identity Data", "Category", "mullion");
            assert_text(element, "Identity Data", "Name", &name);
            assert_text(element, "Identity Data", "Title", &name);
            assert_eq!(
                identity_property_names(element),
                vec!["Category", "Name", "Title"],
                "frames never receive Material"
            );
            assert_eq!(pset_names(element), vec!["Dimensions", "Identity Data"]);
            assert!(
                !has_material(element),
                "frame {index} must not carry a Material property"
            );
            assert_real(element, "Dimensions", "Volume", 0.75);
            assert_real(element, "Dimensions", "Depth", 0.25);
        } else {
            let panel_index = index - 6;
            let name = format!("Panel {}", panel_index + 1);
            // Bay order: i (X) outer, j (Z) inner; centers advance by the
            // spacing 3 between 2.5-wide clear bays.
            let center_x = 11.5 + 3.0 * (panel_index / 2) as f64;
            let center_z = 3.5 + 3.0 * (panel_index % 2) as f64;
            assert_panel(element, &name, center_x, 20.0, center_z, 2.5, 2.5, 0.1);
            assert_eq!(
                identity_property_names(element),
                vec!["Category", "Name", "Title", "Material"],
                "Material is appended after the legacy Identity Data rows"
            );
            assert_text(element, "Identity Data", "Material", "Low E Glass");
            assert_eq!(pset_names(element), vec!["Dimensions", "Identity Data"]);
            assert_real(element, "Dimensions", "Volume", 2.5 * 2.5 * 0.1);
            assert_real(element, "Dimensions", "Width", 2.5);
            assert_real(element, "Dimensions", "Height", 2.5);
            assert_real(element, "Dimensions", "Thickness", 0.1);
        }
    }
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "curtaingrid.created");
    assert_eq!(diagnostic.object, Some(outcome.objects[0]));
    assert!(
        diagnostic.message.starts_with(
            "CURTAINGRID: created 3 vertical + 3 horizontal = 6 mullions at (10, 20, 2) with width 6, height 6, spacing 3, mullion 0.5, depth 0.25, volume 4.5; entities ["
        ),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.ends_with(&format!(
            "; panels 4 with thickness 0.1, volume 2.5; panel entities [{}..{}]; material Low E Glass",
            outcome.objects[6].0, outcome.objects[9].0
        )),
        "{}",
        diagnostic.message
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    for &id in &ids {
        assert!(drawing(&app).entity(id).is_none(), "undo removes {}", id.0);
        assert!(
            drawing(&app).bim_element(id).is_none(),
            "undo removes BIM {}",
            id.0
        );
    }
    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 2));
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 3));
    for (panel_index, &id) in ids[6..].iter().enumerate() {
        let element = drawing(&app)
            .bim_element(id)
            .expect("redo restores panel BIM");
        assert_eq!(
            identity_property_names(element),
            vec!["Category", "Name", "Title", "Material"],
            "redo restores Material on panel {}",
            panel_index + 1
        );
        assert_text(element, "Identity Data", "Material", "Low E Glass");
    }
    for &id in &ids[..6] {
        let element = drawing(&app)
            .bim_element(id)
            .expect("redo restores frame BIM");
        assert!(
            !has_material(element),
            "redo restores frames without Material"
        );
    }
}

#[test]
fn curtaingrid_material_with_name_and_explicit_positions_combines_clauses() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_payload(
            Some(0.1),
            vec![0.0, 1.5, 4.0],
            vec![0.5, 2.5, 5.0],
            Some("  Low E Glass  "),
            Some("  Pan el XPOS NAME  "),
        ),
    )
    .expect("CURTAINGRID with MATERIAL, NAME and explicit positions");
    assert_eq!(
        outcome.objects.len(),
        10,
        "3 vertical + 3 horizontal + 4 panels"
    );
    let group = "Pan el XPOS NAME";
    let material = "Low E Glass";
    for (index, object) in outcome.objects.iter().enumerate() {
        let element = drawing(&app)
            .bim_element(EntityId(object.0))
            .expect("BIM identity");
        if index < 6 {
            let name = format!("Mullion {}", index + 1);
            assert_native_element(element, "mullion", &name);
            assert_text(element, "Identity Data", "Group", group);
            assert_eq!(
                identity_property_names(element),
                vec!["Category", "Name", "Title", "Group"],
                "frames get Group but never Material"
            );
            assert!(!has_material(element));
        } else {
            let name = format!("Panel {}", index - 5);
            assert_native_element(element, "curtain_panel", &name);
            assert_text(element, "Identity Data", "Group", group);
            assert_text(element, "Identity Data", "Material", material);
            assert_eq!(
                identity_property_names(element),
                vec!["Category", "Name", "Title", "Group", "Material"],
                "Material follows Group in the panel Identity Data pset"
            );
        }
    }
    // Explicit positions still drive the bays: absolute lines X 10, 11.5, 14
    // and Z 2.5, 4.5, 7; clear bays are 1.0/2.0 wide and 1.5/2.0 high.
    let first_panel = drawing(&app)
        .bim_element(EntityId(outcome.objects[6].0))
        .expect("first panel BIM");
    assert_panel(first_panel, "Panel 1", 10.75, 20.0, 3.5, 1.0, 1.5, 0.1);
    assert_text(first_panel, "Identity Data", "Group", group);
    assert_text(first_panel, "Identity Data", "Material", material);
    let last_panel = drawing(&app)
        .bim_element(EntityId(outcome.objects[9].0))
        .expect("last panel BIM");
    assert_panel(last_panel, "Panel 4", 12.75, 20.0, 5.75, 2.0, 2.0, 0.1);
    assert_text(last_panel, "Identity Data", "Material", material);
    assert_eq!(calls.lock().unwrap().len(), 10);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "curtaingrid.created");
    assert!(
        diagnostic
            .message
            .contains("; panels 4 with thickness 0.1, volume "),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.ends_with(&format!(
            "; panel entities [{}..{}]; material Low E Glass; group Pan el XPOS NAME",
            outcome.objects[6].0, outcome.objects[9].0
        )),
        "material precedes the group suffix: {}",
        diagnostic.message
    );
}

#[test]
fn curtaingrid_material_accepts_keyword_like_text_and_64_code_points() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    // The host receives the material as one already joined string; keyword-
    // like words inside it are plain material text, never re-parsed.
    let keyword_material = "NAME PANEL XPOS ZPOS";
    let first = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_payload(
            Some(0.1),
            Vec::new(),
            Vec::new(),
            Some(keyword_material),
            None,
        ),
    )
    .expect("CURTAINGRID with keyword-like material");
    assert_eq!(first.objects.len(), 10);
    for (index, object) in first.objects.iter().enumerate() {
        let element = drawing(&app)
            .bim_element(EntityId(object.0))
            .expect("BIM identity");
        if index < 6 {
            assert!(!has_material(element), "frame {index} has no Material");
        } else {
            assert_text(element, "Identity Data", "Material", keyword_material);
        }
    }
    assert!(
        first.diagnostics[0]
            .message
            .ends_with(&format!("; material {keyword_material}")),
        "{}",
        first.diagnostics[0].message
    );
    // 64 code points (multi-byte characters count as code points, not bytes).
    let long_material = "界".repeat(64);
    assert_eq!(long_material.chars().count(), 64);
    let second = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_payload(
            Some(0.1),
            Vec::new(),
            Vec::new(),
            Some(&long_material),
            None,
        ),
    )
    .expect("CURTAINGRID with 64-code-point material");
    assert_eq!(second.objects.len(), 10);
    for (index, object) in second.objects.iter().enumerate() {
        let element = drawing(&app)
            .bim_element(EntityId(object.0))
            .expect("BIM identity");
        if index < 6 {
            assert!(!has_material(element), "frame {index} has no Material");
        } else {
            assert_eq!(
                identity_property_names(element),
                vec!["Category", "Name", "Title", "Material"]
            );
            assert_text(element, "Identity Data", "Material", &long_material);
        }
    }
    assert!(
        second.diagnostics[0]
            .message
            .ends_with(&format!("; material {long_material}")),
        "{}",
        second.diagnostics[0].message
    );
    assert_eq!(calls.lock().unwrap().len(), 20);
}

#[test]
fn curtaingrid_material_refuses_without_panel_or_invalid_text_without_writing() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    // MATERIAL requires PANEL: a frame-only grid refuses as curtaingrid.material.
    refuse(
        &mut app,
        &mut session,
        grid_payload(None, Vec::new(), Vec::new(), Some("Glass"), None),
        "curtaingrid.material",
    );
    // A valid PANEL does not excuse an empty/blank/overlong/control material.
    let over_limit = "a".repeat(65);
    let invalid = ["", "   ", over_limit.as_str(), "A\nB", "A\tB", "A\u{85}B"];
    for material in invalid {
        refuse(
            &mut app,
            &mut session,
            grid_payload(Some(0.1), Vec::new(), Vec::new(), Some(material), None),
            "curtaingrid.material",
        );
    }
    // MATERIAL before NAME: a bad material is checked first even when a group
    // name is also present, and the refusal still writes nothing.
    refuse(
        &mut app,
        &mut session,
        grid_payload(Some(0.1), Vec::new(), Vec::new(), Some(""), Some("Group")),
        "curtaingrid.material",
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "material refusals never reach the modeler"
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn curtaingrid_without_material_keeps_legacy_psets_and_diagnostic() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let _calls = with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_payload(Some(0.1), Vec::new(), Vec::new(), None, None),
    )
    .expect("CURTAINGRID without MATERIAL");
    for object in &outcome.objects {
        let element = drawing(&app)
            .bim_element(EntityId(object.0))
            .expect("BIM identity");
        assert_eq!(
            identity_property_names(element),
            vec!["Category", "Name", "Title"],
            "no Material row without MATERIAL"
        );
        assert!(
            !has_material(element),
            "no Material property anywhere without MATERIAL"
        );
        assert_eq!(
            pset_names(element),
            vec!["Dimensions", "Identity Data"],
            "legacy psets stay unchanged"
        );
    }
    let entities = outcome
        .objects
        .iter()
        .map(|object| object.0.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let expected = format!(
        "CURTAINGRID: created 3 vertical + 3 horizontal = 6 mullions at (10, 20, 2) with width 6, height 6, spacing 3, mullion 0.5, depth 0.25, volume 4.5; entities [{entities}]; panels 4 with thickness 0.1, volume 2.5; panel entities [{}..{}]",
        outcome.objects[6].0, outcome.objects[9].0
    );
    assert_eq!(
        outcome.diagnostics[0].message, expected,
        "without MATERIAL the created diagnostic is byte-for-byte legacy"
    );
}

#[test]
fn curtaingrid_material_round_trips_through_snapshot_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (MULLION_LAYER, "MULLIONS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder.insert_entity(seed_line()).unwrap();
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    host.session.active_layer = MULLION_LAYER;
    let calls = with_modeler(&mut host.application);
    let outcome = host
        .application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::CurtainGrid,
                grid_payload(
                    Some(0.1),
                    Vec::new(),
                    Vec::new(),
                    Some("Low E Glass"),
                    Some("Curtain Group A"),
                ),
            ),
        )
        .expect("CURTAINGRID with material");
    assert_eq!(outcome.objects.len(), 10, "6 frames + 4 panels");
    assert_eq!(calls.lock().unwrap().len(), 10);
    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("curtaingrid-material.ymodel".into()),
        )
        .expect("install");
    let reopened_document = reopened.document_id;
    let db = &reopened.application.workspace.documents[&reopened_document].drawing;
    assert_eq!(category_ids(db, "curtain_panel").len(), 4);
    assert_eq!(category_ids(db, "mullion").len(), 6);
    for (index, object) in outcome.objects.iter().enumerate() {
        let id = EntityId(object.0);
        let element = db.bim_element(id).expect("reopened BIM identity");
        let (category, name) = if index < 6 {
            ("mullion", format!("Mullion {}", index + 1))
        } else {
            ("curtain_panel", format!("Panel {}", index - 5))
        };
        assert_native_element(element, category, &name);
        assert_text(element, "Identity Data", "Group", "Curtain Group A");
        if index < 6 {
            assert_eq!(
                identity_property_names(element),
                vec!["Category", "Name", "Title", "Group"],
                "reopened frames still carry no Material"
            );
            assert!(!has_material(element));
        } else {
            assert_eq!(
                identity_property_names(element),
                vec!["Category", "Name", "Title", "Group", "Material"]
            );
            assert_text(element, "Identity Data", "Material", "Low E Glass");
        }
    }
    // The reopened panel keeps its geometry and legacy dimensions.
    let first_panel = db
        .bim_element(EntityId(outcome.objects[6].0))
        .expect("reopened panel BIM");
    assert_panel(first_panel, "Panel 1", 11.5, 20.0, 3.5, 2.5, 2.5, 0.1);
    assert_text(first_panel, "Identity Data", "Material", "Low E Glass");
    assert_text(first_panel, "Identity Data", "Group", "Curtain Group A");
}

#[test]
fn curtaingrid_material_feeds_material_takeoff() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    let grid = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_payload(
            Some(0.1),
            Vec::new(),
            Vec::new(),
            Some("Low E Glass"),
            None,
        ),
    )
    .expect("CURTAINGRID with panel material");
    assert_eq!(grid.objects.len(), 10);
    assert_eq!(calls.lock().unwrap().len(), 10);
    let before_revision = drawing(&app).revision();
    let before_entities = drawing(&app).entities().count();
    let before_undo = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MaterialTakeoff,
        CommandPayload::None,
    )
    .expect("MATERIALTAKEOFF");
    assert_eq!(
        drawing(&app).revision(),
        before_revision,
        "read-only command"
    );
    assert_eq!(
        drawing(&app).entities().count(),
        before_entities,
        "read-only command"
    );
    assert_eq!(undo_depth(&app), before_undo, "read-only command");
    assert_eq!(outcome.objects.len(), 10, "every BIM element is listed");
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .map(|row| row.code.as_str())
            .collect::<Vec<_>>(),
        vec![
            "materialtakeoff.report",
            "materialtakeoff.material",
            "materialtakeoff.material",
        ]
    );
    assert_eq!(
        outcome.diagnostics[0].message,
        "MATERIALTAKEOFF: 2 material(s), 10 measured element(s), 0 element(s) without Area/Volume, total area 0, total volume 7",
        "frame volume 4.5 + panel volume 2.5"
    );
    assert_eq!(
        outcome.diagnostics[1].message,
        "MATERIALTAKEOFF (unassigned): 6 element(s), area 0, volume 4.5",
        "frames stay unassigned"
    );
    assert_eq!(
        outcome.diagnostics[2].message,
        "MATERIALTAKEOFF Low E Glass: 4 element(s), area 0, volume 2.5",
        "panels aggregate under the written Material text"
    );
}
