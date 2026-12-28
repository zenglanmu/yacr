//! `SHELLBOX` opening-face history: a non-default opening is recorded on the
//! applied shell row and every rebuild path (`FEATUREEDIT`, suppression, rollback)
//! replays that opening instead of hard-coding the default `+Z` top face.
//!
//! The fake modeler answers every extrusion/primitive/subtract with the unit
//! box and logs the cavity `PrimitiveSpec`, so the opening face is pinned by
//! the cavity's exact extents while the command/rebuild layer is tested without
//! the real kernel.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, FeatureOperation, Layer};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, PrimitiveSpec, SolidModeler, SolidOperation,
    SolidOutcome, SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

use super::solids::unit_box;

const BASE_DISTANCE: f64 = 5.0;
/// The unit box's default wall is 10 % of its smallest extent (1) → 0.1.
const DEFAULT_WALL: f64 = 0.1;

#[derive(Default)]
struct ShellOpeningModeler {
    primitives: Arc<Mutex<Vec<PrimitiveSpec>>>,
    booleans: Arc<Mutex<Vec<BooleanOp>>>,
    extrudes: Arc<Mutex<usize>>,
}

impl SolidModeler for ShellOpeningModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.shell-opening".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec![
                "primitives.box".into(),
                "booleans".into(),
                "extrude.profile".into(),
            ],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::all(),
            booleans: true,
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
        match &request.operation {
            SolidOperation::Primitive { spec } => {
                self.primitives.lock().expect("primitive log").push(*spec);
            }
            SolidOperation::Boolean { op, .. } => {
                self.booleans.lock().expect("boolean log").push(*op);
            }
            SolidOperation::ExtrudeProfile { .. } => {
                *self.extrudes.lock().expect("extrude log") += 1;
            }
            other => panic!("unexpected kernel call {other:?}"),
        }
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: unit_box(),
                diagnostics: Vec::new(),
            }),
        })
    }
}

fn line_entity(id: u128, start: Point3, end: Point3) -> DbEntity {
    ent(id, SemanticGeometry::Line { start, end }, id as i64)
}

/// A 2 × 3 rectangle at z = 0 (ids 1..4) plus the logging shell modeler.
fn app_with_rectangle() -> (Application, SessionState, ShellOpeningModeler) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    for (id, start, end) in [
        (1u128, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0)),
        (2, p3(2.0, 0.0, 0.0), p3(2.0, 3.0, 0.0)),
        (3, p3(2.0, 3.0, 0.0), p3(0.0, 3.0, 0.0)),
        (4, p3(0.0, 3.0, 0.0), p3(0.0, 0.0, 0.0)),
    ] {
        builder
            .insert_entity(line_entity(id, start, end))
            .expect("profile line");
    }
    let (mut app, session, _) = app_from_builder(builder);
    let modeler = ShellOpeningModeler::default();
    app.set_solid_modeler(Some(Arc::new(ShellOpeningModeler {
        primitives: modeler.primitives.clone(),
        booleans: modeler.booleans.clone(),
        extrudes: modeler.extrudes.clone(),
    })));
    (app, session, modeler)
}

fn extrude_base(app: &mut Application, session: &mut SessionState) -> EntityId {
    let refs: Vec<SelectionRef> = (1..=4).map(ref_of).collect();
    session.selection = SelectionSet::from_refs(refs.clone());
    session
        .set_tool_parameter(
            ToolParameter::ExtrudeDistance,
            ToolValue::Number(BASE_DISTANCE),
        )
        .expect("the extrude distance is legal");
    let outcome = execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::Extrude),
        CommandPayload::ProfileRefs(refs),
    )
    .expect("EXTRUDE");
    assert_eq!(outcome.objects.len(), 1, "one base body");
    EntityId(outcome.objects[0].0)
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

fn select_face(
    app: &Application,
    session: &mut SessionState,
    id: EntityId,
    axis: usize,
    positive: bool,
) {
    let face = face_source(app, id, axis, positive);
    session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(1),
        entity: id,
        instance: InstancePath::default(),
        sub_element: Some(face),
    }]);
}

fn shell_selected(app: &mut Application, session: &mut SessionState) -> CommandOutcome {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::Shell),
        CommandPayload::None,
    )
    .expect("SHELLBOX")
}

fn base_with_side_shell(
    axis: usize,
    positive: bool,
) -> (Application, SessionState, ShellOpeningModeler, EntityId) {
    let (mut app, mut session, modeler) = app_with_rectangle();
    let body = extrude_base(&mut app, &mut session);
    select_face(&app, &mut session, body, axis, positive);
    let outcome = shell_selected(&mut app, &mut session);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "shell.applied"),
        "the shell applies: {:?}",
        outcome.diagnostics
    );
    (app, session, modeler, body)
}

fn feature_edit(
    app: &mut Application,
    session: &mut SessionState,
    order: u32,
    value: f64,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order,
            value,
            mode: None,
        }),
    )
}

/// The last logged cavity box as `(origin, length, width, height)`.
fn last_cavity(modeler: &ShellOpeningModeler) -> (Point3, f64, f64, f64) {
    let primitives = modeler.primitives.lock().expect("primitive log");
    let PrimitiveSpec::Box {
        origin,
        length,
        width,
        height,
    } = *primitives.last().expect("a cavity box was sent")
    else {
        panic!("the cavity must be a box primitive");
    };
    (origin, length, width, height)
}

fn assert_cavity(modeler: &ShellOpeningModeler, opening: &str, wall: f64) {
    let (origin, length, width, height) = last_cavity(modeler);
    let (axis, positive) = match opening {
        "+X" => (0, true),
        "-X" => (0, false),
        "+Y" => (1, true),
        "-Y" => (1, false),
        "+Z" => (2, true),
        "-Z" => (2, false),
        other => panic!("unknown opening label {other}"),
    };
    let mut low = [wall, wall, wall];
    let mut high = [1.0 - wall, 1.0 - wall, 1.0 - wall];
    if positive {
        high[axis] = 1.0 + wall;
    } else {
        low[axis] = -wall;
    }
    let expected_origin = Point3 {
        x: low[0],
        y: low[1],
        z: low[2],
    };
    let expected_size = [high[0] - low[0], high[1] - low[1], high[2] - low[2]];
    assert!(
        (origin.x - expected_origin.x).abs() < 1e-9
            && (origin.y - expected_origin.y).abs() < 1e-9
            && (origin.z - expected_origin.z).abs() < 1e-9,
        "{opening}: origin {origin:?} vs {:?}",
        expected_origin
    );
    assert!(
        (length - expected_size[0]).abs() < 1e-9
            && (width - expected_size[1]).abs() < 1e-9
            && (height - expected_size[2]).abs() < 1e-9,
        "{opening}: size ({length}, {width}, {height}) vs ({}, {}, {})",
        expected_size[0],
        expected_size[1],
        expected_size[2]
    );
}

#[test]
fn shellbox_records_a_selected_side_opening_and_opens_that_face() {
    let (_, session, modeler, body) = base_with_side_shell(0, true);
    let row = &session.feature_history[1];
    assert_eq!(row.operation, FeatureOperation::Shell);
    assert_eq!(row.target, body);
    assert!(row.inputs.is_empty());
    assert_eq!(row.value, Some(DEFAULT_WALL));
    assert_eq!(row.opening.as_deref(), Some("+X"));
    assert!(!row.symmetric);
    assert_cavity(&modeler, "+X", DEFAULT_WALL);
    assert_eq!(
        *modeler.booleans.lock().expect("boolean log"),
        vec![BooleanOp::Subtract]
    );
}

#[test]
fn a_side_opening_diagnostic_names_the_removed_face() {
    let (mut app, mut session, _) = app_with_rectangle();
    let body = extrude_base(&mut app, &mut session);
    select_face(&app, &mut session, body, 0, true);
    let outcome = shell_selected(&mut app, &mut session);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "shell.applied"
                && diagnostic.message.contains("+X")),
        "the diagnostic names the removed +X face: {:?}",
        outcome.diagnostics
    );
}

#[test]
fn shellbox_without_a_face_selection_keeps_the_default_top_opening() {
    let (mut app, mut session, modeler) = app_with_rectangle();
    let body = extrude_base(&mut app, &mut session);
    session.selection = SelectionSet::from_refs([ref_of(body.0)]);
    let outcome = shell_selected(&mut app, &mut session);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("+Z")),
        "the default opening is +Z: {:?}",
        outcome.diagnostics
    );
    let row = &session.feature_history[1];
    assert!(
        row.opening.is_none(),
        "the default +Z opening must not write a row label"
    );
    assert_cavity(&modeler, "+Z", DEFAULT_WALL);
}

#[test]
fn feature_edit_rebuilds_the_recorded_side_opening_not_the_default_top() {
    let (mut app, mut session, modeler, _) = base_with_side_shell(0, true);
    let before_revision = revision(&app);
    let before_undo = app.history[&DocumentId(1)].undo_depth();
    let outcome = feature_edit(&mut app, &mut session, 1, 0.2).expect("FEATUREEDIT");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.edited"),
        "the edit reports feature.edited: {:?}",
        outcome.diagnostics
    );
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        app.history[&DocumentId(1)].undo_depth(),
        before_undo + 1,
        "one undo step"
    );
    let row = &session.feature_history[1];
    assert_eq!(row.operation, FeatureOperation::Shell);
    assert_eq!(row.value, Some(0.2));
    assert_eq!(
        row.opening.as_deref(),
        Some("+X"),
        "the edit keeps the recorded opening"
    );
    assert_eq!(
        modeler.primitives.lock().expect("primitive log").len(),
        2,
        "one cavity at SHELLBOX time and one during the rebuild"
    );
    assert_eq!(*modeler.extrudes.lock().expect("extrude log"), 2);
    assert_cavity(&modeler, "+X", 0.2);
}

#[test]
fn feature_edit_without_a_recorded_opening_rebuilds_the_default_top_opening() {
    let (mut app, mut session, modeler) = app_with_rectangle();
    let body = extrude_base(&mut app, &mut session);
    session.selection = SelectionSet::from_refs([ref_of(body.0)]);
    shell_selected(&mut app, &mut session);
    assert!(session.feature_history[1].opening.is_none());
    feature_edit(&mut app, &mut session, 1, 0.2).expect("FEATUREEDIT");
    assert!(session.feature_history[1].opening.is_none());
    assert_cavity(&modeler, "+Z", 0.2);
}

#[test]
fn feature_edit_refuses_an_unknown_recorded_opening_without_writing() {
    let (mut app, mut session, _, body) = base_with_side_shell(0, true);
    session.feature_history[1].opening = Some("sideways".into());
    let before_revision = revision(&app);
    let before_undo = app.history[&DocumentId(1)].undo_depth();
    let before_brep = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(body)
        .cloned()
        .expect("body");
    let error = feature_edit(&mut app, &mut session, 1, 0.2)
        .expect_err("an unknown opening label is refused");
    match &error {
        CadError::InvalidInput(text) => {
            assert!(text.starts_with("feature.rebuild_shell_opening:"), "{text}")
        }
        other => panic!("expected a named refusal, got {other:?}"),
    }
    assert_eq!(revision(&app), before_revision, "no revision written");
    assert_eq!(
        app.history[&DocumentId(1)].undo_depth(),
        before_undo,
        "no undo step pushed"
    );
    let after = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(body)
        .cloned()
        .expect("body");
    assert_eq!(after.geometry, before_brep.geometry, "geometry untouched");
    assert_eq!(
        session.feature_history[1].opening.as_deref(),
        Some("sideways"),
        "the failed edit keeps the row as it was"
    );
}

#[test]
fn suppress_and_unsuppress_rebuild_the_recorded_side_opening() {
    let (mut app, mut session, modeler, body) = base_with_side_shell(0, true);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureSuppress,
        CommandPayload::FeatureToggle {
            order: 1,
            suppressed: true,
        },
    )
    .expect("FEATURESUPPRESS");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.suppressed"),
        "{:?}",
        outcome.diagnostics
    );
    assert!(session.feature_history[1].suppressed);
    assert_eq!(
        session.feature_history[1].opening.as_deref(),
        Some("+X"),
        "suppression keeps the recorded opening"
    );
    assert_eq!(
        modeler.primitives.lock().expect("primitive log").len(),
        1,
        "the suppressed shell skips the cavity kernel call"
    );
    assert_eq!(*modeler.extrudes.lock().expect("extrude log"), 2);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureUnsuppress,
        CommandPayload::FeatureToggle {
            order: 1,
            suppressed: false,
        },
    )
    .expect("FEATUREUNSUPPRESS");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.unsuppressed"),
        "{:?}",
        outcome.diagnostics
    );
    assert!(!session.feature_history[1].suppressed);
    assert_eq!(session.feature_history[1].target, body);
    assert_eq!(
        session.feature_history[1].opening.as_deref(),
        Some("+X"),
        "unsuppression keeps the recorded opening"
    );
    assert_eq!(
        modeler.primitives.lock().expect("primitive log").len(),
        2,
        "unsuppressing replays the cavity"
    );
    assert_cavity(&modeler, "+X", DEFAULT_WALL);
}

#[test]
fn rollback_and_rollforward_rebuild_the_recorded_side_opening() {
    let (mut app, mut session, modeler, _) = base_with_side_shell(0, true);
    execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect("ROLLBACK");
    assert_eq!(
        session.feature_history[1].operation,
        FeatureOperation::Shell
    );
    assert_eq!(session.feature_history[1].opening.as_deref(), Some("+X"));
    assert_eq!(
        modeler.primitives.lock().expect("primitive log").len(),
        1,
        "the rolled-back shell is not evaluated"
    );
    assert_eq!(*modeler.extrudes.lock().expect("extrude log"), 2);

    execute(
        &mut app,
        &mut session,
        CommandId::RollForward,
        CommandPayload::None,
    )
    .expect("ROLLFORWARD");
    assert_eq!(session.feature_history[1].opening.as_deref(), Some("+X"));
    assert_eq!(
        modeler.primitives.lock().expect("primitive log").len(),
        2,
        "rolling forward replays the cavity"
    );
    assert_cavity(&modeler, "+X", DEFAULT_WALL);
}
