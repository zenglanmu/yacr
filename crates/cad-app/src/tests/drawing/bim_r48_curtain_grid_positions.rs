//! Round-48 BIM curtain grid explicit line positions:
//! `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
//! [PANEL <thickness>] [XPOS <p1> <p2> ...] [ZPOS <p1> <p2> ...]
//! [NAME <name tokens...>]`.
//!
//! `XPOS` / `ZPOS` replace the uniform `spacing` rule on their axis with the
//! explicit local offsets (`x + p` / `z + p`), without adding the end positions
//! automatically; an axis without them keeps the legacy `0, spacing, ...,
//! length` rule. Positions must be at least two finite, strictly increasing
//! values within `0..=width` / `0..=height` (`curtaingrid.positions`, zero
//! write). Frames, panels, names, psets, diagnostics, one transaction / one
//! revision / one undo step and the 256-element cap are shared with the legacy
//! uniform path. The fake extrude modeler pins every absolute grid line and
//! the clear bay geometry independently of the kernel.
//!
//! Wiring note: the registration change adds `mod
//! bim_r48_curtain_grid_positions;` to `tests/drawing/mod.rs` (not owned by
//! this change).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, execute, p, undo_depth,
};
use super::bim_r45_curtain_grid::{
    app_with, assert_profile, category_ids, frame_names, host_command, line_edge, refuse,
    seed_line, MULLION_LAYER,
};
use super::bim_r47_curtain_panel::{assert_panel, with_group_name};
use super::extrude_profile::with_modeler;
use super::*;
use crate::command_payload::CurtainGridInput;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{DrawingDatabaseBuilder, Layer};
use cad_domain::{BodyKind, DatabaseId, EntityId, LayerId, Revision, SemanticGeometry, SpaceId};
use std::sync::Arc;

#[allow(clippy::too_many_arguments)]
fn grid_with(
    x: f64,
    y: f64,
    z: f64,
    width: f64,
    height: f64,
    spacing: f64,
    mullion: f64,
    depth: f64,
    panel: Option<f64>,
    x_positions: Vec<f64>,
    z_positions: Vec<f64>,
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
        panel,
        x_positions,
        z_positions,
        material: None,
        name: None,
    }))
}

fn close(actual: &[f64], expected: &[f64]) {
    assert_eq!(
        actual.len(),
        expected.len(),
        "expected {expected:?}, got {actual:?}"
    );
    for (a, e) in actual.iter().zip(expected) {
        assert!(
            (a - e).abs() <= 1e-9,
            "expected {expected:?}, got {actual:?}"
        );
    }
}

fn call_centers(
    calls: &[super::extrude_profile::ExtrudeCall],
    mullion: f64,
) -> (Vec<f64>, Vec<f64>) {
    let mut vertical = Vec::new();
    let mut horizontal = Vec::new();
    for call in calls {
        let (start, _) = line_edge(&call.profile[0]);
        if call.direction == p(0.0, 0.0, 1.0) {
            vertical.push(start.x + mullion * 0.5);
        } else if call.direction == p(1.0, 0.0, 0.0) {
            horizontal.push(start.z + mullion * 0.5);
        } else {
            panic!("unexpected extrusion direction {:?}", call.direction);
        }
    }
    (vertical, horizontal)
}

#[test]
fn curtaingrid_custom_positions_build_frames_and_panels_at_explicit_lines() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    session.active_layer = MULLION_LAYER;
    let calls = with_modeler(&mut app);
    for (elevation, name) in [
        (2.0, "Base"),
        (2.5, "Low"),
        (4.5, "Mid"),
        (5.75, "High"),
        (7.0, "Top"),
    ] {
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
    // x=10, z=2: XPOS 0 1.5 4 -> absolute X 10, 11.5, 14 (width 6: no
    // automatic 6); ZPOS 0.5 2.5 5 -> absolute Z 2.5, 4.5, 7 (height 6: no
    // automatic 0 or 6). That is 3 vertical + 3 horizontal + 2*2 = 4 panels.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_with(
            10.0,
            20.0,
            2.0,
            6.0,
            6.0,
            3.0,
            0.5,
            0.25,
            Some(0.1),
            vec![0.0, 1.5, 4.0],
            vec![0.5, 2.5, 5.0],
        ),
    )
    .expect("CURTAINGRID with explicit XPOS/ZPOS");
    assert_eq!(
        outcome.objects.len(),
        10,
        "3 vertical + 3 horizontal + 4 panels"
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
    let names = frame_names(&app, &outcome.objects);
    assert_eq!(
        names.iter().map(String::as_str).collect::<Vec<_>>(),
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
    );
    assert_eq!(category_ids(drawing(&app), "mullion").len(), 6);
    assert_eq!(category_ids(drawing(&app), "curtain_panel").len(), 4);
    // Frames: Dimensions on the absolute grid lines and the shared Level psets.
    for (index, (x, z, level)) in [
        (10.0, 2.0, "Base"),
        (11.5, 2.0, "Base"),
        (14.0, 2.0, "Base"),
        (10.0, 2.5, "Low"),
        (10.0, 4.5, "Mid"),
        (10.0, 7.0, "Top"),
    ]
    .iter()
    .enumerate()
    {
        let element = drawing(&app).bim_element(ids[index]).expect("frame BIM");
        assert_native_element(element, "mullion", &format!("Mullion {}", index + 1));
        assert_real(element, "Dimensions", "X", *x);
        assert_real(element, "Dimensions", "Y", 20.0);
        assert_real(element, "Dimensions", "Z", *z);
        assert_real(element, "Dimensions", "Volume", 0.75);
        assert_text(element, "Level", "Name", level);
    }
    // Panels: bay i (X) outer, j (Z) inner; clear bay = custom gap - mullion.
    let panel_places = [
        (0, 10.75, 3.5, 1.0, 1.5),
        (1, 10.75, 5.75, 1.0, 2.0),
        (0, 12.75, 3.5, 2.0, 1.5),
        (1, 12.75, 5.75, 2.0, 2.0),
    ];
    for (panel_index, &(j, center_x, center_z, width, height)) in panel_places.iter().enumerate() {
        let element = drawing(&app)
            .bim_element(ids[6 + panel_index])
            .expect("panel BIM");
        assert_panel(
            element,
            &format!("Panel {}", panel_index + 1),
            center_x,
            20.0,
            center_z,
            width,
            height,
            0.1,
        );
        if j == 0 {
            assert!(
                element
                    .psets
                    .iter()
                    .all(|pset| pset.name.as_str() != "Level"),
                "no level at panel center z 3.5"
            );
        } else {
            assert_text(element, "Level", "Name", "High");
        }
    }
    {
        let snapshot = calls.lock().unwrap();
        assert_eq!(
            snapshot.len(),
            10,
            "6 frame extrusions + 4 panel extrusions"
        );
        for (index, &center_x) in [10.0f64, 11.5, 14.0].iter().enumerate() {
            let call = &snapshot[index];
            assert_eq!(call.direction, p(0.0, 0.0, 1.0));
            assert_eq!(call.distance, 6.0);
            assert_profile(
                &call.profile,
                &[
                    p(center_x - 0.25, 20.0 - 0.125, 2.0),
                    p(center_x + 0.25, 20.0 - 0.125, 2.0),
                    p(center_x + 0.25, 20.0 + 0.125, 2.0),
                    p(center_x - 0.25, 20.0 + 0.125, 2.0),
                ],
            );
        }
        for (index, &center_z) in [2.5f64, 4.5, 7.0].iter().enumerate() {
            let call = &snapshot[3 + index];
            assert_eq!(call.direction, p(1.0, 0.0, 0.0));
            assert_eq!(call.distance, 6.0);
            assert_profile(
                &call.profile,
                &[
                    p(10.0, 20.0 - 0.125, center_z - 0.25),
                    p(10.0, 20.0 + 0.125, center_z - 0.25),
                    p(10.0, 20.0 + 0.125, center_z + 0.25),
                    p(10.0, 20.0 - 0.125, center_z + 0.25),
                ],
            );
        }
        let expected_panels = [
            (10.25, 11.25, 2.75, 4.25),
            (10.25, 11.25, 4.75, 6.75),
            (11.75, 13.75, 2.75, 4.25),
            (11.75, 13.75, 4.75, 6.75),
        ];
        for (panel_index, &(x_low, x_high, z_low, z_high)) in expected_panels.iter().enumerate() {
            let call = &snapshot[6 + panel_index];
            assert_eq!(call.direction, p(0.0, 0.0, 1.0));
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
    // The panel volume is a float sum (1.0*1.5 + 1.0*2.0 + 2.0*1.5 +
    // 2.0*2.0) * 0.1, so compare it with a tolerance instead of exact text.
    let panel_prefix = "; panels 4 with thickness 0.1, volume ";
    let (volume_text, after_volume) = diagnostic
        .message
        .split_once(panel_prefix)
        .and_then(|(_, rest)| rest.split_once(';'))
        .unwrap_or_else(|| panic!("expected panel tail in {}", diagnostic.message));
    let panel_volume: f64 = volume_text
        .parse()
        .unwrap_or_else(|_| panic!("panel volume is not a number: {volume_text}"));
    assert!(
        (panel_volume - 1.05).abs() <= 1e-9,
        "panel volume {panel_volume} != 1.05 +/- 1e-9"
    );
    assert_eq!(
        after_volume,
        format!(
            " panel entities [{}..{}]",
            outcome.objects[6].0, outcome.objects[9].0
        ),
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
    assert_eq!(drawing(&app).entities().count(), before_entities + 10);
    assert_eq!(drawing(&app).bim_elements().len(), before_bims + 10);
    for (index, &id) in ids.iter().enumerate() {
        let element = drawing(&app).bim_element(id).expect("redo restores BIM");
        assert_eq!(element.name.as_deref(), Some(names[index].as_str()));
        if index < 6 {
            assert_real(element, "Dimensions", "Volume", 0.75);
        }
    }
}

#[test]
fn curtaingrid_custom_positions_apply_per_axis_and_keep_the_other_axis_uniform() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    // XPOS custom [0, 2, 5] on width 6; ZPOS empty keeps uniform [0, 3, 6]
    // on height 6 / spacing 3.
    execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_with(
            0.0,
            0.0,
            0.0,
            6.0,
            6.0,
            3.0,
            0.4,
            0.2,
            None,
            vec![0.0, 2.0, 5.0],
            Vec::new(),
        ),
    )
    .expect("CURTAINGRID XPOS only");
    {
        let snapshot = calls.lock().unwrap();
        assert_eq!(
            snapshot.len(),
            6,
            "3 vertical + 3 horizontal, no automatic X end"
        );
        let (vertical, horizontal) = call_centers(&snapshot, 0.4);
        close(&vertical, &[0.0, 2.0, 5.0]);
        close(&horizontal, &[0.0, 3.0, 6.0]);
    }
    let start = calls.lock().unwrap().len();
    // ZPOS custom [1, 2.5, 5] on height 6 at z origin 1 -> absolute Z
    // [2, 3.5, 6]; XPOS empty keeps uniform [0, 3, 6] on width 6 / spacing 3.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_with(
            0.0,
            0.0,
            1.0,
            6.0,
            6.0,
            3.0,
            0.4,
            0.2,
            None,
            Vec::new(),
            vec![1.0, 2.5, 5.0],
        ),
    )
    .expect("CURTAINGRID ZPOS only");
    assert_eq!(outcome.objects.len(), 6);
    {
        let snapshot = calls.lock().unwrap();
        let (vertical, horizontal) = call_centers(&snapshot[start..], 0.4);
        close(&vertical, &[0.0, 3.0, 6.0]);
        close(&horizontal, &[2.0, 3.5, 6.0]);
    }
}

#[test]
fn curtaingrid_refuses_invalid_custom_positions_without_writing() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    // width 4 / height 4, spacing 2, mullion 0.2.
    let bad_x: Vec<Vec<f64>> = vec![
        vec![0.0],
        vec![0.0, 1.0, 1.0, 2.0],
        vec![0.0, 2.0, 1.0],
        vec![1.0, 0.0],
        vec![-0.5, 1.0],
        vec![0.0, 4.5],
        vec![0.0, f64::NAN, 2.0],
        vec![0.0, f64::INFINITY],
        vec![0.0, f64::NEG_INFINITY],
    ];
    for positions in bad_x {
        refuse(
            &mut app,
            &mut session,
            grid_with(
                0.0,
                0.0,
                0.0,
                4.0,
                4.0,
                2.0,
                0.2,
                0.1,
                None,
                positions,
                Vec::new(),
            ),
            "curtaingrid.positions",
        );
    }
    let bad_z: Vec<Vec<f64>> = vec![
        vec![0.0],
        vec![0.0, 1.0, 1.0],
        vec![0.0, 3.0, 2.0],
        vec![-0.1, 2.0],
        vec![0.0, 4.5],
        vec![0.0, f64::NAN, 2.0],
        vec![0.0, f64::INFINITY],
    ];
    for positions in bad_z {
        refuse(
            &mut app,
            &mut session,
            grid_with(
                0.0,
                0.0,
                0.0,
                4.0,
                4.0,
                2.0,
                0.2,
                0.1,
                None,
                Vec::new(),
                positions,
            ),
            "curtaingrid.positions",
        );
    }
    // A valid XPOS list does not excuse a bad ZPOS list.
    refuse(
        &mut app,
        &mut session,
        grid_with(
            0.0,
            0.0,
            0.0,
            4.0,
            4.0,
            2.0,
            0.2,
            0.1,
            None,
            vec![0.0, 1.0],
            vec![0.0, 9.0],
        ),
        "curtaingrid.positions",
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "positions refusals never reach the modeler"
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn curtaingrid_custom_positions_respect_the_256_element_limit() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    // 20 explicit lines per axis => 40 frames + 19*19 = 361 panels = 401.
    let positions: Vec<f64> = (0..20).map(|index| index as f64 * 0.2).collect();
    let error = refuse(
        &mut app,
        &mut session,
        grid_with(
            0.0,
            0.0,
            0.0,
            4.0,
            4.0,
            1.0,
            0.05,
            0.1,
            Some(0.01),
            positions.clone(),
            positions,
        ),
        "curtaingrid.count",
    );
    let text = format!("{error:?}");
    assert!(
        text.contains("20 vertical + 20 horizontal = 40 frames + 361 panels = 401"),
        "{text}"
    );
    assert!(text.contains("limit is 256"), "{text}");
    // 130 explicit lines per axis without panels => 260 frames > 256.
    let dense: Vec<f64> = (0..130).map(|index| index as f64 * 0.05).collect();
    let error = refuse(
        &mut app,
        &mut session,
        grid_with(
            0.0,
            0.0,
            0.0,
            10.0,
            10.0,
            1.0,
            0.01,
            0.01,
            None,
            dense.clone(),
            dense,
        ),
        "curtaingrid.count",
    );
    let text = format!("{error:?}");
    assert!(
        text.contains("130 vertical + 130 horizontal = 260"),
        "{text}"
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "count refusals never reach the modeler"
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn curtaingrid_custom_positions_refuse_tiny_panel_bays_without_writing() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    // XPOS gap 0.4 with mullion 0.5 => clear bay width -0.1.
    refuse(
        &mut app,
        &mut session,
        grid_with(
            0.0,
            0.0,
            0.0,
            4.0,
            4.0,
            2.0,
            0.5,
            0.1,
            Some(0.05),
            vec![0.0, 0.4, 4.0],
            vec![0.0, 4.0],
        ),
        "curtaingrid.panel",
    );
    // ZPOS gap 0.3 with mullion 0.5 => clear bay height -0.2.
    refuse(
        &mut app,
        &mut session,
        grid_with(
            0.0,
            0.0,
            0.0,
            4.0,
            4.0,
            2.0,
            0.5,
            0.1,
            Some(0.05),
            vec![0.0, 4.0],
            vec![0.0, 0.3, 3.0],
        ),
        "curtaingrid.panel",
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "tiny bay refusals never reach the modeler"
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn curtaingrid_custom_positions_accept_inclusive_extent_bounds() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_with(
            1_000_000.0,
            -1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            None,
            vec![0.0, 1_000_000.0],
            vec![0.0, 500_000.0, 1_000_000.0],
        ),
    )
    .expect("CURTAINGRID custom positions at inclusive bounds");
    assert_eq!(outcome.objects.len(), 5, "2 vertical + 3 horizontal");
    let ids: Vec<EntityId> = outcome
        .objects
        .iter()
        .map(|object| EntityId(object.0))
        .collect();
    for (index, &id) in ids.iter().enumerate() {
        let element = drawing(&app).bim_element(id).expect("BIM identity");
        assert_native_element(element, "mullion", &format!("Mullion {}", index + 1));
        assert_real(element, "Dimensions", "Volume", 1e18);
        assert_real(element, "Dimensions", "Depth", 1_000_000.0);
        assert!(
            element
                .pset_real("Dimensions", "Volume")
                .is_some_and(f64::is_finite),
            "volume stays finite"
        );
    }
    let second_vertical = drawing(&app).bim_element(ids[1]).expect("second vertical");
    assert_real(second_vertical, "Dimensions", "X", 2_000_000.0);
    assert_real(second_vertical, "Dimensions", "Z", 1_000_000.0);
    for (index, expected_z) in [1_000_000.0, 1_500_000.0, 2_000_000.0].iter().enumerate() {
        let horizontal = drawing(&app)
            .bim_element(ids[2 + index])
            .expect("horizontal");
        assert_real(horizontal, "Dimensions", "X", 1_000_000.0);
        assert_real(horizontal, "Dimensions", "Z", *expected_z);
        assert_real(horizontal, "Dimensions", "Length", 1_000_000.0);
        assert_real(horizontal, "Dimensions", "Height", 1_000_000.0);
    }
    let snapshot = calls.lock().unwrap();
    assert_eq!(snapshot.len(), 5);
    let (vertical, _) = call_centers(&snapshot[..2], 1_000_000.0);
    close(&vertical, &[1_000_000.0, 2_000_000.0]);
    let (_, horizontal_heads) = call_centers(&snapshot[2..], 1_000_000.0);
    close(&horizontal_heads, &[1_000_000.0, 1_500_000.0, 2_000_000.0]);
    assert_eq!(snapshot[0].direction, p(0.0, 0.0, 1.0));
    assert_eq!(snapshot[0].distance, 1_000_000.0);
    assert_eq!(snapshot[2].direction, p(1.0, 0.0, 0.0));
    assert_eq!(snapshot[2].distance, 1_000_000.0);
}

#[test]
fn curtaingrid_custom_positions_round_trip_through_snapshot_and_reopen() {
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
    let group = "Curtain Group A";
    let outcome = host
        .application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::CurtainGrid,
                with_group_name(
                    grid_with(
                        3.0,
                        4.0,
                        1.0,
                        4.0,
                        4.0,
                        2.0,
                        0.4,
                        0.2,
                        Some(0.1),
                        vec![0.0, 1.0, 3.5],
                        vec![0.5, 2.0, 4.0],
                    ),
                    Some(group),
                ),
            ),
        )
        .expect("CURTAINGRID custom positions with panel");
    assert_eq!(
        outcome.objects.len(),
        10,
        "3 vertical + 3 horizontal + 4 panels"
    );
    assert_eq!(calls.lock().unwrap().len(), 10);
    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("curtaingrid-positions.ymodel".into()),
        )
        .expect("install");
    let reopened_document = reopened.document_id;
    let db = &reopened.application.workspace.documents[&reopened_document].drawing;
    assert_eq!(category_ids(db, "mullion").len(), 6);
    assert_eq!(category_ids(db, "curtain_panel").len(), 4);
    for (index, object) in outcome.objects.iter().enumerate() {
        let id = EntityId(object.0);
        let entity = db.entity(id).expect("reopened row");
        assert_eq!(entity.object.type_key, "AcDb3dSolid");
        assert_eq!(entity.layer, MULLION_LAYER);
        assert_eq!(entity.space, SpaceId::Model);
        let element = db.bim_element(id).expect("reopened BIM identity");
        let (expected_category, expected_name) = if index < 6 {
            ("mullion", format!("Mullion {}", index + 1))
        } else {
            ("curtain_panel", format!("Panel {}", index - 5))
        };
        assert_eq!(element.category.as_deref(), Some(expected_category));
        assert_eq!(element.name.as_deref(), Some(expected_name.as_str()));
        assert_text(element, "Identity Data", "Group", group);
    }
    // Absolute grid lines: X 3, 4, 6.5; Z 1.5, 3, 5.
    let vertical = db
        .bim_element(EntityId(outcome.objects[1].0))
        .expect("reopened vertical BIM");
    assert_real(vertical, "Dimensions", "X", 4.0);
    assert_real(vertical, "Dimensions", "Z", 1.0);
    let horizontal = db
        .bim_element(EntityId(outcome.objects[3].0))
        .expect("reopened horizontal BIM");
    assert_real(horizontal, "Dimensions", "X", 3.0);
    assert_real(horizontal, "Dimensions", "Z", 1.5);
    let last_horizontal = db
        .bim_element(EntityId(outcome.objects[5].0))
        .expect("reopened last horizontal BIM");
    assert_real(last_horizontal, "Dimensions", "Z", 5.0);
    // Bay (0,0): x 3.2..3.8 (width 0.6), z 1.7..2.8 (height 1.1).
    let panel = db
        .bim_element(EntityId(outcome.objects[6].0))
        .expect("reopened panel BIM");
    assert_panel(panel, "Panel 1", 3.5, 4.0, 2.25, 0.6, 1.1, 0.1);
    assert_text(panel, "Identity Data", "Group", group);
}
