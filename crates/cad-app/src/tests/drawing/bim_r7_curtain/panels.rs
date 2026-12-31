//! Round-51 `CURTAINBYFACE ... PANEL <thickness>` contracts.
//!
//! `PANEL` is an optional keyword right after `depth`; without it the legacy
//! frame-only command and its messages stay byte-for-byte unchanged. With it,
//! one exact `curtain_panel` solid is created per clear bay after all frames in
//! the same `insert_with_bim` transaction (one revision, one undo step). Bays
//! run i (X) outer, j (Y) inner; the panel footprint is the clear-bay
//! parallelogram between the adjacent mullion inner faces, extruded along the
//! outward face normal `w` by the panel thickness.

#![allow(unused_imports, unused_macros)]
use super::super::bim_r45_curtain_grid::{category_ids, host_command, TwoShellModeler};
use super::super::chamfer_edge::BlockingBooleanModeler;
use super::super::solids::unit_box;
use super::*;
use crate::host::HostController;
use crate::tasks::{SolidBooleanOperand, SolidBooleanPlan};
use crate::PersistenceState;
use cad_db::{BimElement, DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, Point3, SpaceId};
use cad_kernel_adapter::BooleanOp;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

fn curtain_panel_payload(
    spacing: f64,
    mullion: f64,
    depth: f64,
    panel: Option<f64>,
    name: Option<&str>,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::CurtainByFace(CurtainByFaceInput {
        spacing,
        mullion,
        depth,
        panel,
        name: name.map(str::to_string),
    }))
}

fn assert_panel_refusal(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
    marker: &str,
) -> String {
    let (revision, entities, bims, undo) = (
        drawing(app).revision(),
        entity_count(app),
        drawing(app).bim_elements().len(),
        undo_depth(app),
    );
    let error = execute(app, session, CommandId::CurtainByFace, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(drawing(app).revision(), revision, "refusal writes nothing");
    assert_eq!(entity_count(app), entities, "refusal writes no entity");
    assert_eq!(
        drawing(app).bim_elements().len(),
        bims,
        "refusal writes no BIM identity"
    );
    assert_eq!(undo_depth(app), undo, "refusal adds no undo step");
    text
}

fn assert_panel_identity(element: &BimElement, name: &str, face_key: &str) {
    assert_native_element(element, "curtain_panel", name);
    assert_text(element, "Identity Data", "Category", "curtain_panel");
    assert_text(element, "Identity Data", "Name", name);
    assert_text(element, "Identity Data", "Title", name);
    assert_text(element, "Identity Data", "FaceKey", face_key);
}

fn assert_panel_dimensions(
    element: &BimElement,
    center: Point3,
    width: f64,
    height: f64,
    thickness: f64,
    volume: f64,
) {
    for (key, expected) in [
        ("X", center.x),
        ("Y", center.y),
        ("Z", center.z),
        ("Width", width),
        ("Height", height),
        ("Thickness", thickness),
        ("Volume", volume),
    ] {
        assert_real(element, "Dimensions", key, expected);
    }
}

fn panel_volume_in_message(message: &str) -> f64 {
    let start = message
        .find("volume ")
        .expect("the panel suffix names its volume")
        + "volume ".len();
    let rest = &message[start..];
    let end = rest.find(';').expect("a `;` closes the panel volume");
    rest[..end].parse::<f64>().expect("a numeric panel volume")
}

fn assert_panel_suffix(
    message: &str,
    panel_count: usize,
    thickness: f64,
    expected_volume: f64,
    first_panel: u128,
    last_panel: u128,
) {
    assert!(
        message.contains(&format!(
            "; panels {panel_count} with thickness {thickness}, volume "
        )),
        "{message}"
    );
    assert!(
        message.ends_with(&format!("; panel entities [{first_panel}..{last_panel}]")),
        "{message}"
    );
    let parsed = panel_volume_in_message(message);
    assert!(
        (parsed - expected_volume).abs() < 1e-9,
        "panel volume: expected {expected_volume}, got {parsed} in {message}"
    );
}

#[test]
fn curtain_by_face_panels_build_in_the_same_transaction() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    execute(
        &mut app,
        &mut session,
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 2.0,
            name: Some("Roof Level".into()),
        })),
    )
    .expect("LEVEL");
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    let before_revision = drawing(&app).revision();
    let before_entities = entity_count(&app);
    let before_bims = drawing(&app).bim_elements().len();
    let before_undo = undo_depth(&app);
    let max_order = drawing(&app)
        .entities()
        .map(|entity| entity.draw_order)
        .max()
        .expect("seeded box");
    let active_layer = session.active_layer;
    // Width 4: 0, 1, 2, 3, 4 (5 vertical); height 6: 0..6 (7 horizontal) = 12
    // frames; 4 * 6 = 24 bays, clear extent 1 - 0.1 = 0.9 on both axes.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainByFace,
        curtain_panel_payload(1.0, 0.1, 0.2, Some(0.05), Some("Curtain A")),
    )
    .expect("CURTAINBYFACE with PANEL");
    assert_eq!(outcome.objects.len(), 36, "12 frames + 24 panels");
    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(entity_count(&app), before_entities + 36);
    assert_eq!(
        drawing(&app).bim_elements().len(),
        before_bims + 1 + 24,
        "only the first frame carries curtain_system; every panel carries curtain_panel"
    );
    assert_eq!(undo_depth(&app), before_undo + 1);

    // Every created row is an exact solid body on the session layer with
    // consecutive draw_order: frames first, then panels.
    for (index, object) in outcome.objects.iter().enumerate() {
        let entity = drawing(&app)
            .entity(EntityId(object.0))
            .expect("created solid row");
        assert_eq!(entity.object.type_key, "AcDb3dSolid");
        assert_eq!(entity.layer, active_layer);
        assert_eq!(entity.space, SpaceId::Model);
        assert_eq!(entity.draw_order, max_order + 1 + index as i64);
        let SemanticGeometry::Body3d(body) = &entity.geometry else {
            panic!("created row {index} is not a body");
        };
        assert_eq!(body.kind, BodyKind::Solid);
    }

    // Frames keep the legacy identity rule: only the first frame carries the
    // curtain_system BIM identity.
    let first_frame = EntityId(outcome.objects[0].0);
    let frame_element = drawing(&app)
        .bim_element(first_frame)
        .expect("first frame identity");
    assert_native_element(frame_element, "curtain_system", "Curtain A");
    for object in &outcome.objects[1..12] {
        assert!(
            drawing(&app).bim_element(EntityId(object.0)).is_none(),
            "no frame beyond the first carries BIM identity"
        );
    }

    // Panels are Panel 1..Panel 24 in bay order i (X) outer, j (Y) inner.
    for bay_index in 0..24usize {
        let i = bay_index / 6;
        let j = bay_index % 6;
        let name = format!("Panel {}", bay_index + 1);
        let id = EntityId(outcome.objects[12 + bay_index].0);
        let element = drawing(&app).bim_element(id).expect("panel BIM identity");
        assert_panel_identity(element, &name, "brep:face:0/1");
        assert_panel_dimensions(
            element,
            p3(i as f64 + 0.5, j as f64 + 0.5, 2.0),
            0.9,
            0.9,
            0.05,
            0.9 * 0.9 * 0.05,
        );
        assert_text(element, "Level", "Name", "Roof Level");
        assert_real(element, "Level", "BaseOffset", 0.0);
    }

    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 36, "12 frame extrusions + 24 panel extrusions");
        for call in &calls[..12] {
            assert_eq!(call.curves, 4);
            assert_eq!(call.distance, 0.2, "frames keep their depth");
            assert_eq!(call.direction, p3(0.0, 0.0, 1.0));
        }
        for bay_index in 0..24usize {
            let i = bay_index / 6;
            let j = bay_index % 6;
            let call = &calls[12 + bay_index];
            assert_eq!(call.curves, 4);
            assert_eq!(call.distance, 0.05, "panel extrusion = panel thickness");
            assert_eq!(call.direction, p3(0.0, 0.0, 1.0), "panel along face.w");
            let x_low = i as f64 + 0.05;
            let x_high = i as f64 + 0.95;
            let y_low = j as f64 + 0.05;
            let y_high = j as f64 + 0.95;
            let expected = [
                p3(x_low, y_low, 2.0),
                p3(x_high, y_low, 2.0),
                p3(x_high, y_high, 2.0),
                p3(x_low, y_high, 2.0),
            ];
            let starts = profile_starts(&call.profile);
            assert_points_close(&starts, &expected);
            assert_profile_closed(&call.profile, &starts);
        }
    }

    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "curtainbyface.created");
    assert_eq!(outcome.diagnostics[0].object, Some(outcome.objects[0]));
    let message = &outcome.diagnostics[0].message;
    let legacy_prefix = "CURTAINBYFACE: created `Curtain A` from face brep:face:0/1 (spacing 1, mullion 0.1, depth 0.2, 5 vertical + 7 horizontal = 12 frames)";
    assert!(message.starts_with(legacy_prefix), "{message}");
    assert_panel_suffix(
        message,
        24,
        0.05,
        24.0 * 0.9 * 0.9 * 0.05,
        outcome.objects[12].0,
        outcome.objects[35].0,
    );

    // One undo removes all frames and panels together with their BIM identity;
    // redo restores them all.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    for object in &outcome.objects {
        assert!(
            drawing(&app).entity(EntityId(object.0)).is_none(),
            "undo removes the solid"
        );
        assert!(
            drawing(&app).bim_element(EntityId(object.0)).is_none(),
            "undo removes BIM"
        );
    }
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(drawing(&app).bim_elements().len(), before_bims);
    assert_eq!(undo_depth(&app), before_undo);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    for object in &outcome.objects {
        assert!(
            drawing(&app).entity(EntityId(object.0)).is_some(),
            "redo restores the solid"
        );
    }
    assert_eq!(entity_count(&app), before_entities + 36);
    assert_eq!(drawing(&app).bim_elements().len(), before_bims + 1 + 24);
    assert_eq!(undo_depth(&app), before_undo + 1);
    let restored = drawing(&app)
        .bim_element(EntityId(outcome.objects[12].0))
        .expect("panel BIM restored by redo");
    assert_panel_identity(restored, "Panel 1", "brep:face:0/1");
}

#[test]
fn curtain_by_face_without_panel_keeps_the_legacy_message_and_has_no_panels() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainByFace,
        curtain_panel_payload(1.0, 0.1, 0.2, None, Some("Plain")),
    )
    .expect("CURTAINBYFACE without PANEL");
    assert_eq!(outcome.objects.len(), 12, "5 vertical + 7 horizontal");
    assert!(
        drawing(&app)
            .bim_elements()
            .values()
            .all(|element| element.category.as_deref() != Some("curtain_panel")),
        "no panel is created without PANEL"
    );
    assert_eq!(calls.lock().unwrap().len(), 12);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "curtainbyface.created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CURTAINBYFACE: created `Plain` from face brep:face:0/1 (spacing 1, mullion 0.1, depth 0.2, 5 vertical + 7 horizontal = 12 frames)"
    );
}

#[test]
fn curtain_by_face_panel_names_continue_from_existing_panel_rows() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    // Width 4: 0, 2, 4; height 6: 0, 2, 4, 6 -> 3 + 4 = 7 frames, 2 * 3 = 6
    // panels with clear extent 2 - 0.1 = 1.9.
    let first = execute(
        &mut app,
        &mut session,
        CommandId::CurtainByFace,
        curtain_panel_payload(2.0, 0.1, 0.2, Some(0.05), None),
    )
    .expect("first CURTAINBYFACE with panels");
    assert_eq!(first.objects.len(), 13, "7 frames + 6 panels");
    for index in 0..6 {
        let element = drawing(&app)
            .bim_element(EntityId(first.objects[7 + index].0))
            .expect("first panel BIM");
        assert_native_element(element, "curtain_panel", &format!("Panel {}", index + 1));
    }
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    let second = execute(
        &mut app,
        &mut session,
        CommandId::CurtainByFace,
        curtain_panel_payload(2.0, 0.1, 0.2, Some(0.05), None),
    )
    .expect("second CURTAINBYFACE with panels");
    assert_eq!(second.objects.len(), 13);
    let second_frame = drawing(&app)
        .bim_element(EntityId(second.objects[0].0))
        .expect("second frame identity");
    assert_native_element(second_frame, "curtain_system", "Curtain 2");
    for index in 0..6 {
        let id = EntityId(second.objects[7 + index].0);
        let element = drawing(&app).bim_element(id).expect("second panel BIM");
        let name = format!("Panel {}", 6 + index + 1);
        assert_panel_identity(element, &name, "brep:face:0/1");
        assert!(
            element.psets.iter().all(|pset| pset.name != "Level"),
            "no level exists at the panel center z"
        );
    }
    assert_eq!(category_ids(drawing(&app), "curtain_panel").len(), 12);
    assert_eq!(calls.lock().unwrap().len(), 13 + 13);
}

#[test]
fn curtain_by_face_panel_volume_uses_the_face_sine() {
    let cycle = [
        p3(0.0, 0.0, 0.0),
        p3(4.0, 0.0, 0.0),
        p3(5.0, 3.0, 0.0),
        p3(1.0, 3.0, 0.0),
    ];
    let face = plane_face_from_cycle(0, &cycle);
    let (mut app, mut session) =
        app_with(vec![body_entity(BOX_ID, body_from_faces(vec![face], None))]);
    let calls = with_modeler(&mut app);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/0")]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainByFace,
        curtain_panel_payload(2.0, 0.1, 0.2, Some(0.05), Some("Slanted Panels")),
    )
    .expect("oblique CURTAINBYFACE with PANEL");
    let height = 10.0_f64.sqrt();
    let sine = 3.0 / height;
    // width 4: 0, 2, 4 (3); height sqrt(10): 0, 2, sqrt(10) (3) -> 6 frames,
    // 2 * 2 = 4 panels.
    assert_eq!(outcome.objects.len(), 10, "6 frames + 4 panels");
    let map = |a: f64, b: f64| p3(a + b / height, 3.0 * b / height, 0.0);
    let ys = [0.0, 2.0, height];
    let mut expected_volume = 0.0;
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 10);
        for call in &calls[..6] {
            assert_eq!(call.curves, 4);
            assert_eq!(call.distance, 0.2);
            assert_eq!(call.direction, p3(0.0, 0.0, 1.0));
        }
        for bay_index in 0..4usize {
            let i = bay_index / 2;
            let j = bay_index % 2;
            let x_low = i as f64 * 2.0 + 0.05;
            let x_high = (i as f64 + 1.0) * 2.0 - 0.05;
            let y_low = ys[j] + 0.05;
            let y_high = ys[j + 1] - 0.05;
            let width = x_high - x_low;
            let clear_height = y_high - y_low;
            let call = &calls[6 + bay_index];
            assert_eq!(call.curves, 4);
            assert_eq!(call.distance, 0.05);
            assert_eq!(call.direction, p3(0.0, 0.0, 1.0));
            let expected = [
                map(x_low, y_low),
                map(x_high, y_low),
                map(x_high, y_high),
                map(x_low, y_high),
            ];
            let starts = profile_starts(&call.profile);
            assert_points_close(&starts, &expected);
            assert_profile_closed(&call.profile, &starts);
            let volume = width * clear_height * sine * 0.05;
            expected_volume += volume;
            let center = map((x_low + x_high) * 0.5, (y_low + y_high) * 0.5);
            let element = drawing(&app)
                .bim_element(EntityId(outcome.objects[6 + bay_index].0))
                .expect("oblique panel BIM");
            let name = format!("Panel {}", bay_index + 1);
            assert_panel_identity(element, &name, "brep:face:0/0");
            assert_panel_dimensions(element, center, width, clear_height, 0.05, volume);
            assert!(
                element.psets.iter().all(|pset| pset.name != "Level"),
                "no level exists at the panel center z"
            );
        }
    }
    let message = &outcome.diagnostics[0].message;
    assert!(
        message
            .contains("(spacing 2, mullion 0.1, depth 0.2, 3 vertical + 3 horizontal = 6 frames)"),
        "{message}"
    );
    assert_panel_suffix(
        message,
        4,
        0.05,
        expected_volume,
        outcome.objects[6].0,
        outcome.objects[9].0,
    );
}

#[test]
fn curtain_by_face_refuses_bad_panel_thickness_without_writing() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    for value in [
        0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1_000_001.0,
        2_000_000.0,
    ] {
        assert_panel_refusal(
            &mut app,
            &mut session,
            curtain_panel_payload(1.0, 0.1, 0.2, Some(value), Some("C")),
            "curtainbyface.panel",
        );
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "a bad panel thickness must not reach the modeler"
    );
}

#[test]
fn curtain_by_face_refuses_panel_bays_without_clear_space() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    // (1, 1): clear width 0; (1, 1.2): clear width -0.2; (2.5, 1): the last
    // 1-wide height bay has clear height 0; (2.5, 1.2): clear height -0.2.
    for (spacing, mullion) in [(1.0, 1.0), (1.0, 1.2), (2.5, 1.0), (2.5, 1.2)] {
        assert_panel_refusal(
            &mut app,
            &mut session,
            curtain_panel_payload(spacing, mullion, 0.2, Some(0.05), Some("C")),
            "curtainbyface.panel",
        );
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "a degenerate clear bay must not reach the modeler"
    );
}

#[test]
fn curtain_by_face_refuses_combined_frame_and_panel_count_over_the_cap() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    // spacing 0.25 on 4 x 6: X has 17 lines, Y has 25 -> 42 frames and
    // 16 * 24 = 384 panels, 426 elements in total (> 256). Each axis stays
    // under the 256 line cap and every clear bay is 0.15.
    let text = assert_panel_refusal(
        &mut app,
        &mut session,
        curtain_panel_payload(0.25, 0.1, 0.2, Some(0.05), Some("Dense")),
        "curtainbyface.count",
    );
    for needle in [
        "17 vertical + 25 horizontal = 42 frames",
        "384 panels",
        "426 elements",
        "the limit is 256",
    ] {
        assert!(text.contains(needle), "missing `{needle}` in {text}");
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "a count refusal must not call the modeler"
    );
    // The same spacing without PANEL keeps the legacy frame-only path: 42
    // frames are below the 256-frame limit and are created.
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainByFace,
        curtain_panel_payload(0.25, 0.1, 0.2, None, Some("Frames Only")),
    )
    .expect("frames-only CURTAINBYFACE at 0.25 spacing");
    assert_eq!(outcome.objects.len(), 42);
    assert_eq!(calls.lock().unwrap().len(), 42);
}

#[test]
fn curtain_by_face_panel_refuses_without_modeler_busy_kernel_and_two_shells() {
    // No modeler: stable unsupported-runtime marker, zero write.
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    assert_panel_refusal(
        &mut app,
        &mut session,
        curtain_panel_payload(1.0, 0.1, 0.2, Some(0.05), Some("C")),
        "unsupported-runtime: solid-modeler",
    );

    // Kernel busy: the first frame refuses before any modeler call or write.
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    let seed_entity = drawing(&app)
        .entity(EntityId(BOX_ID))
        .expect("seeded box")
        .clone();
    let release = Arc::new(AtomicBool::new(false));
    let operands: Vec<SolidBooleanOperand> = (0..2)
        .map(|_| SolidBooleanOperand {
            id: seed_entity.id,
            revision: seed_entity.object.revision,
            brep: unit_box(),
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
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    let text = assert_panel_refusal(
        &mut app,
        &mut session,
        curtain_panel_payload(1.0, 0.1, 0.2, Some(0.05), Some("C")),
        "curtainbyface.kernel_busy",
    );
    assert!(
        text.contains("a solid boolean is running; wait for it to settle"),
        "{text}"
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "no frame or panel reaches the modeler while busy"
    );
    release.store(true, Ordering::SeqCst);
    app.abort_solid_boolean();

    // Two-shell answer: the panel solid check refuses as curtainbyface.solid,
    // zero write (frames are only staged in memory before the transaction).
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    app.set_solid_modeler(Some(Arc::new(TwoShellModeler)));
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    let text = assert_panel_refusal(
        &mut app,
        &mut session,
        curtain_panel_payload(1.0, 0.1, 0.2, Some(0.05), Some("C")),
        "curtainbyface.solid",
    );
    assert!(text.contains("exactly one closed solid body"), "{text}");
}

#[test]
fn curtain_by_face_panels_round_trip_through_snapshot_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(box_entity(BOX_ID)).unwrap();
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    let calls = with_modeler(&mut host.application);
    select(&mut host.session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    let outcome = host
        .application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::CurtainByFace,
                curtain_panel_payload(2.0, 0.1, 0.2, Some(0.05), Some("Roundtrip")),
            ),
        )
        .expect("CURTAINBYFACE with panels");
    assert_eq!(outcome.objects.len(), 13, "7 frames + 6 panels");
    assert_eq!(calls.lock().unwrap().len(), 13);
    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("curtainbyface-panel.ymodel".into()),
        )
        .expect("install");
    let reopened_document = reopened.document_id;
    let db = &reopened.application.workspace.documents[&reopened_document].drawing;
    let panel_ids: Vec<EntityId> = outcome.objects[7..]
        .iter()
        .map(|object| EntityId(object.0))
        .collect();
    let frame_ids: Vec<EntityId> = outcome.objects[..7]
        .iter()
        .map(|object| EntityId(object.0))
        .collect();
    assert_eq!(
        category_ids(db, "curtain_panel"),
        panel_ids,
        "panels keep their IDs and order across save/reopen"
    );
    assert_eq!(
        category_ids(db, "curtain_system"),
        vec![frame_ids[0]],
        "only the first frame carries the curtain_system identity"
    );
    assert_eq!(db.bim_elements().len(), 1 + 6);
    for (bay_index, &id) in panel_ids.iter().enumerate() {
        let entity = db.entity(id).expect("reopened panel row");
        assert_eq!(entity.object.type_key, "AcDb3dSolid");
        assert_eq!(entity.layer, LayerId(0));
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
        let element = db.bim_element(id).expect("reopened panel BIM identity");
        let name = format!("Panel {}", bay_index + 1);
        assert_panel_identity(element, &name, "brep:face:0/1");
        // spacing 2: X bays [0,2],[2,4] clear 1.9; Y bays [0,2],[2,4],[4,6]
        // clear 1.9; centers (2i + 1, 2j + 1, 2).
        let i = bay_index / 3;
        let j = bay_index % 3;
        assert_panel_dimensions(
            element,
            p3(2.0 * i as f64 + 1.0, 2.0 * j as f64 + 1.0, 2.0),
            1.9,
            1.9,
            0.05,
            1.9 * 1.9 * 0.05,
        );
        assert!(
            element.psets.iter().all(|pset| pset.name != "Level"),
            "no level exists at the reopened panel center z"
        );
    }
    let frame_element = db
        .bim_element(frame_ids[0])
        .expect("reopened frame BIM identity");
    assert_native_element(frame_element, "curtain_system", "Roundtrip");
}
