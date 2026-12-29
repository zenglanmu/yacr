//! Round-10 BIM freestanding opening: `OPENINGFREE <x> <y> <z> <width> <depth>
//! <height>`.
//!
//! The fixtures build one or two box `Body3d` hosts and install a **fake**
//! recording Boolean modeler that answers every `Boolean { op: Subtract, left,
//! right }` request with a distinct marker box. The contracts pin the cut box
//! geometry (bounds/centre/dimensions), one Subtract per intersecting host,
//! in-place host geometry replacement, the single `opening` BIM element
//! (`HostIds`/centre/`FreeOpening`/dimensions/volume), the marker entity, the
//! diagnostic, one revision / one undo step and full undo/redo restoration.
//! Every refusal is checked for zero revision, zero entity/BIM change, zero
//! undo step and zero modeler call. The real kernel is not linked into
//! `cad-app`; this is a bounded fake-modeler command contract.

#![allow(unused_imports, unused_macros)]
use super::solids::plane_face;
use super::*;
use crate::command_payload::OpeningFreeInput;
use crate::tests::inquiry::app_from_builder;
use cad_db::{
    BimElement, BimEvidence, BimValue, DbEntity, DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepData, BrepShell, Completeness, DocumentId,
    EntityId, InstancePath, LayerId, Mesh, ObjectId, Point3, Precision, Registration, Revision,
    SelectionRef, SemanticGeometry, SpaceId, SubElementId,
};
use cad_kernel_adapter::{
    brep_bounds, BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation,
    SolidOutcome, SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

const HOST_A: u128 = 3101;
const HOST_B: u128 = 3102;

// ---- fixtures ---------------------------------------------------------------

fn pt(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn assert_near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{what}: expected {expected}, got {actual}"
    );
}

/// A closed outward-wound box `[min, max]` built with the shared planar-face
/// helper. Matches the hand-built cutter box face-for-face.
fn box_brep(min: Point3, max: Point3) -> BrepData {
    let corners = [
        pt(min.x, min.y, min.z),
        pt(max.x, min.y, min.z),
        pt(max.x, max.y, min.z),
        pt(min.x, max.y, min.z),
        pt(min.x, min.y, max.z),
        pt(max.x, min.y, max.z),
        pt(max.x, max.y, max.z),
        pt(min.x, max.y, max.z),
    ];
    // Outward-wound cycles: -Z, +Z, -Y, +X, +Y, -X.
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

/// A distinct result body `[10, 11] x [20, 21] x [30, 31]` returned by the
/// Boolean modeler, visibly not any host fixture box.
fn result_box() -> BrepData {
    box_brep(pt(10.0, 20.0, 30.0), pt(11.0, 21.0, 31.0))
}

fn empty_display() -> BodyDisplay {
    BodyDisplay {
        mesh: Mesh::default(),
        edges: Vec::new(),
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    }
}

fn body_from_exact(brep: BrepData) -> Body3d {
    Body3d {
        kind: BodyKind::Solid,
        exact: BodyExact::Exact(Box::new(brep)),
        display: empty_display(),
    }
}

fn host_entity(id: u128, brep: BrepData) -> DbEntity {
    let mut entity = ent(
        id,
        SemanticGeometry::Body3d(Box::new(body_from_exact(brep))),
        id as i64,
    );
    entity.object.type_key = "AcDb3dSolid".into();
    entity
}

fn unavailable_body_entity(id: u128) -> DbEntity {
    let mut entity = ent(
        id,
        SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Solid,
            exact: BodyExact::Unavailable {
                reason: "test: no exact geometry".into(),
            },
            display: empty_display(),
        })),
        id as i64,
    );
    entity.object.type_key = "AcDb3dSolid".into();
    entity
}

fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn entity_count(app: &Application) -> usize {
    drawing(app).entities().count()
}

fn opening_bim_count(app: &Application) -> usize {
    drawing(app)
        .bim_elements()
        .values()
        .filter(|element| element.category.as_deref() == Some("opening"))
        .count()
}

fn brep_of(app: &Application, id: u128) -> BrepData {
    let entity = drawing(app).entity(EntityId(id)).expect("host entity row");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("entity {id} is not a body");
    };
    body.exact_brep().expect("host has an exact B-rep").clone()
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|&id| ref_of(id)));
}

fn select_refs(session: &mut SessionState, refs: Vec<SelectionRef>) {
    session.selection = SelectionSet::from_refs(refs);
}

// ---- fake Boolean modeler ---------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
struct BooleanCall {
    op: BooleanOp,
    left: BrepData,
    right: BrepData,
}

/// Records each Boolean request and answers with `result`; a non-Boolean
/// request is a test failure because the cutter box is hand-built (no extrude
/// call is expected). `fail_on_call` is the 1-based call number that returns an
/// injected kernel failure.
struct FakeOpeningModeler {
    calls: Arc<Mutex<Vec<BooleanCall>>>,
    result: BrepData,
    fail_on_call: Option<usize>,
}

impl SolidModeler for FakeOpeningModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-openingfree-boolean".into(),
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
            panic!("OPENINGFREE must send only Boolean requests");
        };
        let call_index = {
            let mut calls = self.calls.lock().unwrap();
            calls.push(BooleanCall {
                op,
                left: left.clone(),
                right: right.clone(),
            });
            calls.len()
        };
        if self.fail_on_call == Some(call_index) {
            return Err(CadError::Unsupported(
                "test.openingfree_injected_failure: injected modeler failure".into(),
            ));
        }
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: self.result.clone(),
                diagnostics: Vec::new(),
            }),
        })
    }
}

fn install_modeler(
    app: &mut Application,
    result: BrepData,
    fail_on_call: Option<usize>,
) -> Arc<Mutex<Vec<BooleanCall>>> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeOpeningModeler {
        calls: calls.clone(),
        result,
        fail_on_call,
    })));
    calls
}

// ---- command / payload helpers ---------------------------------------------

fn opening_payload(x: f64, y: f64, z: f64, width: f64, depth: f64, height: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::OpeningFree(OpeningFreeInput {
        x,
        y,
        z,
        width,
        depth,
        height,
    }))
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::OpeningFree,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

fn refusal_text(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

fn assert_refusal(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
    marker: &str,
) {
    let (revision, entities, undo, openings) = (
        drawing(app).revision(),
        entity_count(app),
        undo_depth(app),
        opening_bim_count(app),
    );
    let error = run(app, session, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(drawing(app).revision(), revision, "refusal writes nothing");
    assert_eq!(entity_count(app), entities, "refusal writes no entity");
    assert_eq!(undo_depth(app), undo, "refusal adds no undo step");
    assert_eq!(
        opening_bim_count(app),
        openings,
        "refusal writes no opening row"
    );
}

// ---- BIM property helpers ---------------------------------------------------

fn value_in<'a>(element: &'a BimElement, set: &str, name: &str) -> &'a BimValue {
    &element
        .psets
        .iter()
        .find(|candidate| candidate.name == set)
        .unwrap_or_else(|| panic!("missing pset `{set}`"))
        .properties
        .iter()
        .find(|property| property.name == name)
        .unwrap_or_else(|| panic!("missing property `{set}.{name}`"))
        .value
}

fn assert_real(element: &BimElement, set: &str, name: &str, expected: f64) {
    let actual = match value_in(element, set, name) {
        BimValue::Real { value, .. } => *value,
        other => panic!("expected real `{set}.{name}`, got {other:?}"),
    };
    assert!(
        (actual - expected).abs() < 1e-9,
        "{set}.{name}: expected {expected}, got {actual}"
    );
}

fn assert_text(element: &BimElement, set: &str, name: &str, expected: &str) {
    match value_in(element, set, name) {
        BimValue::Text(value) => assert_eq!(value.as_str(), expected),
        other => panic!("expected text `{set}.{name}`, got {other:?}"),
    }
}

fn assert_bool(element: &BimElement, set: &str, name: &str, expected: bool) {
    match value_in(element, set, name) {
        BimValue::Bool(value) => assert_eq!(*value, expected),
        other => panic!("expected bool `{set}.{name}`, got {other:?}"),
    }
}

fn assert_native_element(element: &BimElement, category: &str, name: &str) {
    assert_eq!(element.category.as_deref(), Some(category));
    assert_eq!(element.name.as_deref(), Some(name));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
}

// ---- success contracts ------------------------------------------------------

#[test]
fn openingfree_cuts_one_host_and_inserts_one_opening_marker() {
    let host_box = box_brep(pt(0.0, 0.0, 0.0), pt(4.0, 3.0, 2.0));
    let (mut app, mut session) = app_with(vec![host_entity(HOST_A, host_box.clone())]);
    let calls = install_modeler(&mut app, result_box(), None);
    select(&mut session, &[HOST_A]);
    let before_revision = drawing(&app).revision();
    let before_entities = entity_count(&app);
    let before_undo = undo_depth(&app);

    // Cut box: centre (2, 1.5, 1), 1 x 1 x 0.8 -> [1.5, 2.5] x [1, 2] x [0.6, 1.4].
    let outcome = run(
        &mut app,
        &mut session,
        opening_payload(2.0, 1.5, 1.0, 1.0, 1.0, 0.8),
    )
    .expect("OPENINGFREE");

    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(
        entity_count(&app),
        before_entities + 1,
        "the host is replaced in place and one marker row is added"
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "one exact Boolean subtract per cut host");
        assert_eq!(calls[0].op, BooleanOp::Subtract);
        assert_eq!(
            calls[0].left, host_box,
            "left is the host's exact original B-rep"
        );
        let cutter = &calls[0].right;
        assert_eq!(cutter.shells.len(), 1);
        assert_eq!(cutter.shells[0].faces.len(), 6);
        let (min, max) = brep_bounds(cutter).expect("cutter bounds");
        assert_near(min.x, 1.5, "cutter min x");
        assert_near(min.y, 1.0, "cutter min y");
        assert_near(min.z, 0.6, "cutter min z");
        assert_near(max.x, 2.5, "cutter max x");
        assert_near(max.y, 2.0, "cutter max y");
        assert_near(max.z, 1.4, "cutter max z");
        assert_eq!(
            cutter,
            &box_brep(pt(1.5, 1.0, 0.6), pt(2.5, 2.0, 1.4)),
            "the cutter is the world-axis-aligned box centred on the payload"
        );
    }

    assert_eq!(
        brep_of(&app, HOST_A),
        result_box(),
        "the Boolean result body replaced the host geometry"
    );
    let host_entity_after = drawing(&app).entity(EntityId(HOST_A)).unwrap();
    assert_eq!(host_entity_after.object.type_key, "AcDb3dSolid");
    assert_eq!(host_entity_after.layer, LayerId(0));
    assert_eq!(host_entity_after.space, SpaceId::Model);

    assert_eq!(outcome.objects, vec![ObjectId(HOST_A), outcome.objects[1]]);
    let marker_id = outcome.objects[1].0;
    let marker = drawing(&app)
        .entity(EntityId(marker_id))
        .expect("marker row")
        .clone();
    assert_eq!(marker.object.type_key, "AcDbPolyline");
    assert_eq!(marker.layer, LayerId(0));
    assert_eq!(marker.space, SpaceId::Model);
    match &marker.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width,
        } => {
            assert_eq!(
                points,
                &vec![
                    pt(1.5, 1.0, 1.4),
                    pt(2.5, 1.0, 1.4),
                    pt(2.5, 2.0, 1.4),
                    pt(1.5, 2.0, 1.4)
                ],
                "the marker outlines the cut box's top face"
            );
            assert!(bulges.is_empty());
            assert!(*closed, "the marker is a closed boundary");
            assert_eq!(*width, 0.0, "the marker is an unfilled outline");
        }
        other => panic!("marker must be a closed Polyline, got {other:?}"),
    }

    let element = drawing(&app)
        .bim_element(EntityId(marker_id))
        .expect("opening BIM row");
    assert_native_element(element, "opening", "Opening 1");
    assert_real(element, "Dimensions", "Width", 1.0);
    assert_real(element, "Dimensions", "Depth", 1.0);
    assert_real(element, "Dimensions", "Height", 0.8);
    assert_real(element, "Dimensions", "Volume", 0.8);
    assert_text(element, "Identity Data", "Category", "opening");
    assert_text(element, "Identity Data", "Name", "Opening 1");
    assert_real(element, "Identity Data", "CenterX", 2.0);
    assert_real(element, "Identity Data", "CenterY", 1.5);
    assert_real(element, "Identity Data", "CenterZ", 1.0);
    assert_real(element, "Identity Data", "Width", 1.0);
    assert_real(element, "Identity Data", "Depth", 1.0);
    assert_real(element, "Identity Data", "Height", 0.8);
    assert_bool(element, "Identity Data", "FreeOpening", true);
    assert_text(element, "Identity Data", "HostIds", "3101");

    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "openingfree.applied");
    assert_eq!(outcome.diagnostics[0].object, Some(ObjectId(marker_id)));
    let message = &outcome.diagnostics[0].message;
    assert!(message.contains("Opening 1"), "{message}");
    assert!(message.contains("1 x 1 x 0.8"), "{message}");
    assert!(message.contains("1 host(s)"), "{message}");
    assert!(message.contains("3101"), "{message}");
    assert!(message.contains("skipped 0"), "{message}");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        brep_of(&app, HOST_A),
        host_box,
        "undo restores the original host body"
    );
    assert!(
        drawing(&app).entity(EntityId(marker_id)).is_none(),
        "undo removes the marker entity"
    );
    assert!(
        drawing(&app).bim_element(EntityId(marker_id)).is_none(),
        "undo removes the opening BIM row"
    );
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(undo_depth(&app), before_undo);

    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(brep_of(&app, HOST_A), result_box());
    let redone_element = drawing(&app)
        .bim_element(EntityId(marker_id))
        .expect("redo restores the opening BIM row");
    assert_text(redone_element, "Identity Data", "HostIds", "3101");
    assert_eq!(entity_count(&app), before_entities + 1);
    assert_eq!(undo_depth(&app), before_undo + 1);
}

#[test]
fn openingfree_cuts_only_the_intersecting_host_of_two_and_skips_the_other() {
    let host_a_box = box_brep(pt(0.0, 0.0, 0.0), pt(4.0, 3.0, 2.0));
    let host_b_box = box_brep(pt(100.0, 100.0, 100.0), pt(101.0, 101.0, 101.0));
    let (mut app, mut session) = app_with(vec![
        host_entity(HOST_A, host_a_box.clone()),
        host_entity(HOST_B, host_b_box.clone()),
    ]);
    let calls = install_modeler(&mut app, result_box(), None);
    select(&mut session, &[HOST_A, HOST_B]);
    let before_revision = drawing(&app).revision();
    let before_entities = entity_count(&app);
    let before_undo = undo_depth(&app);

    let outcome = run(
        &mut app,
        &mut session,
        opening_payload(2.0, 1.5, 1.0, 1.0, 1.0, 0.8),
    )
    .expect("OPENINGFREE");

    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(entity_count(&app), before_entities + 1);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "only the intersecting host is cut");
        assert_eq!(calls[0].left, host_a_box);
    }
    assert_eq!(brep_of(&app, HOST_A), result_box());
    assert_eq!(
        brep_of(&app, HOST_B),
        host_b_box,
        "the non-intersecting host keeps its geometry"
    );

    let marker_id = outcome.objects.last().expect("marker id").0;
    assert_eq!(
        outcome.objects,
        vec![ObjectId(HOST_A), ObjectId(marker_id)],
        "only the cut host and the marker are reported"
    );
    let element = drawing(&app)
        .bim_element(EntityId(marker_id))
        .expect("opening BIM row");
    assert_text(element, "Identity Data", "HostIds", "3101");
    let message = &outcome.diagnostics[0].message;
    assert!(message.contains("1 host(s)"), "{message}");
    assert!(message.contains("3101"), "{message}");
    assert!(message.contains("skipped 1"), "{message}");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(brep_of(&app, HOST_A), host_a_box);
    assert_eq!(brep_of(&app, HOST_B), host_b_box);
    assert!(drawing(&app).entity(EntityId(marker_id)).is_none());
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(undo_depth(&app), before_undo);
}

#[test]
fn openingfree_cuts_two_intersecting_hosts_in_one_transaction_and_one_undo() {
    let host_a_box = box_brep(pt(0.0, 0.0, 0.0), pt(2.0, 2.0, 2.0));
    let host_b_box = box_brep(pt(3.0, 0.0, 0.0), pt(5.0, 2.0, 2.0));
    let (mut app, mut session) = app_with(vec![
        host_entity(HOST_A, host_a_box.clone()),
        host_entity(HOST_B, host_b_box.clone()),
    ]);
    let calls = install_modeler(&mut app, result_box(), None);
    select(&mut session, &[HOST_A, HOST_B]);
    let before_revision = drawing(&app).revision();
    let before_entities = entity_count(&app);
    let before_undo = undo_depth(&app);

    // Cut box: centre (2.5, 1, 1), 2 x 1 x 1 -> [1.5, 3.5] x [0.5, 1.5] x [0.5, 1.5].
    let outcome = run(
        &mut app,
        &mut session,
        opening_payload(2.5, 1.0, 1.0, 2.0, 1.0, 1.0),
    )
    .expect("OPENINGFREE");

    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(
        entity_count(&app),
        before_entities + 1,
        "both hosts are replaced in place; one marker row is added"
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2, "one Subtract per intersecting host");
        assert_eq!(calls[0].op, BooleanOp::Subtract);
        assert_eq!(calls[1].op, BooleanOp::Subtract);
        assert_eq!(calls[0].left, host_a_box);
        assert_eq!(calls[1].left, host_b_box);
        let expected_cutter = box_brep(pt(1.5, 0.5, 0.5), pt(3.5, 1.5, 1.5));
        assert_eq!(calls[0].right, expected_cutter);
        assert_eq!(calls[1].right, expected_cutter);
    }
    assert_eq!(brep_of(&app, HOST_A), result_box());
    assert_eq!(brep_of(&app, HOST_B), result_box());

    let marker_id = outcome.objects.last().expect("marker id").0;
    assert_eq!(
        outcome.objects,
        vec![ObjectId(HOST_A), ObjectId(HOST_B), ObjectId(marker_id)]
    );
    let element = drawing(&app)
        .bim_element(EntityId(marker_id))
        .expect("one logical opening element");
    assert_native_element(element, "opening", "Opening 1");
    assert_text(element, "Identity Data", "HostIds", "3101,3102");
    assert_real(element, "Dimensions", "Width", 2.0);
    assert_real(element, "Dimensions", "Depth", 1.0);
    assert_real(element, "Dimensions", "Height", 1.0);
    assert_real(element, "Dimensions", "Volume", 2.0);
    assert_eq!(opening_bim_count(&app), 1);
    let message = &outcome.diagnostics[0].message;
    assert!(message.contains("2 host(s)"), "{message}");
    assert!(message.contains("3101,3102"), "{message}");
    assert!(message.contains("skipped 0"), "{message}");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        brep_of(&app, HOST_A),
        host_a_box,
        "one undo restores the first host too"
    );
    assert_eq!(brep_of(&app, HOST_B), host_b_box);
    assert!(drawing(&app).entity(EntityId(marker_id)).is_none());
    assert!(drawing(&app).bim_element(EntityId(marker_id)).is_none());
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(undo_depth(&app), before_undo);

    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(brep_of(&app, HOST_A), result_box());
    assert_eq!(brep_of(&app, HOST_B), result_box());
    assert!(drawing(&app).entity(EntityId(marker_id)).is_some());
}

// ---- refusal contracts ------------------------------------------------------

#[test]
fn openingfree_second_modeler_failure_writes_nothing() {
    let host_a_box = box_brep(pt(0.0, 0.0, 0.0), pt(2.0, 2.0, 2.0));
    let host_b_box = box_brep(pt(3.0, 0.0, 0.0), pt(5.0, 2.0, 2.0));
    let (mut app, mut session) = app_with(vec![
        host_entity(HOST_A, host_a_box.clone()),
        host_entity(HOST_B, host_b_box.clone()),
    ]);
    let calls = install_modeler(&mut app, result_box(), Some(2));
    select(&mut session, &[HOST_A, HOST_B]);
    let before_revision = drawing(&app).revision();
    let before_entities = entity_count(&app);
    let before_undo = undo_depth(&app);

    let error = run(
        &mut app,
        &mut session,
        opening_payload(2.5, 1.0, 1.0, 2.0, 1.0, 1.0),
    )
    .expect_err("the second Subtract fails");
    let text = refusal_text(error);
    assert!(text.contains("injected modeler failure"), "{text}");
    assert_eq!(
        calls.lock().unwrap().len(),
        2,
        "all modeler calls run before the candidate is built"
    );
    assert_eq!(drawing(&app).revision(), before_revision);
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(opening_bim_count(&app), 0);
    assert_eq!(
        brep_of(&app, HOST_A),
        host_a_box,
        "the first host is not partially replaced"
    );
    assert_eq!(brep_of(&app, HOST_B), host_b_box);
}

#[test]
fn openingfree_refuses_when_no_host_intersects_the_box() {
    let host_box = box_brep(pt(0.0, 0.0, 0.0), pt(1.0, 1.0, 1.0));
    let (mut app, mut session) = app_with(vec![host_entity(HOST_A, host_box)]);
    let calls = install_modeler(&mut app, result_box(), None);
    select(&mut session, &[HOST_A]);

    // Far away: completely disjoint.
    assert_refusal(
        &mut app,
        &mut session,
        opening_payload(10.0, 10.0, 10.0, 1.0, 1.0, 1.0),
        "openingfree.empty",
    );
    // Exact touch at x = 1: [1, 2] x [0, 1] x [0, 1] grazes the host face.
    assert_refusal(
        &mut app,
        &mut session,
        opening_payload(1.5, 0.5, 0.5, 1.0, 1.0, 1.0),
        "openingfree.empty",
    );
    // Contact within 1e-9 of overlap is treated as touching, not intersecting:
    // the cut box starts at 1 - 5e-10.
    assert_refusal(
        &mut app,
        &mut session,
        opening_payload(1.5 - 5e-10, 0.5, 0.5, 1.0, 1.0, 1.0),
        "openingfree.empty",
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "no modeler call is made when nothing intersects"
    );
}

#[test]
fn openingfree_refuses_bad_payload_and_box_arguments_before_the_modeler() {
    let host_box = box_brep(pt(0.0, 0.0, 0.0), pt(4.0, 3.0, 2.0));
    let (mut app, mut session) = app_with(vec![host_entity(HOST_A, host_box)]);
    let calls = install_modeler(&mut app, result_box(), None);
    select(&mut session, &[HOST_A]);

    assert_refusal(
        &mut app,
        &mut session,
        CommandPayload::None,
        "openingfree.payload",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandPayload::Architecture(ArchCommand::ReloadLatest),
        "openingfree.payload",
    );

    let cases: [(CommandPayload, &str); 22] = [
        (
            opening_payload(f64::NAN, 1.5, 1.0, 1.0, 1.0, 0.8),
            "openingfree.x",
        ),
        (
            opening_payload(f64::INFINITY, 1.5, 1.0, 1.0, 1.0, 0.8),
            "openingfree.x",
        ),
        (
            opening_payload(1_000_001.0, 1.5, 1.0, 1.0, 1.0, 0.8),
            "openingfree.x",
        ),
        (
            opening_payload(-1_000_001.0, 1.5, 1.0, 1.0, 1.0, 0.8),
            "openingfree.x",
        ),
        (
            opening_payload(2.0, f64::NAN, 1.0, 1.0, 1.0, 0.8),
            "openingfree.y",
        ),
        (
            opening_payload(2.0, f64::INFINITY, 1.0, 1.0, 1.0, 0.8),
            "openingfree.y",
        ),
        (
            opening_payload(2.0, 1_000_001.0, 1.0, 1.0, 1.0, 0.8),
            "openingfree.y",
        ),
        (
            opening_payload(2.0, 1.5, f64::NAN, 1.0, 1.0, 0.8),
            "openingfree.z",
        ),
        (
            opening_payload(2.0, 1.5, f64::NEG_INFINITY, 1.0, 1.0, 0.8),
            "openingfree.z",
        ),
        (
            opening_payload(2.0, 1.5, -1_000_001.0, 1.0, 1.0, 0.8),
            "openingfree.z",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 0.0, 1.0, 0.8),
            "openingfree.width",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, -1.0, 1.0, 0.8),
            "openingfree.width",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, f64::NAN, 1.0, 0.8),
            "openingfree.width",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, f64::INFINITY, 1.0, 0.8),
            "openingfree.width",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1_000_001.0, 1.0, 0.8),
            "openingfree.width",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1.0, 0.0, 0.8),
            "openingfree.depth",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1.0, -0.5, 0.8),
            "openingfree.depth",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1.0, f64::INFINITY, 0.8),
            "openingfree.depth",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1.0, 1_000_001.0, 0.8),
            "openingfree.depth",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1.0, 1.0, 0.0),
            "openingfree.height",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1.0, 1.0, -1.0),
            "openingfree.height",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1.0, 1.0, 1_000_001.0),
            "openingfree.height",
        ),
    ];
    for (payload, marker) in cases {
        assert_refusal(&mut app, &mut session, payload, marker);
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "argument refusals happen before any modeler call"
    );
}

#[test]
fn openingfree_refuses_bad_selection_before_the_modeler() {
    let host_box = box_brep(pt(0.0, 0.0, 0.0), pt(4.0, 3.0, 2.0));
    let (mut app, mut session) = app_with(vec![
        host_entity(HOST_A, host_box.clone()),
        ent(
            3103,
            SemanticGeometry::Line {
                start: pt(0.0, 0.0, 0.0),
                end: pt(1.0, 0.0, 0.0),
            },
            1,
        ),
        unavailable_body_entity(3104),
    ]);
    let calls = install_modeler(&mut app, result_box(), None);
    let payload = || opening_payload(2.0, 1.5, 1.0, 1.0, 1.0, 0.8);

    // Empty selection.
    select_refs(&mut session, Vec::new());
    assert_refusal(&mut app, &mut session, payload(), "openingfree.selection");

    // More than 8 rows (the count check precedes entity resolution).
    let nine: Vec<SelectionRef> = (0..9).map(|i| ref_of(HOST_A + i)).collect();
    select_refs(&mut session, nine);
    assert_refusal(&mut app, &mut session, payload(), "openingfree.selection");

    // A reference to another document.
    select_refs(
        &mut session,
        vec![SelectionRef {
            document: DocumentId(2),
            entity: EntityId(HOST_A),
            instance: InstancePath::default(),
            sub_element: None,
        }],
    );
    assert_refusal(&mut app, &mut session, payload(), "openingfree.selection");

    // A sub-element reference on the host body.
    select_refs(
        &mut session,
        vec![SelectionRef {
            document: DocumentId(1),
            entity: EntityId(HOST_A),
            instance: InstancePath::default(),
            sub_element: Some(SubElementId {
                source_key: "brep:face:0/1".into(),
                topology_revision: Revision(0),
            }),
        }],
    );
    assert_refusal(&mut app, &mut session, payload(), "openingfree.selection");

    // A block-member instance path.
    select_refs(
        &mut session,
        vec![SelectionRef {
            document: DocumentId(1),
            entity: EntityId(HOST_A),
            instance: InstancePath(vec![EntityId(999)]),
            sub_element: None,
        }],
    );
    assert_refusal(&mut app, &mut session, payload(), "openingfree.selection");

    // A non-body entity.
    select(&mut session, &[3103]);
    assert_refusal(&mut app, &mut session, payload(), "openingfree.not_body");

    // A body without an exact B-rep.
    select(&mut session, &[3104]);
    assert_refusal(&mut app, &mut session, payload(), "openingfree.not_body");

    // A missing entity.
    select(&mut session, &[3999]);
    assert_refusal(&mut app, &mut session, payload(), "openingfree.selection");

    assert!(
        calls.lock().unwrap().is_empty(),
        "selection refusals happen before any modeler call"
    );
}

#[test]
fn openingfree_without_a_modeler_refuses_by_name_and_writes_nothing() {
    let host_box = box_brep(pt(0.0, 0.0, 0.0), pt(4.0, 3.0, 2.0));
    let (mut app, mut session) = app_with(vec![host_entity(HOST_A, host_box.clone())]);
    select(&mut session, &[HOST_A]);
    let before_revision = drawing(&app).revision();
    let before_entities = entity_count(&app);
    let before_undo = undo_depth(&app);

    let error = run(
        &mut app,
        &mut session,
        opening_payload(2.0, 1.5, 1.0, 1.0, 1.0, 0.8),
    )
    .expect_err("no modeler");
    let text = refusal_text(error);
    assert!(
        text.contains("unsupported-runtime: solid-modeler"),
        "{text}"
    );
    assert_eq!(drawing(&app).revision(), before_revision);
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(opening_bim_count(&app), 0);
    assert_eq!(brep_of(&app, HOST_A), host_box);
}
