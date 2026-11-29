#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn ent(id: u128, geometry: SemanticGeometry, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: order,
    }
}
pub(crate) fn build(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([0u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}
pub(crate) fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn select(session: &mut SessionState, ids: &[u128]) {
    session
        .selection
        .replace(ids.iter().map(|id| ref_of(*id)).collect::<Vec<_>>());
}
pub(crate) fn exec(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: Draw2Payload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(id, CommandPayload::Draw2(Box::new(payload))),
    )
}
pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn entity(app: &Application, id: u128) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .cloned()
        .expect("entity must exist")
}
pub(crate) fn assert_refused_unchanged(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: Draw2Payload,
    code: &str,
) {
    let before = revision(app);
    let depth = undo_depth(app);
    let error = exec(app, session, id, payload).expect_err("must be refused");
    let text = error.to_string();
    assert!(text.contains(code), "expected {code}, got {text}");
    assert_eq!(
        revision(app),
        before,
        "a refusal must not bump the revision"
    );
    assert_eq!(undo_depth(app), depth, "a refusal must not record undo");
}
pub(crate) fn undo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
}

// ---------------------------------------------------------------- SOLID ----
#[test]
pub(crate) fn solid_creates_a_filled_triangle_and_a_quad() {
    let (mut app, mut session) = build(Vec::new());
    let outcome = exec(
        &mut app,
        &mut session,
        CommandId::Solid,
        Draw2Payload::Solid {
            points: vec![p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0), p3(0.0, 4.0, 0.0)],
        },
    )
    .unwrap();
    let id = outcome.objects[0].0;
    let stored = entity(&app, id);
    assert_eq!(stored.object.type_key, "AcDbSolid");
    match stored.geometry {
        SemanticGeometry::Mesh(mesh) => {
            assert_eq!(mesh.vertices.len(), 3);
            assert_eq!(mesh.triangles, vec![[0, 1, 2]]);
            assert_eq!(mesh.normals.len(), 3);
        }
        other => panic!("SOLID must store a Mesh, got {other:?}"),
    }

    let outcome = exec(
        &mut app,
        &mut session,
        CommandId::Solid,
        Draw2Payload::Solid { points: square() },
    )
    .unwrap();
    let id = outcome.objects[0].0;
    match entity(&app, id).geometry {
        SemanticGeometry::Mesh(mesh) => {
            assert_eq!(mesh.triangles, vec![[0, 1, 2], [0, 2, 3]]);
        }
        other => panic!("SOLID must store a Mesh, got {other:?}"),
    }
    assert_eq!(undo_depth(&app), 2);
}
pub(crate) fn square() -> Vec<Point3> {
    vec![
        p3(0.0, 0.0, 0.0),
        p3(4.0, 0.0, 0.0),
        p3(4.0, 4.0, 0.0),
        p3(0.0, 4.0, 0.0),
    ]
}
#[test]
pub(crate) fn solid_refuses_point_count_crossing_planarity_and_area() {
    let (mut app, mut session) = build(Vec::new());
    assert_refused_unchanged(
        &mut app,
        &mut session,
        CommandId::Solid,
        Draw2Payload::Solid {
            points: vec![p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)],
        },
        "solid.point_count",
    );
    assert_refused_unchanged(
        &mut app,
        &mut session,
        CommandId::Solid,
        Draw2Payload::Solid {
            points: vec![
                p3(0.0, 0.0, 0.0),
                p3(4.0, 4.0, 0.0),
                p3(4.0, 0.0, 0.0),
                p3(0.0, 4.0, 0.0),
            ],
        },
        "solid.self_crossing",
    );
    assert_refused_unchanged(
        &mut app,
        &mut session,
        CommandId::Solid,
        Draw2Payload::Solid {
            points: vec![p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 1.0), p3(0.0, 2.0, 0.0)],
        },
        "solid.not_planar",
    );
    assert_refused_unchanged(
        &mut app,
        &mut session,
        CommandId::Solid,
        Draw2Payload::Solid {
            points: vec![p3(0.0, 0.0, 0.0), p3(1.0, 1.0, 0.0), p3(2.0, 2.0, 0.0)],
        },
        "solid.zero_area",
    );
}

// ---------------------------------------------------------------- HELIX ----
#[test]
pub(crate) fn helix_builds_a_flat_spiral_with_the_requested_turns() {
    let (mut app, mut session) = build(Vec::new());
    let outcome = exec(
        &mut app,
        &mut session,
        CommandId::Helix,
        Draw2Payload::Helix {
            base: p3(1.0, 2.0, 0.0),
            radius: 3.0,
            turns: 2.0,
            height: 0.0,
        },
    )
    .unwrap();
    let stored = entity(&app, outcome.objects[0].0);
    match stored.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => {
            assert_eq!(points.len(), 2 * 64 + 1, "64 segments per turn");
            assert_eq!(bulges.len(), points.len());
            assert!(!closed);
            assert!((points[0].x - 1.0).abs() < 1e-12);
            assert!((points[0].y - 2.0).abs() < 1e-12);
            let last = points[points.len() - 1];
            assert!((last.x - 4.0).abs() < 1e-9, "spiral ends at base + radius");
            assert!((last.y - 2.0).abs() < 1e-9);
        }
        other => panic!("HELIX must store a Polyline, got {other:?}"),
    }
}
#[test]
pub(crate) fn helix_refuses_degenerate_inputs_and_the_3d_spring() {
    let (mut app, mut session) = build(Vec::new());
    for (radius, turns, height, code) in [
        (0.0, 1.0, 0.0, "helix.invalid_radius"),
        (1.0, 0.0, 0.0, "helix.invalid_turns"),
        (1.0, 1.0, -1.0, "helix.invalid_height"),
        (1.0, 1.0, 2.0, "helix.3d_not_implemented"),
    ] {
        let before = revision(&app);
        let error = exec(
            &mut app,
            &mut session,
            CommandId::Helix,
            Draw2Payload::Helix {
                base: p3(0.0, 0.0, 0.0),
                radius,
                turns,
                height,
            },
        )
        .expect_err("must be refused");
        assert!(error.to_string().contains(code), "{}", error);
        assert_eq!(revision(&app), before);
    }
}

// ---------------------------------------------------------------- MLINE ----
#[test]
pub(crate) fn mline_creates_two_parallel_lines_at_the_spacing() {
    let (mut app, mut session) = build(Vec::new());
    let outcome = exec(
        &mut app,
        &mut session,
        CommandId::Mline,
        Draw2Payload::Mline {
            spacing: Some(2.0),
            offset: 0.0,
            points: vec![p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)],
        },
    )
    .unwrap();
    assert_eq!(outcome.objects.len(), 2);
    let mut ys: Vec<f64> = outcome
        .objects
        .iter()
        .map(|object| match entity(&app, object.0).geometry {
            SemanticGeometry::Line { start, .. } => start.y,
            other => panic!("expected a line, got {other:?}"),
        })
        .collect();
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(ys, vec![-1.0, 1.0]);
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn mline_reads_the_current_mlstyle_spacing_and_applies_the_offset() {
    let (mut app, mut session) = build(Vec::new());
    exec(
        &mut app,
        &mut session,
        CommandId::MlStyle,
        Draw2Payload::MlStyle(MlStyleCommand::Set {
            name: "WALL".into(),
            spacing: 3.0,
        }),
    )
    .unwrap();
    let outcome = exec(
        &mut app,
        &mut session,
        CommandId::Mline,
        Draw2Payload::Mline {
            spacing: None,
            offset: 0.5,
            points: vec![p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)],
        },
    )
    .unwrap();
    let mut ys: Vec<f64> = outcome
        .objects
        .iter()
        .map(|object| match entity(&app, object.0).geometry {
            SemanticGeometry::Line { start, .. } => start.y,
            other => panic!("expected a line, got {other:?}"),
        })
        .collect();
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!((ys[0] - (-1.0)).abs() < 1e-12, "got {ys:?}");
    assert!((ys[1] - 2.0).abs() < 1e-12, "got {ys:?}");
}
#[test]
pub(crate) fn mline_miters_a_multi_segment_baseline() {
    let (mut app, mut session) = build(Vec::new());
    let outcome = exec(
        &mut app,
        &mut session,
        CommandId::Mline,
        Draw2Payload::Mline {
            spacing: Some(2.0),
            offset: 0.0,
            points: vec![p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), p3(10.0, 10.0, 0.0)],
        },
    )
    .unwrap();
    assert_eq!(
        outcome.objects.len(),
        4,
        "one LINE per element per segment (two elements, two segments)"
    );
    let segments: Vec<((f64, f64), (f64, f64))> = outcome
        .objects
        .iter()
        .map(|object| match &entity(&app, object.0).geometry {
            SemanticGeometry::Line { start, end } => ((start.x, start.y), (end.x, end.y)),
            other => panic!("expected a line, got {other:?}"),
        })
        .collect();
    let near = |point: (f64, f64), target: (f64, f64)| {
        (point.0 - target.0).abs() < 1e-9 && (point.1 - target.1).abs() < 1e-9
    };
    // The +1 element turns at the intersection of its two offset lines (9,1);
    // the -1 element at (11,-1). A bevelled or unjoined corner would end at
    // (10,1)/(10,-1) and leave a notch.
    assert!(
        segments
            .iter()
            .any(|(start, end)| near(*start, (0.0, 1.0)) && near(*end, (9.0, 1.0))),
        "{segments:?}"
    );
    assert!(
        segments
            .iter()
            .any(|(start, end)| near(*start, (9.0, 1.0)) && near(*end, (9.0, 10.0))),
        "{segments:?}"
    );
    assert!(
        segments
            .iter()
            .any(|(start, end)| near(*start, (0.0, -1.0)) && near(*end, (11.0, -1.0))),
        "{segments:?}"
    );
    assert!(
        segments
            .iter()
            .any(|(start, end)| near(*start, (11.0, -1.0)) && near(*end, (11.0, 10.0))),
        "{segments:?}"
    );
    assert_eq!(undo_depth(&app), 1, "one transaction / one undo step");
}
