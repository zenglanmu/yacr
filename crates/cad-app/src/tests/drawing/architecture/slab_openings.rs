//! `OPENING FLOOR|ROOF <x> <y> <width> <depth>`: rectangular openings hosted in
//! a selected floor/roof slab.
//!
//! These contracts pin the slab host read (stored thickness/area + exact
//! extents), the vertical prism cutter through the full thickness, the real
//! `Subtract`, the horizontal closed boundary marker on the top face, the
//! `Opening Data` / `Identity Data` / copied `Level` psets, one revision/undo
//! step, snapshot reopen, and every named refusal with zero writes.

#![allow(unused_imports, unused_macros)]
use super::slab_opening_support::*;
use super::*;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use cad_domain::Registration;
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};

// ---------------------------------------------------------------- contracts ---

#[test]
fn floor_opening_subtracts_through_the_slab_and_inserts_a_horizontal_marker() {
    let (mut app, mut session, floor_id, level_key, calls) = app_with_created_slab(false);
    let floor_key = floor_id.0.to_string();
    session.selection = SelectionSet::from_refs([ref_of(floor_id.0)]);
    let before = drawing(&app).revision();
    let undo_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        floor_opening_input(1.5, 1.0, 1.0, 0.6),
    )
    .expect("OPENING FLOOR");

    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_eq!(outcome.objects.len(), 2, "the cut slab + the boundary marker");
    let marker = EntityId(outcome.objects[1].0);

    // One cutter extrusion through the full slab thickness (z -0.2..0 plus the
    // 0.05 margin on both faces) and one real Subtract of the host by it.
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 2, "one cutter extrusion + one Subtract");
    match &calls[0] {
        KernelCall::Extrude {
            direction,
            distance,
            points,
        } => {
            assert_eq!(*direction, p(0.0, 0.0, 1.0));
            assert!((*distance - 0.3).abs() < 1e-9, "{distance}");
            assert_eq!(points.len(), 4);
            assert_point_near(points[0], (1.0, 0.7, -0.25));
            assert_point_near(points[2], (2.0, 1.3, -0.25));
        }
        other => panic!("expected the cutter extrusion, got {other:?}"),
    }
    match &calls[1] {
        KernelCall::Subtract {
            left_bounds,
            right_bounds,
        } => {
            assert_bounds_near(
                *left_bounds,
                ((0.0, 0.0, -0.2), (3.0, 2.0, 0.0)),
            );
            assert_bounds_near(
                *right_bounds,
                ((1.0, 0.7, -0.25), (2.0, 1.3, 0.05)),
            );
        }
        other => panic!("expected Subtract, got {other:?}"),
    }
    drop(calls);

    // The marker is a horizontal closed polyline on the slab top face (z = 0),
    // never a solid body standing in for the hole.
    let entity = drawing(&app).entity(marker).expect("marker row");
    assert_eq!(entity.object.type_key, "AcDbPolyline");
    let SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        width,
    } = &entity.geometry
    else {
        panic!("the slab opening marker is a closed polyline, not a solid");
    };
    assert!(*closed);
    assert!(bulges.is_empty());
    assert_eq!(*width, 0.0);
    assert_eq!(points.len(), 4);
    for (point, want) in points.iter().zip([
        (1.0, 0.7, 0.0),
        (2.0, 0.7, 0.0),
        (2.0, 1.3, 0.0),
        (1.0, 1.3, 0.0),
    ]) {
        assert_point_near(*point, want);
    }
    let bodies = drawing(&app)
        .entities()
        .filter(|row| matches!(row.geometry, SemanticGeometry::Body3d(_)))
        .count();
    assert_eq!(bodies, 1, "only the host slab is a 3D body");

    let element = drawing(&app).bim_element(marker).expect("opening identity");
    assert_eq!(element.category.as_deref(), Some("opening"));
    assert_eq!(element.name.as_deref(), Some("Opening 1"));
    assert_eq!(element.pset_real("Opening Data", "Width"), Some(1.0));
    assert_eq!(element.pset_real("Opening Data", "Depth"), Some(0.6));
    assert_eq!(element.pset_real("Opening Data", "CenterX"), Some(1.5));
    assert_eq!(element.pset_real("Opening Data", "CenterY"), Some(1.0));
    assert_eq!(
        element.pset_text("Opening Data", "HostId"),
        Some(floor_key.as_str())
    );
    assert_eq!(
        element.pset_text("Identity Data", "Category"),
        Some("opening")
    );
    assert_eq!(
        element.pset_text("Identity Data", "Host"),
        Some(floor_key.as_str())
    );
    assert_eq!(
        element.pset_text("Level", "Id"),
        Some(level_key.as_str()),
        "the opening copies the host floor's Level pset"
    );
    assert_eq!(element.pset_text("Level", "Name"), Some("Level 1"));
    assert_eq!(element.pset_real("Level", "BaseOffset"), Some(0.0));
    assert!(
        drawing(&app)
            .bim_elements()
            .values()
            .all(|row| !matches!(row.category.as_deref(), Some("door") | Some("window"))),
        "a slab opening never tags a door/window leaf"
    );

    // Undo removes the marker and its BIM block together and restores the slab;
    // redo brings the opening back.
    refresh(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert!(drawing(&app).entity(marker).is_none());
    assert!(drawing(&app).bim_element(marker).is_none());
    assert!(drawing(&app).entity(floor_id).is_some());
    assert_eq!(undo_depth(&app), undo_before);
    refresh(&mut app, &mut session, CommandId::Redo).expect("redo");
    assert!(drawing(&app).entity(marker).is_some());
    assert_eq!(
        drawing(&app)
            .bim_element(marker)
            .and_then(|element| element.category.as_deref()),
        Some("opening")
    );

    // Snapshot reopen keeps the closed marker, the psets, the Level copy and
    // the host floor.
    let snapshot = drawing(&app)
        .snapshot(
            cad_domain::UnitContext::drawing_units(),
            cad_domain::DocumentIdentity::Temporary(1),
            Vec::new(),
            drawing(&app).revision(),
        )
        .expect("snapshot");
    let reopened = cad_db::DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let entity = reopened.entity(marker).expect("marker survives reopen");
    assert!(
        matches!(&entity.geometry, SemanticGeometry::Polyline { closed: true, points, .. } if points.len() == 4),
        "the closed boundary survives as a polyline, not a solid"
    );
    let reopened_element = reopened.bim_element(marker).expect("opening BIM row survives");
    assert_eq!(reopened_element.category.as_deref(), Some("opening"));
    assert_eq!(reopened_element.pset_real("Opening Data", "Width"), Some(1.0));
    assert_eq!(reopened_element.pset_real("Opening Data", "Depth"), Some(0.6));
    assert_eq!(
        reopened_element.pset_real("Opening Data", "CenterX"),
        Some(1.5)
    );
    assert_eq!(
        reopened_element.pset_text("Opening Data", "HostId"),
        Some(floor_key.as_str())
    );
    assert_eq!(
        reopened_element.pset_text("Level", "Id"),
        Some(level_key.as_str())
    );
    assert!(reopened.entity(floor_id).is_some());
}

#[test]
fn roof_opening_cuts_through_the_roof_thickness_and_marks_its_top_face() {
    let (mut app, mut session, roof_id, _level_key, calls) = app_with_created_slab(true);
    session.selection = SelectionSet::from_refs([ref_of(roof_id.0)]);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        roof_opening_input(1.5, 1.0, 1.0, 0.6),
    )
    .expect("OPENING ROOF");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    let marker = EntityId(outcome.objects[1].0);

    let SemanticGeometry::Polyline {
        points, closed, ..
    } = &drawing(&app).entity(marker).expect("marker").geometry
    else {
        panic!("the roof opening marker is a polyline");
    };
    assert!(*closed);
    for point in points {
        assert!((point.z - 0.2).abs() < 1e-9, "top face z = 0.2: {point:?}");
    }
    assert_point_near(points[0], (1.0, 0.7, 0.2));
    assert_point_near(points[2], (2.0, 1.3, 0.2));

    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    match &calls[0] {
        KernelCall::Extrude {
            direction,
            distance,
            points,
        } => {
            assert_eq!(*direction, p(0.0, 0.0, 1.0));
            // Roof z 0..0.2 plus 0.05 margin on both faces.
            assert!((*distance - 0.3).abs() < 1e-9, "{distance}");
            assert_point_near(points[0], (1.0, 0.7, -0.05));
        }
        other => panic!("expected the cutter extrusion, got {other:?}"),
    }
    match &calls[1] {
        KernelCall::Subtract {
            left_bounds,
            right_bounds,
        } => {
            assert_bounds_near(*left_bounds, ((0.0, 0.0, 0.0), (3.0, 2.0, 0.2)));
            assert_bounds_near(
                *right_bounds,
                ((1.0, 0.7, -0.05), (2.0, 1.3, 0.25)),
            );
        }
        other => panic!("expected Subtract, got {other:?}"),
    }
    drop(calls);

    let element = drawing(&app).bim_element(marker).expect("opening identity");
    assert_eq!(element.category.as_deref(), Some("opening"));
    assert_eq!(element.pset_real("Opening Data", "Width"), Some(1.0));
    assert_eq!(element.pset_real("Opening Data", "Depth"), Some(0.6));
    assert_eq!(element.pset_real("Opening Data", "CenterY"), Some(1.0));
}

#[test]
fn bare_opening_on_a_floor_uses_centered_defaults_and_copies_the_level() {
    let (mut app, mut session, floor_id, level_key, calls) = app_with_created_slab(false);
    let floor_key = floor_id.0.to_string();
    session.selection = SelectionSet::from_refs([ref_of(floor_id.0)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        CommandPayload::None,
    )
    .expect("bare OPENING on a floor");
    let marker = EntityId(outcome.objects[1].0);
    let element = drawing(&app).bim_element(marker).expect("opening identity");
    assert_eq!(element.category.as_deref(), Some("opening"));
    // Declared bare defaults: 1 x 1 centred on the 3 x 2 slab.
    assert_eq!(element.pset_real("Opening Data", "Width"), Some(1.0));
    assert_eq!(element.pset_real("Opening Data", "Depth"), Some(1.0));
    assert_eq!(element.pset_real("Opening Data", "CenterX"), Some(1.5));
    assert_eq!(element.pset_real("Opening Data", "CenterY"), Some(1.0));
    assert_eq!(
        element.pset_text("Opening Data", "HostId"),
        Some(floor_key.as_str())
    );
    assert_eq!(
        element.pset_text("Level", "Id"),
        Some(level_key.as_str()),
        "the opening copies the host floor's Level pset"
    );
    let SemanticGeometry::Polyline { points, closed, .. } =
        &drawing(&app).entity(marker).expect("marker").geometry
    else {
        panic!("the opening marker is a polyline");
    };
    assert!(*closed);
    assert_point_near(points[0], (1.0, 0.5, 0.0));
    assert_point_near(points[2], (2.0, 1.5, 0.0));
    let calls = calls.lock().unwrap();
    assert!(
        calls
            .iter()
            .any(|call| matches!(call, KernelCall::Subtract { .. })),
        "the bare form still runs the real Subtract"
    );
}

#[test]
fn floor_opening_refuses_mismatched_payloads_sizes_and_bounds_without_writing() {
    let (mut app, mut session, _calls) = app_with_box_floor(6.0, false);
    session.selection = SelectionSet::from_refs([ref_of(20)]);
    let before = drawing(&app).revision();
    let entities_before = drawing(&app).entity_count();

    for (payload, code) in [
        // A wall-shaped or roof-shaped payload on a floor host is refused, not
        // reinterpreted; a non-opening payload is outside the grammar too.
        (wall_opening_input(0.5, 0.2, 0.6, 0.0), "opening.payload"),
        (roof_opening_input(1.5, 1.0, 1.0, 0.6), "opening.payload"),
        (
            CommandPayload::Architecture(ArchCommand::Door(HostedOpeningInput {
                offset: 0.5,
                width: 0.2,
                height: 0.6,
                sill: 0.0,
            })),
            "opening.payload",
        ),
        // Negative / zero / non-finite sizes.
        (floor_opening_input(1.5, 1.0, -1.0, 0.6), "opening.width"),
        (floor_opening_input(1.5, 1.0, 0.0, 0.6), "opening.width"),
        (
            floor_opening_input(1.5, 1.0, f64::INFINITY, 0.6),
            "opening.width",
        ),
        (floor_opening_input(1.5, 1.0, 1.0, -0.6), "opening.depth"),
        (floor_opening_input(1.5, 1.0, 1.0, 0.0), "opening.depth"),
        // Equal to or larger than the slab span leaves no margin.
        (floor_opening_input(1.5, 1.0, 3.0, 0.6), "opening.width"),
        (floor_opening_input(1.5, 1.0, 1.0, 2.0), "opening.depth"),
        // Centre outside the usable span.
        (floor_opening_input(0.2, 1.0, 1.0, 0.6), "opening.offset"),
        (floor_opening_input(2.6, 1.0, 1.0, 0.6), "opening.offset"),
        (floor_opening_input(1.5, 0.2, 1.0, 0.6), "opening.offset"),
        (floor_opening_input(f64::NAN, 1.0, 1.0, 0.6), "opening.offset"),
    ] {
        let error = execute(&mut app, &mut session, CommandId::Opening, payload)
            .expect_err("must refuse");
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
    assert!(
        drawing(&app)
            .bim_elements()
            .values()
            .all(|element| element.category.as_deref() != Some("opening")),
        "no opening row was created"
    );
}

#[test]
fn floor_opening_refuses_a_non_rectangular_slab_host_without_writing() {
    // Stored area 5 vs the 3 x 2 extent rectangle (6): an L-shaped footprint.
    let (mut app, mut session, _calls) = app_with_box_floor(5.0, false);
    session.selection = SelectionSet::from_refs([ref_of(20)]);
    let before = drawing(&app).revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        floor_opening_input(1.5, 1.0, 1.0, 0.6),
    )
    .expect_err("non-rectangular slab footprint");
    let text = refusal_text(error);
    assert!(text.starts_with("opening.host:"), "{text}");
    assert!(text.contains("not rectangular"), "{text}");
    assert_eq!(drawing(&app).revision(), before);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn opening_refuses_non_host_bodies_without_writing() {
    // A LINE is not a 3D body host.
    let (mut app, mut session) = app();
    insert_profile_lines(&mut app);
    session.selection = SelectionSet::from_refs([ref_of(911)]);
    let before = drawing(&app).revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        floor_opening_input(1.5, 1.0, 1.0, 0.6),
    )
    .expect_err("a line is not a host");
    let text = refusal_text(error);
    assert!(text.starts_with("opening.host:"), "{text}");
    assert!(text.contains("not a 3D body"), "{text}");
    assert_eq!(drawing(&app).revision(), before);
    assert_eq!(undo_depth(&app), 0);

    // A ceiling slab is a real promoted BIM body but not a floor/roof host.
    let (mut app, mut session, _floor_id, _level_key, _calls) = app_with_created_slab(false);
    session.selection = SelectionSet::from_refs((0..4u128).map(|index| ref_of(911 + index)));
    let ceiling = execute(
        &mut app,
        &mut session,
        CommandId::Ceiling,
        CommandPayload::Architecture(ArchCommand::Ceiling(SlabInput { thickness: 0.2 })),
    )
    .expect("CEILING");
    let ceiling_id = EntityId(ceiling.objects[0].0);
    session.selection = SelectionSet::from_refs([ref_of(ceiling_id.0)]);
    let before = drawing(&app).revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        floor_opening_input(1.5, 1.0, 1.0, 0.6),
    )
    .expect_err("a ceiling is not a floor/roof host");
    let text = refusal_text(error);
    assert!(text.starts_with("opening.host:"), "{text}");
    assert!(text.contains("not a wall, floor or roof"), "{text}");
    assert_eq!(drawing(&app).revision(), before);
    assert!(
        drawing(&app)
            .bim_elements()
            .values()
            .all(|element| element.category.as_deref() != Some("opening"))
    );
}

#[test]
fn floor_opening_refuses_a_locked_layer_without_writing() {
    let (mut app, mut session, _calls) = app_with_box_floor(6.0, true);
    session.selection = SelectionSet::from_refs([ref_of(20)]);
    let before = drawing(&app).revision();
    let entities_before = drawing(&app).entity_count();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        floor_opening_input(1.5, 1.0, 1.0, 0.6),
    )
    .expect_err("locked layer");
    let text = refusal_text(error);
    assert!(text.contains("layer.locked"), "{text}");
    assert_eq!(drawing(&app).revision(), before);
    assert_eq!(drawing(&app).entity_count(), entities_before);
    assert_eq!(undo_depth(&app), 0);
    assert!(
        drawing(&app)
            .bim_elements()
            .values()
            .all(|element| element.category.as_deref() != Some("opening"))
    );
}

#[test]
fn floor_opening_refuses_without_a_modeler_and_never_writes() {
    let (mut app, mut session, _calls) = app_with_box_floor(6.0, false);
    app.set_solid_modeler(None);
    session.selection = SelectionSet::from_refs([ref_of(20)]);
    let before = drawing(&app).revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        floor_opening_input(1.5, 1.0, 1.0, 0.6),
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

struct BlockingSlabBooleanModeler {
    release: Arc<AtomicBool>,
}

impl SolidModeler for BlockingSlabBooleanModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.blocking-slab-boolean".into(),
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
fn floor_opening_refuses_while_a_solid_boolean_is_running() {
    let (mut app, mut session, _calls) = app_with_box_floor(6.0, false);
    let release = Arc::new(AtomicBool::new(false));
    let floor = drawing(&app).entity(EntityId(20)).expect("floor").clone();
    let brep = match &floor.geometry {
        SemanticGeometry::Body3d(body) => body.exact_brep().cloned().expect("exact floor brep"),
        other => panic!("expected a body, got {other:?}"),
    };
    let operands = (0..2)
        .map(|_| crate::tasks::SolidBooleanOperand {
            id: floor.id,
            revision: floor.object.revision,
            brep: brep.clone(),
            snapshot: floor.clone(),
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
        Arc::new(BlockingSlabBooleanModeler {
            release: release.clone(),
        }),
    )
    .expect("hold the boolean slot");
    assert!(app.solid_boolean_running(), "the kernel slot is held");

    session.selection = SelectionSet::from_refs([ref_of(20)]);
    let before = drawing(&app).revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        floor_opening_input(1.5, 1.0, 1.0, 0.6),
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
