//! `SHELL` contract: one axis-aligned exact box, composed from the kernel's own
//! primitive + subtract seam, replaced in place with one undo entry.

use super::*;
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, PrimitiveSpec, SolidModeler, SolidOperation,
    SolidOutcome, SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct ShellModeler {
    primitives: Arc<Mutex<Vec<PrimitiveSpec>>>,
    booleans: Arc<Mutex<Vec<BooleanOp>>>,
}

impl SolidModeler for ShellModeler {
    fn registration(&self) -> cad_domain::Registration {
        cad_domain::Registration {
            type_key: "test.shell".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["primitives.box".into(), "booleans".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::all(),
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
        match &request.operation {
            SolidOperation::Primitive { spec } => {
                self.primitives.lock().expect("primitive log").push(*spec);
            }
            SolidOperation::Boolean { op, .. } => {
                self.booleans.lock().expect("boolean log").push(*op);
            }
            other => panic!("SHELL must only submit primitive+boolean, got {other:?}"),
        }
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: super::solids::unit_box(),
                diagnostics: Vec::new(),
            }),
        })
    }
}

fn app_with_shell_modeler() -> (Application, SessionState, ShellModeler) {
    let (mut app, session) = application_with_document();
    let modeler = ShellModeler::default();
    app.set_solid_modeler(Some(Arc::new(ShellModeler {
        primitives: modeler.primitives.clone(),
        booleans: modeler.booleans.clone(),
    })));
    (app, session, modeler)
}

#[test]
fn shell_hollows_one_box_with_an_exact_primitive_and_subtract_in_place() {
    let (mut app, mut session, modeler) = app_with_shell_modeler();
    let created = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Box),
        CommandPayload::Points(vec![p3(0.0, 0.0, 0.0), p3(10.0, 10.0, 10.0)]),
    )
    .expect("BOX");
    let id = EntityId(created.objects[0].0);
    session.selection = SelectionSet::from_refs([ref_of(id.0)]);
    let revision_before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Shell),
        CommandPayload::None,
    )
    .expect("SHELL");
    assert_eq!(outcome.objects, vec![ObjectId(id.0)]);
    assert_eq!(revision(&app).0, revision_before.0 + 1, "one revision");
    assert_eq!(
        session.feature_history.len(),
        1,
        "the shell is one applied feature"
    );
    let history = &session.feature_history[0];
    assert_eq!(history.operation, cad_db::FeatureOperation::Shell);
    assert_eq!(history.target, id);
    assert!(history.value.is_some_and(|wall| wall > 0.0));
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .expect("the body still exists");
    assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
    let primitives = modeler.primitives.lock().expect("primitive log");
    assert_eq!(primitives.len(), 2, "the BOX plus one cavity box");
    let cavity = primitives.last().expect("cavity");
    let PrimitiveSpec::Box {
        origin,
        length,
        width,
        height,
    } = *cavity
    else {
        panic!("the cavity must be a box primitive");
    };
    // The fake box is the unit box, so the 10% wall is 0.1 and the cavity opens
    // through +Z, ending one wall beyond the top face.
    assert!((origin.x - 0.1).abs() < 1e-9);
    assert!((origin.y - 0.1).abs() < 1e-9);
    assert!((origin.z - 0.1).abs() < 1e-9);
    assert!((length - 0.8).abs() < 1e-9);
    assert!((width - 0.8).abs() < 1e-9);
    assert!((height - 1.0).abs() < 1e-9);
    assert_eq!(
        *modeler.booleans.lock().expect("boolean log"),
        vec![BooleanOp::Subtract]
    );
}

#[test]
fn shell_refuses_an_empty_selection_without_writing() {
    let (mut app, mut session, _) = app_with_shell_modeler();
    let revision_before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Shell),
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("shell.selection_required")),
        "{error:?}"
    );
    assert_eq!(revision(&app).0, revision_before.0);
}

/// Pick the display face whose triangle centroid is farthest toward `axis`/sign.
fn face_source(
    app: &Application,
    id: EntityId,
    axis: usize,
    positive: bool,
) -> cad_domain::SubElementId {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .expect("body");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("body");
    };
    let mesh = &body.display.mesh;
    let mut best: Option<(f64, cad_domain::SubElementId)> = None;
    for (index, triangle) in mesh.triangles.iter().enumerate() {
        let source = mesh
            .face_sources
            .get(index)
            .and_then(|source| source.clone());
        let Some(source) = source else { continue };
        let points = [
            mesh.vertices[triangle[0] as usize],
            mesh.vertices[triangle[1] as usize],
            mesh.vertices[triangle[2] as usize],
        ];
        let centroid = match axis {
            0 => (points[0].x + points[1].x + points[2].x) / 3.0,
            1 => (points[0].y + points[1].y + points[2].y) / 3.0,
            _ => (points[0].z + points[1].z + points[2].z) / 3.0,
        };
        let score = if positive { centroid } else { -centroid };
        if best.as_ref().is_none_or(|(current, _)| score > *current) {
            best = Some((score, source));
        }
    }
    best.expect("a tessellated box has face sources").1
}

#[test]
fn shell_removes_the_selected_planar_face_instead_of_always_the_top() {
    let (mut app, mut session, modeler) = app_with_shell_modeler();
    let created = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Box),
        CommandPayload::Points(vec![p3(0.0, 0.0, 0.0), p3(10.0, 10.0, 10.0)]),
    )
    .expect("BOX");
    let id = EntityId(created.objects[0].0);
    let face = face_source(&app, id, 0, true);
    session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(1),
        entity: id,
        instance: InstancePath::default(),
        sub_element: Some(face),
    }]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Shell),
        CommandPayload::None,
    )
    .expect("SHELL on a selected +X face");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("+X")),
        "the diagnostic names the removed face"
    );
    let primitives = modeler.primitives.lock().expect("primitive log");
    let PrimitiveSpec::Box {
        origin,
        length,
        width,
        height,
    } = *primitives.last().expect("cavity")
    else {
        panic!("the cavity must be a box");
    };
    // +X opening: the cavity runs from min.x+wall through max.x+wall, while the
    // other two axes stay inset by one wall.
    assert!((origin.x - 0.1).abs() < 1e-9);
    assert!((length - 1.0).abs() < 1e-9);
    assert!((width - 0.8).abs() < 1e-9);
    assert!((height - 0.8).abs() < 1e-9);
}
