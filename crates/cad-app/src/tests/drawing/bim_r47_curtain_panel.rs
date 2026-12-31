//! Round-47 BIM curtain-grid panels:
//! `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
//! [PANEL <thickness>] [NAME <name tokens...>]`.
//!
//! `PANEL <thickness>` adds one exact `curtain_panel` box per clear bay after
//! all mullions in the same `insert_with_bim` transaction (one revision, one
//! undo step). Panels are ordered with the X bay `i` outer and the Z bay `j`
//! inner; clear bay width/height is the gap between the adjacent mullion inner
//! faces. The fake extrude modeler pins the box footprint, direction/distance,
//! BIM category/names/psets and the combined frame + panel cap independently
//! of the kernel. Every refusal checks zero revision, zero entity/BIM change
//! and zero undo step.
//!
//! Wiring note: the registration change adds `mod bim_r47_curtain_panel;` to
//! `tests/drawing/mod.rs` (not owned by this change).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, execute, p, undo_depth,
};
use super::bim_r45_curtain_grid::{
    app_with, assert_profile, category_ids, frame_names, host_command, line_edge, mullion_payload,
    refuse, seed_line, TwoShellModeler, MULLION_LAYER,
};
use super::chamfer_edge::BlockingBooleanModeler;
use super::extrude_profile::{with_modeler, ExtrudeCall};
use super::*;
use crate::command_payload::CurtainGridInput;
use crate::host::HostController;
use crate::tasks::{SolidBooleanOperand, SolidBooleanPlan};
use crate::PersistenceState;
use cad_db::{BimElement, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    BodyKind, DatabaseId, DocumentId, EntityId, LayerId, Revision, SemanticGeometry, SpaceId,
};
use cad_kernel_adapter::BooleanOp;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

#[allow(clippy::too_many_arguments)]
fn panel_payload(
    x: f64,
    y: f64,
    z: f64,
    width: f64,
    height: f64,
    spacing: f64,
    mullion: f64,
    depth: f64,
    thickness: f64,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::CurtainGrid(CurtainGridInput {
        x,
        y,
        z,
        width,
        height,
        spacing,
        mullion,
        depth,
        panel: Some(thickness),
        x_positions: Vec::new(),
        z_positions: Vec::new(),
        material: None,
        name: None,
    }))
}

/// Set the optional `NAME` group on an already-built `CURTAINGRID` payload.
pub(crate) fn with_group_name(payload: CommandPayload, name: Option<&str>) -> CommandPayload {
    match payload {
        CommandPayload::Architecture(ArchCommand::CurtainGrid(mut input)) => {
            input.name = name.map(str::to_string);
            CommandPayload::Architecture(ArchCommand::CurtainGrid(input))
        }
        other => other,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn assert_panel(
    element: &BimElement,
    name: &str,
    center_x: f64,
    center_y: f64,
    center_z: f64,
    width: f64,
    height: f64,
    thickness: f64,
) {
    assert_native_element(element, "curtain_panel", name);
    assert_text(element, "Identity Data", "Category", "curtain_panel");
    assert_text(element, "Identity Data", "Name", name);
    assert_text(element, "Identity Data", "Title", name);
    for (key, value) in [
        ("X", center_x),
        ("Y", center_y),
        ("Z", center_z),
        ("Width", width),
        ("Height", height),
        ("Thickness", thickness),
        ("Volume", width * height * thickness),
    ] {
        assert_real(element, "Dimensions", key, value);
    }
}

#[test]
fn curtaingrid_panel_builds_exact_panels_in_the_same_transaction() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    session.active_layer = MULLION_LAYER;
    let calls = with_modeler(&mut app);
    for (elevation, name) in [(3.5, "Mid Low"), (6.5, "Mid High")] {
        let payload = CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation,
            name: Some(name.into()),
        }));
        execute(&mut app, &mut session, CommandId::Level, payload).expect("LEVEL");
    }
    let before_revision = drawing(&app).revision();
    let before_entities = drawing(&app).entities().count();
    let before_bims = drawing(&app).bim_elements().len();
    let before_undo = undo_depth(&app);
    let max_order = drawing(&app)
        .entities()
        .map(|e| e.draw_order)
        .max()
        .expect("seeded");
    // Same 3x3 grid as the frame contract: 3 vertical + 3 horizontal = 6
    // frames, 2*2 = 4 panels of clear bay 3 - 0.5 = 2.5.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        panel_payload(10.0, 20.0, 2.0, 6.0, 6.0, 3.0, 0.5, 0.25, 0.1),
    )
    .expect("CURTAINGRID with panels");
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
    for (index, &id) in ids.iter().enumerate() {
        let entity = drawing(&app).entity(id).expect("created row");
        assert_eq!(entity.object.type_key, "AcDb3dSolid");
        assert_eq!(entity.layer, MULLION_LAYER);
        assert_eq!(entity.space, SpaceId::Model);
        assert_eq!(entity.draw_order, max_order + 1 + index as i64);
        let SemanticGeometry::Body3d(body) = &entity.geometry else {
            panic!("row {index} is not Body3d")
        };
        assert_eq!(body.kind, BodyKind::Solid);
        assert_eq!(body.exact_brep().expect("exact B-Rep").shells.len(), 1);
    }
    assert_eq!(
        frame_names(&app, &outcome.objects)
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec![
            "Mullion 1",
            "Mullion 2",
            "Mullion 3",
            "Mullion 4",
            "Mullion 5",
            "Mullion 6",
            "Panel 1",
            "Panel 2",
            "Panel 3",
            "Panel 4",
        ],
        "frames first, then panels; panel names count only curtain_panel rows"
    );
    assert_eq!(category_ids(drawing(&app), "mullion").len(), 6);
    assert_eq!(category_ids(drawing(&app), "curtain_panel").len(), 4);
    // Bay order: i (X) outer, j (Z) inner.
    let panel_places = [(11.5, 3.5), (11.5, 6.5), (14.5, 3.5), (14.5, 6.5)];
    let panel_levels = ["Mid Low", "Mid High", "Mid Low", "Mid High"];
    for (panel_index, &(center_x, center_z)) in panel_places.iter().enumerate() {
        let id = ids[6 + panel_index];
        let element = drawing(&app).bim_element(id).expect("panel BIM identity");
        assert_panel(
            element,
            &format!("Panel {}", panel_index + 1),
            center_x,
            20.0,
            center_z,
            2.5,
            2.5,
            0.1,
        );
        assert_text(element, "Level", "Name", panel_levels[panel_index]);
        assert_real(element, "Level", "BaseOffset", 0.0);
    }
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 10, "6 frame extrusions + 4 panel extrusions");
        let expected_panels: [(f64, f64, f64, f64); 4] = [
            (10.25, 12.75, 2.25, 4.75),
            (10.25, 12.75, 5.25, 7.75),
            (13.25, 15.75, 2.25, 4.75),
            (13.25, 15.75, 5.25, 7.75),
        ];
        for (panel_index, &(x_low, x_high, z_low, z_high)) in expected_panels.iter().enumerate() {
            let call = &calls[6 + panel_index];
            assert_eq!(call.curves, 4);
            assert_eq!(call.direction, p(0.0, 0.0, 1.0), "panel along +Z");
            assert_eq!(
                call.distance,
                z_high - z_low,
                "panel extrusion = clear height"
            );
            assert_profile(
                &call.profile,
                &[
                    p(x_low, 20.0 - 0.05, z_low),
                    p(x_high, 20.0 - 0.05, z_low),
                    p(x_high, 20.0 + 0.05, z_low),
                    p(x_low, 20.0 + 0.05, z_low),
                ],
            );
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
        diagnostic.message.contains(&format!(
            "; panels 4 with thickness 0.1, volume 2.5; panel entities [{}..{}]",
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
    assert_eq!(
        drawing(&app).revision(),
        Revision(before_revision.0 + 2),
        "the panel grid and its undo each bump the revision once"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(
        drawing(&app).revision(),
        Revision(before_revision.0 + 3),
        "redo is one revision"
    );
    assert_eq!(drawing(&app).entities().count(), before_entities + 10);
    assert_eq!(drawing(&app).bim_elements().len(), before_bims + 10);
    for (panel_index, &(center_x, center_z)) in panel_places.iter().enumerate() {
        let id = ids[6 + panel_index];
        let element = drawing(&app)
            .bim_element(id)
            .expect("redo restores panel BIM");
        assert_panel(
            element,
            &format!("Panel {}", panel_index + 1),
            center_x,
            20.0,
            center_z,
            2.5,
            2.5,
            0.1,
        );
    }
}

#[test]
fn curtaingrid_panel_names_continue_the_panel_category_only() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    // 3 vertical + 3 horizontal = 6 frames, 2*2 = 4 panels (Panel 1..4).
    let first = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        panel_payload(0.0, 0.0, 0.0, 4.0, 4.0, 2.0, 0.4, 0.2, 0.1),
    )
    .expect("CURTAINGRID with panels");
    assert_eq!(
        frame_names(&app, &first.objects)
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec![
            "Mullion 1",
            "Mullion 2",
            "Mullion 3",
            "Mullion 4",
            "Mullion 5",
            "Mullion 6",
            "Panel 1",
            "Panel 2",
            "Panel 3",
            "Panel 4",
        ]
    );
    assert_eq!(category_ids(drawing(&app), "mullion").len(), 6);
    assert_eq!(category_ids(drawing(&app), "curtain_panel").len(), 4);
    // An explicit mullion advances only the mullion count.
    execute(
        &mut app,
        &mut session,
        CommandId::Mullion,
        mullion_payload(0.0, 0.0, 0.0, "Existing Vertical"),
    )
    .expect("seed MULLION");
    // 2 vertical + 2 horizontal = 4 frames, 1*1 = 1 panel.
    let second = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        panel_payload(10.0, 0.0, 0.0, 2.0, 2.0, 2.0, 0.4, 0.2, 0.1),
    )
    .expect("CURTAINGRID after existing panel rows");
    assert_eq!(
        frame_names(&app, &second.objects)
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec![
            "Mullion 8",
            "Mullion 9",
            "Mullion 10",
            "Mullion 11",
            "Panel 5"
        ],
        "existing Panel rows continue at Panel 5; mullions count 6 + 1 existing"
    );
    assert_eq!(category_ids(drawing(&app), "mullion").len(), 11);
    assert_eq!(category_ids(drawing(&app), "curtain_panel").len(), 5);
    assert_eq!(
        calls.lock().unwrap().len(),
        10 + 1 + 5,
        "every frame and panel extrudes once"
    );
    assert_eq!(undo_depth(&app), 3);
}

#[test]
fn curtaingrid_panel_refuses_bad_thickness_and_tiny_bays_without_writing() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    for thickness in [0.0, -1.0, f64::NAN, f64::INFINITY, 1_000_001.0] {
        refuse(
            &mut app,
            &mut session,
            panel_payload(0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 0.2, 0.1, thickness),
            "curtaingrid.panel",
        );
    }
    // (width, height, spacing, mullion): clear bay width/height <= mullion.
    for (width, height, spacing, mullion) in [
        (1.0, 2.0, 2.0, 1.0),
        (2.0, 1.0, 2.0, 1.0),
        (3.0, 3.0, 1.0, 1.5),
    ] {
        refuse(
            &mut app,
            &mut session,
            panel_payload(0.0, 0.0, 0.0, width, height, spacing, mullion, 0.1, 0.05),
            "curtaingrid.panel",
        );
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "no refusal reaches the modeler"
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn curtaingrid_panel_refuses_frame_plus_panel_count_over_limit_without_writing() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    // 16/1 + 1 => 17 vertical + 17 horizontal = 34 frames; 16*16 = 256
    // panels; 34 + 256 = 290 > 256 (the frames alone are under the limit).
    let error = refuse(
        &mut app,
        &mut session,
        panel_payload(0.0, 0.0, 0.0, 16.0, 16.0, 1.0, 0.2, 0.1, 0.05),
        "curtaingrid.count",
    );
    let text = format!("{error:?}");
    assert!(
        text.contains("17 vertical + 17 horizontal = 34 frames + 256 panels = 290"),
        "count refusal names frames + panels: {text}"
    );
    assert!(text.contains("limit is 256"), "{text}");
    assert!(
        calls.lock().unwrap().is_empty(),
        "count refusal never reaches the modeler"
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn curtaingrid_panel_inclusive_extent_bounds_stay_finite() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        panel_payload(
            1_000_000.0,
            -1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            2.0,
            1_000_000.0,
            1_000_000.0,
        ),
    )
    .expect("CURTAINGRID with a panel at inclusive bounds");
    assert_eq!(
        outcome.objects.len(),
        5,
        "2 vertical + 2 horizontal + 1 panel"
    );
    let panel_id = EntityId(outcome.objects[4].0);
    let panel = drawing(&app)
        .bim_element(panel_id)
        .expect("panel BIM identity");
    let bay = 1_000_000.0 - 2.0;
    // Clear bay spans 1_000_001..1_999_999; centers at 1_500_000.
    assert_panel(
        panel,
        "Panel 1",
        1_500_000.0,
        -1_000_000.0,
        1_500_000.0,
        bay,
        bay,
        1_000_000.0,
    );
    assert!(
        panel
            .pset_real("Dimensions", "Volume")
            .is_some_and(f64::is_finite),
        "the panel volume stays finite"
    );
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 5, "4 frames + 1 panel");
    assert_eq!(calls[4].direction, p(0.0, 0.0, 1.0), "panel along +Z");
    assert_eq!(calls[4].distance, bay);
    assert_profile(
        &calls[4].profile,
        &[
            p(1_000_001.0, -1_500_000.0, 1_000_001.0),
            p(1_999_999.0, -1_500_000.0, 1_000_001.0),
            p(1_999_999.0, -500_000.0, 1_000_001.0),
            p(1_000_001.0, -500_000.0, 1_000_001.0),
        ],
    );
}

#[test]
fn curtaingrid_panel_refusals_write_nothing_without_modeler_busy_or_two_shells() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    // No modeler: exact_solid refuses with the stable runtime marker.
    refuse(
        &mut app,
        &mut session,
        panel_payload(0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 0.2, 0.1, 0.05),
        "unsupported-runtime: solid-modeler",
    );
    // Kernel busy: hold the boolean slot and check a panel command refuses.
    let calls = with_modeler(&mut app);
    let seed_outcome = execute(
        &mut app,
        &mut session,
        CommandId::Mullion,
        mullion_payload(0.0, 0.0, 0.0, "Seed For Boolean"),
    )
    .expect("seed MULLION");
    let seed = EntityId(seed_outcome.objects[0].0);
    let seed_entity = drawing(&app).entity(seed).expect("seed mullion").clone();
    let seed_brep = match &seed_entity.geometry {
        SemanticGeometry::Body3d(body) => body.exact_brep().expect("exact seed brep").clone(),
        other => panic!("expected a Body3d, got {other:?}"),
    };
    let release = Arc::new(AtomicBool::new(false));
    let operands: Vec<SolidBooleanOperand> = (0..2)
        .map(|_| SolidBooleanOperand {
            id: seed_entity.id,
            revision: seed_entity.object.revision,
            brep: seed_brep.clone(),
            snapshot: seed_entity.clone(),
        })
        .collect();
    let plan = SolidBooleanPlan {
        document: DocumentId(1),
        op: BooleanOp::Union,
        layer: LayerId(0),
        space: SpaceId::Model,
        draw_order: 0,
        operands,
    };
    app.start_solid_boolean(
        plan,
        Arc::new(BlockingBooleanModeler {
            release: release.clone(),
        }),
    )
    .expect("hold the boolean slot");
    assert!(app.solid_boolean_running(), "the kernel slot is held");
    let before_entities = drawing(&app).entities().count();
    let before_bims = drawing(&app).bim_elements().len();
    let before_revision = drawing(&app).revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        panel_payload(0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 0.2, 0.1, 0.05),
    )
    .expect_err("kernel busy with panel");
    let text = format!("{error:?}");
    assert!(text.contains("curtaingrid.kernel_busy"), "{text}");
    assert_eq!(drawing(&app).entities().count(), before_entities);
    assert_eq!(drawing(&app).bim_elements().len(), before_bims);
    assert_eq!(drawing(&app).revision(), before_revision);
    assert_eq!(
        calls.lock().unwrap().len(),
        1,
        "no panel or frame reaches the modeler while busy"
    );
    release.store(true, std::sync::atomic::Ordering::SeqCst);
    app.abort_solid_boolean();
    // Two-shell answer: not one closed solid -> curtaingrid.solid, zero write.
    let (mut two_app, mut two_session) = app_with(vec![seed_line()]);
    two_app.set_solid_modeler(Some(Arc::new(TwoShellModeler)));
    refuse(
        &mut two_app,
        &mut two_session,
        panel_payload(0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 0.2, 0.1, 0.05),
        "curtaingrid.solid",
    );
    assert_eq!(undo_depth(&two_app), 0);
}

#[test]
fn curtaingrid_panel_round_trips_through_snapshot_and_reopen() {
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
                panel_payload(3.0, 4.0, 1.0, 4.0, 4.0, 4.0, 0.4, 0.2, 0.1),
            ),
        )
        .expect("CURTAINGRID with panel");
    assert_eq!(
        outcome.objects.len(),
        5,
        "2 vertical + 2 horizontal + 1 panel"
    );
    assert_eq!(calls.lock().unwrap().len(), 5);
    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("curtaingrid-panel.ymodel".into()),
        )
        .expect("install");
    let reopened_document = reopened.document_id;
    let db = &reopened.application.workspace.documents[&reopened_document].drawing;
    let panel_id = EntityId(outcome.objects[4].0);
    assert_eq!(
        category_ids(db, "curtain_panel"),
        vec![panel_id],
        "the panel keeps its entity id"
    );
    assert_eq!(category_ids(db, "mullion").len(), 4);
    let entity = db.entity(panel_id).expect("reopened panel row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert_eq!(entity.layer, MULLION_LAYER);
    assert_eq!(entity.space, SpaceId::Model);
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("expected a Body3d panel after reopen");
    };
    assert_eq!(body.kind, BodyKind::Solid);
    assert_eq!(
        body.exact_brep()
            .expect("reopened panel exact B-Rep")
            .shells
            .len(),
        1
    );
    let panel = db
        .bim_element(panel_id)
        .expect("reopened panel BIM identity");
    // Clear bay = 4 - 0.4 = 3.6; center (3 + 2, 4, 1 + 2).
    assert_panel(panel, "Panel 1", 5.0, 4.0, 3.0, 3.6, 3.6, 0.1);
    assert!(panel.psets.iter().all(|pset| pset.name.as_str() != "Level"));
    let vertical = db
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("reopened vertical BIM");
    assert_real(vertical, "Dimensions", "Volume", 0.32);
    assert_eq!(vertical.name.as_deref(), Some("Mullion 1"));
    for (index, object) in outcome.objects[..4].iter().enumerate() {
        let element = db
            .bim_element(EntityId(object.0))
            .expect("reopened frame BIM");
        assert_native_element(element, "mullion", &format!("Mullion {}", index + 1));
    }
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

#[test]
fn curtaingrid_group_name_marks_frames_and_panels_but_keeps_auto_names() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    session.active_layer = MULLION_LAYER;
    let calls = with_modeler(&mut app);
    let before_revision = drawing(&app).revision();
    let before_entities = drawing(&app).entities().count();
    let before_bims = drawing(&app).bim_elements().len();
    let before_undo = undo_depth(&app);
    // The app receives an already joined/trimmed name; a multi-token name with
    // keyword-like words and surrounding whitespace trims to its inner text.
    let group = "Pan el XPOS NAME";
    let payload = with_group_name(
        panel_payload(10.0, 20.0, 2.0, 6.0, 6.0, 3.0, 0.5, 0.25, 0.1),
        Some("  Pan el XPOS NAME  "),
    );
    let outcome = execute(&mut app, &mut session, CommandId::CurtainGrid, payload)
        .expect("CURTAINGRID with NAME");
    assert_eq!(
        outcome.objects.len(),
        10,
        "NAME marks the group only and adds no geometry"
    );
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
    assert_eq!(
        frame_names(&app, &outcome.objects)
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec![
            "Mullion 1",
            "Mullion 2",
            "Mullion 3",
            "Mullion 4",
            "Mullion 5",
            "Mullion 6",
            "Panel 1",
            "Panel 2",
            "Panel 3",
            "Panel 4",
        ],
        "the group name never replaces the automatic entity names"
    );
    for (index, &id) in ids.iter().enumerate() {
        let element = drawing(&app).bim_element(id).expect("BIM identity");
        let (category, name) = if index < 6 {
            ("mullion", format!("Mullion {}", index + 1))
        } else {
            ("curtain_panel", format!("Panel {}", index - 5))
        };
        assert_native_element(element, category, &name);
        assert_text(element, "Identity Data", "Category", category);
        assert_text(element, "Identity Data", "Name", &name);
        assert_text(element, "Identity Data", "Title", &name);
        assert_text(element, "Identity Data", "Group", group);
        assert_eq!(
            identity_property_names(element),
            vec!["Category", "Name", "Title", "Group"],
            "Group is appended after the legacy Identity Data rows"
        );
        assert_eq!(
            element
                .psets
                .iter()
                .map(|pset| pset.name.as_str())
                .collect::<Vec<_>>(),
            vec!["Dimensions", "Identity Data"],
            "the legacy psets stay unchanged"
        );
    }
    // Legacy pset values are untouched by the group.
    let first = drawing(&app).bim_element(ids[0]).unwrap();
    assert_real(first, "Dimensions", "Volume", 0.75);
    assert_real(first, "Dimensions", "Width", 0.5);
    let first_panel = drawing(&app).bim_element(ids[6]).unwrap();
    assert_real(first_panel, "Dimensions", "Width", 2.5);
    assert_real(first_panel, "Dimensions", "Thickness", 0.1);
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
            "; panels 4 with thickness 0.1, volume 2.5; panel entities [{}..{}]; group {group}",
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
        assert!(
            drawing(&app).bim_element(id).is_none(),
            "undo removes {}",
            id.0
        );
    }
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    for (index, &id) in ids.iter().enumerate() {
        let element = drawing(&app).bim_element(id).expect("redo restores BIM");
        let name = if index < 6 {
            format!("Mullion {}", index + 1)
        } else {
            format!("Panel {}", index - 5)
        };
        assert_eq!(element.name.as_deref(), Some(name.as_str()));
        assert_text(element, "Identity Data", "Group", group);
    }
}

#[test]
fn curtaingrid_group_name_accepts_64_code_points_and_frame_only_grid() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    let long_group = "界".repeat(64);
    let payload = with_group_name(
        CommandPayload::Architecture(ArchCommand::CurtainGrid(CurtainGridInput {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            width: 2.0,
            height: 2.0,
            spacing: 2.0,
            mullion: 0.4,
            depth: 0.2,
            panel: None,
            x_positions: Vec::new(),
            z_positions: Vec::new(),
            material: None,
            name: None,
        })),
        Some(&long_group),
    );
    let outcome = execute(&mut app, &mut session, CommandId::CurtainGrid, payload)
        .expect("CURTAINGRID with a 64-code-point NAME");
    assert_eq!(outcome.objects.len(), 4, "2 vertical + 2 horizontal");
    for (index, object) in outcome.objects.iter().enumerate() {
        let element = drawing(&app)
            .bim_element(EntityId(object.0))
            .expect("frame BIM");
        assert_native_element(element, "mullion", &format!("Mullion {}", index + 1));
        assert_text(element, "Identity Data", "Group", &long_group);
    }
    let diagnostic = &outcome.diagnostics[0];
    let entities = outcome
        .objects
        .iter()
        .map(|object| object.0.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    assert!(
        diagnostic
            .message
            .ends_with(&format!("; entities [{entities}]; group {long_group}")),
        "{}",
        diagnostic.message
    );
    assert_eq!(calls.lock().unwrap().len(), 4);
}

#[test]
fn curtaingrid_group_name_refuses_invalid_names_without_writing() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    let over_limit = "a".repeat(65);
    let invalid = ["", "   ", over_limit.as_str(), "A\nB", "A\tB", "A\u{85}B"];
    for name in invalid {
        refuse(
            &mut app,
            &mut session,
            with_group_name(
                panel_payload(0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 0.2, 0.1, 0.05),
                Some(name),
            ),
            "curtaingrid.name",
        );
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "name refusals never reach the modeler"
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn curtaingrid_without_name_keeps_legacy_psets_and_diagnostic() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let _calls = with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        panel_payload(10.0, 20.0, 2.0, 6.0, 6.0, 3.0, 0.5, 0.25, 0.1),
    )
    .expect("CURTAINGRID without NAME");
    for object in &outcome.objects {
        let element = drawing(&app)
            .bim_element(EntityId(object.0))
            .expect("BIM identity");
        assert_eq!(
            identity_property_names(element),
            vec!["Category", "Name", "Title"],
            "no Group row without NAME"
        );
        assert!(
            element.psets.iter().all(|pset| pset
                .properties
                .iter()
                .all(|property| property.name != "Group")),
            "no Group property anywhere without NAME"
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
        "without NAME the created diagnostic is byte-for-byte legacy"
    );
}
