#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_parallel_mate_copies_the_first_components_x_axis_and_persists() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database_with(true));
    assert!(
        (x_axis(&controller, 31).y).abs() > 0.1,
        "fixture starts rotated"
    );
    controller.session.selection = selection(&[30, 31]);
    mate_spec(&mut controller, MateKind::Parallel, None);
    let axis = x_axis(&controller, 31);
    assert!(
        (axis.x - 1.0).abs() < 1e-9 && axis.y.abs() < 1e-9,
        "{axis:?}"
    );
    assert!(
        (insertion(&controller, 31).x - 5.0).abs() < 1e-9,
        "parallel must not translate the component"
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "parallel");
    assert!(rows[0].get("value").is_none());
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("parallel".into()),
        )
        .expect("install");
    let axis = x_axis(&reopened, 31);
    assert!(
        (axis.x - 1.0).abs() < 1e-9 && axis.y.abs() < 1e-9,
        "{axis:?}"
    );
}
#[test]
pub(crate) fn distance_payload_validation_and_duplicate_dedupe() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    let execute = |controller: &mut HostController, value: Option<f64>| {
        let document = controller.document_id;
        let viewport = controller.viewport_id;
        controller.application.execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Mate,
                document,
                viewport,
                payload: CommandPayload::Mate(AssemblyMateSpec {
                    kind: MateKind::Distance,
                    value,
                }),
            },
        )
    };
    controller.session.selection = selection(&[30, 31]);
    assert!(matches!(
        execute(&mut controller, None),
        Err(cad_domain::CadError::InvalidInput(ref message))
            if message.contains("assembly.mate.invalid_value")
    ));
    execute(&mut controller, Some(3.0)).expect("distance 3");
    execute(&mut controller, Some(3.0)).expect("same distance again");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    execute(&mut controller, Some(4.0)).expect("a different distance is a new row");
    assert_eq!(controller.session.assembly_mates.len(), 2);
}
