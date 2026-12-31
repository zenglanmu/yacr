//! Round-45 BIM curtain grids:
//! `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>`.
//!
//! `CURTAINGRID` creates every vertical mullion (X positions `x + 0, x +
//! spacing, ...` plus `x + width`, the `MULLION` shape extruded along `+Z` by
//! `height`) and every horizontal mullion (Z positions `z + 0, z + spacing,
//! ...` plus `z + height`, the `MULLIONH` shape extruded along `+X` by
//! `width`) on the vertical XZ plane `y`. The exact-solid kernel is replaced
//! by the shared fake extrude modeler, so these contracts pin validation,
//! footprint order, extrusion arguments, consecutive `draw_order`, BIM psets,
//! shared auto-naming, one transaction / one undo step and the diagnostic
//! independently of the kernel. Every refusal checks zero revision, zero
//! entity/BIM change and zero undo step.
//!
//! Wiring note: the registration change adds `mod bim_r45_curtain_grid;` to
//! `tests/drawing/mod.rs` and the shared `CommandId::CurtainGrid` /
//! `ArchCommand::CurtainGrid` / `CurtainGridInput` / table / dispatch / parser
//! entries; `mod curtaingrid;` and `self.curtain_grid(session, command)`.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, execute, p, undo_depth,
};
use super::chamfer_edge::BlockingBooleanModeler;
use super::extrude_profile::{with_modeler, ExtrudeCall};
use super::solids::unit_box;
use super::*;
use crate::command_payload::{CurtainGridInput, MullionHInput, MullionInput};
use crate::host::HostController;
use crate::tasks::{SolidBooleanOperand, SolidBooleanPlan};
use crate::tests::inquiry::app_from_builder;
use crate::PersistenceState;
use cad_db::{DbEntity, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    BodyKind, BrepCurve, DatabaseId, DocumentId, EntityId, LayerId, Point3, Registration, Revision,
    SemanticGeometry, SpaceId,
};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

const SEED_LINE: u128 = 45_001;
pub(crate) const MULLION_LAYER: LayerId = LayerId(7);

pub(crate) fn seed_line() -> DbEntity {
    ent(
        SEED_LINE,
        SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        5,
    )
}

pub(crate) fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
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
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

#[allow(clippy::too_many_arguments)]
fn grid_payload(
    x: f64,
    y: f64,
    z: f64,
    width: f64,
    height: f64,
    spacing: f64,
    mullion: f64,
    depth: f64,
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
        panel: None,
        x_positions: Vec::new(),
        z_positions: Vec::new(),
        material: None,
        name: None,
    }))
}

pub(crate) fn mullion_payload(x: f64, y: f64, z: f64, name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Mullion(MullionInput {
        x,
        y,
        z,
        height: 1.0,
        width: 0.2,
        depth: 0.1,
        name: Some(name.to_string()),
    }))
}

fn mullionh_payload(x: f64, y: f64, z: f64, name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::MullionH(MullionHInput {
        x,
        y,
        z,
        length: 1.0,
        height: 0.2,
        depth: 0.1,
        name: Some(name.to_string()),
    }))
}

#[derive(Debug, Clone, PartialEq)]
struct State {
    revision: Revision,
    entities: Vec<EntityId>,
    bims: Vec<EntityId>,
    undo: usize,
    redo: usize,
}

fn state(app: &Application) -> State {
    let db = drawing(app);
    let (undo, redo) = app
        .history
        .get(&DocumentId(1))
        .map(|history| (history.undo_depth(), history.redo_depth()))
        .unwrap_or((0, 0));
    State {
        revision: db.revision(),
        entities: db.entities().map(|entity| entity.id).collect(),
        bims: db.bim_elements().keys().copied().collect(),
        undo,
        redo,
    }
}

pub(crate) fn refuse(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
    marker: &str,
) -> CadError {
    let before = state(app);
    let error = execute(app, session, CommandId::CurtainGrid, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(state(app), before, "refusal writes nothing");
    error
}

pub(crate) fn category_ids(db: &DrawingDatabase, category: &str) -> Vec<EntityId> {
    db.bim_elements()
        .iter()
        .filter(|(_, element)| element.category.as_deref() == Some(category))
        .map(|(id, _)| *id)
        .collect()
}

pub(crate) fn frame_names(app: &Application, objects: &[ObjectId]) -> Vec<String> {
    objects
        .iter()
        .map(|object| {
            drawing(app)
                .bim_element(EntityId(object.0))
                .expect("BIM identity")
                .name
                .clone()
                .expect("element name")
        })
        .collect()
}

pub(crate) fn line_edge(curve: &BrepCurve) -> (Point3, Point3) {
    match curve {
        BrepCurve::Line { start, end } => (*start, *end),
        other => panic!("straight edge expected, got {other:?}"),
    }
}

fn assert_points_close(actual: &[Point3], expected: &[Point3]) {
    assert_eq!(actual.len(), expected.len(), "point count");
    for (index, (a, e)) in actual.iter().zip(expected).enumerate() {
        let delta = (a.x - e.x)
            .abs()
            .max((a.y - e.y).abs())
            .max((a.z - e.z).abs());
        assert!(
            delta <= 1e-9,
            "point {index}: expected ({}, {}, {}), got ({}, {}, {})",
            e.x,
            e.y,
            e.z,
            a.x,
            a.y,
            a.z
        );
    }
}

pub(crate) fn assert_profile(profile: &[BrepCurve], expected: &[Point3; 4]) {
    assert_eq!(profile.len(), 4, "a mullion section has four edges");
    for (index, curve) in profile.iter().enumerate() {
        let (start, end) = line_edge(curve);
        assert_points_close(&[start, end], &[expected[index], expected[(index + 1) % 4]]);
    }
}

fn assert_positions_close(actual: &[f64], expected: &[f64], what: &str) {
    assert_eq!(
        actual.len(),
        expected.len(),
        "{what} count: expected {expected:?}, got {actual:?}"
    );
    for (index, (a, e)) in actual.iter().zip(expected).enumerate() {
        assert!(
            (a - e).abs() <= 1e-9,
            "{what}[{index}]: expected {e}, got {a}"
        );
    }
}

/// Absolute centerlines of one grid run, recovered from the fake modeler calls.
fn positions_from_calls(calls: &[ExtrudeCall], mullion: f64) -> (Vec<f64>, Vec<f64>) {
    let mut vertical = Vec::new();
    let mut horizontal = Vec::new();
    for call in calls {
        assert_eq!(call.curves, 4, "one four-corner section per frame");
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

pub(crate) fn host_command(
    document: DocumentId,
    viewport: ViewportId,
    id: CommandId,
    payload: CommandPayload,
) -> Command {
    Command {
        schema_version: 1,
        id,
        document,
        viewport,
        payload,
    }
}

/// A disjoint copy of a closed shell shifted along X.
fn shifted_shell(mut shell: cad_domain::BrepShell, id: u32, dx: f64) -> cad_domain::BrepShell {
    shell.id = id;
    for face in &mut shell.faces {
        if let cad_domain::BrepSurface::Plane { origin, .. } = &mut face.surface {
            origin.x += dx;
        }
        for edge in face.loops.iter_mut().flat_map(|l| l.edges.iter_mut()) {
            if let BrepCurve::Line { start, end } = edge {
                start.x += dx;
                end.x += dx;
            }
        }
    }
    shell
}

/// A modeler that answers with two disjoint closed unit boxes (shifted along
/// X), so the answer tessellates cleanly but is not one closed solid.
pub(crate) struct TwoShellModeler;

impl SolidModeler for TwoShellModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.two-shell-curtaingrid".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["extrude.profile".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            extrude_profile: true,
            ..ModelerCapabilities::default()
        }
    }

    fn execute(
        &self,
        request: &SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<SolidResult> {
        let mut brep = unit_box();
        let shell = shifted_shell(brep.shells[0].clone(), 1, 2.0);
        brep.shells.push(shell);
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep,
                diagnostics: Vec::new(),
            }),
        })
    }
}

#[test]
fn curtaingrid_creates_all_frames_in_one_transaction_with_bim() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    session.active_layer = MULLION_LAYER;
    let calls = with_modeler(&mut app);
    for (elevation, name) in [(2.0, "Level 2"), (5.0, "Level 5"), (8.0, "Level 8")] {
        let payload = CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation,
            name: Some(name.into()),
        }));
        execute(&mut app, &mut session, CommandId::Level, payload).expect("LEVEL");
    }
    let before = state(&app);
    let max_order = drawing(&app)
        .entities()
        .map(|e| e.draw_order)
        .max()
        .expect("seeded");
    // width 6 / height 6 / spacing 3 => vertical at x = 10, 13, 16 and
    // horizontal at z = 2, 5, 8 => 3 vertical + 3 horizontal = 6 frames.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_payload(10.0, 20.0, 2.0, 6.0, 6.0, 3.0, 0.5, 0.25),
    )
    .expect("CURTAINGRID");
    assert_eq!(outcome.objects.len(), 6, "one object per frame");
    let ids: Vec<EntityId> = outcome
        .objects
        .iter()
        .map(|object| EntityId(object.0))
        .collect();
    let after = state(&app);
    assert_eq!(after.revision, Revision(before.revision.0 + 1));
    assert_eq!(after.entities.len(), before.entities.len() + 6);
    assert_eq!(after.bims.len(), before.bims.len() + 6);
    assert_eq!((after.undo, after.redo), (before.undo + 1, 0));
    assert_eq!(undo_depth(&app), before.undo + 1);

    for (index, &id) in ids.iter().enumerate() {
        let entity = drawing(&app).entity(id).expect("created frame row");
        assert_eq!(entity.object.type_key, "AcDb3dSolid");
        assert_eq!(entity.layer, MULLION_LAYER, "session active layer");
        assert_eq!(entity.space, SpaceId::Model);
        assert_eq!(
            entity.draw_order,
            max_order + 1 + index as i64,
            "consecutive draw_order"
        );
        let SemanticGeometry::Body3d(body) = &entity.geometry else {
            panic!("frame {index} is not Body3d")
        };
        assert_eq!(body.kind, BodyKind::Solid);
        assert_eq!(body.exact_brep().expect("exact B-Rep").shells.len(), 1);
        let expected_name = format!("Mullion {}", index + 1);
        let element = drawing(&app)
            .bim_element(id)
            .expect("BIM identity per frame");
        assert_native_element(element, "mullion", &expected_name);
        assert_text(element, "Identity Data", "Category", "mullion");
        assert_text(element, "Identity Data", "Name", &expected_name);
        assert_text(element, "Identity Data", "Title", &expected_name);
    }

    let vertical_centers = [10.0, 13.0, 16.0];
    let horizontal_centers = [2.0, 5.0, 8.0];
    let level_names = ["Level 2", "Level 5", "Level 8"];
    for (index, &id) in ids.iter().enumerate() {
        let element = drawing(&app).bim_element(id).unwrap();
        let vertical = index < 3;
        let expected_x = if vertical {
            vertical_centers[index]
        } else {
            10.0
        };
        let expected_z = if vertical {
            2.0
        } else {
            horizontal_centers[index - 3]
        };
        for (name, value) in [
            ("X", expected_x),
            ("Y", 20.0),
            ("Z", expected_z),
            ("Depth", 0.25),
            ("Volume", 0.75),
        ] {
            assert_real(element, "Dimensions", name, value);
        }
        let (second, second_value, third, third_value, absent) = if vertical {
            ("Height", 6.0, "Width", 0.5, "Length")
        } else {
            ("Length", 6.0, "Height", 0.5, "Width")
        };
        assert_real(element, "Dimensions", second, second_value);
        assert_real(element, "Dimensions", third, third_value);
        assert!(element.pset_real("Dimensions", absent).is_none());
        let level = if vertical { 0 } else { index - 3 };
        assert_text(element, "Level", "Name", level_names[level]);
        assert_real(element, "Level", "BaseOffset", 0.0);
    }

    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 6, "one extrusion per frame");
        for (index, expected_x) in vertical_centers.iter().enumerate() {
            let call = &calls[index];
            assert_eq!(call.curves, 4);
            assert_eq!(call.direction, p(0.0, 0.0, 1.0), "vertical along +Z");
            assert_eq!(call.distance, 6.0);
            assert_profile(
                &call.profile,
                &[
                    p(expected_x - 0.25, 20.0 - 0.125, 2.0),
                    p(expected_x + 0.25, 20.0 - 0.125, 2.0),
                    p(expected_x + 0.25, 20.0 + 0.125, 2.0),
                    p(expected_x - 0.25, 20.0 + 0.125, 2.0),
                ],
            );
        }
        for (index, expected_z) in horizontal_centers.iter().enumerate() {
            let call = &calls[3 + index];
            assert_eq!(call.curves, 4);
            assert_eq!(call.direction, p(1.0, 0.0, 0.0), "horizontal along +X");
            assert_eq!(call.distance, 6.0);
            assert_profile(
                &call.profile,
                &[
                    p(10.0, 20.0 - 0.125, expected_z - 0.25),
                    p(10.0, 20.0 + 0.125, expected_z - 0.25),
                    p(10.0, 20.0 + 0.125, expected_z + 0.25),
                    p(10.0, 20.0 - 0.125, expected_z + 0.25),
                ],
            );
        }
    }

    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "curtaingrid.created");
    assert_eq!(diagnostic.object, Some(outcome.objects[0]));
    let message = &diagnostic.message;
    assert!(message.starts_with(
        "CURTAINGRID: created 3 vertical + 3 horizontal = 6 mullions at (10, 20, 2) with width 6, height 6, spacing 3, mullion 0.5, depth 0.25, volume 4.5; entities ["
    ));
    assert!(message.contains(&ids[0].0.to_string()));
    assert!(message.contains(&ids[5].0.to_string()));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    for &id in &ids {
        assert!(
            drawing(&app).entity(id).is_none(),
            "undo removes frame {}",
            id.0
        );
        assert!(
            drawing(&app).bim_element(id).is_none(),
            "undo removes frame BIM {}",
            id.0
        );
    }
    let undone = state(&app);
    assert_eq!((undone.undo, undone.redo), (before.undo, 1));
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    let redone = state(&app);
    assert_eq!(redone.entities, after.entities);
    assert_eq!(redone.bims, after.bims);
    assert_eq!((redone.undo, redone.redo), (after.undo, 0));
    for (index, &id) in ids.iter().enumerate() {
        assert_eq!(
            drawing(&app)
                .entity(id)
                .expect("redo restores frame")
                .object
                .type_key,
            "AcDb3dSolid"
        );
        let element = drawing(&app).bim_element(id).expect("redo restores BIM");
        assert_native_element(element, "mullion", &format!("Mullion {}", index + 1));
        assert_real(element, "Dimensions", "Volume", 0.75);
    }
}

#[test]
fn curtaingrid_auto_names_continue_the_shared_mullion_count() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    execute(
        &mut app,
        &mut session,
        CommandId::Mullion,
        mullion_payload(0.0, 0.0, 0.0, "Existing Vertical"),
    )
    .expect("seed MULLION");
    // width 4 / height 4 / spacing 4 => 2 vertical + 2 horizontal = 4 frames.
    let first = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_payload(0.0, 0.0, 0.0, 4.0, 4.0, 4.0, 0.4, 0.2),
    )
    .expect("CURTAINGRID after vertical mullion");
    let names = frame_names(&app, &first.objects);
    let expected_names: Vec<String> = ["Mullion 2", "Mullion 3", "Mullion 4", "Mullion 5"]
        .iter()
        .map(|name| (*name).to_string())
        .collect();
    assert_eq!(
        names, expected_names,
        "auto names count the existing vertical mullion and continue consecutively"
    );
    assert_eq!(category_ids(drawing(&app), "mullion").len(), 5);

    execute(
        &mut app,
        &mut session,
        CommandId::MullionH,
        mullionh_payload(0.0, 0.0, 0.0, "Existing Horizontal"),
    )
    .expect("seed MULLIONH");
    let second = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_payload(0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 0.4, 0.2),
    )
    .expect("CURTAINGRID after horizontal mullion");
    let second_names = frame_names(&app, &second.objects);
    let expected_second: Vec<String> = ["Mullion 7", "Mullion 8", "Mullion 9", "Mullion 10"]
        .iter()
        .map(|name| (*name).to_string())
        .collect();
    assert_eq!(
        second_names, expected_second,
        "auto names count both existing vertical and horizontal mullions"
    );
    assert_eq!(category_ids(drawing(&app), "mullion").len(), 10);
    assert_eq!(calls.lock().unwrap().len(), 10, "1 + 4 + 1 + 4 extrusions");
    assert_eq!(undo_depth(&app), 4);
}

#[test]
fn curtaingrid_grid_positions_include_both_ends() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    let cases: &[(f64, f64, f64, &[f64], &[f64])] = &[
        (10.0, 5.0, 10.0, &[0.0, 10.0], &[0.0, 5.0]),
        (4.0, 3.0, 10.0, &[0.0, 4.0], &[0.0, 3.0]),
        (5.0, 5.0, 5.0, &[0.0, 5.0], &[0.0, 5.0]),
        (2.0, 2.0, 3.0, &[0.0, 2.0], &[0.0, 2.0]),
        (6.0, 4.0, 2.0, &[0.0, 2.0, 4.0, 6.0], &[0.0, 2.0, 4.0]),
        (7.0, 5.0, 2.5, &[0.0, 2.5, 5.0, 7.0], &[0.0, 2.5, 5.0]),
    ];
    for (width, height, spacing, expected_x, expected_z) in cases {
        let before_entities = drawing(&app).entities().count();
        let before_bims = drawing(&app).bim_elements().len();
        let start = calls.lock().unwrap().len();
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::CurtainGrid,
            grid_payload(0.0, 4.0, 0.0, *width, *height, *spacing, 0.4, 0.2),
        )
        .expect("CURTAINGRID");
        let expected_frames = expected_x.len() + expected_z.len();
        assert_eq!(outcome.objects.len(), expected_frames);
        assert_eq!(
            drawing(&app).entities().count(),
            before_entities + expected_frames,
            "exactly one entity per frame"
        );
        assert_eq!(
            drawing(&app).bim_elements().len(),
            before_bims + expected_frames,
            "exactly one BIM element per frame"
        );
        let snapshot = calls.lock().unwrap();
        let (vertical, horizontal) = positions_from_calls(&snapshot[start..], 0.4);
        assert_positions_close(&vertical, *expected_x, "vertical x");
        assert_positions_close(&horizontal, *expected_z, "horizontal z");
    }
}

#[test]
fn curtaingrid_refuses_bad_coordinates_sizes_and_payloads() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    for value in [f64::NAN, f64::INFINITY, 1_000_001.0, -1_000_001.0] {
        for (payload, marker) in [
            (
                grid_payload(value, 0.0, 0.0, 1.0, 1.0, 1.0, 0.2, 0.1),
                "curtaingrid.x",
            ),
            (
                grid_payload(0.0, value, 0.0, 1.0, 1.0, 1.0, 0.2, 0.1),
                "curtaingrid.y",
            ),
            (
                grid_payload(0.0, 0.0, value, 1.0, 1.0, 1.0, 0.2, 0.1),
                "curtaingrid.z",
            ),
        ] {
            refuse(&mut app, &mut session, payload, marker);
        }
    }
    for value in [0.0, -1.0, f64::NAN, f64::INFINITY, 1_000_001.0] {
        for payload in [
            grid_payload(0.0, 0.0, 0.0, value, 1.0, 1.0, 0.2, 0.1),
            grid_payload(0.0, 0.0, 0.0, 1.0, value, 1.0, 0.2, 0.1),
            grid_payload(0.0, 0.0, 0.0, 1.0, 1.0, value, 0.2, 0.1),
            grid_payload(0.0, 0.0, 0.0, 1.0, 1.0, 1.0, value, 0.1),
            grid_payload(0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.2, value),
        ] {
            refuse(&mut app, &mut session, payload, "curtaingrid.size");
        }
    }
    refuse(
        &mut app,
        &mut session,
        CommandPayload::None,
        "curtaingrid.payload",
    );
    refuse(
        &mut app,
        &mut session,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: None,
        })),
        "curtaingrid.payload",
    );
    refuse(
        &mut app,
        &mut session,
        mullion_payload(0.0, 0.0, 0.0, "Wrong Payload"),
        "curtaingrid.payload",
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "no refusal reaches the modeler"
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn curtaingrid_accepts_inclusive_extent_bounds() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_payload(
            1_000_000.0,
            -1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
        ),
    )
    .expect("CURTAINGRID at inclusive bounds");
    assert_eq!(outcome.objects.len(), 4, "2 vertical + 2 horizontal");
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
    }
    let first = drawing(&app).bim_element(ids[0]).unwrap();
    for (name, expected) in [
        ("X", 1_000_000.0),
        ("Y", -1_000_000.0),
        ("Z", 1_000_000.0),
        ("Height", 1_000_000.0),
        ("Width", 1_000_000.0),
    ] {
        assert_real(first, "Dimensions", name, expected);
    }
    let first_horizontal = drawing(&app).bim_element(ids[2]).unwrap();
    assert_real(first_horizontal, "Dimensions", "Length", 1_000_000.0);
    assert_real(first_horizontal, "Dimensions", "Height", 1_000_000.0);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 4);
        assert_eq!(
            (calls[0].direction, calls[0].distance),
            (p(0.0, 0.0, 1.0), 1_000_000.0)
        );
        let (v0, _) = line_edge(&calls[0].profile[0]);
        assert_eq!((v0.x, v0.y, v0.z), (500_000.0, -1_500_000.0, 1_000_000.0));
        assert_eq!(
            (calls[2].direction, calls[2].distance),
            (p(1.0, 0.0, 0.0), 1_000_000.0)
        );
        let (h0, _) = line_edge(&calls[2].profile[0]);
        assert_eq!((h0.x, h0.y, h0.z), (1_000_000.0, -1_500_000.0, 500_000.0));
        assert_eq!(calls[3].distance, 1_000_000.0);
    }
}

#[test]
fn curtaingrid_refuses_grids_over_the_frame_limit_without_writing() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    let calls = with_modeler(&mut app);
    // A tiny spacing exceeds the per-axis cap (256).
    refuse(
        &mut app,
        &mut session,
        grid_payload(0.0, 0.0, 0.0, 100.0, 1.0, 0.1, 0.2, 0.1),
        "curtaingrid.count",
    );
    // 100/1 + 1 => 101 vertical, 155/1 + 1 => 156 horizontal, 101 + 156 = 257.
    let error = refuse(
        &mut app,
        &mut session,
        grid_payload(0.0, 0.0, 0.0, 100.0, 155.0, 1.0, 0.2, 0.1),
        "curtaingrid.count",
    );
    let text = format!("{error:?}");
    assert!(
        text.contains("101 vertical + 156 horizontal = 257"),
        "count refusal names the grid: {text}"
    );
    assert!(
        text.contains("limit is 256"),
        "count refusal names the limit: {text}"
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "count refusals never reach the modeler"
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn curtaingrid_refuses_without_a_modeler_and_while_the_kernel_is_busy() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    refuse(
        &mut app,
        &mut session,
        grid_payload(0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 0.2, 0.1),
        "unsupported-runtime: solid-modeler",
    );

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
    let before = state(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_payload(0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 0.2, 0.1),
    )
    .expect_err("kernel busy");
    let text = format!("{error:?}");
    assert!(text.contains("curtaingrid.kernel_busy"), "{text}");
    assert!(
        text.contains("a solid boolean is running; wait for it to settle"),
        "{text}"
    );
    assert_eq!(state(&app), before, "a busy kernel writes nothing");
    assert_eq!(
        calls.lock().unwrap().len(),
        1,
        "no grid frame reaches the modeler while busy"
    );
    release.store(true, Ordering::SeqCst);
    app.abort_solid_boolean();
}

#[test]
fn curtaingrid_refuses_a_non_single_closed_solid_answer_without_writing() {
    let (mut app, mut session) = app_with(vec![seed_line()]);
    app.set_solid_modeler(Some(Arc::new(TwoShellModeler)));
    let before = state(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::CurtainGrid,
        grid_payload(0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 0.2, 0.1),
    )
    .expect_err("must refuse a two-shell answer");
    let text = format!("{error:?}");
    assert!(text.contains("curtaingrid.solid"), "{text}");
    assert_eq!(state(&app), before, "a bad solid answer writes nothing");
    assert_eq!(undo_depth(&app), 0, "a bad solid answer adds no undo step");
}

#[test]
fn curtaingrid_round_trips_through_snapshot_and_reopen() {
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
                grid_payload(3.0, 4.0, 1.0, 4.0, 4.0, 4.0, 0.4, 0.2),
            ),
        )
        .expect("CURTAINGRID");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(calls.lock().unwrap().len(), 4);
    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("curtaingrid.ymodel".into()),
        )
        .expect("install");
    let reopened_document = reopened.document_id;
    let db = &reopened.application.workspace.documents[&reopened_document].drawing;
    let mut persisted_ids = category_ids(db, "mullion");
    persisted_ids.sort_by_key(|id| id.0);
    let mut created_ids: Vec<EntityId> = outcome
        .objects
        .iter()
        .map(|object| EntityId(object.0))
        .collect();
    created_ids.sort_by_key(|id| id.0);
    assert_eq!(
        persisted_ids, created_ids,
        "every frame keeps its entity id"
    );
    for (index, object) in outcome.objects.iter().enumerate() {
        let id = EntityId(object.0);
        let entity = db.entity(id).expect("reopened frame row");
        assert_eq!(entity.object.type_key, "AcDb3dSolid");
        assert_eq!(entity.layer, MULLION_LAYER);
        assert_eq!(entity.space, SpaceId::Model);
        let SemanticGeometry::Body3d(body) = &entity.geometry else {
            panic!("expected a Body3d after reopen");
        };
        assert_eq!(body.kind, BodyKind::Solid);
        assert_eq!(
            body.exact_brep()
                .expect("reopened exact B-Rep")
                .shells
                .len(),
            1
        );
        let expected_name = format!("Mullion {}", index + 1);
        let element = db.bim_element(id).expect("reopened BIM identity");
        assert_native_element(element, "mullion", &expected_name);
        assert_text(element, "Identity Data", "Category", "mullion");
        assert_text(element, "Identity Data", "Name", &expected_name);
        assert_text(element, "Identity Data", "Title", &expected_name);
        assert!(element
            .psets
            .iter()
            .all(|pset| pset.name.as_str() != "Level"));
    }
    let vertical = db
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("reopened vertical BIM");
    for (name, expected) in [
        ("X", 3.0),
        ("Y", 4.0),
        ("Z", 1.0),
        ("Height", 4.0),
        ("Width", 0.4),
        ("Depth", 0.2),
        ("Volume", 0.32),
    ] {
        assert_real(vertical, "Dimensions", name, expected);
    }
    let horizontal = db
        .bim_element(EntityId(outcome.objects[2].0))
        .expect("reopened horizontal BIM");
    for (name, expected) in [
        ("X", 3.0),
        ("Y", 4.0),
        ("Z", 1.0),
        ("Length", 4.0),
        ("Height", 0.4),
        ("Depth", 0.2),
        ("Volume", 0.32),
    ] {
        assert_real(horizontal, "Dimensions", name, expected);
    }
}
