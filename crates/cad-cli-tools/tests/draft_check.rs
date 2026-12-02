//! `DRAFTCHECK` through the real `solidcore` modeler: a box's four side faces
//! have zero draft against +Z and are reported; +Z/-Z faces are not.
//!
//! Linux x86-64 contract only (no GPU/window/carrier); other platforms are NOT
//! VERIFIED.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, DraftCheckInput, ExtendedCommandId, SelectionSet,
};
use cad_domain::{EntityId, InstancePath, Point3, SelectionRef};
use cad_kernel_adapter::SolidModeler;
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn execute(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> cad_app::CommandOutcome {
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id,
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload,
            },
        )
        .expect("command")
}

#[test]
fn draft_check_flags_the_four_side_faces_of_a_real_box() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    controller.application.set_solid_modeler(Some(modeler));
    controller
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));
    let created = execute(
        &mut controller,
        CommandId::Extended(ExtendedCommandId::Box),
        CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(2.0, 3.0, 4.0)]),
    );
    let entity = EntityId(created.objects[0].0);
    controller.session.selection = SelectionSet::from_refs([SelectionRef {
        document: controller.document_id,
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let outcome = execute(
        &mut controller,
        CommandId::DraftCheck,
        CommandPayload::DraftCheck(DraftCheckInput {
            axis: "Z".into(),
            min_angle: 1.0,
        }),
    );
    assert!(outcome.changes.is_none());
    let faces: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "draftcheck.face")
        .collect();
    assert_eq!(faces.len(), 4, "four vertical walls have 0 deg draft");
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "draftcheck.summary")
        .expect("summary");
    assert!(summary.message.contains("faces=6"), "{}", summary.message);
    assert!(
        summary.message.contains("below_min=4"),
        "{}",
        summary.message
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "draftcheck.unsupported"));
}
