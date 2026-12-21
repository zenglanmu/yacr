//! `OPENING`: the leaf-less rectangular hosted opening.
//!
//! `DOOR`/`WINDOW` already pin the shared hosted-opening path; these contracts
//! add the leaf-less kind: the same wall read + cutter + `Subtract` transaction
//! but **no leaf body**, replaced by a closed `AcDbPolyline` boundary marker on
//! the wall's near face, with `Opening Data` / `Identity Data` / `Level` psets,
//! one revision/undo step, and the reopen snapshot carrying both rows.

#![allow(unused_imports, unused_macros)]
use super::*;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cad_domain::{CadError, Registration};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};

fn refusal_text(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

/// The document's undo depth; a fixture with no history entry yet reads as 0.
fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn opening_input(offset: f64, width: f64, height: f64, sill: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Opening(HostedOpeningInput {
        offset,
        width,
        height,
        sill,
    }))
}

/// A modeler that records which operations the hosted opening path asks for
/// (the fake body does not actually subtract, so the call log is the proof the
/// boolean ran) and answers every request with the shared unit box.
struct RecordingOpeningModeler {
    calls: Arc<Mutex<Vec<&'static str>>>,
}

impl SolidModeler for RecordingOpeningModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.recording-opening".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["extrude.profile".into(), "booleans".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: true,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: true,
            revolve_profile: false,
            fillet: false,
            shell: false,
            nurbs: false,
        }
    }

    fn execute(
        &self,
        request: &SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<SolidResult> {
        let call = match &request.operation {
            SolidOperation::ExtrudeProfile { .. } => "extrude",
            SolidOperation::Boolean { op, .. } => {
                if matches!(op, BooleanOp::Subtract) {
                    "subtract"
                } else {
                    "boolean-other"
                }
            }
            _ => "other",
        };
        self.calls.lock().unwrap().push(call);
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: super::super::solids::unit_box(),
                diagnostics: Vec::new(),
            }),
        })
    }
}

fn app_with_recording_modeler() -> (Application, SessionState, Arc<Mutex<Vec<&'static str>>>) {
    let (mut app, session) = app_with_wall();
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(RecordingOpeningModeler {
        calls: calls.clone(),
    })));
    (app, session, calls)
}

#[test]
fn opening_subtracts_the_wall_and_inserts_a_closed_boundary_marker_without_a_leaf() {
    let (mut app, mut session, calls) = app_with_recording_modeler();
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        opening_input(0.5, 0.2, 0.6, 0.0),
    )
    .expect("OPENING");

    // The shared hosted-opening path: one revision, one undo step, the wall +
    // one inserted marker, and one cutter extrusion + one Subtract (no leaf
    // panel extrusion).
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(
        outcome.objects.len(),
        2,
        "the cut wall + the boundary marker"
    );
    assert_eq!(
        *calls.lock().unwrap(),
        vec!["extrude", "subtract"],
        "no leaf panel body is asked of the kernel"
    );
    let marker = EntityId(outcome.objects[1].0);
    let entity = drawing(&app).entity(marker).expect("marker row");
    assert_eq!(entity.object.type_key, "AcDbPolyline");
    let SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        width,
    } = &entity.geometry
    else {
        panic!("the opening marker is a closed polyline, not a solid");
    };
    assert!(*closed, "the boundary marker is a closed outline");
    assert!(bulges.is_empty());
    assert_eq!(*width, 0.0);
    assert_eq!(points.len(), 4);
    // Wall baseline is (0,0)-(1,0), thickness 0.1 → the near face sits at
    // y = -0.05; the rectangle spans x 0.4..0.6 and z 0..0.6.
    let expected = [
        p(0.4, -0.05, 0.0),
        p(0.6, -0.05, 0.0),
        p(0.6, -0.05, 0.6),
        p(0.4, -0.05, 0.6),
    ];
    for (point, want) in points.iter().zip(expected) {
        assert!((point.x - want.x).abs() < 1e-9, "{point:?} vs {want:?}");
        assert!((point.y - want.y).abs() < 1e-9, "{point:?} vs {want:?}");
        assert!((point.z - want.z).abs() < 1e-9, "{point:?} vs {want:?}");
    }

    // The body count stays at the one cut wall: no solid cutter/leaf row was
    // inserted to masquerade as the opening.
    let bodies = drawing(&app)
        .entities()
        .filter(|row| matches!(row.geometry, SemanticGeometry::Body3d(_)))
        .count();
    assert_eq!(bodies, 1, "only the host wall is a 3D body");

    let element = drawing(&app).bim_element(marker).expect("opening identity");
    assert_eq!(element.category.as_deref(), Some("opening"));
    assert_eq!(element.name.as_deref(), Some("Opening 1"));
    assert_eq!(element.pset_real("Opening Data", "Width"), Some(0.2));
    assert_eq!(element.pset_real("Opening Data", "Height"), Some(0.6));
    assert_eq!(element.pset_real("Opening Data", "Sill"), Some(0.0));
    assert_eq!(element.pset_real("Opening Data", "Offset"), Some(0.5));
    assert_eq!(element.pset_text("Opening Data", "HostId"), Some("10"));
    assert_eq!(
        element.pset_text("Identity Data", "Category"),
        Some("opening")
    );
    assert_eq!(element.pset_text("Identity Data", "Host"), Some("10"));
    assert!(
        drawing(&app)
            .bim_elements()
            .values()
            .all(|row| !matches!(row.category.as_deref(), Some("door") | Some("window"))),
        "an opening never tags a door/window leaf"
    );

    // Undo removes the marker and its BIM block together and restores the wall;
    // redo brings the opening back.
    refresh(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert!(drawing(&app).entity(marker).is_none());
    assert!(drawing(&app).bim_element(marker).is_none());
    assert!(drawing(&app).entity(EntityId(10)).is_some());
    refresh(&mut app, &mut session, CommandId::Redo).expect("redo");
    assert!(drawing(&app).entity(marker).is_some());
    assert_eq!(
        drawing(&app)
            .bim_element(marker)
            .and_then(|element| element.category.as_deref()),
        Some("opening")
    );
}

#[test]
fn bare_opening_uses_centered_defaults_and_copies_the_host_level_pset() {
    let (mut app, mut session) = app();
    app.set_solid_modeler(Some(Arc::new(FakeOpeningModeler)));
    let level = execute(
        &mut app,
        &mut session,
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: Some("Level 1".into()),
        })),
    )
    .expect("LEVEL");
    let level_key = level.objects[0].0.to_string();
    let wall = execute(
        &mut app,
        &mut session,
        CommandId::Wall,
        CommandPayload::Architecture(ArchCommand::Wall(WallInput {
            start: p(0.0, 0.0, 0.0),
            end: p(6.0, 0.0, 0.0),
            thickness: 0.2,
            height: 3.0,
            name: Some("Wall 1".into()),
        })),
    )
    .expect("WALL");
    let wall_id = EntityId(wall.objects[0].0);
    let wall_key = wall_id.0.to_string();
    session.selection = SelectionSet::from_refs([ref_of(wall_id.0)]);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        CommandPayload::None,
    )
    .expect("bare OPENING");
    assert_eq!(outcome.objects.len(), 2);
    let marker = EntityId(outcome.objects[1].0);
    let element = drawing(&app).bim_element(marker).expect("opening identity");
    assert_eq!(element.category.as_deref(), Some("opening"));
    // The declared bare defaults: (width, height, sill) = (1.0, 1.0, 0.9),
    // offset centred on the 6-long wall.
    assert_eq!(element.pset_real("Opening Data", "Width"), Some(1.0));
    assert_eq!(element.pset_real("Opening Data", "Height"), Some(1.0));
    assert_eq!(element.pset_real("Opening Data", "Sill"), Some(0.9));
    assert_eq!(element.pset_real("Opening Data", "Offset"), Some(3.0));
    assert_eq!(
        element.pset_real("Opening Data", "Sill"),
        Some(0.9),
        "the opening sill is above the wall base"
    );
    assert_eq!(
        element.pset_text("Opening Data", "HostId"),
        Some(wall_key.as_str())
    );
    assert_eq!(
        element.pset_text("Level", "Id"),
        Some(level_key.as_str()),
        "the opening copies the wall's Level pset"
    );
    assert_eq!(element.pset_text("Level", "Name"), Some("Level 1"));
    assert_eq!(element.pset_real("Level", "BaseOffset"), Some(0.0));
    // The marker follows the centered defaults: x 2.5..3.5, z 0.9..1.9, on the
    // near face y = -0.1.
    let SemanticGeometry::Polyline { points, closed, .. } =
        &drawing(&app).entity(marker).expect("marker").geometry
    else {
        panic!("the opening marker is a polyline");
    };
    assert!(*closed);
    assert!((points[0].x - 2.5).abs() < 1e-9, "{points:?}");
    assert!((points[1].x - 3.5).abs() < 1e-9, "{points:?}");
    assert!((points[0].z - 0.9).abs() < 1e-9, "{points:?}");
    assert!((points[2].z - 1.9).abs() < 1e-9, "{points:?}");
    assert!((points[0].y + 0.1).abs() < 1e-9, "{points:?}");
}

#[test]
fn opening_survives_a_snapshot_reopen_with_bim_psets_and_marker_intact() {
    let (mut app, mut session) = app_with_wall();
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        opening_input(0.5, 0.2, 0.6, 0.0),
    )
    .expect("OPENING");
    let marker = EntityId(outcome.objects[1].0);
    let snapshot = drawing(&app)
        .snapshot(
            cad_domain::UnitContext::drawing_units(),
            cad_domain::DocumentIdentity::Temporary(1),
            Vec::new(),
            drawing(&app).revision(),
        )
        .expect("snapshot");
    let reopened = cad_db::DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let entity = reopened
        .entity(marker)
        .expect("the marker row survives reopen");
    assert!(
        matches!(&entity.geometry, SemanticGeometry::Polyline { closed: true, points, .. } if points.len() == 4),
        "the closed boundary survives as a polyline, not a solid"
    );
    let element = reopened
        .bim_element(marker)
        .expect("opening BIM row survives");
    assert_eq!(element.category.as_deref(), Some("opening"));
    assert_eq!(element.pset_real("Opening Data", "Width"), Some(0.2));
    assert_eq!(element.pset_text("Opening Data", "HostId"), Some("10"));
    assert_eq!(
        element.pset_text("Identity Data", "Category"),
        Some("opening")
    );
    assert!(
        reopened.entity(EntityId(10)).is_some(),
        "the host wall survives"
    );
}

#[test]
fn opening_refuses_a_non_wall_host_and_writes_nothing() {
    // No selection at all: the selection gate refuses by marker.
    let (mut wall_app, mut wall_session) = app_with_wall();
    let before = drawing(&wall_app).revision();
    let error = execute(
        &mut wall_app,
        &mut wall_session,
        CommandId::Opening,
        opening_input(0.5, 0.2, 0.6, 0.0),
    )
    .expect_err("no selection");
    let text = refusal_text(error);
    assert!(text.starts_with("opening.selection:"), "{text}");
    assert_eq!(drawing(&wall_app).revision(), before);
    assert_eq!(undo_depth(&wall_app), 0);

    // A floor slab is a valid slab host now, but the wall-shaped payload is
    // refused by name instead of being reinterpreted as an offset opening.
    let (mut app, mut session) = app();
    app.set_solid_modeler(Some(Arc::new(FakeOpeningModeler)));
    let lines = [
        line(911, p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0)),
        line(912, p(3.0, 0.0, 0.0), p(3.0, 2.0, 0.0)),
        line(913, p(3.0, 2.0, 0.0), p(0.0, 2.0, 0.0)),
        line(914, p(0.0, 2.0, 0.0), p(0.0, 0.0, 0.0)),
    ];
    {
        let drawing = Arc::make_mut(
            &mut app
                .workspace
                .documents
                .get_mut(&DocumentId(1))
                .unwrap()
                .drawing,
        );
        let mut staged = drawing
            .begin_drawing_transaction("fixture", TransactionId(78))
            .expect("fixture transaction");
        for entity in lines {
            staged.insert_entity(entity).expect("fixture row");
        }
        staged.commit().expect("fixture commit");
    }
    session.selection = SelectionSet::from_refs((0..4u128).map(|index| ref_of(911 + index)));
    let floor = execute(
        &mut app,
        &mut session,
        CommandId::Floor,
        CommandPayload::Architecture(ArchCommand::Floor(SlabInput { thickness: 0.2 })),
    )
    .expect("FLOOR");
    let floor_id = EntityId(floor.objects[0].0);
    let before = drawing(&app).revision();
    session.selection = SelectionSet::from_refs([ref_of(floor_id.0)]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        opening_input(0.5, 0.2, 0.6, 0.0),
    )
    .expect_err("a wall payload needs a wall host");
    let text = refusal_text(error);
    assert!(text.starts_with("opening.payload:"), "{text}");
    assert!(text.contains("needs a wall host"), "{text}");
    assert!(text.contains("OPENING FLOOR"), "{text}");
    assert_eq!(drawing(&app).revision(), before, "nothing may be written");
    assert_eq!(undo_depth(&app), 1);
    assert!(
        drawing(&app)
            .bim_elements()
            .values()
            .all(|element| element.category.as_deref() != Some("opening")),
        "no opening row was created"
    );
}

#[test]
fn opening_refuses_negative_out_of_range_and_non_rectangular_inputs_without_writing() {
    let (mut app, mut session) = app_with_wall();
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let before = drawing(&app).revision();
    let entities_before = drawing(&app).entity_count();

    for (payload, code) in [
        (opening_input(0.5, -0.2, 0.6, 0.0), "opening.width"),
        (opening_input(0.5, 0.0, 0.6, 0.0), "opening.width"),
        (opening_input(0.5, 0.2, -0.6, 0.0), "opening.height"),
        (opening_input(0.5, 0.2, 0.6, -0.1), "opening.sill"),
        (opening_input(0.5, 0.2, 1.5, 0.0), "opening.sill"),
        (opening_input(-0.1, 0.2, 0.6, 0.0), "opening.offset"),
        (opening_input(1.0, 0.2, 0.6, 0.0), "opening.offset"),
        // Width equal to the whole 1.0-long wall leaves no jamb.
        (opening_input(0.5, 1.0, 0.6, 0.0), "opening.width"),
        // A payload of another hosted kind is refused by name: the opening
        // grammar is the rectangular rectangle-only input, never a profile.
        (
            CommandPayload::Architecture(ArchCommand::Door(HostedOpeningInput {
                offset: 0.5,
                width: 0.2,
                height: 0.6,
                sill: 0.0,
            })),
            "opening.payload",
        ),
    ] {
        let error =
            execute(&mut app, &mut session, CommandId::Opening, payload).expect_err("must refuse");
        let text = refusal_text(error);
        assert!(text.starts_with(&format!("{code}:")), "{code}: {text}");
        assert_eq!(drawing(&app).revision(), before, "{code} must not write");
        assert_eq!(
            drawing(&app).entity_count(),
            entities_before,
            "{code} must not insert a row"
        );
        assert_eq!(undo_depth(&app), 0);
    }
}

#[test]
fn opening_refuses_without_a_modeler_and_never_writes() {
    let (mut app, mut session) = app_with_wall();
    app.set_solid_modeler(None);
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let before = drawing(&app).revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        opening_input(0.5, 0.2, 0.6, 0.0),
    )
    .expect_err("no modeler");
    let text = refusal_text(error);
    assert!(
        text.contains("unsupported-runtime: solid-modeler"),
        "the stable capability marker: {text}"
    );
    assert_eq!(drawing(&app).revision(), before);
    assert_eq!(undo_depth(&app), 0);
}

struct BlockingBooleanModeler {
    release: Arc<AtomicBool>,
}

impl SolidModeler for BlockingBooleanModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.blocking-opening-boolean".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["booleans".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: true,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: false,
            revolve_profile: false,
            fillet: false,
            shell: false,
            nurbs: false,
        }
    }

    fn execute(
        &self,
        request: &SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<SolidResult> {
        while !self.release.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(1));
        }
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: super::super::solids::unit_box(),
                diagnostics: Vec::new(),
            }),
        })
    }
}

#[test]
fn opening_refuses_while_a_solid_boolean_is_running() {
    let (mut app, mut session) = app_with_wall();
    let release = Arc::new(AtomicBool::new(false));
    let wall = drawing(&app).entity(EntityId(10)).expect("wall").clone();
    let brep = match &wall.geometry {
        SemanticGeometry::Body3d(body) => body.exact_brep().cloned().expect("exact wall brep"),
        other => panic!("expected a body, got {other:?}"),
    };
    let operands = (0..2)
        .map(|_| crate::tasks::SolidBooleanOperand {
            id: wall.id,
            revision: wall.object.revision,
            brep: brep.clone(),
            snapshot: wall.clone(),
        })
        .collect();
    app.start_solid_boolean(
        crate::tasks::SolidBooleanPlan {
            document: DocumentId(1),
            op: BooleanOp::Subtract,
            layer: LayerId(0),
            space: SpaceId::Model,
            draw_order: 0,
            operands,
        },
        Arc::new(BlockingBooleanModeler {
            release: release.clone(),
        }),
    )
    .expect("hold the boolean slot");
    assert!(app.solid_boolean_running(), "the kernel slot is held");

    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let before = drawing(&app).revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        opening_input(0.5, 0.2, 0.6, 0.0),
    )
    .expect_err("boolean busy");
    let text = refusal_text(error);
    assert!(text.starts_with("opening.kernel_busy:"), "{text}");
    assert!(
        text.contains("a solid boolean is running; wait for it to settle"),
        "{text}"
    );
    assert_eq!(drawing(&app).revision(), before);
    assert_eq!(undo_depth(&app), 0);

    release.store(true, Ordering::SeqCst);
    app.abort_solid_boolean();
}
