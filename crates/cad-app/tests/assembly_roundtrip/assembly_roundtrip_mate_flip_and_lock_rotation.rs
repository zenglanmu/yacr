#![allow(unused_imports, unused_macros)]
use super::*;

use cad_app::AppMode;
use cad_app::CommandOutcome;
use cad_domain::CadError;

fn execute(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> Result<CommandOutcome, CadError> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        Command {
            schema_version: 1,
            id,
            document,
            viewport,
            payload,
        },
    )
}

fn mateflip(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    execute(controller, CommandId::MateFlip, CommandPayload::None)
}

fn database_with_b_rotation(degrees: f64) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    for (block, name, member_id) in [
        (BlockId(10), "COMP_A", 20),
        (BlockId(11), "COMP_B", 21),
        (BlockId(12), "COMP_C", 22),
    ] {
        builder
            .insert_block(BlockDefinition {
                id: block,
                entities: vec![EntityId(member_id)],
                dynamic_visibility: None,
            })
            .expect("block");
        builder
            .set_block_metadata(block, name, Point3::default())
            .expect("metadata");
        builder
            .insert_entity(member(member_id, block))
            .expect("member");
    }
    builder
        .insert_entity(insert(30, BlockId(10), [0.0, 0.0]))
        .expect("insert A");
    builder
        .insert_entity(rotated_insert(31, BlockId(11), [5.0, 2.0], degrees))
        .expect("insert B");
    builder
        .insert_entity(insert(32, BlockId(12), [2.0, 4.0]))
        .expect("insert C");
    builder.finish().expect("database")
}

fn controller_with(drawing: DrawingDatabase) -> HostController {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(drawing);
    controller
}

fn axis_angle_degrees(controller: &HostController, id: u128) -> f64 {
    let axis = x_axis(controller, id);
    axis.y.atan2(axis.x).to_degrees()
}

#[test]
pub(crate) fn flipping_an_origin_parallel_mate_turns_the_component_half_a_turn() {
    let mut controller = controller_with(database_with(true));
    let document = controller.document_id;
    controller.session.selection = selection(&[30, 31]);
    mate_spec(&mut controller, MateKind::Parallel, None);
    let axis = x_axis(&controller, 31);
    assert!(
        (axis.x - 1.0).abs() < 1e-9 && axis.y.abs() < 1e-9,
        "{axis:?}"
    );
    let insertion_before = insertion(&controller, 31);
    let depth_before = controller.application.history[&document].undo_depth();

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let axis = x_axis(&controller, 31);
    assert!(
        (axis.x + 1.0).abs() < 1e-9 && axis.y.abs() < 1e-9,
        "a flipped origin parallel mate points local X the other way: {axis:?}"
    );
    let insertion_after = insertion(&controller, 31);
    assert!(
        (insertion_after.x - insertion_before.x).abs() < 1e-9
            && (insertion_after.y - insertion_before.y).abs() < 1e-9,
        "the 180 degree flip keeps the insertion point: {insertion_after:?}"
    );
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(
        controller.application.history[&document].undo_depth(),
        depth_before + 1,
        "one transaction / one undo step"
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "mateflip.applied"
            && diagnostic.message.contains("flipped=true")));

    mateflip(&mut controller).expect("MATEFLIP back");
    let axis = x_axis(&controller, 31);
    assert!(
        (axis.x - 1.0).abs() < 1e-9 && axis.y.abs() < 1e-9,
        "the second flip returns to the aligned orientation: {axis:?}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
}

#[test]
pub(crate) fn a_flipped_parallel_mate_survives_snapshot_reopen() {
    let mut controller = controller_with(database_with(true));
    controller.session.selection = selection(&[30, 31]);
    mate_spec(&mut controller, MateKind::Parallel, None);
    mateflip(&mut controller).expect("MATEFLIP");
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("flipped".into()),
        )
        .expect("install");
    assert!(reopened.session.assembly_mates[0].flipped);
    let axis = x_axis(&reopened, 31);
    assert!(
        (axis.x + 1.0).abs() < 1e-9 && axis.y.abs() < 1e-9,
        "reopen keeps the flipped solution: {axis:?}"
    );
}

#[test]
pub(crate) fn mateflip_undo_restores_the_geometry_but_keeps_the_session_flag() {
    let mut controller = controller_with(database_with(true));
    let document = controller.document_id;
    controller.session.selection = selection(&[30, 31]);
    mate_spec(&mut controller, MateKind::Parallel, None);
    mateflip(&mut controller).expect("MATEFLIP");
    let axis = x_axis(&controller, 31);
    assert!((axis.x + 1.0).abs() < 1e-9, "{axis:?}");

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let axis = x_axis(&controller, 31);
    assert!(
        (axis.x - 1.0).abs() < 1e-9 && axis.y.abs() < 1e-9,
        "undo restores the pre-flip geometry: {axis:?}"
    );
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
    let _ = document;
}

#[test]
pub(crate) fn mateflip_refuses_without_mates_after_delmate_and_in_viewer_mode() {
    let mut blank = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let error = mateflip(&mut blank).expect_err("no mates");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.no_mate")),
        "{error}"
    );

    let mut controller = controller_with(database());
    controller.session.selection = selection(&[30, 31]);
    mate(&mut controller);
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let error = execute(
        &mut controller,
        CommandId::MateFlip,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Parallel,
            value: None,
        }),
    )
    .expect_err("a payload is refused");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.takes_no_argument")),
        "{error}"
    );

    controller.session.selection = selection(&[30, 31]);
    execute(&mut controller, CommandId::DelMate, CommandPayload::None).expect("DELMATE");
    assert!(controller.session.assembly_mates.is_empty());
    let error = mateflip(&mut controller).expect_err("no mates after DELMATE");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.no_mate")),
        "{error}"
    );

    controller.session.selection = selection(&[30, 31]);
    mate(&mut controller);
    controller
        .session
        .switch_mode(AppMode::Viewer)
        .expect("viewer");
    let error = mateflip(&mut controller).expect_err("viewer mode");
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
}

#[test]
pub(crate) fn mateflip_refuses_every_kind_without_a_flipped_alignment_by_token() {
    for (kind, value) in [
        (MateKind::Coincident, None),
        (MateKind::Distance, Some(3.0)),
        (MateKind::Angle, Some(45.0)),
        (MateKind::Perpendicular, None),
        (MateKind::Lock, None),
        (MateKind::LockRotation, None),
    ] {
        let mut controller = controller_with(database());
        controller.session.selection = selection(&[30, 31]);
        mate_spec(&mut controller, kind, value);
        assert_eq!(controller.session.assembly_mates.len(), 1, "{kind:?}");
        let error = mateflip(&mut controller).expect_err("unsupported kind");
        let marker = format!("mateflip.unsupported_kind: {}", kind.token());
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains(&marker)),
            "{kind:?}: {error}"
        );
        assert_eq!(
            controller.session.assembly_mates.len(),
            1,
            "{kind:?} left unchanged"
        );
        assert!(!controller.session.assembly_mates[0].flipped, "{kind:?}");
    }
}

#[test]
pub(crate) fn mateflip_refuses_an_unresolvable_tangent_mate_without_writing() {
    let mut controller = controller_with(database());
    controller.session.assembly_mates = vec![cad_app::AssemblyMate {
        kind: MateKind::Tangent,
        components: vec![EntityId(30), EntityId(31)],
        value: None,
        sub_elements: vec![Some("brep:face:0/0".into()), Some("brep:face:0/1".into())],
        flipped: false,
    }];
    let document = controller.document_id;
    let before_depth = controller
        .application
        .history
        .get(&document)
        .map(|history| history.undo_depth())
        .unwrap_or(0);
    let before_insertion = insertion(&controller, 31);
    // Whole INSERT components have no B-rep faces for the tangent references
    // to resolve against, so the flip is refused before the flag is toggled.
    let error = mateflip(&mut controller).expect_err("the tangent references do not resolve");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.tangent_unsupported")),
        "{error}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let after_depth = controller
        .application
        .history
        .get(&document)
        .map(|history| history.undo_depth())
        .unwrap_or(0);
    assert_eq!(after_depth, before_depth, "a refused flip writes nothing");
    let after_insertion = insertion(&controller, 31);
    assert!(
        (after_insertion.x - before_insertion.x).abs() < 1e-9
            && (after_insertion.y - before_insertion.y).abs() < 1e-9,
        "{after_insertion:?}"
    );
}

#[test]
pub(crate) fn lock_rotation_records_the_signed_relative_angle_and_reopen_is_a_no_op() {
    for degrees in [-45.0_f64, 30.0, 180.0] {
        let mut controller = controller_with(database_with_b_rotation(degrees));
        controller.session.selection = selection(&[30, 31]);
        let axis_before = x_axis(&controller, 31);
        mate_spec(&mut controller, MateKind::LockRotation, None);
        assert_eq!(controller.session.assembly_mates.len(), 1, "{degrees}");
        let mate = &controller.session.assembly_mates[0];
        assert_eq!(mate.kind, MateKind::LockRotation);
        assert!(
            (mate.value.expect("a stored angle") - degrees).abs() < 1e-9,
            "{degrees}: {:?}",
            mate.value
        );
        let axis_after = x_axis(&controller, 31);
        assert!(
            (axis_after.x - axis_before.x).abs() < 1e-9
                && (axis_after.y - axis_before.y).abs() < 1e-9,
            "{degrees}: creation moves nothing"
        );

        // Same pair and same angle dedupes through `has_mate`.
        mate_spec(&mut controller, MateKind::LockRotation, None);
        assert_eq!(controller.session.assembly_mates.len(), 1, "{degrees}");

        let snapshot = controller.snapshot_document().expect("snapshot");
        let rows = snapshot
            .tables
            .get(cad_db::TableKind::Mates)
            .expect("mates table");
        assert_eq!(rows[0]["kind"], "lock_rotation");
        assert!(
            (rows[0]["value"].as_f64().expect("value") - degrees).abs() < 1e-9,
            "{degrees}: {}",
            rows[0]
        );
        let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
        reopened
            .install_snapshot(
                &snapshot,
                PersistenceState::untitled(),
                Some("lock-rotation".into()),
            )
            .expect("install");
        assert!(
            (axis_angle_degrees(&reopened, 31) - degrees).abs() < 1e-6,
            "{degrees}: reopen re-solves to the stored angle"
        );
        assert!(
            (reopened.session.assembly_mates[0].value.expect("angle") - degrees).abs() < 1e-9,
            "{degrees}"
        );
    }
}

#[test]
pub(crate) fn lock_rotation_pulls_the_component_back_after_an_angle_mate() {
    let mut controller = controller_with(database_with_b_rotation(30.0));
    controller.session.selection = selection(&[30, 31]);
    mate_spec(&mut controller, MateKind::LockRotation, None);
    mate_spec(&mut controller, MateKind::Angle, Some(90.0));
    assert_eq!(controller.session.assembly_mates.len(), 2);
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::LockRotation
    );
    assert_eq!(controller.session.assembly_mates[1].kind, MateKind::Angle);
    assert!(
        (axis_angle_degrees(&controller, 31) - 30.0).abs() < 1e-6,
        "the lock-rotation mate wins over the later angle mate: {:?}",
        x_axis(&controller, 31)
    );
    assert!((controller.session.assembly_mates[0].value.expect("angle") - 30.0).abs() < 1e-9);
}

#[test]
pub(crate) fn lock_rotation_refuses_a_scalar_payload() {
    let mut controller = controller_with(database());
    controller.session.selection = selection(&[30, 31]);
    let error = execute(
        &mut controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::LockRotation,
            value: Some(45.0),
        }),
    )
    .expect_err("a lock-rotation spec takes no scalar");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.value")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
}
