#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_perpendicular_mate_rotates_the_second_component_ninety_degrees_and_persists() {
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
    mate_spec(&mut controller, MateKind::Perpendicular, None);
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let axis = x_axis(&controller, 31);
    assert!(
        axis.x.abs() < 1e-9 && (axis.y - 1.0).abs() < 1e-9,
        "the second local X axis must sit at 90 degrees: {axis:?}"
    );
    let at = insertion(&controller, 31);
    assert!(
        (at.x - 5.0).abs() < 1e-9 && (at.y - 2.0).abs() < 1e-9,
        "a perpendicular mate must not translate the component: {at:?}"
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "perpendicular");
    assert!(rows[0].get("value").is_none());

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("perpendicular".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(
        reopened.session.assembly_mates[0].kind,
        MateKind::Perpendicular
    );
    let axis = x_axis(&reopened, 31);
    assert!(
        axis.x.abs() < 1e-9 && (axis.y - 1.0).abs() < 1e-9,
        "{axis:?}"
    );
}

#[test]
pub(crate) fn a_lock_mate_records_the_row_without_moving_the_component() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database_with(true));
    let before_axis = x_axis(&controller, 31);
    let before_at = insertion(&controller, 31);
    controller.session.selection = selection(&[30, 31]);
    mate_spec(&mut controller, MateKind::Lock, None);
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let axis = x_axis(&controller, 31);
    let at = insertion(&controller, 31);
    assert!(
        (axis.x - before_axis.x).abs() < 1e-12
            && (axis.y - before_axis.y).abs() < 1e-12
            && (axis.z - before_axis.z).abs() < 1e-12,
        "a lock mate must preserve the orientation: {before_axis:?} -> {axis:?}"
    );
    assert!(
        (at.x - before_at.x).abs() < 1e-12
            && (at.y - before_at.y).abs() < 1e-12
            && (at.z - before_at.z).abs() < 1e-12,
        "a lock mate must preserve the insertion point: {before_at:?} -> {at:?}"
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "lock");
    assert!(rows[0].get("value").is_none());

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(&snapshot, PersistenceState::untitled(), Some("lock".into()))
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Lock);
    let axis = x_axis(&reopened, 31);
    assert!(
        (axis.x - before_axis.x).abs() < 1e-12 && (axis.y - before_axis.y).abs() < 1e-12,
        "{axis:?}"
    );
}

#[test]
pub(crate) fn perpendicular_and_lock_refuse_a_value() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    let execute = |controller: &mut HostController, kind: MateKind, value: Option<f64>| {
        let document = controller.document_id;
        let viewport = controller.viewport_id;
        controller.application.execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Mate,
                document,
                viewport,
                payload: CommandPayload::Mate(AssemblyMateSpec { kind, value }),
            },
        )
    };
    controller.session.selection = selection(&[30, 31]);
    for (kind, value) in [
        (MateKind::Perpendicular, Some(90.0)),
        (MateKind::Lock, Some(1.0)),
    ] {
        assert!(
            matches!(
                execute(&mut controller, kind, value),
                Err(cad_domain::CadError::InvalidInput(ref message))
                    if message.contains("assembly.mate.value")
            ),
            "{kind:?} must reject a scalar"
        );
    }
    assert!(controller.session.assembly_mates.is_empty());
}
