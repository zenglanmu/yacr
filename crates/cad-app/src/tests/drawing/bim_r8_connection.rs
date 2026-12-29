//! Round-8 BIM steel/structural connection contracts: `CONNECTION`,
//! `MODIFYCONNECTION` and `STRUCTURALCONNECTION`.
//!
//! Members are real `BEAM`/`BRACE` elements created through the shared fake
//! extrude modeler. Each connection command runs against a fake extrude modeler
//! that records the single `ExtrudeProfile` request (profile edges, `+Z`
//! direction, thickness) and returns a distinct marker box. The contracts pin
//! the closest-point centre, plate profile, psets, diagnostics, one revision /
//! one undo step, in-place replacement and restoration on undo. Every refusal
//! is checked for zero revision, zero entity/BIM change, zero undo step and
//! zero modeler call.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    add_ground_level, assert_native_element, assert_real, assert_refusal, assert_text, drawing,
    entity_count, execute, p, undo_depth,
};
use super::extrude_profile::{app_with, with_modeler};
use super::solids::plane_face;
use super::*;
use crate::command_payload::{ConnectionInput, ModifyConnectionInput, StructuralConnectionInput};
use cad_db::{BimElement, BimPatch, BimProperty, BimPropertySet, BimValue, DbEntity};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepShell, Completeness,
    DocumentId, InstancePath, Mesh, ObjectId, Point3, Precision, Revision, SemanticGeometry,
    SubElementId,
};
use cad_kernel_adapter::{
    ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

const WIDTH: f64 = 0.2;
const HEIGHT: f64 = 0.4;

type Calls = Arc<Mutex<Vec<PlateCall>>>;

fn ref_of(entity: EntityId) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn select(session: &mut SessionState, refs: Vec<SelectionRef>) {
    session.selection = SelectionSet::from_refs(refs);
}

fn assert_near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{what}: expected {expected}, got {actual}"
    );
}

fn real_value(value: f64) -> BimValue {
    BimValue::Real {
        value,
        ifc_type: None,
        unit: None,
    }
}

fn conn(ty: &str, w: f64, h: f64, t: f64, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Connection(ConnectionInput {
        connection_type: ty.into(), width: w, height: h, thickness: t,
        name: name.map(str::to_string),
    }))
}

fn modi(w: f64, h: f64, t: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ModifyConnection(ModifyConnectionInput {
        width: w, height: h, thickness: t,
    }))
}

fn struc(ty: &str, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::StructuralConnection(StructuralConnectionInput {
        connection_type: ty.into(),
        name: name.map(str::to_string),
    }))
}

// ---- fake plate extrusion modeler -----------------------------------------

#[derive(Debug, Clone, PartialEq)]
struct PlateCall {
    curves: usize,
    direction: Point3,
    distance: f64,
    profile: Vec<BrepCurve>,
}

struct FakePlateModeler {
    calls: Calls,
    result: BrepData,
}

impl SolidModeler for FakePlateModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-plate-extrude".into(), version: 1, priority: 1,
            entity_types: vec!["3DSOLID".into()], capabilities: vec!["extrude.profile".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: false, mass_properties: false, chamfer: false, offset_face: false,
            extrude_profile: true, revolve_profile: false, fillet: false, shell: false,
            nurbs: false,
        }
    }

    fn execute(
        &self,
        request: &SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<SolidResult> {
        let SolidOperation::ExtrudeProfile { profile, direction, distance } = request.operation
        else {
            panic!("connection commands must send exactly one ExtrudeProfile operation");
        };
        self.calls.lock().unwrap().push(PlateCall {
            curves: profile.len(), direction, distance, profile: profile.to_vec(),
        });
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: self.result.clone(), diagnostics: Vec::new(),
            }),
        })
    }
}

fn with_plate_modeler(app: &mut Application, result: BrepData) -> Calls {
    let calls: Calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakePlateModeler {
        calls: calls.clone(),
        result,
    })));
    calls
}

/// A distinct closed box with its min corner at `origin` and edge `size`.
fn box_at(origin: Point3, size: f64) -> BrepData {
    let c = |dx: f64, dy: f64, dz: f64| {
        p(origin.x + dx * size, origin.y + dy * size, origin.z + dz * size)
    };
    let corners = [
        c(0.0, 0.0, 0.0), c(1.0, 0.0, 0.0), c(1.0, 1.0, 0.0), c(0.0, 1.0, 0.0),
        c(0.0, 0.0, 1.0), c(1.0, 0.0, 1.0), c(1.0, 1.0, 1.0), c(0.0, 1.0, 1.0),
    ];
    let cycles: [[usize; 4]; 6] = [
        [0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4],
        [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7],
    ];
    let faces = cycles
        .iter()
        .enumerate()
        .map(|(id, cycle)| {
            let points: Vec<Point3> = cycle.iter().map(|&index| corners[index]).collect();
            plane_face(id as u32, &points)
        })
        .collect();
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}

fn marker_box() -> BrepData {
    box_at(p(10.0, 20.0, 30.0), 1.0)
}

fn resized_box() -> BrepData {
    box_at(p(20.0, 30.0, 40.0), 2.0)
}

// ---- fixtures ---------------------------------------------------------------

fn member(
    app: &mut Application,
    session: &mut SessionState,
    kind: CommandId,
    start: Point3,
    end: Point3,
    width: f64,
    height: f64,
    name: &str,
) -> EntityId {
    let _member_calls = with_modeler(app);
    let input = MemberInput {
        start,
        end,
        width,
        height,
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
    member(app, session, CommandId::Beam, start, end, WIDTH, HEIGHT, name)
}

/// A beam along X (`0..6`) and a brace along Y crossing it at `(3, 0, 0)`.
fn cross_fixture() -> (Application, SessionState, EntityId, EntityId) {
    let (mut app, mut session) = app_with(Vec::new());
    let a = beam(&mut app, &mut session, p(0.0, 0.0, 0.0), p(6.0, 0.0, 0.0), "Beam A");
    let b = member(
        &mut app,
        &mut session,
        CommandId::Brace,
        p(3.0, -3.0, 0.0),
        p(3.0, 3.0, 0.0),
        WIDTH,
        HEIGHT,
        "Brace B",
    );
    (app, session, a, b)
}

/// The crossing fixture plus one stored connection `Plate A`.
fn connection_fixture() -> (Application, SessionState, EntityId, EntityId, EntityId) {
    let (mut app, mut session, a, b) = cross_fixture();
    select(&mut session, vec![ref_of(a), ref_of(b)]);
    let _calls = with_plate_modeler(&mut app, marker_box());
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Connection,
        conn("bolted", 0.8, 0.6, 0.05, Some("Plate A")),
    )
    .expect("CONNECTION");
    let id = EntityId(outcome.objects[0].0);
    (app, session, id, a, b)
}

fn element_of(app: &Application, id: EntityId) -> BimElement {
    drawing(app).bim_element(id).expect("identity").clone()
}

fn brep_of(app: &Application, id: EntityId) -> BrepData {
    let entity = drawing(app).entity(id).expect("entity row");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("entity {id:?} is not a body");
    };
    body.exact_brep().expect("exact brep").clone()
}

fn assert_plate_profile(call: &PlateCall, center: Point3, width: f64, height: f64, thickness: f64) {
    assert_eq!(call.curves, 4, "a rectangular plate profile");
    assert_eq!(call.direction, p(0.0, 0.0, 1.0), "extruded along +Z");
    assert_near(call.distance, thickness, "plate thickness");
    assert_eq!(call.profile.len(), 4);
    let z = center.z - thickness * 0.5;
    let expected = [
        p(center.x - width * 0.5, center.y - height * 0.5, z),
        p(center.x + width * 0.5, center.y - height * 0.5, z),
        p(center.x + width * 0.5, center.y + height * 0.5, z),
        p(center.x - width * 0.5, center.y + height * 0.5, z),
    ];
    for (index, curve) in call.profile.iter().enumerate() {
        let BrepCurve::Line { start, end } = curve else {
            panic!("the plate profile must be four straight lines");
        };
        assert_eq!(*start, expected[index], "profile corner {index}");
        assert_eq!(*end, expected[(index + 1) % 4], "profile edge {index}");
    }
}

fn assert_center(element: &BimElement, x: f64, y: f64, z: f64) {
    assert_real(element, "Identity Data", "CenterX", x);
    assert_real(element, "Identity Data", "CenterY", y);
    assert_real(element, "Identity Data", "CenterZ", z);
}

fn assert_dims(element: &BimElement, width: f64, height: f64, thickness: f64) {
    assert_real(element, "Dimensions", "Width", width);
    assert_real(element, "Dimensions", "Height", height);
    assert_real(element, "Dimensions", "Thickness", thickness);
    assert_real(element, "Dimensions", "Volume", width * height * thickness);
}

fn assert_members(
    element: &BimElement,
    a: EntityId,
    b: EntityId,
    a_name: &str,
    b_name: &str,
) {
    assert_text(element, "Identity Data", "MemberAId", &a.0.to_string());
    assert_text(element, "Identity Data", "MemberAName", a_name);
    assert_text(element, "Identity Data", "MemberBId", &b.0.to_string());
    assert_text(element, "Identity Data", "MemberBName", b_name);
}

/// A refusal changes nothing: revision, entity/BIM rows, undo depth and the
/// modeler call log all stay identical.
macro_rules! refuse {
    ($app:ident, $session:ident, $calls:ident, $command:expr, $payload:expr, $marker:expr) => {
        {
            let before_entities: Vec<DbEntity> = drawing(&$app).entities().cloned().collect();
            let before_bim = drawing(&$app).bim_elements().clone();
            let before_calls = $calls.lock().unwrap().len();
            assert_refusal(&mut $app, &mut $session, $command, $payload, $marker);
            assert_eq!(
                drawing(&$app).entities().cloned().collect::<Vec<_>>(),
                before_entities,
                "refusal leaves entity rows"
            );
            assert_eq!(drawing(&$app).bim_elements(), &before_bim, "refusal leaves BIM rows");
            assert_eq!(
                $calls.lock().unwrap().len(),
                before_calls,
                "a refused command never calls the modeler"
            );
        }
    };
}

fn drawing_mut(app: &mut Application) -> &mut cad_db::DrawingDatabase {
    Arc::make_mut(
        &mut app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .expect("document")
            .drawing,
    )
}

fn patch_element(app: &mut Application, id: EntityId, edit: impl FnOnce(&mut BimElement)) {
    let drawing = drawing_mut(app);
    let before = drawing.bim_element(id).expect("element").clone();
    let mut after = before.clone();
    edit(&mut after);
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

fn strip_properties(app: &mut Application, id: EntityId, set_name: &str, names: &[&str]) {
    let names: Vec<String> = names.iter().map(|name| (*name).to_string()).collect();
    patch_element(app, id, |element| {
        for set in &mut element.psets {
            if set.name == set_name {
                set.properties
                    .retain(|property| !names.contains(&property.name));
            }
        }
    });
}

fn set_reals(app: &mut Application, id: EntityId, set_name: &str, values: &[(&str, f64)]) {
    let updates: Vec<(String, f64)> =
        values.iter().map(|(name, value)| ((*name).to_string(), *value)).collect();
    patch_element(app, id, |element| {
        for set in &mut element.psets {
            if set.name != set_name {
                continue;
            }
            for property in &mut set.properties {
                if let Some((_, value)) =
                    updates.iter().find(|(name, _)| *name == property.name)
                {
                    property.value = real_value(*value);
                }
            }
        }
    });
}

fn strip_bim(app: &mut Application, id: EntityId) {
    let drawing = drawing_mut(app);
    let before = drawing.bim_element(id).expect("element").clone();
    drawing
        .apply_bim_patches(
            "fixture",
            crate::app_drawing::next_transaction_id(),
            &[BimPatch {
                id,
                before: Some(before),
                after: None,
            }],
        )
        .expect("fixture bim removal");
}

/// Replace the body with an exact-less `Unknown` body (`Unknown` is the honest
/// class for missing exact geometry, and `cad-db` accepts it on a new write).
fn set_body_without_exact(app: &mut Application, id: EntityId) {
    let drawing = drawing_mut(app);
    let before = drawing.entity(id).expect("entity").clone();
    let mut after = before.clone();
    after.geometry = SemanticGeometry::Body3d(Box::new(Body3d {
        kind: BodyKind::Unknown,
        exact: BodyExact::Unavailable { reason: "fixture body without exact geometry".into() },
        display: BodyDisplay {
            mesh: Mesh::default(), edges: Vec::new(), tolerance: None,
            precision: Precision::Analytic, completeness: Completeness::Complete,
        },
    }));
    drawing
        .apply_entity_changes_with_bim(
            "fixture",
            crate::app_drawing::next_transaction_id(),
            vec![(id, Some(after))],
            &[],
        )
        .expect("fixture body patch");
}

fn assert_member_refusal(
    command: CommandId,
    payload: CommandPayload,
    edit: impl FnOnce(&mut Application, EntityId),
    marker: &str,
) {
    let (mut app, mut session, a, b) = cross_fixture();
    edit(&mut app, a);
    select(&mut session, vec![ref_of(a), ref_of(b)]);
    let calls = with_plate_modeler(&mut app, marker_box());
    refuse!(app, session, calls, command, payload, marker);
}

fn assert_modify_refusal(edit: impl FnOnce(&mut Application, EntityId), marker: &str) {
    let (mut app, mut session, id, _, _) = connection_fixture();
    edit(&mut app, id);
    select(&mut session, vec![ref_of(id)]);
    let calls = with_plate_modeler(&mut app, marker_box());
    refuse!(
        app,
        session,
        calls,
        CommandId::ModifyConnection,
        modi(1.0, 1.0, 0.1),
        marker
    );
}

// ---- CONNECTION -------------------------------------------------------------

#[test]
fn connection_between_perpendicular_members_creates_plate_in_one_undo() {
    let (mut app, mut session, a, b) = cross_fixture();
    select(&mut session, vec![ref_of(a), ref_of(b)]);
    let calls = with_plate_modeler(&mut app, marker_box());
    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let before_entities = entity_count(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Connection,
        conn("bolted", 0.8, 0.6, 0.05, None),
    )
    .expect("CONNECTION");

    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(entity_count(&app), before_entities + 1);
    assert_eq!(outcome.objects.len(), 1);
    let created = EntityId(outcome.objects[0].0);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "connection.created");
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("Connection 1")
            && message.contains("bolted")
            && message.contains("0.8")
            && message.contains("0.6")
            && message.contains("0.05")
            && message.contains("(3, 0, 0)")
            && message.contains("Beam A")
            && message.contains("Brace B"),
        "{message}"
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "one exact extrusion");
        assert_plate_profile(&calls[0], p(3.0, 0.0, 0.0), 0.8, 0.6, 0.05);
    }
    let entity = drawing(&app).entity(created).expect("connection row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert_eq!(brep_of(&app, created), marker_box());

    let element = element_of(&app, created);
    assert_native_element(&element, "structural_connection", "Connection 1");
    assert_text(&element, "Identity Data", "Category", "structural_connection");
    assert_text(&element, "Identity Data", "Name", "Connection 1");
    assert_text(&element, "Identity Data", "ConnectionType", "bolted");
    assert_members(&element, a, b, "Beam A", "Brace B");
    assert_center(&element, 3.0, 0.0, 0.0);
    assert_dims(&element, 0.8, 0.6, 0.05);

    execute(&mut app, &mut session, CommandId::Undo, CommandPayload::None).expect("undo");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(entity_count(&app), before_entities, "undo removes the row");
    assert!(drawing(&app).entity(created).is_none());
    assert!(drawing(&app).bim_element(created).is_none());
}

#[test]
fn connection_closest_points_cover_crossing_skew_parallel_and_collinear_axes() {
    let cases = [
        // Crossing at (2, 0, 0).
        (p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), p(2.0, -2.0, 0.0), p(2.0, 2.0, 0.0), p(2.0, 0.0, 0.0)),
        // Skew: closest pair (2, 0, 0) and (2, 0, 2), centre (2, 0, 1).
        (p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), p(2.0, -2.0, 2.0), p(2.0, 2.0, 2.0), p(2.0, 0.0, 1.0)),
        // Parallel offset overlapping spans: overlap midpoint (3, 1, 0).
        (p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), p(2.0, 2.0, 0.0), p(6.0, 2.0, 0.0), p(3.0, 1.0, 0.0)),
        // Collinear overlapping: overlap midpoint (3, 0, 0).
        (p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), p(2.0, 0.0, 0.0), p(6.0, 0.0, 0.0), p(3.0, 0.0, 0.0)),
        // Parallel disjoint: nearest endpoints (2, 0, 0) and (5, 2, 0).
        (p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), p(5.0, 2.0, 0.0), p(7.0, 2.0, 0.0), p(3.5, 1.0, 0.0)),
    ];
    for (a0, a1, b0, b1, center) in cases {
        let (mut app, mut session) = app_with(Vec::new());
        let a = beam(&mut app, &mut session, a0, a1, "A");
        let b = beam(&mut app, &mut session, b0, b1, "B");
        select(&mut session, vec![ref_of(a), ref_of(b)]);
        let calls = with_plate_modeler(&mut app, marker_box());
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::Connection,
            conn("welded", 0.5, 0.5, 0.1, None),
        )
        .expect("CONNECTION");
        let created = EntityId(outcome.objects[0].0);
        assert_center(&element_of(&app, created), center.x, center.y, center.z);
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_plate_profile(&calls[0], center, 0.5, 0.5, 0.1);
    }
}

// ---- STRUCTURALCONNECTION ---------------------------------------------------

#[test]
fn structural_connection_derives_default_plate_and_accepts_brace() {
    let (mut app, mut session) = app_with(Vec::new());
    add_ground_level(&mut app, &mut session);
    let a = beam(&mut app, &mut session, p(0.0, 0.0, 0.0), p(6.0, 0.0, 0.0), "Beam A");
    let b = member(
        &mut app,
        &mut session,
        CommandId::Brace,
        p(3.0, -3.0, 0.0),
        p(3.0, 3.0, 0.0),
        0.3,
        0.25,
        "Brace B",
    );
    select(&mut session, vec![ref_of(a), ref_of(b)]);
    let calls = with_plate_modeler(&mut app, marker_box());
    let before_entities = entity_count(&app);
    let before_undo = undo_depth(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::StructuralConnection,
        struc("  welded  ", Some("  Splice  ")),
    )
    .expect("STRUCTURALCONNECTION");

    assert_eq!(entity_count(&app), before_entities + 1);
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "structuralconnection.created");
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("Splice")
            && message.contains("welded")
            && message.contains("0.6")
            && message.contains("0.8")
            && message.contains("0.05")
            && message.contains("(3, 0, 0)")
            && message.contains("Beam A")
            && message.contains("Brace B"),
        "{message}"
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        // width = 2·max(0.2, 0.3), height = 2·max(0.4, 0.25), thickness = 0.05.
        assert_plate_profile(&calls[0], p(3.0, 0.0, 0.0), 0.6, 0.8, 0.05);
    }
    let created = EntityId(outcome.objects[0].0);
    let element = element_of(&app, created);
    assert_native_element(&element, "structural_connection", "Splice");
    assert_text(&element, "Identity Data", "Category", "structural_connection");
    assert_text(&element, "Identity Data", "Name", "Splice");
    assert_text(&element, "Identity Data", "ConnectionType", "welded");
    assert_members(&element, a, b, "Beam A", "Brace B");
    assert_center(&element, 3.0, 0.0, 0.0);
    assert_dims(&element, 0.6, 0.8, 0.05);
    assert_text(&element, "Level", "Name", "Ground");

    select(&mut session, vec![ref_of(a), ref_of(b)]);
    let _calls = with_plate_modeler(&mut app, marker_box());
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::StructuralConnection,
        struc("welded", None),
    )
    .expect("auto name");
    let second = EntityId(outcome.objects[0].0);
    assert_native_element(&element_of(&app, second), "structural_connection", "Connection 2");
}

// ---- MODIFYCONNECTION -------------------------------------------------------

#[test]
fn modify_connection_resizes_in_place_and_preserves_identity_psets_and_undo() {
    let (mut app, mut session) = app_with(Vec::new());
    add_ground_level(&mut app, &mut session);
    let a = beam(&mut app, &mut session, p(0.0, 0.0, 0.0), p(6.0, 0.0, 0.0), "Beam A");
    let b = member(
        &mut app,
        &mut session,
        CommandId::Brace,
        p(3.0, -3.0, 0.0),
        p(3.0, 3.0, 0.0),
        WIDTH,
        HEIGHT,
        "Brace B",
    );
    select(&mut session, vec![ref_of(a), ref_of(b)]);
    let _calls = with_plate_modeler(&mut app, marker_box());
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Connection,
        conn("bolted", 0.8, 0.6, 0.05, Some("Plate A")),
    )
    .expect("CONNECTION");
    let id = EntityId(outcome.objects[0].0);

    // Extra pset/property fixtures that MODIFYCONNECTION must keep.
    patch_element(&mut app, id, |element| {
        element.psets.push(BimPropertySet {
            name: "Custom".into(),
            properties: vec![BimProperty {
                name: "Note".into(),
                value: BimValue::Text("keep".into()),
            }],
        });
        for set in &mut element.psets {
            if set.name == "Dimensions" {
                set.properties.push(BimProperty {
                    name: "Extra".into(),
                    value: real_value(1.25),
                });
            }
        }
    });
    let original_entity = drawing(&app).entity(id).expect("connection row").clone();
    let original_element = element_of(&app, id);
    let original_body = brep_of(&app, id);

    select(&mut session, vec![ref_of(id)]);
    let calls = with_plate_modeler(&mut app, resized_box());
    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let before_entities = entity_count(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::ModifyConnection,
        modi(1.2, 0.9, 0.08),
    )
    .expect("MODIFYCONNECTION");

    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(outcome.objects, vec![ObjectId(id.0)]);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "modifyconnection.applied");
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("Plate A")
            && message.contains("1.2")
            && message.contains("0.9")
            && message.contains("0.08")
            && message.contains("(3, 0, 0)"),
        "{message}"
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_plate_profile(&calls[0], p(3.0, 0.0, 0.0), 1.2, 0.9, 0.08);
    }
    let entity = drawing(&app).entity(id).expect("connection row").clone();
    assert_eq!(entity.object.type_key, original_entity.object.type_key);
    assert_eq!(entity.layer, original_entity.layer);
    assert_eq!(entity.space, original_entity.space);
    assert_eq!(entity.draw_order, original_entity.draw_order);
    assert_eq!(brep_of(&app, id), resized_box(), "geometry replaced");
    assert_ne!(brep_of(&app, id), original_body);

    let element = element_of(&app, id);
    assert_native_element(&element, "structural_connection", "Plate A");
    assert_text(&element, "Identity Data", "Category", "structural_connection");
    assert_text(&element, "Identity Data", "Name", "Plate A");
    assert_text(&element, "Identity Data", "ConnectionType", "bolted");
    assert_members(&element, a, b, "Beam A", "Brace B");
    assert_center(&element, 3.0, 0.0, 0.0);
    assert_dims(&element, 1.2, 0.9, 0.08);
    assert_real(&element, "Dimensions", "Extra", 1.25);
    assert_text(&element, "Custom", "Note", "keep");
    assert_text(&element, "Level", "Name", "Ground");

    execute(&mut app, &mut session, CommandId::Undo, CommandPayload::None).expect("undo");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(brep_of(&app, id), original_body, "undo restores the body");
    assert_eq!(element_of(&app, id), original_element, "undo restores BIM");
}

// ---- refusals ---------------------------------------------------------------

#[test]
fn connection_refuses_bad_payload_type_name_dimensions_and_selection() {
    let (mut app, mut session, a, b) = cross_fixture();
    select(&mut session, vec![ref_of(a), ref_of(b)]);
    let calls = with_plate_modeler(&mut app, marker_box());
    let long_type = "t".repeat(33);
    let long_name = "n".repeat(65);
    let bad = [
        (CommandPayload::None, "connection.payload"),
        (conn("   ", 0.8, 0.6, 0.05, None), "connection.type"),
        (conn("a\nb", 0.8, 0.6, 0.05, None), "connection.type"),
        (conn(&long_type, 0.8, 0.6, 0.05, None), "connection.type"),
        (conn("bolted", 0.0, 0.6, 0.05, None), "connection.geometry"),
        (conn("bolted", 0.8, -1.0, 0.05, None), "connection.geometry"),
        (conn("bolted", 0.8, 0.6, 0.0, None), "connection.geometry"),
        (conn("bolted", f64::NAN, 0.6, 0.05, None), "connection.geometry"),
        (conn("bolted", 1_000_001.0, 0.6, 0.05, None), "connection.geometry"),
        (conn("bolted", 0.8, 0.6, 0.05, Some("   ")), "connection.name"),
        (conn("bolted", 0.8, 0.6, 0.05, Some("a\u{7}b")), "connection.name"),
        (conn("bolted", 0.8, 0.6, 0.05, Some(&long_name)), "connection.name"),
    ];
    let command = CommandId::Connection;
    for (payload, marker) in bad {
        refuse!(app, session, calls, command, payload, marker);
    }

    let valid = || conn("bolted", 0.8, 0.6, 0.05, None);
    select(&mut session, vec![]);
    refuse!(app, session, calls, command, valid(), "connection.selection");
    select(&mut session, vec![ref_of(a)]);
    refuse!(app, session, calls, command, valid(), "connection.selection");
    select(&mut session, vec![ref_of(a), ref_of(a)]);
    refuse!(app, session, calls, command, valid(), "connection.selection");
    let mut foreign = ref_of(b);
    foreign.document = DocumentId(2);
    select(&mut session, vec![ref_of(a), foreign]);
    refuse!(app, session, calls, command, valid(), "connection.foreign");
    let mut sub = ref_of(a);
    sub.sub_element = Some(SubElementId {
        source_key: "brep:face:0/1".into(),
        topology_revision: Revision(0),
    });
    select(&mut session, vec![sub, ref_of(b)]);
    refuse!(app, session, calls, command, valid(), "connection.selection");
    let mut instance = ref_of(a);
    instance.instance = InstancePath(vec![EntityId(999)]);
    select(&mut session, vec![instance, ref_of(b)]);
    refuse!(app, session, calls, command, valid(), "connection.selection");
}

#[test]
fn connection_refuses_non_members_and_bad_member_identity_or_exact_body() {
    let line = ent(900, SemanticGeometry::Line { start: p(0.0, 0.0, 0.0), end: p(1.0, 0.0, 0.0) }, 0);
    let (mut app, mut session) = app_with(vec![line]);
    let b = beam(&mut app, &mut session, p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), "B");
    select(&mut session, vec![ref_of(EntityId(900)), ref_of(b)]);
    let calls = with_plate_modeler(&mut app, marker_box());
    let command = CommandId::Connection;
    refuse!(app, session, calls, command, conn("bolted", 0.8, 0.6, 0.05, None), "connection.not_member");

    let payload = || conn("bolted", 0.8, 0.6, 0.05, None);
    assert_member_refusal(command, payload(), |app, id| patch_element(app, id, |element| {
        element.category = Some("column".into())
    }), "connection.not_member");
    assert_member_refusal(command, payload(), |app, id| strip_bim(app, id), "connection.not_member");
    assert_member_refusal(command, payload(), |app, id| strip_properties(app, id, "Identity Data",
        &["StartX", "StartY", "StartZ", "EndX", "EndY", "EndZ"]), "connection.identity");
    assert_member_refusal(command, payload(), |app, id| {
        strip_properties(app, id, "Dimensions", &["Width", "Height"])
    }, "connection.identity");
    assert_member_refusal(command, payload(), |app, id| set_reals(app, id, "Identity Data",
        &[("EndX", 0.0), ("EndY", 0.0), ("EndZ", 0.0)]), "connection.identity");
    assert_member_refusal(command, payload(), |app, id| set_body_without_exact(app, id), "connection.geometry");
}

#[test]
fn structural_connection_refuses_payload_type_name_selection_and_members() {
    let (mut app, mut session, a, b) = cross_fixture();
    select(&mut session, vec![ref_of(a), ref_of(b)]);
    let calls = with_plate_modeler(&mut app, marker_box());
    let command = CommandId::StructuralConnection;
    let valid = || struc("welded", None);
    let long_type = "t".repeat(33);
    refuse!(app, session, calls, command, CommandPayload::None, "structuralconnection.payload");
    refuse!(app, session, calls, command, struc("  ", None), "structuralconnection.type");
    refuse!(app, session, calls, command, struc(&long_type, None), "structuralconnection.type");
    refuse!(app, session, calls, command, struc("welded", Some("   ")), "structuralconnection.name");
    refuse!(app, session, calls, command, struc("welded", Some("a\u{7}b")), "structuralconnection.name");
    select(&mut session, vec![]);
    refuse!(app, session, calls, command, valid(), "structuralconnection.selection");
    let mut foreign = ref_of(b);
    foreign.document = DocumentId(2);
    select(&mut session, vec![ref_of(a), foreign]);
    refuse!(app, session, calls, command, valid(), "structuralconnection.foreign");

    assert_member_refusal(command, valid(), |app, id| patch_element(app, id, |element| {
        element.category = Some("column".into())
    }), "structuralconnection.not_member");
    assert_member_refusal(command, valid(), |app, id| {
        strip_properties(app, id, "Identity Data", &["EndX"])
    }, "structuralconnection.identity");
    assert_member_refusal(command, valid(), |app, id| set_body_without_exact(app, id), "structuralconnection.geometry");

    // Derived default width above the 1e6 extent bound is `geometry`.
    let (mut wide_app, mut wide_session) = app_with(Vec::new());
    let wide_a = member(
        &mut wide_app, &mut wide_session, CommandId::Beam,
        p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), 600_000.0, 1.0, "Wide A",
    );
    let wide_b = beam(&mut wide_app, &mut wide_session, p(0.0, 1.0, 0.0), p(1.0, 1.0, 0.0), "Wide B");
    select(&mut wide_session, vec![ref_of(wide_a), ref_of(wide_b)]);
    let wide_calls = with_plate_modeler(&mut wide_app, marker_box());
    refuse!(wide_app, wide_session, wide_calls, command, valid(), "structuralconnection.geometry");
}

#[test]
fn modify_connection_refuses_bad_selection_category_identity_geometry_and_payload() {
    let (mut app, mut session, id, a, _b) = connection_fixture();
    select(&mut session, vec![ref_of(id)]);
    let calls = with_plate_modeler(&mut app, marker_box());
    let command = CommandId::ModifyConnection;
    let valid = || modi(1.0, 1.0, 0.1);
    refuse!(app, session, calls, command, CommandPayload::None, "modifyconnection.payload");
    refuse!(app, session, calls, command, modi(0.0, 0.6, 0.05), "modifyconnection.geometry");
    refuse!(app, session, calls, command, modi(0.8, f64::NAN, 0.05), "modifyconnection.geometry");
    refuse!(app, session, calls, command, modi(0.8, 0.6, 1_000_001.0), "modifyconnection.geometry");
    select(&mut session, vec![]);
    refuse!(app, session, calls, command, valid(), "modifyconnection.selection");
    select(&mut session, vec![ref_of(id), ref_of(a)]);
    refuse!(app, session, calls, command, valid(), "modifyconnection.selection");
    let mut foreign = ref_of(id);
    foreign.document = DocumentId(2);
    select(&mut session, vec![foreign]);
    refuse!(app, session, calls, command, valid(), "modifyconnection.foreign");
    let mut sub = ref_of(id);
    sub.sub_element = Some(SubElementId { source_key: "brep:face:0/1".into(), topology_revision: Revision(0) });
    select(&mut session, vec![sub]);
    refuse!(app, session, calls, command, valid(), "modifyconnection.selection");
    let mut instance = ref_of(id);
    instance.instance = InstancePath(vec![EntityId(999)]);
    select(&mut session, vec![instance]);
    refuse!(app, session, calls, command, valid(), "modifyconnection.selection");
    select(&mut session, vec![ref_of(a)]);
    refuse!(app, session, calls, command, valid(), "modifyconnection.not_connection");

    let line = ent(901, SemanticGeometry::Line { start: p(0.0, 0.0, 0.0), end: p(1.0, 0.0, 0.0) }, 0);
    let (mut line_app, mut line_session) = app_with(vec![line]);
    select(&mut line_session, vec![ref_of(EntityId(901))]);
    let line_calls = with_plate_modeler(&mut line_app, marker_box());
    refuse!(line_app, line_session, line_calls, command, valid(), "modifyconnection.not_connection");

    assert_modify_refusal(|app, id| patch_element(app, id, |element| {
        element.category = Some("beam".into())
    }), "modifyconnection.not_connection");
    assert_modify_refusal(|app, id| {
        strip_properties(app, id, "Identity Data", &["CenterX"])
    }, "modifyconnection.identity");
    assert_modify_refusal(|app, id| {
        set_reals(app, id, "Identity Data", &[("CenterY", f64::NAN)])
    }, "modifyconnection.identity");
    assert_modify_refusal(|app, id| set_body_without_exact(app, id), "modifyconnection.geometry");
}

#[test]
fn connection_commands_refuse_a_carrier_without_a_modeler() {
    let (mut app, mut session, a, b) = cross_fixture();
    select(&mut session, vec![ref_of(a), ref_of(b)]);
    app.set_solid_modeler(None);
    let before_revision = drawing(&app).revision();
    let before_entities = entity_count(&app);
    let before_undo = undo_depth(&app);
    for (command, payload) in [
        (CommandId::Connection, conn("bolted", 0.8, 0.6, 0.05, None)),
        (CommandId::StructuralConnection, struc("welded", None)),
    ] {
        let error = execute(&mut app, &mut session, command, payload).expect_err("no modeler");
        assert!(
            error.to_string().contains("unsupported-runtime: solid-modeler"),
            "{error}"
        );
        assert_eq!(drawing(&app).revision(), before_revision);
        assert_eq!(entity_count(&app), before_entities);
        assert_eq!(undo_depth(&app), before_undo);
    }

    let (mut app, mut session, id, _, _) = connection_fixture();
    select(&mut session, vec![ref_of(id)]);
    app.set_solid_modeler(None);
    let before_revision = drawing(&app).revision();
    let before_entities = entity_count(&app);
    let before_undo = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ModifyConnection,
        modi(1.0, 1.0, 0.1),
    )
    .expect_err("no modeler");
    assert!(
        error.to_string().contains("unsupported-runtime: solid-modeler"),
        "{error}"
    );
    assert_eq!(drawing(&app).revision(), before_revision);
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(brep_of(&app, id), marker_box());
}
