//! `INTERFERE` / `SLICE` command contracts (Round 58).
//!
//! The command/undo/refusal contracts run here over fake modelers, so the
//! command layer is pinned independently of a kernel; the real `solidcore`
//! volumes and splits are exercised by `crates/cad-cli-tools/tests/
//! solid_interfere_slice.rs`.

#![allow(unused_imports, unused_macros)]
use super::interference::{app_with, exact_body, select, with_modeler, Answer};
use super::*;
use cad_db::{DbEntity, DbObject};
use cad_domain::{
    BodyExact, BodyKind, BrepData, EntityId, ObjectId, Point3, Registration, Revision,
    SemanticGeometry, SpaceId,
};
use cad_kernel_adapter::{
    BooleanOp, MassAccuracy, ModelerCapabilities, ModelerPrimitives, PrimitiveSpec,
    SolidMassProperties, SolidModeler, SolidOperation, SolidOutcome, SolidProduct, SolidRequest,
    SolidResult,
};
use std::sync::Arc;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn line_entity(id: u128) -> DbEntity {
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
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        draw_order: id as i64,
    }
}

/// The shared interference test fixture with the two standard layers (`0` and
/// the `WALLS` layer 3) available for the layer-inheritance assertion.
fn app_with_layers(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_layout(cad_db::Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}

fn on_layer(mut entity: DbEntity, layer: u128) -> DbEntity {
    entity.layer = LayerId(layer);
    entity
}

fn interfere(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    super::execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::Interfere),
        CommandPayload::None,
    )
}

fn slice(
    app: &mut Application,
    session: &mut SessionState,
    points: Vec<Point3>,
) -> CadResult<CommandOutcome> {
    super::execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::Slice),
        CommandPayload::Points(points),
    )
}

fn solid_count(app: &Application) -> usize {
    // The shared `exact_body` fixture uses the generic `AcDbEntity` type key,
    // while the commands write `AcDb3dSolid`; count the solid Body3d semantics
    // so both the sources and the created bodies are seen.
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| {
            matches!(&entity.geometry, SemanticGeometry::Body3d(body) if body.kind == BodyKind::Solid)
        })
        .count()
}

fn stored_entity(app: &Application, id: ObjectId) -> Option<DbEntity> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .find(|entity| entity.object.id == id)
        .cloned()
}

// ---- the SLICE fake modeler ------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum SliceAnswer {
    Split,
    Empty,
}

struct SliceModeler {
    answer: SliceAnswer,
}

fn unit_box() -> BrepData {
    super::solids::unit_box()
}

impl SolidModeler for SliceModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.slice".into(),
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
            mass_properties: true,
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
        let outcome = match request.operation {
            SolidOperation::Primitive { .. } | SolidOperation::Transform { .. } => {
                SolidOutcome::Success(SolidProduct::Body {
                    brep: unit_box(),
                    diagnostics: Vec::new(),
                })
            }
            SolidOperation::Boolean { op, .. } => {
                assert_eq!(op, BooleanOp::Intersect, "SLICE asks for intersections");
                match self.answer {
                    SliceAnswer::Empty => SolidOutcome::Failed {
                        diagnostics: vec![Diagnostic {
                            object: None,
                            code: "solid.empty_result".into(),
                            message: "the fake half-space intersection is empty".into(),
                        }],
                    },
                    SliceAnswer::Split => SolidOutcome::Success(SolidProduct::Body {
                        brep: unit_box(),
                        diagnostics: Vec::new(),
                    }),
                }
            }
            SolidOperation::MassProperties { density, .. } => {
                SolidOutcome::Success(SolidProduct::Mass(SolidMassProperties {
                    volume: 0.25,
                    surface_area: 1.5,
                    centroid: p(0.25, 0.5, 0.5),
                    inertia: Some([[0.0; 3]; 3]),
                    density,
                    accuracy: MassAccuracy::Requested { relative: 1e-6 },
                }))
            }
            other => panic!("the SLICE fake modeler does not answer {other:?}"),
        };
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome,
        })
    }
}

fn with_slice_modeler(app: &mut Application, answer: SliceAnswer) {
    app.set_solid_modeler(Some(Arc::new(SliceModeler { answer })));
}

// ---- INTERFERE -------------------------------------------------------------

#[test]
fn interfere_reports_exact_overlap_volume_and_centroid_without_writing() {
    let (mut app, mut session) = app_with(vec![
        exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0)),
        exact_body(20, p(5.0, 0.0, 0.0), p(15.0, 10.0, 10.0)),
    ]);
    let _calls = with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[10, 20]);
    let before = revision(&app);
    let undo_before = app.can_undo(&DocumentId(1));
    let outcome = interfere(&mut app, &mut session).expect("INTERFERE report");

    assert!(outcome.changes.is_none(), "report-only writes nothing");
    assert_eq!(
        outcome.objects,
        vec![ObjectId(10), ObjectId(20)],
        "report-only `objects` lists the selected rows"
    );
    assert_eq!(undo_before, app.can_undo(&DocumentId(1)), "no undo entry");
    assert_eq!(revision(&app), before, "the revision does not move");
    assert_eq!(solid_count(&app), 2, "no intersection solid is created");
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.created"));
    let volume = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "interference.volume")
        .expect("volume row");
    assert!(
        volume
            .message
            .contains("INTERFERE: entities 10 and 20 intersect"),
        "{}",
        volume.message
    );
    assert!(
        volume.message.contains("volume=0.125000"),
        "{}",
        volume.message
    );
    assert!(
        volume.message.contains("surface_area=1.500000"),
        "{}",
        volume.message
    );
    assert!(
        volume
            .message
            .contains("centroid=(0.750000, 0.750000, 0.750000)"),
        "{}",
        volume.message
    );
    assert!(
        volume.message.contains("no entity is created"),
        "{}",
        volume.message
    );
}

#[test]
fn interfere_disjoint_bodies_report_no_interference() {
    let (mut app, mut session) = app_with(vec![
        exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0)),
        exact_body(20, p(20.0, 0.0, 0.0), p(30.0, 10.0, 10.0)),
    ]);
    let _calls = with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[10, 20]);
    let outcome = interfere(&mut app, &mut session).expect("INTERFERE report");
    assert!(outcome.changes.is_none());
    let none = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "interference.none")
        .expect("no-interference row");
    assert!(
        none.message
            .contains("INTERFERE: entities 10 and 20 are AABB-disjoint"),
        "{}",
        none.message
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.volume"));
}

#[test]
fn interfere_create_adds_one_intersection_solid_that_undoes_in_one_step() {
    let (mut app, mut session) = app_with_layers(vec![
        on_layer(exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0)), 3),
        exact_body(20, p(5.0, 0.0, 0.0), p(15.0, 10.0, 10.0)),
    ]);
    let _calls = with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[10, 20]);
    session
        .set_tool_parameter(ToolParameter::InterfereCreate, ToolValue::Flag(true))
        .expect("the create flag is a legal Work-mode flag");
    let outcome = interfere(&mut app, &mut session).expect("INTERFERE create");

    assert_eq!(outcome.objects.len(), 1, "one intersection solid per pair");
    let created = outcome.objects[0];
    assert_ne!(created, ObjectId(10));
    assert_ne!(created, ObjectId(20));
    assert!(outcome.changes.is_some());
    assert_eq!(solid_count(&app), 3, "two sources plus the new solid");
    let row = stored_entity(&app, created).expect("the created solid row exists");
    assert_eq!(row.object.type_key, "AcDb3dSolid");
    assert_eq!(
        row.layer,
        LayerId(3),
        "the created solid inherits the pair's FIRST entity layer"
    );
    let SemanticGeometry::Body3d(body) = &row.geometry else {
        panic!("the intersection product must be a Body3d");
    };
    assert_eq!(body.kind, BodyKind::Solid);
    assert!(matches!(body.exact, BodyExact::Exact(_)));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.created"
            && diagnostic.object == Some(created)));
    assert!(app.can_undo(&DocumentId(1)));

    super::execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(solid_count(&app), 2, "one undo removes the created solid");
    assert!(stored_entity(&app, created).is_none());
    assert!(stored_entity(&app, ObjectId(10)).is_some());
    assert!(stored_entity(&app, ObjectId(20)).is_some());

    super::execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(solid_count(&app), 3, "redo restores the created solid");
    assert!(stored_entity(&app, created).is_some());
}

#[test]
fn interfere_uses_the_same_four_pair_budget_and_creates_nothing_over_it() {
    let entities: Vec<DbEntity> = (1..=5u128)
        .map(|id| exact_body(id, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0)))
        .collect();
    let (mut app, mut session) = app_with(entities);
    let _calls = with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[1, 2, 3, 4, 5]);
    let outcome = interfere(&mut app, &mut session).expect("INTERFERE report");
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "interference.volume")
            .count(),
        4,
        "the first four pairs take the exact path"
    );
    let budget = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "interference.candidate")
        .expect("the fifth pair is over budget");
    assert!(
        budget.message.contains("interference.pair_budget"),
        "{}",
        budget.message
    );
    assert!(outcome.changes.is_none());
}

#[test]
fn interfere_refuses_empty_and_non_body_selections_by_name() {
    let (mut app, mut session) = app_with(vec![line_entity(30)]);
    let error = interfere(&mut app, &mut session).expect_err("empty selection");
    assert!(
        error.to_string().contains("interference.selection"),
        "{error}"
    );

    let (mut app, mut session) = app_with(vec![
        exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0)),
        line_entity(30),
    ]);
    select(&mut session, &[10, 30]);
    let error = interfere(&mut app, &mut session).expect_err("a LINE is not a body");
    assert!(
        error.to_string().contains("interference.not_solid"),
        "{error}"
    );
    assert_eq!(solid_count(&app), 1, "a refusal writes nothing");
}

// ---- SLICE -----------------------------------------------------------------

#[test]
fn slice_box_by_mid_plane_replaces_source_with_two_halves_and_undo_redo() {
    let (mut app, mut session) =
        app_with(vec![exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0))]);
    with_slice_modeler(&mut app, SliceAnswer::Split);
    select(&mut session, &[10]);
    let outcome = slice(
        &mut app,
        &mut session,
        vec![p(0.0, 0.0, 5.0), p(1.0, 0.0, 5.0), p(0.0, 1.0, 5.0)],
    )
    .expect("SLICE");
    assert_eq!(outcome.objects.len(), 2, "two halves");
    assert!(outcome.changes.is_some());
    assert_eq!(
        solid_count(&app),
        2,
        "the source is replaced by both halves"
    );
    assert!(
        stored_entity(&app, ObjectId(10)).is_none(),
        "source removed"
    );
    for id in &outcome.objects {
        let row = stored_entity(&app, *id).expect("half exists");
        assert_eq!(row.object.type_key, "AcDb3dSolid");
        assert_eq!(row.layer, LayerId(0), "the source layer is preserved");
        assert!(matches!(
            row.geometry,
            SemanticGeometry::Body3d(ref body) if body.kind == BodyKind::Solid
        ));
    }
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "slice.applied")
            .count(),
        2
    );
    assert!(app.can_undo(&DocumentId(1)));

    super::execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(solid_count(&app), 1, "one undo restores the source only");
    assert!(stored_entity(&app, ObjectId(10)).is_some());
    for id in &outcome.objects {
        assert!(stored_entity(&app, *id).is_none());
    }

    super::execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(solid_count(&app), 2, "redo re-splits into the two halves");
    assert!(stored_entity(&app, ObjectId(10)).is_none());
}

#[test]
fn slice_refuses_a_plane_that_does_not_split_the_solid() {
    let (mut app, mut session) =
        app_with(vec![exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0))]);
    with_slice_modeler(&mut app, SliceAnswer::Empty);
    select(&mut session, &[10]);
    let before = revision(&app);
    let error = slice(
        &mut app,
        &mut session,
        vec![p(0.0, 0.0, 20.0), p(1.0, 0.0, 20.0), p(0.0, 1.0, 20.0)],
    )
    .expect_err("a plane outside the solid does not split it");
    assert!(
        error.to_string().contains("slice.plane_no_intersection"),
        "{error}"
    );
    assert_eq!(revision(&app), before, "a refusal bumps no revision");
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(solid_count(&app), 1);
    assert!(stored_entity(&app, ObjectId(10)).is_some());
}

#[test]
fn slice_refuses_bad_plane_bad_selection_and_a_missing_modeler() {
    // Collinear plane points are refused before any kernel call.
    let (mut app, mut session) =
        app_with(vec![exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0))]);
    with_slice_modeler(&mut app, SliceAnswer::Split);
    select(&mut session, &[10]);
    let error = slice(
        &mut app,
        &mut session,
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(2.0, 0.0, 0.0)],
    )
    .expect_err("collinear points");
    assert!(
        error.to_string().contains("slice.plane_degenerate"),
        "{error}"
    );

    let error = slice(&mut app, &mut session, vec![p(0.0, 0.0, 1.0)]).expect_err("short plane");
    assert!(error.to_string().contains("slice.plane"), "{error}");

    // A LINE selection is not a solid body.
    let (mut app, mut session) = app_with(vec![line_entity(30)]);
    with_slice_modeler(&mut app, SliceAnswer::Split);
    select(&mut session, &[30]);
    let error = slice(
        &mut app,
        &mut session,
        vec![p(0.0, 0.0, 5.0), p(1.0, 0.0, 5.0), p(0.0, 1.0, 5.0)],
    )
    .expect_err("not a body");
    assert!(error.to_string().contains("slice.not_body"), "{error}");

    // Two selected solids refuse arity.
    let (mut app, mut session) = app_with(vec![
        exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0)),
        exact_body(20, p(20.0, 0.0, 0.0), p(30.0, 10.0, 10.0)),
    ]);
    with_slice_modeler(&mut app, SliceAnswer::Split);
    select(&mut session, &[10, 20]);
    let error = slice(
        &mut app,
        &mut session,
        vec![p(0.0, 0.0, 5.0), p(1.0, 0.0, 5.0), p(0.0, 1.0, 5.0)],
    )
    .expect_err("two bodies");
    assert!(error.to_string().contains("slice.selection"), "{error}");

    // No injected modeler is the stable runtime refusal.
    let (mut app, mut session) =
        app_with(vec![exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0))]);
    select(&mut session, &[10]);
    let error = slice(
        &mut app,
        &mut session,
        vec![p(0.0, 0.0, 5.0), p(1.0, 0.0, 5.0), p(0.0, 1.0, 5.0)],
    )
    .expect_err("no modeler");
    assert!(
        error
            .to_string()
            .contains("unsupported-runtime: solid-modeler"),
        "{error}"
    );
}
