//! Multi-vertex `MLEADER` creation (`PATH <count> …`), the real B-spline path
//! and the existing `MLEADEREDIT` options on a multi-vertex line.
//!
//! The legacy four-coordinate form is the two-point case and stays byte-for-byte
//! the old rule; these tests pin the new geometry, the one-transaction / one-undo
//! shape, the named refusals (budget / degenerate / non-finite / off-plane), the
//! collinear allowance, the `MLEADEREDIT` add/pathtype/remove path and the DXF
//! round trip of a created multi-vertex line.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::MLeaderStyle;
use cad_domain::MLeaderStyleId;

/// A creation payload with the typed `PATH` bends (`Some(empty)` is the
/// `PATH 2` shape; `None` is the legacy four-coordinate form).
fn payload_with_bends(
    arrow: Point3,
    landing: Point3,
    bends: &[Point3],
    path_type: Option<MLeaderPathType>,
    text: &str,
) -> CommandPayload {
    CommandPayload::MLeader {
        arrow,
        landing,
        bends: Some(bends.to_vec()),
        text: text.to_string(),
        style_name: None,
        dogleg_length: None,
        dogleg_angle: None,
        attachment: None,
        text_angle: None,
        path_type,
        content: None,
    }
}

fn edit_payload(action: MLeaderEditAction) -> CommandPayload {
    CommandPayload::MLeaderEdit(Box::new(MLeaderEditCommand { action }))
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: DocumentId(1),
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
}

#[test]
pub(crate) fn multi_vertex_line_creation_stores_every_vertex_and_undoes_in_one_step() {
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    let before = revision(&app);
    let arrow = p3(0.0, 0.0, 0.0);
    let landing = p3(10.0, 2.0, 0.0);
    let bends = [p3(3.0, 4.0, 0.0), p3(6.0, 4.0, 0.0)];
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload_with_bends(
            arrow,
            landing,
            &bends,
            Some(MLeaderPathType::StraightLineSegments),
            "Line path",
        ),
    )
    .expect("the multi-vertex LINE leader creates");

    assert_eq!(outcome.objects.len(), 1, "one MULTILEADER");
    assert_eq!(
        revision(&app),
        Revision(before.0 + 1),
        "exactly one revision / one transaction"
    );
    assert!(app.can_undo(&DocumentId(1)), "one undo step");

    let (_, leader) = the_leader(&app);
    let line = &leader.lines()[0];
    assert_eq!(
        line.points.len(),
        4,
        "arrow + 2 bends + derived dogleg start"
    );
    assert!(approx_point(line.points[0], arrow));
    assert!(approx_point(line.points[1], bends[0]));
    assert!(approx_point(line.points[2], bends[1]));
    assert!(approx_point(line.points[3], p3(9.64, 2.0, 0.0)));
    assert_eq!(
        leader.roots()[0].landing_point,
        landing,
        "the supplied last point is still the landing point"
    );
    assert_eq!(leader.text().location, landing);
    assert_eq!(
        line.path_type,
        MLeaderPathType::StraightLineSegments,
        "LINE stores the straight path type"
    );
    assert_eq!(
        line.override_flags & MLeaderLine::PATH_TYPE,
        MLeaderLine::PATH_TYPE,
        "the typed PATHTYPE option stores the per-line override"
    );
    assert!(
        leader.display().iter().any(|child| matches!(
            child,
            SemanticGeometry::Polyline { points, .. } if points == &line.points
        )),
        "the LINE path is the four-vertex polyline: {:?}",
        leader.display()
    );
    assert!(
        leader
            .display()
            .iter()
            .all(|child| !matches!(child, SemanticGeometry::Spline { .. })),
        "no spline child for a LINE creation: {:?}",
        leader.display()
    );
    let row = outcome
        .diagnostics
        .iter()
        .find(|row| row.code == "mleader.vertices")
        .expect("the multi-vertex creation reports the created vertex count");
    assert!(row.message.contains("4 vertices"), "{}", row.message);
    assert!(row.message.contains("polyline"), "{}", row.message);
    assert!(
        !outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "mleader.spline_two_vertices"),
        "a four-vertex LINE never claims the two-vertex spline limit"
    );

    // One undo step removes the whole multi-vertex leader; redo restores exactly
    // the same vertices and path type.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo is admitted");
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .model_space()
            .is_empty(),
        "undo removes the created leader"
    );
    assert_eq!(
        revision(&app),
        Revision(before.0 + 2),
        "the creation and its undo each bump the revision once"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo is admitted");
    let (_, restored) = the_leader(&app);
    assert_eq!(restored.lines()[0].points, line.points);
    assert_eq!(
        restored.lines()[0].path_type,
        MLeaderPathType::StraightLineSegments
    );
    assert_eq!(
        restored.lines()[0].override_flags & MLeaderLine::PATH_TYPE,
        MLeaderLine::PATH_TYPE
    );
}

#[test]
pub(crate) fn multi_vertex_spline_creation_builds_a_real_cubic_bspline() {
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    let arrow = p3(0.0, 0.0, 0.0);
    let landing = p3(10.0, 2.0, 0.0);
    let bends = [p3(3.0, 4.0, 0.0), p3(6.0, 4.0, 0.0)];
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload_with_bends(
            arrow,
            landing,
            &bends,
            Some(MLeaderPathType::Spline),
            "Spline path",
        ),
    )
    .expect("the multi-vertex SPLINE leader creates");
    assert_eq!(outcome.objects.len(), 1);

    let (_, leader) = the_leader(&app);
    let line = &leader.lines()[0];
    assert_eq!(line.points.len(), 4);
    assert_eq!(line.path_type, MLeaderPathType::Spline);
    assert_eq!(
        line.override_flags & MLeaderLine::PATH_TYPE,
        MLeaderLine::PATH_TYPE
    );
    assert!(
        leader.display().iter().any(|child| matches!(
            child,
            SemanticGeometry::Spline {
                degree: 3,
                control_points,
                ..
            } if control_points == &line.points
        )),
        "four vertices build a degree-3 B-spline through them: {:?}",
        leader.display()
    );
    assert!(
        leader
            .display()
            .iter()
            .all(|child| !matches!(child, SemanticGeometry::Polyline { .. })),
        "the spline path is not also emitted as a polyline: {:?}",
        leader.display()
    );
    let row = outcome
        .diagnostics
        .iter()
        .find(|row| row.code == "mleader.vertices")
        .expect("the multi-vertex spline reports the vertex count");
    assert!(row.message.contains("degree-3 B-spline"), "{}", row.message);
    assert!(row.message.contains("4 vertices"), "{}", row.message);
    assert!(
        !outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "mleader.spline_two_vertices"),
        "a real four-vertex spline is not reported as the two-vertex straight run"
    );

    // A spline **style** with typed bends (no explicit PATHTYPE) is the same
    // real spline but keeps the per-line override bit clear, so the style value
    // is what a reload resolves.
    let mut standard = MLeaderStyle::standard_metric(MLeaderStyleId(0));
    standard.path_type = MLeaderPathType::Spline;
    let (mut app, mut session) = mleader_app(Vec::new(), Some(standard));
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload_with_bends(arrow, landing, &bends, None, "Style spline"),
    )
    .expect("a spline style with typed bends creates a real spline");
    let (_, leader) = the_leader(&app);
    let line = &leader.lines()[0];
    assert_eq!(line.points.len(), 4);
    assert_eq!(line.path_type, MLeaderPathType::Spline);
    assert_eq!(
        line.override_flags & MLeaderLine::PATH_TYPE,
        0,
        "the style drives the spline path, so no per-line override is invented"
    );
    assert_eq!(leader.style().path_type, MLeaderPathType::Spline);
    assert!(leader.display().iter().any(|child| matches!(
        child,
        SemanticGeometry::Spline {
            degree: 3,
            control_points,
            ..
        } if control_points == &line.points
    )));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleader.vertices"));
}

#[test]
pub(crate) fn two_point_path_creation_matches_the_legacy_form_and_keeps_the_two_vertex_spline_note()
{
    let arrow = p3(0.0, 0.0, 0.0);
    let landing = p3(10.0, 2.0, 0.0);

    // The old four-coordinate payload and the `bends: Some(empty)` shape store
    // the same geometry, path type, mask and diagnostic codes.
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    let legacy = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload(arrow, landing, "Old"),
    )
    .expect("the legacy two-point form still creates");
    let (_, old) = the_leader(&app);
    assert_eq!(old.lines()[0].points.len(), 2);
    assert!(approx_point(old.lines()[0].points[1], p3(9.64, 2.0, 0.0)));
    assert_eq!(old.lines()[0].override_flags, 0);
    let legacy_codes: Vec<&str> = legacy
        .diagnostics
        .iter()
        .map(|row| row.code.as_str())
        .collect();
    assert!(!legacy_codes.contains(&"mleader.vertices"));

    let (mut app, mut session) = mleader_app(Vec::new(), None);
    let path_two = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload_with_bends(arrow, landing, &[], None, "Old"),
    )
    .expect("PATH 2 is the same two-point creation");
    let (_, new) = the_leader(&app);
    assert_eq!(new.lines()[0].points, old.lines()[0].points);
    assert_eq!(new.lines()[0].path_type, old.lines()[0].path_type);
    assert_eq!(new.lines()[0].override_flags, old.lines()[0].override_flags);
    assert_eq!(new.override_mask(), old.override_mask());
    assert_eq!(new.text().string, old.text().string);
    let path_two_codes: Vec<&str> = path_two
        .diagnostics
        .iter()
        .map(|row| row.code.as_str())
        .collect();
    assert_eq!(path_two_codes, legacy_codes);

    // SPLINE with two created vertices still reports the degree-1 straight run
    // (`mleader.spline_two_vertices`) and never claims a bend.
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload_with_bends(arrow, landing, &[], Some(MLeaderPathType::Spline), "Flat"),
    )
    .expect("PATH 2 SPLINE creates the degree-1 run");
    let (_, leader) = the_leader(&app);
    assert_eq!(leader.lines()[0].points.len(), 2);
    assert!(leader
        .display()
        .iter()
        .any(|child| matches!(child, SemanticGeometry::Spline { degree: 1, .. })));
    let note = outcome
        .diagnostics
        .iter()
        .find(|row| row.code == "mleader.spline_two_vertices")
        .expect("the two-vertex spline diagnostic is kept");
    assert!(
        note.message.contains("three or more vertices"),
        "{}",
        note.message
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .all(|row| row.code != "mleader.vertices"),
        "a two-vertex path is not a multi-vertex creation"
    );
}

#[test]
pub(crate) fn multi_vertex_creation_refuses_budget_degenerate_non_finite_and_off_plane_without_writing(
) {
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    let before = revision(&app);

    // 63 bends + arrow + landing = 65 > 64: the named creation budget.
    let too_many: Vec<Point3> = (0..63)
        .map(|index| {
            p3(
                1.0 + index as f64 * 0.1,
                1.0 + (index % 3) as f64 * 0.5,
                0.0,
            )
        })
        .collect();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload_with_bends(
            p3(0.0, 0.0, 0.0),
            p3(10.0, 2.0, 0.0),
            &too_many,
            None,
            "Too many",
        ),
    )
    .expect_err("65 leader vertices exceed the creation budget");
    assert!(
        format!("{error}").contains("mleader.point_budget"),
        "{error:?}"
    );

    // Consecutive coincident bends.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload_with_bends(
            p3(0.0, 0.0, 0.0),
            p3(10.0, 2.0, 0.0),
            &[p3(3.0, 4.0, 0.0), p3(3.0, 4.0, 0.0)],
            None,
            "Dup",
        ),
    )
    .expect_err("consecutive coincident bends are degenerate");
    assert!(
        format!("{error}").contains("mleader.leader_degenerate"),
        "{error:?}"
    );

    // A bend coincident with the arrow.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload_with_bends(
            p3(0.0, 0.0, 0.0),
            p3(10.0, 2.0, 0.0),
            &[p3(0.0, 0.0, 0.0), p3(6.0, 4.0, 0.0)],
            None,
            "Arrow dup",
        ),
    )
    .expect_err("a bend on the arrow is degenerate");
    assert!(
        format!("{error}").contains("mleader.leader_degenerate"),
        "{error:?}"
    );

    // A bend coincident with the derived dogleg start (landing 10,2 minus the
    // standard 0.36 dogleg along +X = 9.64,2).
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload_with_bends(
            p3(0.0, 0.0, 0.0),
            p3(10.0, 2.0, 0.0),
            &[p3(3.0, 4.0, 0.0), p3(9.64, 2.0, 0.0)],
            None,
            "Dogleg dup",
        ),
    )
    .expect_err("a bend on the derived dogleg start is degenerate");
    assert!(
        format!("{error}").contains("mleader.leader_degenerate"),
        "{error:?}"
    );

    // Non-finite bend.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload_with_bends(
            p3(0.0, 0.0, 0.0),
            p3(10.0, 2.0, 0.0),
            &[p3(f64::NAN, 4.0, 0.0)],
            None,
            "Nan",
        ),
    )
    .expect_err("a non-finite bend refuses by name");
    assert!(
        format!("{error}").contains("mleader.points_not_finite"),
        "{error:?}"
    );

    // Off-plane bend.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload_with_bends(
            p3(0.0, 0.0, 0.0),
            p3(10.0, 2.0, 0.0),
            &[p3(3.0, 4.0, 1.0)],
            None,
            "Off plane",
        ),
    )
    .expect_err("an off-plane bend refuses by name");
    assert!(format!("{error}").contains("mleader.plane"), "{error:?}");

    assert_eq!(revision(&app), before, "every refusal writes nothing");
    assert!(!app.can_undo(&DocumentId(1)), "and opens no transaction");

    // Collinear vertices are allowed (the straight case), for LINE and SPLINE.
    let collinear = [p3(4.0, 0.0, 0.0), p3(7.0, 0.0, 0.0)];
    for path_type in [
        MLeaderPathType::StraightLineSegments,
        MLeaderPathType::Spline,
    ] {
        let (mut app, mut session) = mleader_app(Vec::new(), None);
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::MLeader,
            payload_with_bends(
                p3(0.0, 0.0, 0.0),
                p3(10.0, 0.0, 0.0),
                &collinear,
                Some(path_type),
                "Collinear",
            ),
        )
        .unwrap_or_else(|error| panic!("collinear {path_type:?} is not degenerate: {error:?}"));
        assert_eq!(outcome.objects.len(), 1);
        let (_, leader) = the_leader(&app);
        assert_eq!(leader.lines()[0].points.len(), 4);
        assert!(approx_point(
            leader.lines()[0].points[3],
            p3(9.64, 0.0, 0.0)
        ));
    }

    // The largest accepted creation: 62 bends + arrow + landing = 64 vertices.
    let max_bends: Vec<Point3> = (0..62)
        .map(|index| {
            p3(
                1.0 + index as f64 * 0.1,
                1.0 + (index % 3) as f64 * 0.5,
                0.0,
            )
        })
        .collect();
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload_with_bends(
            p3(0.0, 0.0, 0.0),
            p3(10.0, 2.0, 0.0),
            &max_bends,
            None,
            "Max",
        ),
    )
    .expect("64 leader vertices is exactly the creation budget");
    assert_eq!(outcome.objects.len(), 1);
    let (_, leader) = the_leader(&app);
    assert_eq!(leader.lines()[0].points.len(), 64);
}

#[test]
pub(crate) fn mleaderedit_add_pathtype_and_remove_work_on_a_multi_vertex_leader() {
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload_with_bends(
            p3(0.0, 0.0, 0.0),
            p3(10.0, 2.0, 0.0),
            &[p3(3.0, 4.0, 0.0), p3(6.0, 4.0, 0.0)],
            Some(MLeaderPathType::StraightLineSegments),
            "Edit me",
        ),
    )
    .expect("the multi-vertex leader creates");
    let entity = EntityId(outcome.objects[0].0);
    let (_, before) = the_leader(&app);
    let bends_points = before.lines()[0].points.clone();
    assert_eq!(bends_points.len(), 4);
    select(&mut session, &[entity.0]);

    // ADD appends one **leader line** from the typed arrow to the root's
    // existing dogleg vertex; it is not a vertex-add operation. The multi-vertex
    // line keeps all its bends.
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        edit_payload(MLeaderEditAction::Add {
            arrow: p3(0.0, 10.0, 0.0),
        }),
    )
    .expect("MLEADEREDIT ADD appends a second leader line");
    let (_, added) = the_leader(&app);
    assert_eq!(added.lines().len(), 2);
    assert_eq!(
        added.lines()[0].points,
        bends_points,
        "ADD does not change the existing multi-vertex line"
    );
    assert_eq!(
        added.lines()[1].points,
        vec![
            p3(0.0, 10.0, 0.0),
            *bends_points.last().expect("dogleg start")
        ],
        "the new line runs from the typed arrow to the existing dogleg vertex"
    );

    // PATHTYPE on the multi-vertex line rebuilds a cubic spline on the same four
    // vertices; the added two-vertex line keeps its straight path.
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        edit_payload(MLeaderEditAction::SetPathType {
            line_index: 0,
            path_type: MLeaderPathType::Spline,
        }),
    )
    .expect("MLEADEREDIT PATHTYPE 0 SPLINE switches the multi-vertex line");
    let (_, pathed) = the_leader(&app);
    assert_eq!(pathed.lines()[0].points, bends_points);
    assert_eq!(pathed.lines()[0].path_type, MLeaderPathType::Spline);
    assert_eq!(
        pathed.lines()[1].path_type,
        MLeaderPathType::StraightLineSegments,
        "the per-line path edit leaves the sibling line alone"
    );
    assert!(pathed.display().iter().any(|child| matches!(
        child,
        SemanticGeometry::Spline {
            degree: 3,
            control_points,
            ..
        } if control_points == &bends_points
    )));
    assert!(pathed.display().iter().any(
        |child| matches!(child, SemanticGeometry::Polyline { points, .. } if points.len() == 2)
    ));

    // REMOVE 1 drops the added line by its 0-based line index and keeps the
    // spline path and all four vertices of the first line.
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        edit_payload(MLeaderEditAction::Remove { line_index: 1 }),
    )
    .expect("MLEADEREDIT REMOVE 1 drops the added line");
    let (_, removed) = the_leader(&app);
    assert_eq!(removed.lines().len(), 1);
    assert_eq!(removed.lines()[0].points, bends_points);
    assert_eq!(removed.lines()[0].path_type, MLeaderPathType::Spline);
    assert_eq!(
        removed
            .display()
            .iter()
            .filter(|child| matches!(child, SemanticGeometry::Spline { .. }))
            .count(),
        1,
        "the single remaining line is one cubic spline"
    );
}

#[test]
pub(crate) fn multi_vertex_creation_exports_and_reimports_vertices_and_path_type_in_dxf() {
    for spline in [false, true] {
        let (mut app, mut session) = mleader_app(Vec::new(), None);
        let bends = [p3(3.0, 4.0, 0.0), p3(6.0, 4.0, 0.0)];
        let path_type = if spline {
            MLeaderPathType::Spline
        } else {
            MLeaderPathType::StraightLineSegments
        };
        execute(
            &mut app,
            &mut session,
            CommandId::MLeader,
            payload_with_bends(
                p3(0.0, 0.0, 0.0),
                p3(10.0, 2.0, 0.0),
                &bends,
                Some(path_type),
                "Round trip",
            ),
        )
        .expect("the multi-vertex leader creates");
        let (_, created) = the_leader(&app);
        let expected = created.lines()[0].points.clone();
        assert_eq!(expected.len(), 4);

        let (bytes, _) = export(&ExportRequest {
            database: &app.workspace.documents[&DocumentId(1)].drawing,
            document_id: DocumentId(1),
            space: ExportSpace::Model,
            format: ExportFormat::DxfText,
            acis_version: AcisVersion::default(),
            dxf_target: DxfTarget::default(),
            limits: ExportLimits::default(),
            units: None,
        })
        .expect("the multi-vertex leader exports");
        let request = ImportRequest {
            document: DocumentId(2),
            database: DatabaseId(2),
            bytes: Arc::from(bytes.into_boxed_slice()),
            limits: ImportLimits::default(),
            generation: 0,
            xref: None,
        };
        let imported = AcadrustImporter::new()
            .import(&request, &|| false)
            .expect("the exported drawing re-imports");
        let reimported = imported
            .database
            .model_space()
            .iter()
            .find_map(|entity| match &entity.geometry {
                SemanticGeometry::MultiLeader(leader) => Some(leader.as_ref()),
                _ => None,
            })
            .expect("the created multi-vertex leader re-imports as a MULTILEADER");
        let line = &reimported.lines()[0];
        assert_eq!(
            line.points, expected,
            "{path_type:?}: every created vertex survives DXF"
        );
        assert_eq!(line.path_type, path_type, "{path_type:?}");
        assert_eq!(
            line.override_flags & MLeaderLine::PATH_TYPE,
            MLeaderLine::PATH_TYPE,
            "{path_type:?}: the explicit PATHTYPE override survives"
        );
        assert_eq!(reimported.style().path_type, path_type, "{path_type:?}");
        if spline {
            assert!(reimported.display().iter().any(|child| matches!(
                child,
                SemanticGeometry::Spline {
                    degree: 3,
                    control_points,
                    ..
                } if control_points == &expected
            )));
        } else {
            assert!(reimported.display().iter().any(|child| matches!(
                child,
                SemanticGeometry::Polyline { points, .. } if points == &expected
            )));
        }
    }
}
