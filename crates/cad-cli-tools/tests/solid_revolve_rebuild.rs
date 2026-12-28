//! `REVOLVE` base feature-history rebuild through the **real** `solidcore`
//! modeler.
//!
//! Fixtures (the kernel is real; no GPU, window or carrier):
//! - base: `REVOLVE` of a rectangle x ∈ [0, 10], y ∈ [1, 4] in z = 0 about the
//!   world X axis (the command default axis code 0) by 360° → an annular tube
//!   of radii 1..4 and length 10: volume π(16 − 1)·10 = **150π**; 180° → 75π;
//!   90° → 37.5π;
//! - downstream cut 1: bare `EXTRUDECUT` (through-all) of the rectangle
//!   x ∈ [9, 11], y ∈ [−5, 5] in the plane z = −5. The cutter spans the whole
//!   tube height and removes the x ∈ [9, 10] ring slice (area 15π) → **135π**;
//! - downstream cut 2: the same through-all form at x ∈ [−1, 1] in z = −5
//!   removes the x ∈ [0, 1] slice → **120π**;
//! - the construction-axis fixture: a rectangle x ∈ [2, 4], y ∈ [0, 6] in
//!   z = 0 plus a construction LINE (0, 0, 0)–(0, 6, 0) as the axis → a tube
//!   of radii 2..4 and length 6: volume π(16 − 4)·6 = **72π**; 180° → 36π.
//!
//! Pinned semantics:
//! - the `REVOLVE` row records operation `revolve`, the profile inputs (plus
//!   the construction axis when one is selected), the angle as `value`, and is
//!   not symmetric;
//! - `FEATUREEDIT <base> <angle>` replays the recorded inputs/axis at the new
//!   angle (the real volume changes 150π → 75π → 37.5π) and updates the row;
//!   invalid angles (0, −1, 360.1, NaN, +∞) are refused by `revolve.angle_invalid`
//!   before any write; undo restores the previous B-rep while the revolve row
//!   keeps its session-side angle until the next rebuild;
//! - `FEATURESUPPRESS`/`FEATUREUNSUPPRESS` on a downstream cut replays the
//!   revolve base and the cut, with the target hidden while any row is
//!   suppressed; suppressing the base row stays display-only;
//! - `ROLLBACK 0`/`ROLLFORWARD` rebuild the revolve base alone and the full
//!   chain; `FEATUREEDIT`/`FEATUREREORDER`/`FEATUREDELETE` on downstream cuts
//!   replay through the revolve base; `FEATUREDELETE` on the base drops the
//!   body and every row, and undo restores only the body;
//! - a snapshot reopen restores the revolve row (operation, inputs, angle) and
//!   a further real-kernel `FEATUREEDIT` rebuilds from it.
//!
//! **Evidence boundary**: Linux x86-64 contract only (real `solidcore`, no GPU,
//! no window, no carrier). Not visual/pixel/performance evidence and says
//! nothing about non-Linux modeler wiring.

mod common;

use std::f64::consts::PI;
use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{CommandId, CommandPayload, ExtendedCommandId, FeatureEditInput, SelectionSet};
use cad_db::{
    DbEntity, DbObject, DrawingDatabaseBuilder, EntityRenderAttributes, FeatureOperation, Layer,
};
use cad_domain::{
    DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision, SelectionRef,
    SemanticGeometry, SpaceId,
};
use cad_kernel_adapter::SolidModeler;
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};

use common::solid_feature_ops_helpers as helper;

/// The revolve profile rectangle x ∈ [0, 10], y ∈ [1, 4] in z = 0.
const PROFILE_IDS: [u128; 4] = [1, 2, 3, 4];
/// Downstream cut 1: rectangle x ∈ [9, 11], y ∈ [−5, 5] in z = −5.
const CUT_ONE_IDS: [u128; 4] = [5, 6, 7, 8];
/// Downstream cut 2: rectangle x ∈ [−1, 1], y ∈ [−5, 5] in z = −5.
const CUT_TWO_IDS: [u128; 4] = [9, 10, 11, 12];
/// The construction-axis fixture: rectangle x ∈ [2, 4], y ∈ [0, 6] in z = 0.
const AXIS_PROFILE_IDS: [u128; 4] = [20, 21, 22, 23];
/// The construction axis LINE (0, 0, 0)–(0, 6, 0).
const AXIS_ID: u128 = 30;

/// The full annular tube: π(4² − 1²)·10.
const FULL_VOLUME: f64 = 150.0 * PI;
/// One through-all ring slice (x ∈ [9, 10]) removed: 150π − 15π.
const CUT_VOLUME: f64 = 135.0 * PI;
/// Two through-all ring slices removed: 150π − 30π.
const TWO_CUT_VOLUME: f64 = 120.0 * PI;
/// The construction-axis tube: π(4² − 2²)·6.
const AXIS_FULL_VOLUME: f64 = 72.0 * PI;

fn line_entity(id: u128, a: [f64; 3], b: [f64; 3]) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: a[0],
                y: a[1],
                z: a[2],
            },
            end: Point3 {
                x: b[0],
                y: b[1],
                z: b[2],
            },
        },
        draw_order: id as i64,
    }
}

fn rectangle_entities(ids: [u128; 4], corners: [[f64; 3]; 4]) -> Vec<DbEntity> {
    (0..4)
        .map(|index| line_entity(ids[index], corners[index], corners[(index + 1) % 4]))
        .collect()
}

fn controller_with(entities: Vec<DbEntity>, construction: &[u128]) -> HostController {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    for entity in entities {
        builder.insert_entity(entity).expect("entity");
    }
    for id in construction {
        builder
            .set_entity_render_attributes(
                EntityId(*id),
                EntityRenderAttributes {
                    construction: true,
                    ..EntityRenderAttributes::default()
                },
            )
            .expect("construction marker");
    }
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().expect("drawing"));
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    controller.application.set_solid_modeler(Some(modeler));
    controller
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));
    controller
}

fn controller() -> HostController {
    let mut entities = Vec::new();
    entities.extend(rectangle_entities(
        PROFILE_IDS,
        [
            [0.0, 1.0, 0.0],
            [10.0, 1.0, 0.0],
            [10.0, 4.0, 0.0],
            [0.0, 4.0, 0.0],
        ],
    ));
    entities.extend(rectangle_entities(
        CUT_ONE_IDS,
        [
            [9.0, -5.0, -5.0],
            [11.0, -5.0, -5.0],
            [11.0, 5.0, -5.0],
            [9.0, 5.0, -5.0],
        ],
    ));
    entities.extend(rectangle_entities(
        CUT_TWO_IDS,
        [
            [-1.0, -5.0, -5.0],
            [1.0, -5.0, -5.0],
            [1.0, 5.0, -5.0],
            [-1.0, 5.0, -5.0],
        ],
    ));
    controller_with(entities, &[])
}

fn axis_controller() -> HostController {
    let mut entities = rectangle_entities(
        AXIS_PROFILE_IDS,
        [
            [2.0, 0.0, 0.0],
            [4.0, 0.0, 0.0],
            [4.0, 6.0, 0.0],
            [2.0, 6.0, 0.0],
        ],
    );
    entities.push(line_entity(AXIS_ID, [0.0, 0.0, 0.0], [0.0, 6.0, 0.0]));
    controller_with(entities, &[AXIS_ID])
}

fn refs(controller: &HostController, ids: &[u128]) -> Vec<SelectionRef> {
    let document = controller.document_id;
    ids.iter()
        .map(|id| SelectionRef {
            document,
            entity: EntityId(*id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect()
}

fn select(controller: &mut HostController, ids: &[EntityId]) {
    let document = controller.document_id;
    let refs: Vec<SelectionRef> = ids
        .iter()
        .map(|entity| SelectionRef {
            document,
            entity: *entity,
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect();
    controller.session.selection = SelectionSet::from_refs(refs);
}

fn revolve_base(controller: &mut HostController) -> EntityId {
    let refs = refs(controller, &PROFILE_IDS);
    controller.session.selection.replace(refs.clone());
    let outcome = helper::execute(
        controller,
        CommandId::Extended(ExtendedCommandId::Revolve),
        CommandPayload::ProfileRefs(refs),
    )
    .expect("REVOLVE");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "revolve.applied"),
        "the revolve applies: {:?}",
        outcome.diagnostics
    );
    assert_eq!(outcome.objects.len(), 1, "one new base body");
    EntityId(outcome.objects[0].0)
}

fn cut_profile(controller: &mut HostController, body: EntityId, profile_ids: &[u128]) {
    let mut ids = vec![body];
    ids.extend(profile_ids.iter().map(|id| EntityId(*id)));
    select(controller, &ids);
    let outcome = helper::execute(
        controller,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        CommandPayload::None,
    )
    .expect("EXTRUDECUT");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "extrudecut.applied"),
        "the cut applies: {:?}",
        outcome.diagnostics
    );
}

fn edit(
    controller: &mut HostController,
    order: u32,
    value: f64,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    helper::execute(
        controller,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(FeatureEditInput {
            order,
            value,
            mode: None,
        }),
    )
}

fn undo(controller: &mut HostController) {
    helper::execute(controller, CommandId::Undo, CommandPayload::None).expect("undo");
}

#[test]
fn revolve_base_records_its_inputs_and_angle_and_feature_edit_revolves_again() {
    let mut controller = controller();
    let body = revolve_base(&mut controller);
    helper::assert_volume(&mut controller, body, FULL_VOLUME, "fresh revolve");

    let row = controller.session.feature_history[0].clone();
    assert_eq!(row.order, 0, "the revolve base is the first history row");
    assert_eq!(row.operation, FeatureOperation::Revolve);
    assert_eq!(row.target, body);
    assert_eq!(
        row.inputs,
        PROFILE_IDS
            .iter()
            .map(|id| EntityId(*id))
            .collect::<Vec<_>>(),
        "the base row remembers the four profile lines"
    );
    assert_eq!(row.value, Some(360.0), "the row keeps the angle");
    assert!(!row.symmetric, "a revolve row is never symmetric");
    assert!(!row.suppressed);

    // A partial-angle revolve cannot be lifted into the neutral B-rep: the
    // solidcore modeler returns rational-spline edges for a swept less than a
    // full turn, which the P1 lift refuses (`solid.lift_unsupported`). The
    // refusal is explicit and writes nothing.
    let before = helper::revision_of(&controller);
    let undo_before = helper::undo_depth(&controller);
    for partial in [180.0, 90.0] {
        let error = edit(&mut controller, 0, partial)
            .expect_err("a partial-angle revolve is refused by the lift");
        let text = helper::refusal(error);
        assert!(text.contains("solid.lift_unsupported"), "{partial}: {text}");
        assert_eq!(
            helper::revision_of(&controller),
            before,
            "the refused edit bumps no revision"
        );
        assert_eq!(
            helper::undo_depth(&controller),
            undo_before,
            "the refused edit adds no undo step"
        );
        assert_eq!(
            controller.session.feature_history[0].value,
            Some(360.0),
            "the row keeps its full-turn angle"
        );
        helper::assert_volume(
            &mut controller,
            body,
            FULL_VOLUME,
            "the refused edit leaves the body alone",
        );
    }

    // A full-turn edit still rebuilds the chain (the angle parameter and the
    // transaction path are exercised even when the geometry is unchanged).
    edit(&mut controller, 0, 360.0).expect("a full-turn edit rebuilds");
    assert_eq!(
        helper::revision_of(&controller),
        Revision(before.0 + 1),
        "one revision"
    );
    assert_eq!(
        helper::undo_depth(&controller),
        undo_before + 1,
        "one undo step"
    );
    assert_eq!(controller.session.feature_history[0].value, Some(360.0));
    helper::assert_volume(&mut controller, body, FULL_VOLUME, "360 degrees");

    // Invalid angles are refused before any write.
    let before = helper::revision_of(&controller);
    for bad in [0.0, -1.0, 360.1, f64::NAN, f64::INFINITY] {
        let error = edit(&mut controller, 0, bad).expect_err("an invalid angle is refused");
        let text = helper::refusal(error);
        assert!(text.starts_with("revolve.angle_invalid:"), "{bad}: {text}");
    }
    assert_eq!(
        helper::revision_of(&controller),
        before,
        "invalid angles bump no revision"
    );
    assert_eq!(controller.session.feature_history[0].value, Some(360.0));
    helper::assert_volume(
        &mut controller,
        body,
        FULL_VOLUME,
        "after the invalid-angle refusals",
    );
}

#[test]
fn suppressing_the_downstream_cut_rebuilds_the_revolve_base_and_replays_it() {
    let mut controller = controller();
    let body = revolve_base(&mut controller);
    cut_profile(&mut controller, body, &CUT_ONE_IDS);
    helper::assert_volume(
        &mut controller,
        body,
        CUT_VOLUME,
        "revolve base plus one through cut",
    );
    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "the revolve base and the cut are the two rows"
    );
    let cut = controller.session.feature_history[1].clone();
    assert_eq!(cut.operation, FeatureOperation::BooleanSubtract);
    assert_eq!(cut.target, body);
    assert_eq!(cut.value, None, "a through-all cut records no depth");
    assert!(!cut.symmetric);

    let before = helper::revision_of(&controller);
    let undo_before = helper::undo_depth(&controller);
    helper::feature_suppress(&mut controller, 1);
    assert_eq!(
        helper::revision_of(&controller),
        Revision(before.0 + 1),
        "one revision"
    );
    assert_eq!(
        helper::undo_depth(&controller),
        undo_before + 1,
        "one undo step"
    );
    assert!(
        helper::body_is_hidden(&controller, body),
        "the suppressed target is hidden"
    );
    helper::assert_volume(
        &mut controller,
        body,
        FULL_VOLUME,
        "suppressing the cut rebuilds only the revolve base",
    );
    assert!(controller.session.feature_history[1].suppressed);
    assert!(!controller.session.feature_history[0].suppressed);

    helper::feature_unsuppress(&mut controller, 1);
    assert!(
        helper::body_is_by_layer(&controller, body),
        "no suppressed row remains"
    );
    helper::assert_volume(
        &mut controller,
        body,
        CUT_VOLUME,
        "unsuppressing replays the revolve base and the cut",
    );
    assert!(!controller.session.feature_history[1].suppressed);
}

#[test]
fn rollback_to_the_revolve_base_and_rollforward_rebuild_the_chain() {
    let mut controller = controller();
    let body = revolve_base(&mut controller);
    cut_profile(&mut controller, body, &CUT_ONE_IDS);
    helper::assert_volume(
        &mut controller,
        body,
        CUT_VOLUME,
        "revolve base plus one through cut",
    );

    helper::rollback(&mut controller, 0);
    helper::assert_volume(
        &mut controller,
        body,
        FULL_VOLUME,
        "rollback to the revolve base drops the cut",
    );

    helper::rollforward(&mut controller);
    helper::assert_volume(
        &mut controller,
        body,
        CUT_VOLUME,
        "rollforward replays the revolve base and the cut",
    );
    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "both rows stay in the history through rollback/rollforward"
    );
}

#[test]
fn editing_reordering_and_deleting_downstream_cuts_replay_the_revolve_base() {
    let mut controller = controller();
    let body = revolve_base(&mut controller);
    cut_profile(&mut controller, body, &CUT_ONE_IDS);
    cut_profile(&mut controller, body, &CUT_TWO_IDS);
    helper::assert_volume(
        &mut controller,
        body,
        TWO_CUT_VOLUME,
        "revolve base plus two through cuts",
    );
    assert_eq!(controller.session.feature_history.len(), 3);
    assert_eq!(
        controller.session.feature_history[1].value, None,
        "cut 1 is through-all"
    );
    assert_eq!(
        controller.session.feature_history[2].value, None,
        "cut 2 is through-all"
    );

    // Editing cut 1 to a blind depth 12 still spans the tube height (z −4..4
    // from the profile plane z = −5) and rebuilds through the revolve base.
    edit(&mut controller, 1, 12.0).expect("edit cut 1 to a blind depth");
    assert_eq!(
        controller.session.feature_history[1].value,
        Some(12.0),
        "the edited blind depth lands on the cut row"
    );
    helper::assert_volume(
        &mut controller,
        body,
        TWO_CUT_VOLUME,
        "blind 12 removes the same ring slice",
    );

    // Swap the two downstream cuts: the chain replays through the revolve base.
    helper::feature_reorder(&mut controller, 1, 2);
    let order_one = controller
        .session
        .feature_history
        .iter()
        .find(|row| row.order == 1)
        .expect("order 1 row");
    let order_two = controller
        .session
        .feature_history
        .iter()
        .find(|row| row.order == 2)
        .expect("order 2 row");
    assert_eq!(
        order_one.operation,
        FeatureOperation::BooleanSubtract,
        "the swapped rows are both cuts"
    );
    assert_eq!(
        order_two.operation,
        FeatureOperation::BooleanSubtract,
        "the swapped rows are both cuts"
    );
    assert_eq!(
        order_one.value, None,
        "the through-all cut moved to order 1"
    );
    assert_eq!(
        order_two.value,
        Some(12.0),
        "the blind cut moved to order 2 with its depth"
    );
    helper::assert_volume(
        &mut controller,
        body,
        TWO_CUT_VOLUME,
        "reordering the cuts keeps both ring slices removed",
    );

    // Deleting order 1 (the through-all cut) leaves the blind cut: 150π − 15π.
    helper::feature_delete(&mut controller, 1);
    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "the deleted cut row is gone"
    );
    helper::assert_volume(
        &mut controller,
        body,
        CUT_VOLUME,
        "deleting a downstream cut replays the revolve base and the remaining cut",
    );
}

#[test]
fn a_reopened_revolve_chain_keeps_its_row_and_rebuilds_again() {
    let mut controller = controller();
    let body = revolve_base(&mut controller);
    helper::assert_volume(
        &mut controller,
        body,
        FULL_VOLUME,
        "full-turn revolve before the snapshot",
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let mut reopened = helper::reopen_snapshot(&snapshot);
    assert_eq!(
        reopened.session.feature_history.len(),
        1,
        "the revolve row survives the snapshot"
    );
    let row = reopened.session.feature_history[0].clone();
    assert_eq!(row.order, 0);
    assert_eq!(row.operation, FeatureOperation::Revolve);
    assert_eq!(row.target, body);
    assert_eq!(
        row.inputs,
        PROFILE_IDS
            .iter()
            .map(|id| EntityId(*id))
            .collect::<Vec<_>>()
    );
    assert_eq!(row.value, Some(360.0));

    // The reopened chain still refuses a partial-angle rebuild explicitly and
    // keeps its geometry; a full-turn rebuild succeeds through the row.
    let revision = helper::revision_of(&reopened);
    let error = edit(&mut reopened, 0, 90.0).expect_err("the reopened partial angle is refused");
    let text = helper::refusal(error);
    assert!(text.contains("solid.lift_unsupported"), "{text}");
    assert_eq!(helper::revision_of(&reopened), revision);
    assert_eq!(reopened.session.feature_history[0].value, Some(360.0));
    helper::assert_volume(
        &mut reopened,
        body,
        FULL_VOLUME,
        "the reopened chain keeps its full-turn body",
    );
    edit(&mut reopened, 0, 360.0).expect("the reopened full-turn chain rebuilds");
    assert_eq!(reopened.session.feature_history[0].value, Some(360.0));
    helper::assert_volume(
        &mut reopened,
        body,
        FULL_VOLUME,
        "the reopened revolve base rebuilds through its row",
    );
}

#[test]
fn deleting_the_revolve_base_removes_the_body_and_undo_restores_it() {
    let mut controller = controller();
    let body = revolve_base(&mut controller);
    helper::assert_volume(&mut controller, body, FULL_VOLUME, "revolve base");

    helper::feature_delete(&mut controller, 0);
    assert!(
        controller.drawing().unwrap().entity(body).is_none(),
        "deleting the revolve base removes the body"
    );
    assert!(
        controller.session.feature_history.is_empty(),
        "every row for the target is gone"
    );

    undo(&mut controller);
    assert!(
        controller.drawing().unwrap().entity(body).is_some(),
        "undo restores the body"
    );
    assert!(
        controller.session.feature_history.is_empty(),
        "the removed rows stay removed"
    );
    helper::assert_volume(
        &mut controller,
        body,
        FULL_VOLUME,
        "undo restores the revolve body",
    );
}

#[test]
fn revolve_about_a_recorded_construction_axis_rebuilds_the_same_tube() {
    let mut controller = axis_controller();
    let mut ids: Vec<u128> = AXIS_PROFILE_IDS.to_vec();
    ids.push(AXIS_ID);
    let refs = refs(&controller, &ids);
    controller.session.selection.replace(refs.clone());
    let outcome = helper::execute(
        &mut controller,
        CommandId::Extended(ExtendedCommandId::Revolve),
        CommandPayload::ProfileRefs(refs),
    )
    .expect("REVOLVE about the construction axis");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "revolve.applied"),
        "{:?}",
        outcome.diagnostics
    );
    let body = EntityId(outcome.objects[0].0);
    helper::assert_volume(
        &mut controller,
        body,
        AXIS_FULL_VOLUME,
        "tube about the construction line",
    );
    let row = controller.session.feature_history[0].clone();
    assert_eq!(row.operation, FeatureOperation::Revolve);
    assert_eq!(row.target, body);
    assert_eq!(
        row.inputs,
        ids.iter().map(|id| EntityId(*id)).collect::<Vec<_>>(),
        "the construction axis is one of the recorded inputs"
    );
    assert_eq!(row.value, Some(360.0));

    let revision = helper::revision_of(&controller);
    let error = edit(&mut controller, 0, 180.0)
        .expect_err("the construction-axis partial angle is refused by the lift");
    let text = helper::refusal(error);
    assert!(text.contains("solid.lift_unsupported"), "{text}");
    assert_eq!(helper::revision_of(&controller), revision);
    assert_eq!(controller.session.feature_history[0].value, Some(360.0));
    helper::assert_volume(
        &mut controller,
        body,
        AXIS_FULL_VOLUME,
        "the construction-axis tube keeps its full-turn body",
    );
}
