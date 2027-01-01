//! MLEADER interactive multi-vertex capture host contracts (Round 61).
//!
//! The open-ended capture takes the arrow first, any number of further leader
//! points (the middle ones become bends) and the last point as the landing
//! point; the terminal typed text completes the command. These tests drive the
//! real session/host funnel (begin → capture → set text → confirm → undo) and
//! inspect the stored `MultiLeaderGeometry`, its derived display and the named
//! refusals. The typed `PATH` creation and DXG round trips stay pinned in
//! `crates/cad-app/src/tests/drawing/mleader_create/multi_vertex_creation.rs`.

use super::*;

use crate::command_payload::{StyleTableCommand, StyleTableKind, StyleTableOp};
use crate::{
    CommandId, CommandPayload, ExtendedCommandId, MLeaderEditAction, MLeaderEditCommand,
    SelectionSet,
};

fn pz(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn fixture() -> HostController {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller
}

fn leaders(controller: &HostController) -> Vec<MultiLeaderGeometry> {
    controller
        .drawing()
        .expect("a document")
        .model_space()
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::MultiLeader(leader) => Some(leader.as_ref().clone()),
            _ => None,
        })
        .collect()
}

fn leader_entity(controller: &HostController) -> EntityId {
    controller
        .drawing()
        .expect("a document")
        .model_space()
        .iter()
        .find_map(|entity| {
            matches!(&entity.geometry, SemanticGeometry::MultiLeader(_)).then_some(entity.id)
        })
        .expect("a created MULTILEADER")
}

/// Begin MLEADER, capture every point in order, submit the text and confirm.
fn capture_leader(
    controller: &mut HostController,
    points: &[Point3],
    text: &str,
) -> CadResult<crate::TracedCommandOutcome> {
    controller.begin_draw_tool(DrawToolKind::MLeader)?;
    for point in points {
        controller.capture_tool_point(*point)?;
    }
    controller.session.set_tool_text(text)?;
    controller.confirm_draw_traced()
}

fn close(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9 && (a.z - b.z).abs() < 1e-9
}

fn set_standard_path(controller: &mut HostController, path: &str) {
    controller
        .execute(Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::MLeaderStyleList),
            document: controller.document_id,
            viewport: controller.viewport_id,
            payload: CommandPayload::StyleTable(StyleTableCommand {
                kind: StyleTableKind::MLeaderStyle,
                op: StyleTableOp::Modify {
                    name: "Standard".into(),
                    assignments: vec![("path_type".into(), path.into())],
                },
            }),
        })
        .expect("MLEADERSTYLE MODIFY Standard PATH_TYPE runs");
}

fn select_leader(controller: &mut HostController, entity: EntityId) {
    controller.session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document: controller.document_id,
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
}

fn apply_edit(
    controller: &mut HostController,
    entity: EntityId,
    action: MLeaderEditAction,
) -> CadResult<CommandOutcome> {
    select_leader(controller, entity);
    controller.execute(Command {
        schema_version: 1,
        id: CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        document: controller.document_id,
        viewport: controller.viewport_id,
        payload: CommandPayload::MLeaderEdit(Box::new(MLeaderEditCommand { action })),
    })
}

fn undo(controller: &mut HostController) {
    controller
        .execute(Command {
            schema_version: 1,
            id: CommandId::Undo,
            document: controller.document_id,
            viewport: controller.viewport_id,
            payload: CommandPayload::None,
        })
        .expect("UNDO runs");
}

#[test]
fn a_two_point_interactive_capture_keeps_the_legacy_two_vertex_leader() {
    let mut controller = fixture();
    let before = controller.drawing().unwrap().entity_count();
    let revision = controller.drawing().unwrap().revision();

    controller.begin_draw_tool(DrawToolKind::MLeader).unwrap();
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    controller.capture_tool_point(p(10.0, 2.0)).unwrap();
    let preview = controller.session.draw_preview().expect("the capture");
    assert!(preview.awaiting_text, "the terminal text step is open");
    assert_eq!(preview.points, vec![p(0.0, 0.0), p(10.0, 2.0)]);
    assert_eq!(
        preview.remaining_points(),
        None,
        "open-ended past the minimum"
    );

    controller.session.set_tool_text("Note").unwrap();
    let traced = controller.confirm_draw_traced().expect("the create runs");
    assert!(traced.result.is_ok(), "{:?}", traced.result);
    let outcome = traced.result.as_ref().unwrap();
    assert_eq!(
        controller.drawing().unwrap().entity_count(),
        before + 1,
        "exactly one MULTILEADER"
    );
    assert_eq!(
        controller.drawing().unwrap().revision().0,
        revision.0 + 1,
        "one transaction / one revision"
    );
    assert_eq!(
        controller
            .session
            .draw_preview()
            .map(|preview| preview.kind),
        None,
        "the tool completed"
    );
    let created = leaders(&controller);
    assert_eq!(created.len(), 1);
    let leader = &created[0];
    let line = &leader.lines()[0];
    assert_eq!(line.points.len(), 2, "the legacy two-vertex path");
    assert!(close(line.points[0], p(0.0, 0.0)));
    assert!(
        close(line.points[1], pz(9.64, 2.0, 0.0)),
        "{:?}",
        line.points
    );
    assert_eq!(line.path_type, MLeaderPathType::StraightLineSegments);
    assert_eq!(line.override_flags, 0, "style path, no per-line override");
    assert!(close(leader.roots()[0].landing_point, pz(10.0, 2.0, 0.0)));
    assert!(close(leader.text().location, pz(10.0, 2.0, 0.0)));
    assert_eq!(leader.text().string, "Note");
    assert!(
        leader.display().iter().any(|child| matches!(
            child,
            SemanticGeometry::Polyline { points, .. } if points == &line.points
        )),
        "the derived display is the two-vertex polyline: {:?}",
        leader.display()
    );
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|row| row.code.as_str())
        .collect();
    assert!(!codes.contains(&"mleader.vertices"), "{codes:?}");
    assert!(!codes.contains(&"mleader.spline_two_vertices"), "{codes:?}");

    // One undo step removes the whole leader; the capture is not reopened and
    // holds no points.
    undo(&mut controller);
    assert!(leaders(&controller).is_empty());
    assert_eq!(controller.drawing().unwrap().entity_count(), before);
    assert_eq!(
        controller
            .session
            .draw_preview()
            .map(|preview| preview.kind),
        None
    );
}

#[test]
fn three_and_four_click_captures_store_bends_and_treat_the_last_point_as_the_landing() {
    // Four clicks: arrow, two bends, landing.
    let mut controller = fixture();
    let revision = controller.drawing().unwrap().revision();
    controller.begin_draw_tool(DrawToolKind::MLeader).unwrap();
    let points = [p(0.0, 0.0), p(3.0, 4.0), p(6.0, 4.0), p(10.0, 2.0)];
    for (index, point) in points.iter().enumerate() {
        controller.capture_tool_point(*point).unwrap();
        let preview = controller.session.draw_preview().expect("the capture");
        assert_eq!(preview.points.len(), index + 1);
        if index >= 1 {
            assert!(
                preview.awaiting_text,
                "the text step is open past the two-point minimum"
            );
            assert_eq!(preview.remaining_points(), None);
        }
    }
    // The capture is still open for another leader point before the text.
    controller.capture_tool_point(p(11.0, 1.0)).unwrap();
    assert_eq!(controller.session.draw_preview().unwrap().points.len(), 5);
    controller.undo_draw_point().unwrap();
    assert_eq!(controller.session.draw_preview().unwrap().points.len(), 4);

    controller.session.set_tool_text("Four").unwrap();
    let traced = controller.confirm_draw_traced().expect("the create runs");
    assert!(traced.result.is_ok(), "{:?}", traced.result);
    let outcome = traced.result.as_ref().unwrap();
    assert_eq!(
        controller.drawing().unwrap().revision().0,
        revision.0 + 1,
        "one transaction for the whole path"
    );
    let created = leaders(&controller);
    assert_eq!(created.len(), 1);
    let leader = &created[0];
    let line = &leader.lines()[0];
    assert_eq!(
        line.points.len(),
        4,
        "arrow + 2 bends + derived dogleg start"
    );
    for (got, want) in
        line.points
            .iter()
            .zip([p(0.0, 0.0), p(3.0, 4.0), p(6.0, 4.0), pz(9.64, 2.0, 0.0)])
    {
        assert!(close(*got, want), "{got:?} != {want:?}");
    }
    assert!(
        close(leader.roots()[0].landing_point, pz(10.0, 2.0, 0.0)),
        "the last captured point is the landing point"
    );
    assert!(close(leader.text().location, pz(10.0, 2.0, 0.0)));
    assert_eq!(line.path_type, MLeaderPathType::StraightLineSegments);
    assert_eq!(line.override_flags, 0);
    assert!(
        leader.display().iter().any(|child| matches!(
            child,
            SemanticGeometry::Polyline { points, .. } if points == &line.points
        )),
        "the LINE path is the four-vertex polyline: {:?}",
        leader.display()
    );
    let vertices = outcome
        .diagnostics
        .iter()
        .find(|row| row.code == "mleader.vertices")
        .expect("the multi-vertex creation reports the vertex count");
    assert!(
        vertices.message.contains("4 vertices"),
        "{}",
        vertices.message
    );
    assert!(
        vertices.message.contains("polyline"),
        "{}",
        vertices.message
    );
    assert!(
        !outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "mleader.spline_two_vertices"),
        "a four-vertex LINE never claims the two-vertex spline limit"
    );

    // A three-click capture is arrow + one bend + landing.
    let mut controller = fixture();
    capture_leader(
        &mut controller,
        &[p(0.0, 0.0), p(3.0, 4.0), p(10.0, 2.0)],
        "Three",
    )
    .expect("three clicks create")
    .result
    .expect("ok");
    let created = leaders(&controller);
    let line = &created[0].lines()[0];
    assert_eq!(line.points.len(), 3);
    assert!(close(line.points[1], pz(3.0, 4.0, 0.0)));
    assert!(close(
        created[0].roots()[0].landing_point,
        pz(10.0, 2.0, 0.0)
    ));
}

#[test]
fn a_spline_style_turns_the_interactive_bends_into_a_real_bspline() {
    let mut controller = fixture();
    set_standard_path(&mut controller, "SPLINE");
    let traced = capture_leader(
        &mut controller,
        &[p(0.0, 0.0), p(3.0, 4.0), p(6.0, 4.0), p(10.0, 2.0)],
        "Spline",
    )
    .expect("the spline leader creates");
    assert!(traced.result.is_ok(), "{:?}", traced.result);
    let outcome = traced.result.as_ref().unwrap();
    let created = leaders(&controller);
    let leader = &created[0];
    let line = &leader.lines()[0];
    assert_eq!(line.points.len(), 4);
    assert_eq!(leader.style().path_type, MLeaderPathType::Spline);
    assert_eq!(line.path_type, MLeaderPathType::Spline);
    assert_eq!(
        line.override_flags, 0,
        "the style drives the spline path, no per-line override is invented"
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
    let vertices = outcome
        .diagnostics
        .iter()
        .find(|row| row.code == "mleader.vertices")
        .expect("the vertex count is reported");
    assert!(
        vertices.message.contains("degree-3 B-spline"),
        "{}",
        vertices.message
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleader.spline_two_vertices"));

    // The legacy two-click capture under the same style stays the two-vertex
    // degree-1 spline and keeps the old two-vertex note.
    let mut controller = fixture();
    set_standard_path(&mut controller, "SPLINE");
    let traced = capture_leader(&mut controller, &[p(0.0, 0.0), p(10.0, 2.0)], "Two")
        .expect("the two-point spline leader creates");
    assert!(traced.result.is_ok(), "{:?}", traced.result);
    let outcome = traced.result.as_ref().unwrap();
    let created = leaders(&controller);
    let line = &created[0].lines()[0];
    assert_eq!(line.points.len(), 2);
    assert_eq!(line.path_type, MLeaderPathType::Spline);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleader.spline_two_vertices"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleader.vertices"));
}

#[test]
fn over_budget_and_degenerate_captures_are_refused_without_writing_and_cancel_clears_the_points() {
    // 65 captured points exceed the creation budget of 64 (arrow + bends +
    // landing): mleader.point_budget, nothing written, capture kept.
    let mut controller = fixture();
    let before = controller.drawing().unwrap().entity_count();
    let revision = controller.drawing().unwrap().revision();
    controller.begin_draw_tool(DrawToolKind::MLeader).unwrap();
    for index in 0..65u32 {
        controller.capture_tool_point(p(index as f64, 0.0)).unwrap();
    }
    assert_eq!(controller.session.draw_preview().unwrap().points.len(), 65);
    controller.session.set_tool_text("Too many").unwrap();
    let traced = controller
        .confirm_draw_traced()
        .expect("the trace records the refused create");
    let error = traced
        .result
        .expect_err("65 leader points are over the creation budget");
    let message = error.to_string();
    assert!(message.contains("mleader.point_budget"), "{message}");
    assert_eq!(controller.drawing().unwrap().entity_count(), before);
    assert_eq!(controller.drawing().unwrap().revision().0, revision.0);
    assert!(
        controller.session.draw_preview().is_some(),
        "the refused capture is kept so the user can correct it"
    );
    // Esc/cancel drops the capture points: the next MLEADER starts clean.
    controller.cancel_tool().unwrap();
    assert_eq!(
        controller
            .session
            .draw_preview()
            .map(|preview| preview.kind),
        None
    );

    // Consecutive coincident points: the arrow and the first bend are equal.
    let mut controller = fixture();
    let revision = controller.drawing().unwrap().revision();
    controller.begin_draw_tool(DrawToolKind::MLeader).unwrap();
    for point in [p(0.0, 0.0), p(0.0, 0.0), p(10.0, 2.0)] {
        controller.capture_tool_point(point).unwrap();
    }
    controller.session.set_tool_text("Coincident").unwrap();
    let traced = controller
        .confirm_draw_traced()
        .expect("the trace records the refused create");
    let error = traced
        .result
        .expect_err("consecutive coincident vertices are refused");
    let message = error.to_string();
    assert!(message.contains("mleader.leader_degenerate"), "{message}");
    assert_eq!(controller.drawing().unwrap().revision().0, revision.0);
    assert!(leaders(&controller).is_empty());
    // A non-finite capture point is refused at the capture layer and does not
    // change the stored run.
    let error = controller
        .session
        .capture_point(Point3 {
            x: f64::NAN,
            y: 0.0,
            z: 0.0,
        })
        .expect_err("a non-finite point is refused");
    assert!(
        error.to_string().contains("tool point must be finite"),
        "{error}"
    );
    assert_eq!(controller.session.draw_preview().unwrap().points.len(), 3);
    controller.cancel_tool().unwrap();
    assert_eq!(
        controller
            .session
            .draw_preview()
            .map(|preview| preview.kind),
        None
    );
    assert_eq!(controller.drawing().unwrap().entity_count(), before);
}

#[test]
fn mleaderedit_addvertex_and_removevertex_edit_one_line_and_keep_the_dogleg_connection() {
    let mut controller = fixture();
    capture_leader(
        &mut controller,
        &[p(0.0, 0.0), p(3.0, 4.0), p(10.0, 2.0)],
        "Edit",
    )
    .expect("the source leader creates")
    .result
    .expect("ok");
    let entity = leader_entity(&controller);
    let source = leaders(&controller).remove(0);
    let dogleg_start = *source.lines()[0].points.last().unwrap();
    assert!(close(dogleg_start, pz(9.64, 2.0, 0.0)));

    // ADDVERTEX line 0 index 2 (before the dogleg start) at (7, 4): the old
    // bend stays, the new vertex is inserted before the derived dogleg start.
    let revision = controller.drawing().unwrap().revision();
    let outcome = apply_edit(
        &mut controller,
        entity,
        MLeaderEditAction::AddVertex {
            line_index: 0,
            vertex_index: 2,
            vertex: p(7.0, 4.0),
        },
    )
    .expect("ADDVERTEX runs");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleaderedit.applied"));
    assert_eq!(controller.drawing().unwrap().revision().0, revision.0 + 1);
    let leader = leaders(&controller).remove(0);
    let line = &leader.lines()[0];
    assert_eq!(line.points.len(), 4);
    for (got, want) in line
        .points
        .iter()
        .zip([p(0.0, 0.0), p(3.0, 4.0), p(7.0, 4.0), dogleg_start])
    {
        assert!(close(*got, want), "{got:?} != {want:?}");
    }
    assert!(close(leader.roots()[0].landing_point, pz(10.0, 2.0, 0.0)));
    assert!(close(leader.text().location, pz(10.0, 2.0, 0.0)));
    assert!(leader.display().iter().any(|child| matches!(
        child,
        SemanticGeometry::Polyline { points, .. } if points == &line.points
    )));

    // Switch the line to SPLINE, add another bend and confirm the display is
    // rebuilt with the creation rule (degree min(3, n-1), control points =
    // vertices) while the dogleg start/landing stay fixed.
    apply_edit(
        &mut controller,
        entity,
        MLeaderEditAction::SetPathType {
            line_index: 0,
            path_type: MLeaderPathType::Spline,
        },
    )
    .expect("PATHTYPE SPLINE runs");
    let outcome = apply_edit(
        &mut controller,
        entity,
        MLeaderEditAction::AddVertex {
            line_index: 0,
            vertex_index: 3,
            vertex: p(8.0, 5.0),
        },
    )
    .expect("ADDVERTEX on a spline line runs");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleaderedit.applied"));
    let leader = leaders(&controller).remove(0);
    let line = &leader.lines()[0];
    assert_eq!(line.points.len(), 5);
    assert_eq!(line.path_type, MLeaderPathType::Spline);
    assert!(close(*line.points.last().unwrap(), dogleg_start));
    assert!(leader.display().iter().any(|child| matches!(
        child,
        SemanticGeometry::Spline {
            degree: 3,
            control_points,
            ..
        } if control_points == &line.points
    )));

    // REMOVEVERTEX line 0 index 2 removes the (7,4) bend; the neighbours
    // reconnect (the segment into the dogleg start now comes from (8,5)) and
    // the derived dogleg start, root landing and text stay unchanged.
    let outcome = apply_edit(
        &mut controller,
        entity,
        MLeaderEditAction::RemoveVertex {
            line_index: 0,
            vertex_index: 2,
        },
    )
    .expect("REMOVEVERTEX runs");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleaderedit.applied"));
    let leader = leaders(&controller).remove(0);
    let line = &leader.lines()[0];
    assert_eq!(line.points.len(), 4);
    for (got, want) in line
        .points
        .iter()
        .zip([p(0.0, 0.0), p(3.0, 4.0), p(8.0, 5.0), dogleg_start])
    {
        assert!(close(*got, want), "{got:?} != {want:?}");
    }
    assert!(
        close(leader.roots()[0].landing_point, pz(10.0, 2.0, 0.0)),
        "the root landing point is not a path vertex and never moves"
    );
    assert!(close(leader.text().location, pz(10.0, 2.0, 0.0)));
    assert!(leader.display().iter().any(|child| matches!(
        child,
        SemanticGeometry::Spline {
            degree: 3,
            control_points,
            ..
        } if control_points == &line.points
    )));

    // One undo reverts only the last edit; the geometry returns to 5 vertices.
    undo(&mut controller);
    let leader = leaders(&controller).remove(0);
    assert_eq!(leader.lines()[0].points.len(), 5);
}

#[test]
fn mleaderedit_vertex_edits_refuse_endpoints_bad_indices_plane_budget_and_degeneracy() {
    let mut controller = fixture();
    capture_leader(
        &mut controller,
        &[p(0.0, 0.0), p(3.0, 4.0), p(10.0, 2.0)],
        "Refusals",
    )
    .expect("the source leader creates")
    .result
    .expect("ok");
    let entity = leader_entity(&controller);
    let before = leaders(&controller).remove(0);
    let before_line = before.lines()[0].clone();
    let revision = controller.drawing().unwrap().revision();

    // Removing the arrow or the derived dogleg start is refused by name.
    for index in [0u64, (before_line.points.len() - 1) as u64] {
        let error = apply_edit(
            &mut controller,
            entity,
            MLeaderEditAction::RemoveVertex {
                line_index: 0,
                vertex_index: index as usize,
            },
        )
        .expect_err("an endpoint vertex cannot be removed");
        assert!(
            error.to_string().contains("mleaderedit.vertex_endpoint"),
            "{error}"
        );
    }
    // The insertion index must be strictly after the arrow and at/before the
    // derived dogleg start.
    for index in [0usize, before_line.points.len()] {
        let error = apply_edit(
            &mut controller,
            entity,
            MLeaderEditAction::AddVertex {
                line_index: 0,
                vertex_index: index,
                vertex: p(1.0, 1.0),
            },
        )
        .expect_err("the insertion index is outside 1..=len-1");
        assert!(
            error.to_string().contains("mleaderedit.vertex_index"),
            "{error}"
        );
    }
    // A coincident neighbour is a degenerate insertion.
    let error = apply_edit(
        &mut controller,
        entity,
        MLeaderEditAction::AddVertex {
            line_index: 0,
            vertex_index: 1,
            vertex: p(0.0, 0.0),
        },
    )
    .expect_err("a coincident neighbour is degenerate");
    assert!(
        error.to_string().contains("mleaderedit.vertex_degenerate"),
        "{error}"
    );
    // A line index outside the stored list is refused by the existing reason.
    let error = apply_edit(
        &mut controller,
        entity,
        MLeaderEditAction::AddVertex {
            line_index: 3,
            vertex_index: 1,
            vertex: p(1.0, 1.0),
        },
    )
    .expect_err("the line index is out of range");
    assert!(error.to_string().contains("mleaderedit.index"), "{error}");
    // A vertex inserted far above the line's z plane is refused; it must not
    // be silently projected.
    let error = apply_edit(
        &mut controller,
        entity,
        MLeaderEditAction::AddVertex {
            line_index: 0,
            vertex_index: 1,
            vertex: Point3 {
                x: 1.0,
                y: 1.0,
                z: 7.0,
            },
        },
    )
    .expect_err("an off-plane vertex is refused");
    assert!(error.to_string().contains("mleaderedit.plane"), "{error}");
    // Every refusal above wrote nothing.
    assert_eq!(controller.drawing().unwrap().revision().0, revision.0);
    let after = leaders(&controller).remove(0);
    assert_eq!(after.lines()[0].points, before_line.points);
}
