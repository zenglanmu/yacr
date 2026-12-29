//! Round-7 BIM steel end modifiers: `SHORTEN` and `MITER`.
//!
//! The main fixtures create a real `BEAM`/`BRACE` through the shared fake
//! extrude modeler, then swap in a Boolean fake modeler that records the one
//! `Boolean { op: Subtract, left, right }` request and returns a distinct
//! marker box. The contracts pin the cutter placement/size, the plane normal,
//! the replaced body, the updated psets, one revision / one undo step and the
//! restoration on undo. Every refusal is checked for zero revision, zero
//! entity/BIM change, zero undo step and zero modeler call.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_refusal, assert_text, drawing, entity_count,
    execute, p, undo_depth, value_in,
};
use super::extrude_profile::{app_with, with_modeler};
use super::solids::{plane_face, unit_box};
use super::*;
use crate::command_payload::{MiterInput, ShortenInput};
use cad_db::{BimElement, BimPatch, DbEntity};
use cad_domain::{
    BrepCurve, BrepData, BrepShell, BrepSurface, InstancePath, ObjectId, Point3, Revision,
    SemanticGeometry, SubElementId,
};
use cad_kernel_adapter::{
    brep_bounds, BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation,
    SolidOutcome, SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

const WIDTH: f64 = 0.2;
const HEIGHT: f64 = 0.4;
/// Same margin `steel_modifiers` uses for a 0.2 x 0.4 section:
/// `max(0.05, 5% of the larger half-section)`.
const MARGIN: f64 = 0.05;

// ---- vector helpers ---------------------------------------------------------

fn add_point(a: Point3, b: Point3) -> Point3 {
    p(a.x + b.x, a.y + b.y, a.z + b.z)
}

fn sub_point(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}

fn scale_point(v: Point3, factor: f64) -> Point3 {
    p(v.x * factor, v.y * factor, v.z * factor)
}

fn dot_point(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross_point(a: Point3, b: Point3) -> Point3 {
    p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

// ---- fake Boolean modeler ---------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
struct BooleanCall {
    op: BooleanOp,
    left: BrepData,
    right: BrepData,
}

/// Records each Boolean request and answers with `result`; any non-Boolean
/// request is a test failure (the commands build their cutter directly).
struct FakeSteelModeler {
    calls: Arc<Mutex<Vec<BooleanCall>>>,
    result: BrepData,
}

impl SolidModeler for FakeSteelModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-steel-boolean".into(),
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
        let SolidOperation::Boolean { op, left, right } = request.operation else {
            panic!("SHORTEN/MITER must send exactly one Boolean operation");
        };
        self.calls.lock().unwrap().push(BooleanCall {
            op,
            left: left.clone(),
            right: right.clone(),
        });
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: self.result.clone(),
                diagnostics: Vec::new(),
            }),
        })
    }
}

fn with_boolean_modeler(app: &mut Application, result: BrepData) -> Arc<Mutex<Vec<BooleanCall>>> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeSteelModeler {
        calls: calls.clone(),
        result,
    })));
    calls
}

/// A distinct closed box `[10, 11] x [20, 21] x [30, 31]` returned by the
/// Boolean modeler, so the replaced body is visibly not the member's original
/// `unit_box` fixture.
fn result_box() -> BrepData {
    let corners = [
        p(10.0, 20.0, 30.0),
        p(11.0, 20.0, 30.0),
        p(11.0, 21.0, 30.0),
        p(10.0, 21.0, 30.0),
        p(10.0, 20.0, 31.0),
        p(11.0, 20.0, 31.0),
        p(11.0, 21.0, 31.0),
        p(10.0, 21.0, 31.0),
    ];
    let cycles: [[usize; 4]; 6] = [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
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

// ---- small helpers ----------------------------------------------------------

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

fn shorten_payload(end: &str, distance: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Shorten(ShortenInput {
        end: end.to_string(),
        distance,
    }))
}

fn miter_payload(end: &str, angle_deg: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Miter(MiterInput {
        end: end.to_string(),
        angle_deg,
    }))
}

fn assert_near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{what}: expected {expected}, got {actual}"
    );
}

fn member_brep(app: &Application, id: EntityId) -> BrepData {
    let entity = drawing(app).entity(id).expect("member row");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("member {id:?} is not a body");
    };
    body.exact_brep().expect("exact brep").clone()
}

fn member_element(app: &Application, id: EntityId) -> BimElement {
    drawing(app)
        .bim_element(id)
        .expect("member identity")
        .clone()
}

fn create_member(
    app: &mut Application,
    session: &mut SessionState,
    kind: CommandId,
    start: Point3,
    end: Point3,
    name: &str,
) -> EntityId {
    let _extrude_calls = with_modeler(app);
    let input = MemberInput {
        start,
        end,
        width: WIDTH,
        height: HEIGHT,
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

/// Create a member with the extrude fake, select it, and install the Boolean
/// fake modeler returning `result_box()`.
fn member_fixture(
    kind: CommandId,
    start: Point3,
    end: Point3,
    name: &str,
) -> (
    Application,
    SessionState,
    EntityId,
    Arc<Mutex<Vec<BooleanCall>>>,
) {
    let (mut app, mut session) = app_with(Vec::new());
    let id = create_member(&mut app, &mut session, kind, start, end, name);
    let calls = with_boolean_modeler(&mut app, result_box());
    select(&mut session, vec![ref_of(id)]);
    (app, session, id, calls)
}

/// Assert a refusal changes nothing: revision, entity rows, BIM rows, undo
/// depth, and the modeler call log.
fn assert_steel_refusal(
    app: &mut Application,
    session: &mut SessionState,
    calls: &Arc<Mutex<Vec<BooleanCall>>>,
    command: CommandId,
    payload: CommandPayload,
    marker: &str,
) {
    let before_entities: Vec<DbEntity> = drawing(app).entities().cloned().collect();
    let before_bim = drawing(app).bim_elements().clone();
    assert_refusal(app, session, command, payload, marker);
    let after_entities: Vec<DbEntity> = drawing(app).entities().cloned().collect();
    assert_eq!(
        after_entities, before_entities,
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

fn cutter_points(brep: &BrepData) -> Vec<Point3> {
    let mut points = Vec::new();
    for shell in &brep.shells {
        for face in &shell.faces {
            for loop_ in &face.loops {
                for curve in &loop_.edges {
                    if let BrepCurve::Line { start, end } = curve {
                        points.push(*start);
                        points.push(*end);
                    }
                }
            }
        }
    }
    points
}

/// Assert the cutter has one planar face with outward normal `+normal` and one
/// with `-normal`, and that the `-normal` cut face lies on the plane through
/// `point` (i.e. `normal` is the plane normal).
fn assert_miter_plane(cutter: &BrepData, point: Point3, normal: Point3) {
    let mut cut_faces = 0usize;
    let mut opposite_faces = 0usize;
    for shell in &cutter.shells {
        for face in &shell.faces {
            let BrepSurface::Plane {
                origin,
                normal: face_normal,
                ..
            } = &face.surface
            else {
                panic!("the cutter must have planar faces only");
            };
            let alignment = dot_point(*face_normal, normal);
            if (alignment - 1.0).abs() < 1e-9 {
                opposite_faces += 1;
            } else if (alignment + 1.0).abs() < 1e-9 {
                cut_faces += 1;
                assert_near(
                    dot_point(*face_normal, sub_point(*origin, point)),
                    0.0,
                    "the cut face lies on the plane through the end point",
                );
            }
        }
    }
    assert_eq!(cut_faces, 1, "one cut face with normal -n");
    assert_eq!(opposite_faces, 1, "one opposite face with normal +n");
}

/// The same "not a beam/brace member" refusal for both modifiers.
fn member_refusal_cases() -> Vec<(CommandId, CommandPayload, &'static str)> {
    vec![
        (
            CommandId::Shorten,
            shorten_payload("END", 1.0),
            "shorten.not_member",
        ),
        (
            CommandId::Miter,
            miter_payload("END", 30.0),
            "miter.not_member",
        ),
    ]
}

/// Overwrite the selected member's BIM category (refusal fixtures only).
fn set_category(app: &mut Application, id: EntityId, category: &str) {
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
    after.category = Some(category.to_string());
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

/// Drop the `Identity Data` Start/End coordinates (refusal fixture only).
fn strip_start_end(app: &mut Application, id: EntityId) {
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
    for set in &mut after.psets {
        if set.name == "Identity Data" {
            set.properties.retain(|property| {
                !matches!(
                    property.name.as_str(),
                    "StartX" | "StartY" | "StartZ" | "EndX" | "EndY" | "EndZ"
                )
            });
        }
    }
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

// ---- SHORTEN ----------------------------------------------------------------

#[test]
fn shorten_end_trims_the_end_and_updates_bim_in_one_undo() {
    let (mut app, mut session, id, calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let before_entities = entity_count(&app);
    let original_element = member_element(&app, id);
    let original_entity = drawing(&app).entity(id).expect("member row").clone();

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Shorten,
        shorten_payload("end", 1.5),
    )
    .expect("SHORTEN");
    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(
        entity_count(&app),
        before_entities,
        "the entity is replaced in place"
    );
    assert_eq!(outcome.objects, vec![ObjectId(id.0)]);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "shorten.applied");
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("Beam A") && message.contains("END") && message.contains("1.5"),
        "{message}"
    );

    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "one exact Boolean subtract");
        assert_eq!(calls[0].op, BooleanOp::Subtract);
        assert_eq!(
            calls[0].left,
            unit_box(),
            "left is the member's exact B-rep"
        );
        assert_eq!(calls[0].right.face_count(), 6, "a closed planar cutter box");
        let (min, max) = brep_bounds(&calls[0].right).expect("cutter bounds");
        assert_near(min.x, 4.5, "cutter starts at the new end plane");
        assert_near(max.x, 6.0 + MARGIN, "cutter reaches past the old end");
        assert_near(min.y, -(WIDTH / 2.0 + MARGIN), "cutter min y");
        assert_near(max.y, WIDTH / 2.0 + MARGIN, "cutter max y");
        assert_near(min.z, 2.0 - HEIGHT / 2.0 - MARGIN, "cutter min z");
        assert_near(max.z, 2.0 + HEIGHT / 2.0 + MARGIN, "cutter max z");
    }

    assert_eq!(
        member_brep(&app, id),
        result_box(),
        "the Boolean result was stored"
    );
    let entity = drawing(&app).entity(id).expect("member row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert_eq!(entity.layer, original_entity.layer);
    assert_eq!(entity.space, original_entity.space);
    assert_eq!(entity.draw_order, original_entity.draw_order);

    let element = member_element(&app, id);
    assert_native_element(&element, "beam", "Beam A");
    assert_text(&element, "Identity Data", "Category", "beam");
    assert_text(&element, "Identity Data", "Name", "Beam A");
    assert_real(&element, "Identity Data", "StartX", 0.0);
    assert_real(&element, "Identity Data", "StartY", 0.0);
    assert_real(&element, "Identity Data", "StartZ", 2.0);
    assert_real(&element, "Identity Data", "EndX", 4.5);
    assert_real(&element, "Identity Data", "EndY", 0.0);
    assert_real(&element, "Identity Data", "EndZ", 2.0);
    assert_real(&element, "Dimensions", "Length", 4.5);
    assert_real(&element, "Dimensions", "Width", WIDTH);
    assert_real(&element, "Dimensions", "Height", HEIGHT);
    assert_real(&element, "Dimensions", "Volume", 4.5 * WIDTH * HEIGHT);
    assert_real(&element, "Dimensions", "ShortenDistance", 1.5);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(
        member_brep(&app, id),
        unit_box(),
        "undo restores the original body"
    );
    assert_eq!(
        member_element(&app, id),
        original_element,
        "undo restores the BIM row"
    );
}

#[test]
fn shorten_start_moves_the_start_end_and_keeps_the_end() {
    let (mut app, mut session, id, calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    let before_undo = undo_depth(&app);
    let original_element = member_element(&app, id);

    execute(
        &mut app,
        &mut session,
        CommandId::Shorten,
        shorten_payload("START", 1.0),
    )
    .expect("SHORTEN START");
    assert_eq!(undo_depth(&app), before_undo + 1);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].left, unit_box());
        let (min, max) = brep_bounds(&calls[0].right).expect("cutter bounds");
        assert_near(min.x, -MARGIN, "cutter reaches past the old start");
        assert_near(max.x, 1.0, "cutter stops at the new start plane");
        assert_near(min.y, -(WIDTH / 2.0 + MARGIN), "cutter min y");
        assert_near(max.y, WIDTH / 2.0 + MARGIN, "cutter max y");
        assert_near(min.z, 2.0 - HEIGHT / 2.0 - MARGIN, "cutter min z");
        assert_near(max.z, 2.0 + HEIGHT / 2.0 + MARGIN, "cutter max z");
    }

    let element = member_element(&app, id);
    assert_native_element(&element, "beam", "Beam A");
    assert_real(&element, "Identity Data", "StartX", 1.0);
    assert_real(&element, "Identity Data", "StartY", 0.0);
    assert_real(&element, "Identity Data", "StartZ", 2.0);
    assert_real(&element, "Identity Data", "EndX", 6.0);
    assert_real(&element, "Identity Data", "EndY", 0.0);
    assert_real(&element, "Identity Data", "EndZ", 2.0);
    assert_real(&element, "Dimensions", "Length", 5.0);
    assert_real(&element, "Dimensions", "Volume", 5.0 * WIDTH * HEIGHT);
    assert_real(&element, "Dimensions", "ShortenDistance", 1.0);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(member_element(&app, id), original_element);
    assert_eq!(member_brep(&app, id), unit_box());
}

#[test]
fn shorten_refuses_invalid_distances_before_the_modeler_runs() {
    let (mut app, mut session, id, calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    for distance in [0.0, -0.5, f64::NAN, f64::INFINITY, 6.0, 6.5] {
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(
            &mut app,
            &mut session,
            &calls,
            CommandId::Shorten,
            shorten_payload("END", distance),
            "shorten.distance",
        );
    }
}

// ---- MITER ------------------------------------------------------------------

#[test]
fn miter_end_bevels_the_end_plane_and_updates_bim_in_one_undo() {
    let (mut app, mut session, id, calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let before_entities = entity_count(&app);
    let original_element = member_element(&app, id);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Miter,
        miter_payload("END", 45.0),
    )
    .expect("MITER");
    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(outcome.objects, vec![ObjectId(id.0)]);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "miter.applied");
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("Beam A") && message.contains("END") && message.contains("45"),
        "{message}"
    );

    let radians = 45.0f64.to_radians();
    let (sin, cos) = radians.sin_cos();
    let side = p(0.0, -1.0, 0.0);
    // n = cos(angle)*o + sin(angle)*(side x o), o = +d for END:
    // d = (1,0,0), side x d = (0,0,1) = vertical.
    let normal = p(cos, 0.0, sin);
    let tangent = p(sin, 0.0, -cos);
    let end_point = p(6.0, 0.0, 2.0);
    let depth = HEIGHT / 2.0 * sin + MARGIN;
    let half_t = HEIGHT / 2.0 / cos + MARGIN;
    let half_s = WIDTH / 2.0 + MARGIN;
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].op, BooleanOp::Subtract);
        assert_eq!(calls[0].left, unit_box());
        assert_eq!(calls[0].right.face_count(), 6);
        assert_miter_plane(&calls[0].right, end_point, normal);
        let mut max_normal = f64::NEG_INFINITY;
        for point in cutter_points(&calls[0].right) {
            let offset = sub_point(point, end_point);
            let xi = dot_point(normal, offset);
            assert!(xi >= -1e-9, "cutter stays on the removed side: {xi}");
            assert!(dot_point(side, offset).abs() <= half_s + 1e-9);
            assert!(dot_point(tangent, offset).abs() <= half_t + 1e-9);
            assert!(xi <= depth + 1e-9);
            max_normal = max_normal.max(xi);
        }
        assert_near(max_normal, depth, "cutter axial depth");
        // The +vertical end corner is cut back, the -vertical corner kept.
        assert!(
            dot_point(
                normal,
                sub_point(p(6.0, 0.0, 2.0 + HEIGHT / 2.0), end_point)
            ) > 0.0
        );
        assert!(
            dot_point(
                normal,
                sub_point(p(6.0, 0.0, 2.0 - HEIGHT / 2.0), end_point)
            ) < 0.0
        );
    }

    assert_eq!(member_brep(&app, id), result_box());
    let element = member_element(&app, id);
    assert_native_element(&element, "beam", "Beam A");
    assert_text(&element, "Identity Data", "Name", "Beam A");
    assert_real(&element, "Identity Data", "StartX", 0.0);
    assert_real(&element, "Identity Data", "EndX", 6.0);
    assert_real(&element, "Identity Data", "EndZ", 2.0);
    let total = 6.0 * WIDTH * HEIGHT;
    let removed = WIDTH * radians.tan() * (HEIGHT / 2.0) * (HEIGHT / 2.0) / 2.0;
    assert_real(&element, "Dimensions", "Length", 6.0);
    assert_real(&element, "Dimensions", "Width", WIDTH);
    assert_real(&element, "Dimensions", "Height", HEIGHT);
    assert_real(&element, "Dimensions", "Volume", total - removed);
    assert_real(&element, "Dimensions", "MiterAngle", 45.0);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(member_brep(&app, id), unit_box());
    assert_eq!(member_element(&app, id), original_element);
}

#[test]
fn miter_start_on_an_angled_brace_uses_the_opposite_outward_normal() {
    let start_point = p(0.0, 0.0, 0.0);
    let end_point = p(3.0, 0.0, 3.0);
    let (mut app, mut session, id, calls) =
        member_fixture(CommandId::Brace, start_point, end_point, "Brace 1");
    let before_undo = undo_depth(&app);
    let original_element = member_element(&app, id);

    execute(
        &mut app,
        &mut session,
        CommandId::Miter,
        miter_payload("start", 30.0),
    )
    .expect("MITER START");
    assert_eq!(undo_depth(&app), before_undo + 1);

    let length = 18.0f64.sqrt();
    let axis = p(1.0 / 2.0f64.sqrt(), 0.0, 1.0 / 2.0f64.sqrt());
    let side = p(0.0, -1.0, 0.0);
    let radians = 30.0f64.to_radians();
    let (sin, cos) = radians.sin_cos();
    // o = -axis for START; n = cos(angle)*o + sin(angle)*(side x o).
    let outward = scale_point(axis, -1.0);
    let normal = add_point(
        scale_point(outward, cos),
        scale_point(cross_point(side, outward), sin),
    );
    let tangent = cross_point(normal, side);
    let depth = HEIGHT / 2.0 * sin + MARGIN;
    let half_t = HEIGHT / 2.0 / cos + MARGIN;
    let half_s = WIDTH / 2.0 + MARGIN;
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].op, BooleanOp::Subtract);
        assert_eq!(calls[0].left, unit_box());
        assert_miter_plane(&calls[0].right, start_point, normal);
        assert_near(
            dot_point(normal, outward),
            cos,
            "the normal is angle off the outward axis",
        );
        let mut max_normal = f64::NEG_INFINITY;
        for point in cutter_points(&calls[0].right) {
            let offset = sub_point(point, start_point);
            let xi = dot_point(normal, offset);
            assert!(xi >= -1e-9, "cutter stays on the removed side: {xi}");
            assert!(dot_point(side, offset).abs() <= half_s + 1e-9);
            assert!(dot_point(tangent, offset).abs() <= half_t + 1e-9);
            assert!(xi <= depth + 1e-9);
            max_normal = max_normal.max(xi);
        }
        assert_near(max_normal, depth, "cutter axial depth");
    }

    assert_eq!(member_brep(&app, id), result_box());
    let element = member_element(&app, id);
    assert_native_element(&element, "brace", "Brace 1");
    assert_real(&element, "Identity Data", "StartX", 0.0);
    assert_real(&element, "Identity Data", "StartZ", 0.0);
    assert_real(&element, "Identity Data", "EndX", 3.0);
    assert_real(&element, "Identity Data", "EndZ", 3.0);
    let total = length * WIDTH * HEIGHT;
    let removed = WIDTH * radians.tan() * (HEIGHT / 2.0) * (HEIGHT / 2.0) / 2.0;
    assert_real(&element, "Dimensions", "Length", length);
    assert_real(&element, "Dimensions", "Volume", total - removed);
    assert_real(&element, "Dimensions", "MiterAngle", 30.0);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(member_brep(&app, id), unit_box());
    assert_eq!(member_element(&app, id), original_element);
}

#[test]
fn miter_refuses_angles_outside_the_open_range() {
    let (mut app, mut session, id, calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    for angle in [0.0, 90.0, -15.0, f64::NAN, f64::INFINITY, 180.0] {
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(
            &mut app,
            &mut session,
            &calls,
            CommandId::Miter,
            miter_payload("END", angle),
            "miter.angle",
        );
    }
}

// ---- shared refusals --------------------------------------------------------

#[test]
fn shorten_and_miter_refuse_non_members_and_non_bodies() {
    // Wrong category (wall): both modifiers require beam/brace.
    for (command, payload, marker) in member_refusal_cases() {
        let (mut app, mut session, id, calls) = member_fixture(
            CommandId::Beam,
            p(0.0, 0.0, 2.0),
            p(6.0, 0.0, 2.0),
            "Beam A",
        );
        set_category(&mut app, id, "wall");
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(&mut app, &mut session, &calls, command, payload, marker);
    }

    // A plain LINE is not a body.
    let line = ent(
        77,
        SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        0,
    );
    for (command, payload, marker) in member_refusal_cases() {
        let (mut app, mut session) = app_with(vec![line.clone()]);
        let calls = with_boolean_modeler(&mut app, result_box());
        select(&mut session, vec![ref_of(EntityId(77))]);
        assert_steel_refusal(&mut app, &mut session, &calls, command, payload, marker);
    }

    // A body without any BIM identity is not a member.
    let body = crate::app_drawing::solids::solid_body(unit_box(), None).expect("unit box");
    let plain_body = ent(78, SemanticGeometry::Body3d(Box::new(body)), 1);
    for (command, payload, marker) in member_refusal_cases() {
        let (mut app, mut session) = app_with(vec![plain_body.clone()]);
        let calls = with_boolean_modeler(&mut app, result_box());
        select(&mut session, vec![ref_of(EntityId(78))]);
        assert_steel_refusal(&mut app, &mut session, &calls, command, payload, marker);
    }
}

#[test]
fn shorten_and_miter_refuse_bad_selections_identity_and_payloads() {
    let (mut app, mut session, id, _calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    // A second distinct valid member: `SelectionSet` de-duplicates repeated
    // refs, so a two-row selection must name two different entities.
    let second = create_member(
        &mut app,
        &mut session,
        CommandId::Beam,
        p(0.0, 1.0, 2.0),
        p(6.0, 1.0, 2.0),
        "Beam B",
    );
    let calls = with_boolean_modeler(&mut app, result_box());

    // Wrong payload variants and bad end tokens.
    for (command, payload, marker) in [
        (CommandId::Shorten, CommandPayload::None, "shorten.payload"),
        (
            CommandId::Shorten,
            miter_payload("END", 30.0),
            "shorten.payload",
        ),
        (CommandId::Miter, CommandPayload::None, "miter.payload"),
        (
            CommandId::Miter,
            shorten_payload("END", 1.0),
            "miter.payload",
        ),
        (
            CommandId::Shorten,
            shorten_payload("middle", 1.0),
            "shorten.end",
        ),
        (CommandId::Miter, miter_payload("BOTH", 30.0), "miter.end"),
    ] {
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(&mut app, &mut session, &calls, command, payload, marker);
    }

    // Selection count, foreign document, sub-element and block instance.
    for (command, marker) in [
        (CommandId::Shorten, "shorten.selection"),
        (CommandId::Miter, "miter.selection"),
    ] {
        let mut refuse = |refs: Vec<SelectionRef>| {
            select(&mut session, refs);
            let payload = match command {
                CommandId::Shorten => shorten_payload("END", 1.0),
                CommandId::Miter => miter_payload("END", 30.0),
                other => panic!("unexpected refusal command {other:?}"),
            };
            assert_steel_refusal(&mut app, &mut session, &calls, command, payload, marker);
        };
        refuse(vec![]);
        refuse(vec![ref_of(id), ref_of(second)]);
        let mut foreign = ref_of(id);
        foreign.document = DocumentId(2);
        refuse(vec![foreign]);
        let mut face = ref_of(id);
        face.sub_element = Some(SubElementId {
            source_key: "brep:face:0/1".into(),
            topology_revision: Revision(0),
        });
        refuse(vec![face]);
        let mut instance = ref_of(id);
        instance.instance = InstancePath(vec![EntityId(999)]);
        refuse(vec![instance]);
    }
}

#[test]
fn shorten_and_miter_refuse_a_member_without_start_end_psets() {
    for (command, payload, marker) in [
        (
            CommandId::Shorten,
            shorten_payload("END", 1.0),
            "shorten.identity",
        ),
        (
            CommandId::Miter,
            miter_payload("END", 30.0),
            "miter.identity",
        ),
    ] {
        let (mut app, mut session, id, calls) = member_fixture(
            CommandId::Beam,
            p(0.0, 0.0, 2.0),
            p(6.0, 0.0, 2.0),
            "Beam A",
        );
        strip_start_end(&mut app, id);
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(&mut app, &mut session, &calls, command, payload, marker);
    }
}

#[test]
fn shorten_and_miter_refuse_a_carrier_without_a_modeler() {
    for (command, payload) in [
        (CommandId::Shorten, shorten_payload("END", 1.0)),
        (CommandId::Miter, miter_payload("END", 30.0)),
    ] {
        let (mut app, mut session, id, _calls) = member_fixture(
            CommandId::Beam,
            p(0.0, 0.0, 2.0),
            p(6.0, 0.0, 2.0),
            "Beam A",
        );
        app.set_solid_modeler(None);
        let before_revision = drawing(&app).revision();
        let before_entities = entity_count(&app);
        let before_undo = undo_depth(&app);
        select(&mut session, vec![ref_of(id)]);
        let error = execute(&mut app, &mut session, command, payload).expect_err("no modeler");
        assert!(
            error
                .to_string()
                .contains("unsupported-runtime: solid-modeler"),
            "{error}"
        );
        assert_eq!(drawing(&app).revision(), before_revision);
        assert_eq!(entity_count(&app), before_entities);
        assert_eq!(undo_depth(&app), before_undo);
        assert_eq!(member_brep(&app, id), unit_box());
    }
}
