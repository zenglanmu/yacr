//! Fixtures and helpers for the round-8 steel/structural connection
//! contracts (`CONNECTION`, `MODIFYCONNECTION`, `STRUCTURALCONNECTION`).

#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const WIDTH: f64 = 0.2;
pub(crate) const HEIGHT: f64 = 0.4;

pub(crate) type Calls = Arc<Mutex<Vec<PlateCall>>>;

pub(crate) fn ref_of(entity: EntityId) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }
}

pub(crate) fn select(session: &mut SessionState, refs: Vec<SelectionRef>) {
    session.selection = SelectionSet::from_refs(refs);
}

pub(crate) fn assert_near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{what}: expected {expected}, got {actual}"
    );
}

pub(crate) fn real_value(value: f64) -> BimValue {
    BimValue::Real {
        value,
        ifc_type: None,
        unit: None,
    }
}

pub(crate) fn conn(ty: &str, w: f64, h: f64, t: f64, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Connection(ConnectionInput {
        connection_type: ty.into(),
        width: w,
        height: h,
        thickness: t,
        name: name.map(str::to_string),
    }))
}

pub(crate) fn modi(w: f64, h: f64, t: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ModifyConnection(ModifyConnectionInput {
        width: w,
        height: h,
        thickness: t,
    }))
}

pub(crate) fn struc(ty: &str, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::StructuralConnection(
        StructuralConnectionInput {
            connection_type: ty.into(),
            name: name.map(str::to_string),
        },
    ))
}

// ---- fake plate extrusion modeler -----------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PlateCall {
    curves: usize,
    direction: Point3,
    distance: f64,
    profile: Vec<BrepCurve>,
}

pub(crate) struct FakePlateModeler {
    calls: Calls,
    result: BrepData,
}

impl SolidModeler for FakePlateModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-plate-extrude".into(),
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
        let SolidOperation::ExtrudeProfile {
            profile,
            direction,
            distance,
        } = request.operation
        else {
            panic!("connection commands must send exactly one ExtrudeProfile operation");
        };
        self.calls.lock().unwrap().push(PlateCall {
            curves: profile.len(),
            direction,
            distance,
            profile: profile.to_vec(),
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

pub(crate) fn with_plate_modeler(app: &mut Application, result: BrepData) -> Calls {
    let calls: Calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakePlateModeler {
        calls: calls.clone(),
        result,
    })));
    calls
}

/// A distinct closed box with its min corner at `origin` and edge `size`.
pub(crate) fn box_at(origin: Point3, size: f64) -> BrepData {
    let c = |dx: f64, dy: f64, dz: f64| {
        p(
            origin.x + dx * size,
            origin.y + dy * size,
            origin.z + dz * size,
        )
    };
    let corners = [
        c(0.0, 0.0, 0.0),
        c(1.0, 0.0, 0.0),
        c(1.0, 1.0, 0.0),
        c(0.0, 1.0, 0.0),
        c(0.0, 0.0, 1.0),
        c(1.0, 0.0, 1.0),
        c(1.0, 1.0, 1.0),
        c(0.0, 1.0, 1.0),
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

pub(crate) fn marker_box() -> BrepData {
    box_at(p(10.0, 20.0, 30.0), 1.0)
}

pub(crate) fn resized_box() -> BrepData {
    box_at(p(20.0, 30.0, 40.0), 2.0)
}

// ---- fixtures ---------------------------------------------------------------

pub(crate) fn member(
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

pub(crate) fn beam(
    app: &mut Application,
    session: &mut SessionState,
    start: Point3,
    end: Point3,
    name: &str,
) -> EntityId {
    member(
        app,
        session,
        CommandId::Beam,
        start,
        end,
        WIDTH,
        HEIGHT,
        name,
    )
}

/// A beam along X (`0..6`) and a brace along Y crossing it at `(3, 0, 0)`.
pub(crate) fn cross_fixture() -> (Application, SessionState, EntityId, EntityId) {
    let (mut app, mut session) = app_with(Vec::new());
    let a = beam(
        &mut app,
        &mut session,
        p(0.0, 0.0, 0.0),
        p(6.0, 0.0, 0.0),
        "Beam A",
    );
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
pub(crate) fn connection_fixture() -> (Application, SessionState, EntityId, EntityId, EntityId) {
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

pub(crate) fn element_of(app: &Application, id: EntityId) -> BimElement {
    drawing(app).bim_element(id).expect("identity").clone()
}

pub(crate) fn brep_of(app: &Application, id: EntityId) -> BrepData {
    let entity = drawing(app).entity(id).expect("entity row");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("entity {id:?} is not a body");
    };
    body.exact_brep().expect("exact brep").clone()
}

pub(crate) fn assert_plate_profile(
    call: &PlateCall,
    center: Point3,
    width: f64,
    height: f64,
    thickness: f64,
) {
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

pub(crate) fn assert_center(element: &BimElement, x: f64, y: f64, z: f64) {
    assert_real(element, "Identity Data", "CenterX", x);
    assert_real(element, "Identity Data", "CenterY", y);
    assert_real(element, "Identity Data", "CenterZ", z);
}

pub(crate) fn assert_dims(element: &BimElement, width: f64, height: f64, thickness: f64) {
    assert_real(element, "Dimensions", "Width", width);
    assert_real(element, "Dimensions", "Height", height);
    assert_real(element, "Dimensions", "Thickness", thickness);
    assert_real(element, "Dimensions", "Volume", width * height * thickness);
}

pub(crate) fn assert_members(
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
    ($app:ident, $session:ident, $calls:ident, $command:expr, $payload:expr, $marker:expr) => {{
        let before_entities: Vec<DbEntity> = drawing(&$app).entities().cloned().collect();
        let before_bim = drawing(&$app).bim_elements().clone();
        let before_calls = $calls.lock().unwrap().len();
        assert_refusal(&mut $app, &mut $session, $command, $payload, $marker);
        assert_eq!(
            drawing(&$app).entities().cloned().collect::<Vec<_>>(),
            before_entities,
            "refusal leaves entity rows"
        );
        assert_eq!(
            drawing(&$app).bim_elements(),
            &before_bim,
            "refusal leaves BIM rows"
        );
        assert_eq!(
            $calls.lock().unwrap().len(),
            before_calls,
            "a refused command never calls the modeler"
        );
    }};
}

pub(crate) fn drawing_mut(app: &mut Application) -> &mut cad_db::DrawingDatabase {
    Arc::make_mut(
        &mut app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .expect("document")
            .drawing,
    )
}

pub(crate) fn patch_element(
    app: &mut Application,
    id: EntityId,
    edit: impl FnOnce(&mut BimElement),
) {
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

pub(crate) fn strip_properties(
    app: &mut Application,
    id: EntityId,
    set_name: &str,
    names: &[&str],
) {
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

pub(crate) fn set_reals(
    app: &mut Application,
    id: EntityId,
    set_name: &str,
    values: &[(&str, f64)],
) {
    let updates: Vec<(String, f64)> = values
        .iter()
        .map(|(name, value)| ((*name).to_string(), *value))
        .collect();
    patch_element(app, id, |element| {
        for set in &mut element.psets {
            if set.name != set_name {
                continue;
            }
            for property in &mut set.properties {
                if let Some((_, value)) = updates.iter().find(|(name, _)| *name == property.name) {
                    property.value = real_value(*value);
                }
            }
        }
    });
}

pub(crate) fn strip_bim(app: &mut Application, id: EntityId) {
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
pub(crate) fn set_body_without_exact(app: &mut Application, id: EntityId) {
    let drawing = drawing_mut(app);
    let before = drawing.entity(id).expect("entity").clone();
    let mut after = before.clone();
    after.geometry = SemanticGeometry::Body3d(Box::new(Body3d {
        kind: BodyKind::Unknown,
        exact: BodyExact::Unavailable {
            reason: "fixture body without exact geometry".into(),
        },
        display: BodyDisplay {
            mesh: Mesh::default(),
            edges: Vec::new(),
            tolerance: None,
            precision: Precision::Analytic,
            completeness: Completeness::Complete,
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

pub(crate) fn assert_member_refusal(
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

pub(crate) fn assert_modify_refusal(edit: impl FnOnce(&mut Application, EntityId), marker: &str) {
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
