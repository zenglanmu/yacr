
/// The rectangle profile of the base is 40 × 30 in z = 0.
const BASE_LINE_IDS: [u128; 4] = [1, 2, 3, 4];
/// The second target: 20 × 10 at x ∈ [100, 120], y ∈ [0, 10], extruded 5.
const SECOND_LINE_IDS: [u128; 4] = [5, 6, 7, 8];
const SECOND_EXTRUDE_DISTANCE: f64 = 5.0;
const SECOND_VOLUME: f64 = 20.0 * 10.0 * SECOND_EXTRUDE_DISTANCE;
/// The cut circle: r = 5 centred at (20, 15) in the z = 0 plane.
const CUT_RADIUS: f64 = 5.0;
const CUT_CENTER_X: f64 = 20.0;
const CUT_CENTER_Y: f64 = 15.0;
const CUT_DEPTH: f64 = 8.0;
/// The default `SHELLBOX` wall is 10 % of the smallest extent (20) → 2.
const DEFAULT_WALL: f64 = 2.0;
/// The edited wall, the reopened edit, and an over-thick wall accepted by the
/// `FEATUREEDIT` value rule but refused by the shell extent rule.
const EDITED_WALL: f64 = 3.0;
const REOPENED_WALL: f64 = 4.0;
const OVER_WALL: f64 = 1000.0;
/// Invalid walls refused by `FEATUREEDIT`'s own `feature.edit_value` rule.
const INVALID_WALLS: [f64; 5] = [0.0, -1.0, f64::NAN, f64::INFINITY, 1_000_000.1];

const RECTANGLE_EDGES: [([f64; 3], [f64; 3]); 4] = [
    ([0.0, 0.0, 0.0], [40.0, 0.0, 0.0]),
    ([40.0, 0.0, 0.0], [40.0, 30.0, 0.0]),
    ([40.0, 30.0, 0.0], [0.0, 30.0, 0.0]),
    ([0.0, 30.0, 0.0], [0.0, 0.0, 0.0]),
];
const SECOND_RECTANGLE_EDGES: [([f64; 3], [f64; 3]); 4] = [
    ([100.0, 0.0, 0.0], [120.0, 0.0, 0.0]),
    ([120.0, 0.0, 0.0], [120.0, 10.0, 0.0]),
    ([120.0, 10.0, 0.0], [100.0, 10.0, 0.0]),
    ([100.0, 10.0, 0.0], [100.0, 0.0, 0.0]),
];

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn profile_refs(controller: &HostController, line_ids: &[u128]) -> Vec<SelectionRef> {
    let document = controller.document_id;
    line_ids
        .iter()
        .map(|id| SelectionRef {
            document,
            entity: EntityId(*id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect()
}

fn select_entities(controller: &mut HostController, ids: &[EntityId]) {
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

/// Run `EXTRUDE` over the four given rectangle lines at `distance` and return
/// the new base body's id.
fn extrude_profile(controller: &mut HostController, line_ids: &[u128], distance: f64) -> EntityId {
    let refs = profile_refs(controller, line_ids);
    controller.session.selection.replace(refs.clone());
    controller
        .session
        .set_tool_parameter(ToolParameter::ExtrudeDistance, ToolValue::Number(distance))
        .expect("a positive extrude distance is legal");
    let outcome = helper::execute(
        controller,
        CommandId::Extended(ExtendedCommandId::Extrude),
        CommandPayload::ProfileRefs(refs),
    )
    .expect("EXTRUDE");
    assert_eq!(outcome.objects.len(), 1, "one new base body");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "extrude.applied"),
        "the extrusion reports success: {:?}",
        outcome.diagnostics
    );
    EntityId(outcome.objects[0].0)
}

/// Create a circle profile at z = 0 with the given centre and radius.
fn create_circle_profile(
    controller: &mut HostController,
    center_x: f64,
    center_y: f64,
    radius: f64,
) -> EntityId {
    let outcome = helper::execute(
        controller,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![
            p(center_x, center_y, 0.0),
            p(center_x + radius, center_y, 0.0),
        ]),
    )
    .expect("CIRCLE");
    assert_eq!(outcome.objects.len(), 1, "one circle profile");
    EntityId(outcome.objects[0].0)
}

/// Run `SHELLBOX` over the current whole-body selection.
fn shell_selected(controller: &mut HostController) -> CommandOutcome {
    helper::execute(
        controller,
        CommandId::Extended(ExtendedCommandId::Shell),
        CommandPayload::None,
    )
    .expect("SHELLBOX")
}

fn try_feature_edit(
    controller: &mut HostController,
    order: u32,
    value: f64,
) -> cad_domain::CadResult<CommandOutcome> {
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

fn feature_edit(controller: &mut HostController, order: u32, value: f64) -> CommandOutcome {
    try_feature_edit(controller, order, value).expect("FEATUREEDIT")
}

fn face_count(brep: &BrepData) -> usize {
    brep.shells.iter().map(|shell| shell.faces.len()).sum()
}

/// The volume of the base box hollowed out with a wall and the default `+Z`
/// opening: the cavity box extends one wall past the top, so the removed part
/// is `(40 − 2w) × (30 − 2w) × (20 − w)`.
fn shell_volume(wall: f64) -> f64 {
    let base = helper::base_volume();
    let cavity = (helper::RECT_WIDTH - 2.0 * wall)
        * (helper::RECT_HEIGHT - 2.0 * wall)
        * (helper::EXTRUDE_DISTANCE - wall);
    base - cavity
}

/// The volume of the shelled box after a blind bottom cut of the CUT_RADIUS
/// circle at (20, 15): the circle lies inside the cavity footprint, so only
/// the bottom slab (height = wall, since wall < CUT_DEPTH) is removed.
fn shell_cut_volume(wall: f64) -> f64 {
    assert!(
        wall < CUT_DEPTH,
        "the fixture assumes a bottom slab thinner than the cut"
    );
    shell_volume(wall) - PI * CUT_RADIUS * CUT_RADIUS * wall
}

fn assert_shell_row(controller: &HostController, body: EntityId, order: u32, wall: f64) {
    let row = controller
        .session
        .feature_history
        .iter()
        .find(|row| row.order == order)
        .unwrap_or_else(|| panic!("no shell row at order {order}"));
    assert_eq!(row.operation, FeatureOperation::Shell);
    assert_eq!(row.target, body);
    assert!(
        row.inputs.is_empty(),
        "a shell row records no profile inputs: {:?}",
        row.inputs
    );
    assert_eq!(row.value, Some(wall), "the shell row keeps the wall");
    assert!(!row.symmetric, "a shell row is not symmetric");
    assert!(!row.suppressed, "the shell row is not suppressed");
}

/// Assert the stored B-rep is one shell with the cavity's inner faces and keeps
/// the kernel record (a single unplaced shell result).
fn assert_shell_brep(brep: &BrepData, context: &str) {
    assert_eq!(brep.shells.len(), 1, "{context}: one shell");
    assert!(
        face_count(brep) > 6,
        "{context}: the cavity adds inner faces ({} faces)",
        face_count(brep)
    );
    assert!(
        brep.kernel_record.is_some(),
        "{context}: the shelled body keeps its kernel record"
    );
}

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

/// A controller with the same injected real modeler/tessellator as the r177
/// fixture, holding both the 40 × 30 base rectangle (ids 1..4) and the
/// 20 × 10 second target rectangle (ids 5..8).
fn two_rectangle_controller() -> HostController {
    let mut controller = helper::base_controller();
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer 0");
    for (index, (a, b)) in RECTANGLE_EDGES.iter().enumerate() {
        builder
            .insert_entity(line_entity(BASE_LINE_IDS[index], *a, *b))
            .expect("base rectangle line");
    }
    for (index, (a, b)) in SECOND_RECTANGLE_EDGES.iter().enumerate() {
        builder
            .insert_entity(line_entity(SECOND_LINE_IDS[index], *a, *b))
            .expect("second rectangle line");
    }
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().expect("drawing"));
    controller
}

/// Build the real `EXTRUDE 20` + default `SHELLBOX` chain (wall 2, volume 7152)
/// and return the controller and the body.
fn base_with_shell() -> (HostController, EntityId) {
    let mut controller = helper::base_controller();
    let body = extrude_profile(&mut controller, &BASE_LINE_IDS, helper::EXTRUDE_DISTANCE);
    helper::assert_volume(
        &mut controller,
        body,
        helper::base_volume(),
        "extruded base before SHELLBOX",
    );
    select_entities(&mut controller, &[body]);
    let outcome = shell_selected(&mut controller);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "shell.applied"),
        "the shell applies: {:?}",
        outcome.diagnostics
    );
    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "base extrude + shell rows"
    );
    assert_shell_row(&controller, body, 1, DEFAULT_WALL);
    helper::assert_volume(
        &mut controller,
        body,
        shell_volume(DEFAULT_WALL),
        "shell chain before FEATUREEDIT",
    );
    (controller, body)
}

#[test]
fn shellbox_on_an_extruded_box_records_the_shell_row_and_volume() {
    let mut controller = helper::base_controller();
    let body = extrude_profile(&mut controller, &BASE_LINE_IDS, helper::EXTRUDE_DISTANCE);
    helper::assert_volume(
        &mut controller,
        body,
        helper::base_volume(),
        "extruded base",
    );
    let before_revision = helper::revision_of(&controller);
    let before_undo = helper::undo_depth(&controller);
    let before_brep = helper::stored_brep(&controller, body);

    select_entities(&mut controller, &[body]);
    let outcome = shell_selected(&mut controller);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "shell.applied"
                && diagnostic.message.contains("+Z")
                && diagnostic.message.contains("with a 2 wall")),
        "the shell success names the default +Z opening and the computed wall: {:?}",
        outcome.diagnostics
    );
    helper::assert_history_step(&controller, before_revision, before_undo, 1, "SHELLBOX");

    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "the base extrude and the shell are the two history rows"
    );
    helper::assert_base_row(&controller, body, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&controller, body, 1, DEFAULT_WALL);

    let brep = helper::stored_brep(&controller, body);
    assert_shell_brep(&brep, "SHELLBOX on an extruded box");
    assert_ne!(brep, before_brep, "the shelled body changed the base B-rep");

    helper::assert_volume(
        &mut controller,
        body,
        shell_volume(DEFAULT_WALL),
        "shelled extruded box volume (default +Z opening)",
    );
    let closed = helper::base_volume() - 36.0 * 26.0 * 16.0;
    assert!(
        (shell_volume(DEFAULT_WALL) - closed).abs() > 100.0,
        "an open top (7152) differs from a closed cavity (9024): {} vs {closed}",
        shell_volume(DEFAULT_WALL)
    );
}

#[test]
fn feature_edit_of_the_shell_row_thickens_the_real_wall() {
    let (mut controller, body) = base_with_shell();
    let before_revision = helper::revision_of(&controller);
    let before_undo = helper::undo_depth(&controller);

    let outcome = feature_edit(&mut controller, 1, EDITED_WALL);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(body.0)],
        "the rebuilt shell replaces the target body"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.edited"),
        "the edit reports feature.edited: {:?}",
        outcome.diagnostics
    );
    helper::assert_history_step(
        &controller,
        before_revision,
        before_undo,
        1,
        "FEATUREEDIT shell",
    );

    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "the rebuild keeps the base and shell rows"
    );
    helper::assert_base_row(&controller, body, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&controller, body, 1, EDITED_WALL);

    let brep = helper::stored_brep(&controller, body);
    assert_shell_brep(&brep, "FEATUREEDIT shell wall 3");

    helper::assert_volume(
        &mut controller,
        body,
        shell_volume(EDITED_WALL),
        "edited shell wall 3 volume (default +Z opening)",
    );
    let closed = helper::base_volume() - 34.0 * 24.0 * 14.0;
    assert!(
        (shell_volume(EDITED_WALL) - closed).abs() > 100.0,
        "the rebuilt cavity still opens through the top (10128), not closed (12576): {} vs {closed}",
        shell_volume(EDITED_WALL)
    );
}

#[test]
fn editing_the_shell_row_refuses_invalid_walls_without_writing() {
    for bad in INVALID_WALLS {
        let (mut controller, body) = base_with_shell();
        let before_brep = helper::stored_brep(&controller, body);
        let before_revision = helper::revision_of(&controller);
        let before_undo = helper::undo_depth(&controller);
        let before_history = controller.session.feature_history.clone();

        let error = try_feature_edit(&mut controller, 1, bad)
            .expect_err("an invalid edited shell wall is refused");
        let text = helper::refusal(error);
        assert!(
            text.starts_with("feature.edit_value:"),
            "{bad}: the FEATUREEDIT wall rule must refuse before the rebuild: {text}"
        );
        assert!(text.contains("shell wall"), "{bad}: {text}");
        assert!(
            !text.starts_with("shell.wall_too_large:"),
            "{bad}: the refusal must not come from the shell extent rule: {text}"
        );

        assert_eq!(
            helper::revision_of(&controller),
            before_revision,
            "{bad} must not write a revision"
        );
        assert_eq!(
            helper::undo_depth(&controller),
            before_undo,
            "{bad} must not push undo"
        );
        assert_eq!(
            helper::stored_brep(&controller, body),
            before_brep,
            "{bad} must not change the body"
        );
        assert_eq!(
            controller.session.feature_history, before_history,
            "{bad} must not change the history"
        );
    }

    // The over-thick wall passes FEATUREEDIT's finite/positive/upper-bound rule
    // (1000 ≤ 1e6) and is refused by the shell extent check (20 ≤ 2·1000) before
    // the cavity kernel call; nothing is written.
    let (mut controller, body) = base_with_shell();
    let before_brep = helper::stored_brep(&controller, body);
    let before_revision = helper::revision_of(&controller);
    let before_undo = helper::undo_depth(&controller);
    let before_history = controller.session.feature_history.clone();

    let error = try_feature_edit(&mut controller, 1, OVER_WALL)
        .expect_err("an over-thick wall does not fit the base box");
    let text = helper::refusal(error);
    assert!(
        text.starts_with("shell.wall_too_large:"),
        "{OVER_WALL}: {text}"
    );
    assert!(
        !text.starts_with("feature.edit_value:"),
        "{OVER_WALL}: the value passes FEATUREEDIT validation and the extent rule refuses: {text}"
    );
    assert_eq!(
        helper::revision_of(&controller),
        before_revision,
        "the refused rebuild must not write a revision"
    );
    assert_eq!(
        helper::undo_depth(&controller),
        before_undo,
        "the refused rebuild must not push undo"
    );
    assert_eq!(
        helper::stored_brep(&controller, body),
        before_brep,
        "the refused rebuild must not change the body"
    );
    assert_eq!(
        controller.session.feature_history, before_history,
        "the refused rebuild must not change the history"
    );
}
