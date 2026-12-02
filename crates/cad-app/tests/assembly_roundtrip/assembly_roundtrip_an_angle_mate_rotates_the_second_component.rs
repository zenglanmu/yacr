#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn an_angle_mate_rotates_the_second_component_and_persists() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    controller.session.selection = selection(&[30, 31]);
    mate_spec(&mut controller, MateKind::Angle, Some(45.0));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let expected = 45.0_f64.to_radians();
    let axis = x_axis(&controller, 31);
    assert!((axis.x - expected.cos()).abs() < 1e-9, "{axis:?}");
    assert!((axis.y - expected.sin()).abs() < 1e-9, "{axis:?}");
    let at = insertion(&controller, 31);
    assert!(
        (at.x - 5.0).abs() < 1e-9 && (at.y - 2.0).abs() < 1e-9,
        "an angle mate must not translate the component: {at:?}"
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "angle");
    assert_eq!(rows[0]["value"], serde_json::json!(45.0));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("angle".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(45.0));
    let axis = x_axis(&reopened, 31);
    assert!(
        (axis.x - expected.cos()).abs() < 1e-9 && (axis.y - expected.sin()).abs() < 1e-9,
        "{axis:?}"
    );
}

#[test]
pub(crate) fn angle_payload_validation_bounds_the_value_to_zero_and_one_hundred_eighty() {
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
                    kind: MateKind::Angle,
                    value,
                }),
            },
        )
    };
    controller.session.selection = selection(&[30, 31]);
    for value in [None, Some(-1.0), Some(180.5), Some(f64::NAN)] {
        assert!(
            matches!(
                execute(&mut controller, value),
                Err(cad_domain::CadError::InvalidInput(ref message))
                    if message.contains("assembly.mate.invalid_value")
            ),
            "{value:?}"
        );
    }
    execute(&mut controller, Some(30.0)).expect("30 degrees");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    execute(&mut controller, Some(30.0)).expect("the same angle again");
    assert_eq!(controller.session.assembly_mates.len(), 1);
}
