//! Round-8 BIM steel automation contracts: `STEELAUTOMATION`.
//!
//! The fixtures create real `BEAM`/`BRACE` members through the shared fake
//! extrude modeler, then install a fresh recorder modeler and pin the plate
//! extrusion requests (profile corners, `+Z` direction, thickness) and the
//! declared BIM identity. Every refusal is checked for zero revision, zero
//! entity/BIM change, zero undo step and zero modeler call.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_refusal, assert_text, drawing, entity_count,
    execute, p, undo_depth,
};
use super::extrude_profile::{app_with, line, with_modeler, ExtrudeCall};
use super::solids::unit_box;
use super::*;
use crate::command_payload::SteelAutomationInput;
use cad_db::{BimElement, BimPatch, DbEntity};
use cad_domain::{
    BrepCurve, DocumentId, EntityId, InstancePath, ObjectId, Point3, Revision, SemanticGeometry,
    SpaceId,
};
use cad_kernel_adapter::{
    ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

const PLATE_W: f64 = 0.6;
const PLATE_H: f64 = 0.3;
const PLATE_T: f64 = 0.05;
const PLATE_TOL: f64 = 1e-6;
const MEMBER_W: f64 = 0.2;
const MEMBER_H: f64 = 0.4;

fn automation_payload(width: f64, height: f64, thickness: f64, tolerance: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::SteelAutomation(SteelAutomationInput {
        width,
        height,
        thickness,
        tolerance,
    }))
}

fn default_payload() -> CommandPayload {
    automation_payload(PLATE_W, PLATE_H, PLATE_T, PLATE_TOL)
}

/// A fresh document with the shared fake extrude modeler installed.
fn scene(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let (mut app, session) = app_with(entities);
    with_modeler(&mut app);
    (app, session)
}

fn create_member(
    app: &mut Application,
    session: &mut SessionState,
    kind: CommandId,
    start: Point3,
    end: Point3,
    name: &str,
) -> EntityId {
    let input = MemberInput {
        start,
        end,
        width: MEMBER_W,
        height: MEMBER_H,
        name: Some(name.to_string()),
    };
    let payload = match kind {
        CommandId::Beam => CommandPayload::Architecture(ArchCommand::Beam(input)),
        CommandId::Brace => CommandPayload::Architecture(ArchCommand::Brace(input)),
        other => panic!("unexpected member kind {other:?}"),
    };
    let outcome = execute(app, session, kind, payload).expect("member");
    EntityId(outcome.objects[0].0)
}

fn beam(
    app: &mut Application,
    session: &mut SessionState,
    start: Point3,
    end: Point3,
    name: &str,
) -> EntityId {
    create_member(app, session, CommandId::Beam, start, end, name)
}

/// Two perpendicular beams crossing at `(3, 0, 2)`.
fn crossing_beams() -> (Application, SessionState, EntityId, EntityId) {
    let (mut app, mut session) = scene(Vec::new());
    let a = beam(
        &mut app,
        &mut session,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    let b = beam(
        &mut app,
        &mut session,
        p(3.0, -3.0, 2.0),
        p(3.0, 3.0, 2.0),
        "Beam B",
    );
    (app, session, a, b)
}

fn assert_point(actual: Point3, expected: Point3, what: &str) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "{what}: expected {expected:?}, got {actual:?}"
    );
}

/// Assert one recorded extrusion is exactly the axis-aligned plate for
/// `center`/`width`/`height`/`thickness`: a CCW XY profile at
/// `z = center.z - thickness/2`, extruded `thickness` along `+Z`.
fn assert_plate_call(call: &ExtrudeCall, center: Point3, width: f64, height: f64, thickness: f64) {
    assert_eq!(call.curves, 4, "the plate profile has four edges");
    assert_eq!(call.direction, p(0.0, 0.0, 1.0), "the plate grows along +Z");
    assert!(
        (call.distance - thickness).abs() < 1e-12,
        "distance {} != thickness {thickness}",
        call.distance
    );
    let z = center.z - thickness * 0.5;
    let hw = width * 0.5;
    let hh = height * 0.5;
    let corners = [
        p(center.x - hw, center.y - hh, z),
        p(center.x + hw, center.y - hh, z),
        p(center.x + hw, center.y + hh, z),
        p(center.x - hw, center.y + hh, z),
    ];
    assert_eq!(call.profile.len(), 4);
    for (index, expected) in corners.iter().enumerate() {
        let BrepCurve::Line { start, end } = &call.profile[index] else {
            panic!("the plate profile must be four straight edges");
        };
        assert_point(*start, *expected, &format!("plate corner {index} start"));
        assert_point(
            *end,
            corners[(index + 1) % 4],
            &format!("plate corner {index} end"),
        );
    }
}

fn assert_connection_element(
    app: &Application,
    id: EntityId,
    name: &str,
    first: EntityId,
    first_name: &str,
    second: EntityId,
    second_name: &str,
    center: Point3,
) {
    let element = drawing(app)
        .bim_element(id)
        .unwrap_or_else(|| panic!("connection {id:?} has a BIM identity"))
        .clone();
    assert_native_element(&element, "structural_connection", name);
    assert_text(
        &element,
        "Identity Data",
        "Category",
        "structural_connection",
    );
    assert_text(&element, "Identity Data", "Name", name);
    assert_text(&element, "Identity Data", "ConnectionType", "auto");
    assert_text(&element, "Identity Data", "MemberAId", &first.0.to_string());
    assert_text(&element, "Identity Data", "MemberAName", first_name);
    assert_text(
        &element,
        "Identity Data",
        "MemberBId",
        &second.0.to_string(),
    );
    assert_text(&element, "Identity Data", "MemberBName", second_name);
    assert_real(&element, "Identity Data", "CenterX", center.x);
    assert_real(&element, "Identity Data", "CenterY", center.y);
    assert_real(&element, "Identity Data", "CenterZ", center.z);
    assert_real(&element, "Dimensions", "Width", PLATE_W);
    assert_real(&element, "Dimensions", "Height", PLATE_H);
    assert_real(&element, "Dimensions", "Thickness", PLATE_T);
    assert_real(
        &element,
        "Dimensions",
        "Volume",
        PLATE_W * PLATE_H * PLATE_T,
    );
}

fn assert_steel_refusal(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
    marker: &str,
    calls: &Arc<Mutex<Vec<ExtrudeCall>>>,
) {
    let before_entities: Vec<DbEntity> = drawing(app).entities().cloned().collect();
    let before_bim = drawing(app).bim_elements().clone();
    let (before_revision, before_undo) = (drawing(app).revision(), undo_depth(app));
    assert_refusal(app, session, CommandId::SteelAutomation, payload, marker);
    assert_eq!(
        drawing(app).revision(),
        before_revision,
        "refusal leaves revision"
    );
    assert_eq!(undo_depth(app), before_undo, "refusal leaves undo depth");
    assert_eq!(
        drawing(app).entities().cloned().collect::<Vec<_>>(),
        before_entities,
        "refusal leaves entity rows"
    );
    assert_eq!(
        drawing(app).bim_elements(),
        &before_bim,
        "refusal leaves BIM rows"
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "a refused command never calls the modeler"
    );
}

/// Overwrite one element's BIM data in place (fixture only).
fn patch_element(app: &mut Application, id: EntityId, mutate: impl FnOnce(&mut BimElement)) {
    let drawing = Arc::make_mut(
        &mut app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .expect("document")
            .drawing,
    );
    let before = drawing.bim_element(id).expect("element").clone();
    let mut after = before.clone();
    mutate(&mut after);
    drawing
        .apply_bim_patches(
            "fixture",
            crate::app_drawing::next_transaction_id(),
            &[BimPatch {
                id,
                before: Some(before),
                after: Some(after),
            }],
        )
        .expect("fixture bim patch");
}

fn set_category(app: &mut Application, id: EntityId, category: &str) {
    patch_element(app, id, |element| {
        element.category = Some(category.to_string());
    });
}

fn strip_start_end(app: &mut Application, id: EntityId) {
    patch_element(app, id, |element| {
        for set in &mut element.psets {
            if set.name == "Identity Data" {
                set.properties.retain(|property| {
                    !matches!(
                        property.name.as_str(),
                        "StartX" | "StartY" | "StartZ" | "EndX" | "EndY" | "EndZ"
                    )
                });
            }
        }
    });
}

// ---- creation ---------------------------------------------------------------

#[test]
fn steel_automation_creates_one_plate_for_crossing_beams() {
    let (mut app, mut session, beam_a, beam_b) = crossing_beams();
    let calls = with_modeler(&mut app);
    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let before_entities = entity_count(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SteelAutomation,
        default_payload(),
    )
    .expect("STEELAUTOMATION");

    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(entity_count(&app), before_entities + 1);
    assert_eq!(outcome.objects.len(), 1);
    let connection = outcome.objects[0];
    assert!(![beam_a.0, beam_b.0].contains(&connection.0));
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "steelautomation.applied");
    assert_eq!(
        outcome.diagnostics[0].message,
        "steelautomation: candidate pairs 1, created 1, skipped 0, total entities 3"
    );

    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "one plate extrusion");
        assert_plate_call(&calls[0], p(3.0, 0.0, 2.0), PLATE_W, PLATE_H, PLATE_T);
    }

    let entity = drawing(&app)
        .entity(EntityId(connection.0))
        .expect("connection row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert_eq!(entity.space, SpaceId::Model);
    assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
    assert_connection_element(
        &app,
        EntityId(connection.0),
        "Connection 1",
        beam_a,
        "Beam A",
        beam_b,
        "Beam B",
        p(3.0, 0.0, 2.0),
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(entity_count(&app), before_entities);
    assert!(
        drawing(&app).entity(EntityId(connection.0)).is_none(),
        "undo removes the plate row"
    );
    assert!(
        drawing(&app).bim_element(EntityId(connection.0)).is_none(),
        "undo removes the plate BIM identity"
    );
    assert!(
        drawing(&app).entity(beam_a).is_some() && drawing(&app).entity(beam_b).is_some(),
        "undo keeps both members"
    );
}

#[test]
fn steel_automation_creates_every_qualifying_pair_in_id_order() {
    let (mut app, mut session) = scene(Vec::new());
    let a = beam(
        &mut app,
        &mut session,
        p(0.0, 0.0, 2.0),
        p(10.0, 0.0, 2.0),
        "Beam A",
    );
    let b = beam(
        &mut app,
        &mut session,
        p(2.0, -5.0, 2.0),
        p(2.0, 5.0, 2.0),
        "Beam B",
    );
    // The brace touches Beam B at its start and Beam A at its end.
    let c = create_member(
        &mut app,
        &mut session,
        CommandId::Brace,
        p(2.0, 4.0, 2.0),
        p(8.0, 0.0, 2.0),
        "Brace C",
    );
    let calls = with_modeler(&mut app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SteelAutomation,
        default_payload(),
    )
    .expect("STEELAUTOMATION");

    assert_eq!(outcome.objects.len(), 3);
    assert_eq!(
        outcome.diagnostics[0].message,
        "steelautomation: candidate pairs 3, created 3, skipped 0, total entities 6"
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 3);
        assert_plate_call(&calls[0], p(2.0, 0.0, 2.0), PLATE_W, PLATE_H, PLATE_T);
        assert_plate_call(&calls[1], p(8.0, 0.0, 2.0), PLATE_W, PLATE_H, PLATE_T);
        assert_plate_call(&calls[2], p(2.0, 4.0, 2.0), PLATE_W, PLATE_H, PLATE_T);
    }
    let expected = [
        ("Connection 1", a, "Beam A", b, "Beam B", 2.0, 0.0),
        ("Connection 2", a, "Beam A", c, "Brace C", 8.0, 0.0),
        ("Connection 3", b, "Beam B", c, "Brace C", 2.0, 4.0),
    ];
    for (index, (name, first, first_name, second, second_name, x, y)) in expected.iter().enumerate()
    {
        let id = EntityId(outcome.objects[index].0);
        assert_connection_element(
            &app,
            id,
            name,
            *first,
            first_name,
            *second,
            second_name,
            p(*x, *y, 2.0),
        );
    }
}

// ---- refusals ---------------------------------------------------------------

#[test]
fn no_qualifying_pair_refuses_none_and_writes_nothing() {
    let (mut app, mut session) = scene(Vec::new());
    let _a = beam(
        &mut app,
        &mut session,
        p(0.0, 0.0, 2.0),
        p(4.0, 0.0, 2.0),
        "Beam A",
    );
    let _b = beam(
        &mut app,
        &mut session,
        p(0.0, 5.0, 2.0),
        p(4.0, 5.0, 2.0),
        "Beam B",
    );
    let calls = with_modeler(&mut app);
    assert_steel_refusal(
        &mut app,
        &mut session,
        default_payload(),
        "steelautomation.none",
        &calls,
    );
}

#[test]
fn existing_connection_pairs_are_skipped() {
    let (mut app, mut session, beam_a, beam_b) = crossing_beams();
    let first = execute(
        &mut app,
        &mut session,
        CommandId::SteelAutomation,
        default_payload(),
    )
    .expect("first STEELAUTOMATION");
    let existing = EntityId(first.objects[0].0);
    let existing_entity = drawing(&app)
        .entity(existing)
        .expect("existing row")
        .clone();
    let existing_element = drawing(&app)
        .bim_element(existing)
        .expect("existing element")
        .clone();
    let before_entities = entity_count(&app);
    let before_undo = undo_depth(&app);
    let calls = with_modeler(&mut app);

    assert_steel_refusal(
        &mut app,
        &mut session,
        default_payload(),
        "steelautomation.none",
        &calls,
    );
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(drawing(&app).entity(existing), Some(&existing_entity));
    assert_eq!(drawing(&app).bim_element(existing), Some(&existing_element));

    // A third member touching both existing members adds the two missing
    // pairs; the already-connected pair is skipped and left untouched.
    let beam_c = beam(
        &mut app,
        &mut session,
        p(0.0, 0.0, 2.0),
        p(3.0, 0.0, 2.0),
        "Beam C",
    );
    let calls = with_modeler(&mut app);
    let before_entities = entity_count(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SteelAutomation,
        default_payload(),
    )
    .expect("second STEELAUTOMATION");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(entity_count(&app), before_entities + 2);
    assert_eq!(
        outcome.diagnostics[0].message,
        "steelautomation: candidate pairs 3, created 2, skipped 1, total entities 6"
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert_plate_call(&calls[0], p(0.0, 0.0, 2.0), PLATE_W, PLATE_H, PLATE_T);
        assert_plate_call(&calls[1], p(3.0, 0.0, 2.0), PLATE_W, PLATE_H, PLATE_T);
    }
    let first_new = EntityId(outcome.objects[0].0);
    let second_new = EntityId(outcome.objects[1].0);
    assert_connection_element(
        &app,
        first_new,
        "Connection 2",
        beam_a,
        "Beam A",
        beam_c,
        "Beam C",
        p(0.0, 0.0, 2.0),
    );
    assert_connection_element(
        &app,
        second_new,
        "Connection 3",
        beam_b,
        "Beam B",
        beam_c,
        "Beam C",
        p(3.0, 0.0, 2.0),
    );
    assert_eq!(drawing(&app).entity(existing), Some(&existing_entity));
    assert_eq!(drawing(&app).bim_element(existing), Some(&existing_element));
}

#[test]
fn tolerance_is_inclusive_and_zero_tolerance_only_takes_touching_axes() {
    // Parallel axes at exactly the tolerance distance are connected.
    let (mut app, mut session) = scene(Vec::new());
    let _a = beam(
        &mut app,
        &mut session,
        p(0.0, 0.0, 2.0),
        p(4.0, 0.0, 2.0),
        "Beam A",
    );
    let _b = beam(
        &mut app,
        &mut session,
        p(0.0, 0.5, 2.0),
        p(4.0, 0.5, 2.0),
        "Beam B",
    );
    let calls = with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SteelAutomation,
        automation_payload(PLATE_W, PLATE_H, PLATE_T, 0.5),
    )
    .expect("inclusive tolerance");
    assert_eq!(outcome.objects.len(), 1);
    assert_plate_call(
        &calls.lock().unwrap()[0],
        p(0.0, 0.25, 2.0),
        PLATE_W,
        PLATE_H,
        PLATE_T,
    );

    // A tolerance just below the distance creates nothing.
    let (mut app, mut session) = scene(Vec::new());
    let _a = beam(
        &mut app,
        &mut session,
        p(0.0, 0.0, 2.0),
        p(4.0, 0.0, 2.0),
        "Beam A",
    );
    let _b = beam(
        &mut app,
        &mut session,
        p(0.0, 0.5, 2.0),
        p(4.0, 0.5, 2.0),
        "Beam B",
    );
    let calls = with_modeler(&mut app);
    assert_steel_refusal(
        &mut app,
        &mut session,
        automation_payload(PLATE_W, PLATE_H, PLATE_T, 0.499_999),
        "steelautomation.none",
        &calls,
    );

    // Zero tolerance accepts axes that cross exactly.
    let (mut app, mut session, _a, _b) = crossing_beams();
    let calls = with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SteelAutomation,
        automation_payload(PLATE_W, PLATE_H, PLATE_T, 0.0),
    )
    .expect("zero tolerance intersection");
    assert_eq!(outcome.objects.len(), 1);
    assert_plate_call(
        &calls.lock().unwrap()[0],
        p(3.0, 0.0, 2.0),
        PLATE_W,
        PLATE_H,
        PLATE_T,
    );

    // Zero tolerance accepts a gap within the `1e-9` touching floor...
    let (mut app, mut session) = scene(Vec::new());
    let _a = beam(
        &mut app,
        &mut session,
        p(0.0, 0.0, 2.0),
        p(4.0, 0.0, 2.0),
        "Beam A",
    );
    let _b = beam(
        &mut app,
        &mut session,
        p(0.0, 5e-10, 2.0),
        p(4.0, 5e-10, 2.0),
        "Beam B",
    );
    let calls = with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SteelAutomation,
        automation_payload(PLATE_W, PLATE_H, PLATE_T, 0.0),
    )
    .expect("zero tolerance within touching floor");
    assert_eq!(outcome.objects.len(), 1);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "one plate extrusion for the touching pair");
        assert_plate_call(&calls[0], p(0.0, 2.5e-10, 2.0), PLATE_W, PLATE_H, PLATE_T);
    }

    // ...but rejects a larger gap.
    let (mut app, mut session) = scene(Vec::new());
    let _a = beam(
        &mut app,
        &mut session,
        p(0.0, 0.0, 2.0),
        p(4.0, 0.0, 2.0),
        "Beam A",
    );
    let _b = beam(
        &mut app,
        &mut session,
        p(0.0, 1e-8, 2.0),
        p(4.0, 1e-8, 2.0),
        "Beam B",
    );
    let calls = with_modeler(&mut app);
    assert_steel_refusal(
        &mut app,
        &mut session,
        automation_payload(PLATE_W, PLATE_H, PLATE_T, 0.0),
        "steelautomation.none",
        &calls,
    );
}

#[test]
fn invalid_parameters_and_payloads_refuse_with_named_markers() {
    let (mut app, mut session, _a, _b) = crossing_beams();
    let calls = with_modeler(&mut app);
    let cases = [
        (CommandPayload::None, "steelautomation.payload"),
        (
            automation_payload(0.0, PLATE_H, PLATE_T, PLATE_TOL),
            "steelautomation.width",
        ),
        (
            automation_payload(-1.0, PLATE_H, PLATE_T, PLATE_TOL),
            "steelautomation.width",
        ),
        (
            automation_payload(1e6 + 1.0, PLATE_H, PLATE_T, PLATE_TOL),
            "steelautomation.width",
        ),
        (
            automation_payload(f64::NAN, PLATE_H, PLATE_T, PLATE_TOL),
            "steelautomation.width",
        ),
        (
            automation_payload(PLATE_W, 0.0, PLATE_T, PLATE_TOL),
            "steelautomation.height",
        ),
        (
            automation_payload(PLATE_W, f64::INFINITY, PLATE_T, PLATE_TOL),
            "steelautomation.height",
        ),
        (
            automation_payload(PLATE_W, PLATE_H, -0.1, PLATE_TOL),
            "steelautomation.thickness",
        ),
        (
            automation_payload(PLATE_W, PLATE_H, 1e6 + 0.5, PLATE_TOL),
            "steelautomation.thickness",
        ),
        (
            automation_payload(PLATE_W, PLATE_H, PLATE_T, -1e-9),
            "steelautomation.tolerance",
        ),
        (
            automation_payload(PLATE_W, PLATE_H, PLATE_T, 1e6 + 1.0),
            "steelautomation.tolerance",
        ),
        (
            automation_payload(PLATE_W, PLATE_H, PLATE_T, f64::NAN),
            "steelautomation.tolerance",
        ),
        (
            automation_payload(PLATE_W, PLATE_H, PLATE_T, f64::INFINITY),
            "steelautomation.tolerance",
        ),
    ];
    for (payload, marker) in cases {
        assert_steel_refusal(&mut app, &mut session, payload, marker, &calls);
    }
}

#[test]
fn more_than_sixty_four_pending_pairs_refuse_cap_before_any_modeler_call() {
    let (mut app, mut session) = scene(Vec::new());
    // 13 collinear beams sharing the start point (0, 0, 2): every one of the
    // 78 unordered pairs has distance 0 and is a pending connection.
    for index in 0..13 {
        beam(
            &mut app,
            &mut session,
            p(0.0, 0.0, 2.0),
            p(index as f64 + 1.0, 0.0, 2.0),
            &format!("Beam {index}"),
        );
    }
    let calls = with_modeler(&mut app);
    assert_steel_refusal(
        &mut app,
        &mut session,
        default_payload(),
        "steelautomation.cap",
        &calls,
    );
}

#[test]
fn a_carrier_without_a_modeler_refuses_and_writes_nothing() {
    let (mut app, mut session, _a, _b) = crossing_beams();
    app.set_solid_modeler(None);
    let before_entities: Vec<DbEntity> = drawing(&app).entities().cloned().collect();
    let before_bim = drawing(&app).bim_elements().clone();
    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::SteelAutomation,
        default_payload(),
    )
    .expect_err("no modeler");
    let text = format!("{error:?}");
    assert!(
        text.contains("unsupported-runtime: solid-modeler"),
        "{text}"
    );
    assert_eq!(drawing(&app).revision(), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(
        drawing(&app).entities().cloned().collect::<Vec<_>>(),
        before_entities
    );
    assert_eq!(drawing(&app).bim_elements(), &before_bim);
}

#[test]
fn non_members_and_non_bodies_are_ignored() {
    // A LINE in model space, a body whose category is not beam/brace and a
    // beam without Start/End are not candidates; only the two crossing beams
    // form the one pair.
    let (mut app, mut session) = scene(vec![line(900, p(0.0, 3.0, 2.0), p(6.0, 3.0, 2.0))]);
    let a = beam(
        &mut app,
        &mut session,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    let b = beam(
        &mut app,
        &mut session,
        p(3.0, -3.0, 2.0),
        p(3.0, 3.0, 2.0),
        "Beam B",
    );
    let wall = create_member(
        &mut app,
        &mut session,
        CommandId::Beam,
        p(3.0, 0.0, 2.0),
        p(8.0, 0.0, 2.0),
        "Not a member",
    );
    set_category(&mut app, wall, "wall");
    let incomplete = create_member(
        &mut app,
        &mut session,
        CommandId::Beam,
        p(3.0, 0.0, 2.0),
        p(3.0, 3.0, 2.0),
        "Incomplete",
    );
    strip_start_end(&mut app, incomplete);
    let calls = with_modeler(&mut app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SteelAutomation,
        default_payload(),
    )
    .expect("STEELAUTOMATION");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(
        outcome.diagnostics[0].message,
        "steelautomation: candidate pairs 1, created 1, skipped 0, total entities 6"
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "only the pair of real members extrudes");
        assert_plate_call(&calls[0], p(3.0, 0.0, 2.0), PLATE_W, PLATE_H, PLATE_T);
    }
    assert_connection_element(
        &app,
        EntityId(outcome.objects[0].0),
        "Connection 1",
        a,
        "Beam A",
        b,
        "Beam B",
        p(3.0, 0.0, 2.0),
    );
}

// ---- modeler failure --------------------------------------------------------

/// Succeeds once, then fails: the second call proves that no plate is written
/// before every modeler call has finished.
struct FailOnSecondExtrude {
    calls: Arc<Mutex<usize>>,
}

impl SolidModeler for FailOnSecondExtrude {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fail-second-extrude".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["extrude.profile".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: false,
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
        let SolidOperation::ExtrudeProfile { .. } = request.operation else {
            panic!("STEELAUTOMATION must send only ExtrudeProfile operations");
        };
        let mut calls = self.calls.lock().unwrap();
        *calls += 1;
        let outcome = if *calls == 1 {
            SolidOutcome::Success(SolidProduct::Body {
                brep: unit_box(),
                diagnostics: Vec::new(),
            })
        } else {
            SolidOutcome::Failed {
                diagnostics: Vec::new(),
            }
        };
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome,
        })
    }
}

#[test]
fn a_modeler_failure_after_the_first_plate_writes_nothing() {
    let (mut app, mut session) = scene(Vec::new());
    // Three pairwise-touching members give three pending pairs.
    beam(
        &mut app,
        &mut session,
        p(0.0, 0.0, 2.0),
        p(10.0, 0.0, 2.0),
        "Beam A",
    );
    beam(
        &mut app,
        &mut session,
        p(2.0, -5.0, 2.0),
        p(2.0, 5.0, 2.0),
        "Beam B",
    );
    create_member(
        &mut app,
        &mut session,
        CommandId::Brace,
        p(2.0, 4.0, 2.0),
        p(8.0, 0.0, 2.0),
        "Brace C",
    );
    let calls = Arc::new(Mutex::new(0usize));
    app.set_solid_modeler(Some(Arc::new(FailOnSecondExtrude {
        calls: calls.clone(),
    })));
    let before_entities: Vec<DbEntity> = drawing(&app).entities().cloned().collect();
    let before_bim = drawing(&app).bim_elements().clone();
    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::SteelAutomation,
        default_payload(),
    )
    .expect_err("the second modeler call fails");
    let text = format!("{error:?}");
    assert!(text.contains("solid.kernel_failed"), "{text}");
    assert_eq!(
        *calls.lock().unwrap(),
        2,
        "the command stops at the failure"
    );
    assert_eq!(drawing(&app).revision(), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(
        drawing(&app).entities().cloned().collect::<Vec<_>>(),
        before_entities,
        "no plate row is written when a later modeler call fails"
    );
    assert_eq!(drawing(&app).bim_elements(), &before_bim);
}
