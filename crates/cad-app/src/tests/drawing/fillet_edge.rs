//! ADR-0036 P2.1c-2: `FILLETEDGE` command contracts.
//!
//! The contracts use a **fake** [`SolidModeler`] that answers the `Fillet`
//! operation with the same hand-built planar product the chamfer contracts use,
//! so the command layer is pinned independently of the kernel. The real kernel
//! round is exercised by `cad-kernel-solidcore/tests/fillet.rs`.
//!
//! Pinned here: one in-place replacement (same id, one revision, one undo), the
//! radius the command reads from the session channel, the `filletedge.applied`
//! diagnostic, and the named radius refusal with **zero** revision/undo change.

#![allow(unused_imports, unused_macros)]
use super::chamfer_edge::{
    assert_wrote_nothing, body_ref, chamfered_box, exact_box, refusal_text, BODY_A,
};
use super::solids::p;
use super::*;
use cad_kernel_adapter::{
    ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult, SolidUnsupportedReason,
};
use std::sync::{Arc, Mutex};

/// The radius the fake modeler was asked for, in call order.
pub(crate) struct FakeFilletModeler {
    radii: Arc<Mutex<Vec<f64>>>,
}

impl SolidModeler for FakeFilletModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-fillet".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["fillet.round".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: false,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: false,
            revolve_profile: false,
            fillet: true,
            shell: false,
            nurbs: false,
        }
    }

    fn execute(
        &self,
        request: &SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<SolidResult> {
        let SolidOperation::Fillet { radius, .. } = request.operation else {
            panic!("FILLETEDGE must send a Fillet operation");
        };
        self.radii.lock().expect("call log").push(radius);
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: chamfered_box(),
                diagnostics: Vec::new(),
            }),
        })
    }
}

fn with_fillet_modeler(app: &mut Application) -> Arc<Mutex<Vec<f64>>> {
    let radii = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeFilletModeler {
        radii: radii.clone(),
    })));
    radii
}

fn fillet_command(body: SelectionRef, seed: Point3) -> (CommandId, CommandPayload) {
    (
        CommandId::Extended(ExtendedCommandId::FilletEdge),
        CommandPayload::SolidEdgeSeed { body, seed },
    )
}

#[test]
pub(crate) fn fillet_edge_rounds_in_place_with_one_transaction_and_one_undo() {
    let (mut app, mut session) = super::chamfer_edge::app_with_bodies(vec![exact_box(BODY_A)]);
    let radii = with_fillet_modeler(&mut app);
    session
        .set_tool_parameter(ToolParameter::FilletRadius, ToolValue::Number(0.25))
        .expect("the radius is a legal parameter value");
    let before_revision = revision(&app);
    let seed = p(0.5, 0.0, 1.0);

    let (id, payload) = fillet_command(body_ref(BODY_A), seed);
    let outcome = execute(&mut app, &mut session, id, payload).expect("the edge is rounded");

    assert_eq!(outcome.objects, vec![ObjectId(BODY_A)]);
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "exactly one revision bump"
    );
    assert_eq!(
        app.history[&DocumentId(1)].undo_depth(),
        1,
        "exactly one undo entry"
    );

    let radii = radii.lock().unwrap();
    assert_eq!(
        radii.as_slice(),
        &[0.25],
        "the kernel gets the session radius"
    );
    drop(radii);

    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(BODY_A))
        .expect("the row is still there");
    assert_eq!(
        entity.object.type_key, "AcDb3dSolid",
        "the type key is kept"
    );

    let applied = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "filletedge.applied")
        .expect("the success names the radius and the seed");
    assert!(
        applied.message.contains("radius 0.25"),
        "{}",
        applied.message
    );
    assert!(
        applied.message.contains("(0.5, 0, 1)"),
        "{}",
        applied.message
    );
    assert!(
        !applied.message.contains("edge 3") && !applied.message.contains("face"),
        "the seam returns only the product body, so no edge identity may be claimed: {}",
        applied.message
    );
}

#[test]
pub(crate) fn a_zero_radius_is_refused_by_name_and_writes_nothing() {
    let (mut app, mut session) = super::chamfer_edge::app_with_bodies(vec![exact_box(BODY_A)]);
    let radii = with_fillet_modeler(&mut app);
    // The 2D FILLET default is 0 (a sharp corner); FILLETEDGE refuses it.
    let before_revision = revision(&app);
    let (id, payload) = fillet_command(body_ref(BODY_A), p(0.5, 0.0, 1.0));
    let text = refusal_text(execute(&mut app, &mut session, id, payload).expect_err("refused"));
    assert!(text.starts_with("filletedge.radius_invalid:"), "{text}");
    assert!(
        radii.lock().unwrap().is_empty(),
        "the kernel is never asked"
    );
    assert_wrote_nothing(&app, before_revision);
}

#[test]
pub(crate) fn a_modeler_without_the_fillet_capability_is_a_named_refusal() {
    let (mut app, mut session) = super::chamfer_edge::app_with_bodies(vec![exact_box(BODY_A)]);
    // No modeler injected: the carrier cannot round, and says so before any work.
    session
        .set_tool_parameter(ToolParameter::FilletRadius, ToolValue::Number(0.25))
        .expect("the radius is a legal parameter value");
    let before_revision = revision(&app);
    let (id, payload) = fillet_command(body_ref(BODY_A), p(0.5, 0.0, 1.0));
    let text = refusal_text(execute(&mut app, &mut session, id, payload).expect_err("refused"));
    assert!(
        text.contains("unsupported-runtime: solid-modeler"),
        "{text}"
    );
    assert_wrote_nothing(&app, before_revision);
}
