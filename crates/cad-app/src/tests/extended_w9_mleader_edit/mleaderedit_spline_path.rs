//! `MLEADEREDIT PATHTYPE` on a multi-vertex leader: the stored path type, the
//! per-line override word, the rebuilt curve display and the named boundaries.
#![allow(unused_imports, unused_macros)]
use super::*;
use crate::{MLeaderAlignCommand, MLeaderAlignMode};

fn leader_with_points(
    id: u128,
    text_position: Point3,
    path_type: MLeaderPathType,
    override_flags: u32,
    points: Vec<Point3>,
) -> DbEntity {
    let (geometry, _) = MultiLeaderGeometry::from_import(MultiLeaderParts {
        style: MLeaderStyleValues {
            path_type: MLeaderPathType::StraightLineSegments,
            enable_landing: true,
            enable_dogleg: true,
            landing_distance: 1.0,
            landing_gap: 0.1,
            arrowhead_size: 0.5,
            text_height: 0.2,
            text_style: StyleId(0),
            text_style_name: "Standard".into(),
            text_font: None,
            scale_factor: 1.0,
            text_angle_type: MLeaderTextAngle::Horizontal,
        },
        style_name: "Standard".into(),
        override_mask: 0,
        content: MLeaderContent::Text,
        text: MLeaderText {
            string: "Spline".into(),
            location: text_position,
            rotation: 0.0,
            height: 0.2,
            width: 0.0,
            attachment_point: 2,
            left_attachment: 2,
        },
        roots: vec![MLeaderRoot {
            leader_index: 0,
            landing_point: text_position,
            dogleg_vector: p3(1.0, 0.0, 0.0),
            dogleg_length: 1.0,
        }],
        lines: vec![MLeaderLine {
            root_index: 0,
            index: 0,
            points,
            path_type,
            override_flags,
            arrowhead_size: 0.5,
            arrowhead_handle: None,
        }],
        reserved: MLeaderReserved::default(),
        plane: PlaneFrame::default(),
    });
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbMultiLeader".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::MultiLeader(Box::new(geometry)),
        draw_order: id as i64,
    }
}

fn set_path(path_type: MLeaderPathType) -> CommandPayload {
    edit_payload(MLeaderEditAction::SetPathType {
        line_index: 0,
        path_type,
    })
}

fn displayed_spline(leader: &MultiLeaderGeometry) -> Option<(u32, Vec<Point3>)> {
    leader.display().iter().find_map(|child| match child {
        SemanticGeometry::Spline {
            degree,
            control_points,
            ..
        } => Some((*degree, control_points.clone())),
        _ => None,
    })
}

#[test]
pub(crate) fn mleaderedit_pathtype_switches_spline_and_line_on_the_current_vertices() {
    let points = vec![
        p3(0.0, 5.0, 0.0),
        p3(3.0, 7.0, 0.0),
        p3(6.0, 4.0, 0.0),
        p3(9.0, 5.0, 0.0),
    ];
    let (mut app, mut session) = app_with(vec![leader_with_points(
        1,
        p3(10.0, 5.0, 0.0),
        MLeaderPathType::StraightLineSegments,
        0,
        points.clone(),
    )]);
    select(&mut session, &[1]);
    let before_rev = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        set_path(MLeaderPathType::Spline),
    )
    .expect("PATHTYPE SPLINE is admitted");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(
        revision(&app),
        Revision(before_rev.0 + 1),
        "one transaction"
    );
    assert_eq!(undo_depth(&app), 1, "one undo step");
    let leader = the_leader(&app);
    let line = &leader.lines()[0];
    assert_eq!(line.path_type, MLeaderPathType::Spline);
    assert_eq!(
        line.override_flags & MLeaderLine::PATH_TYPE,
        MLeaderLine::PATH_TYPE
    );
    assert_eq!(line.points, points, "the vertices are untouched");
    let (degree, control_points) =
        displayed_spline(&leader).expect("the display switches to a spline path");
    assert_eq!(degree, 3, "four vertices build a cubic B-spline");
    assert_eq!(control_points, points);
    assert!(
        leader
            .display()
            .iter()
            .all(|child| !matches!(child, SemanticGeometry::Polyline { .. })),
        "the LINE path is no longer also drawn: {:?}",
        leader.display()
    );
    assert_eq!(leader.text().string, "Spline");
    assert_eq!(leader.roots()[0].landing_point, p3(10.0, 5.0, 0.0));

    // Repeating the same request is the declared no-op.
    let same = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        set_path(MLeaderPathType::Spline),
    )
    .expect("the repeated request is admitted");
    assert!(same
        .diagnostics
        .iter()
        .any(|row| row.code == "mleaderedit.unchanged"));
    assert_eq!(revision(&app), Revision(before_rev.0 + 1), "no transaction");
    assert_eq!(undo_depth(&app), 1);

    // Back to LINE: the vertices stay, and the display becomes a polyline again.
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        set_path(MLeaderPathType::StraightLineSegments),
    )
    .expect("PATHTYPE LINE switches back");
    assert_eq!(revision(&app), Revision(before_rev.0 + 2));
    assert_eq!(undo_depth(&app), 2);
    let leader = the_leader(&app);
    let line = &leader.lines()[0];
    assert_eq!(line.path_type, MLeaderPathType::StraightLineSegments);
    assert_eq!(
        line.override_flags & MLeaderLine::PATH_TYPE,
        MLeaderLine::PATH_TYPE,
        "the explicit LINE choice stays a per-line override"
    );
    assert_eq!(line.points, points);
    assert!(
        leader.display().iter().any(|child| matches!(
            child,
            SemanticGeometry::Polyline { points: shown, .. } if shown == &points
        )),
        "LINE draws the stored vertices as a polyline: {:?}",
        leader.display()
    );
    assert!(
        displayed_spline(&leader).is_none(),
        "no spline child remains after switching back: {:?}",
        leader.display()
    );

    // Undo returns to the spline path; redo applies the LINE switch again.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo is admitted");
    let undone = the_leader(&app);
    assert_eq!(undone.lines()[0].path_type, MLeaderPathType::Spline);
    assert_eq!(undone.lines()[0].points, points);
    assert!(displayed_spline(&undone).is_some());
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo is admitted");
    let redone = the_leader(&app);
    assert_eq!(
        redone.lines()[0].path_type,
        MLeaderPathType::StraightLineSegments
    );
    assert_eq!(redone.lines()[0].points, points);
    assert!(displayed_spline(&redone).is_none());
}

#[test]
pub(crate) fn mleaderedit_pathtype_invisible_still_draws_no_path() {
    let points = vec![
        p3(0.0, 5.0, 0.0),
        p3(3.0, 7.0, 0.0),
        p3(6.0, 4.0, 0.0),
        p3(9.0, 5.0, 0.0),
    ];
    let (mut app, mut session) = app_with(vec![leader_with_points(
        1,
        p3(10.0, 5.0, 0.0),
        MLeaderPathType::StraightLineSegments,
        0,
        points.clone(),
    )]);
    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        set_path(MLeaderPathType::Invisible),
    )
    .expect("PATHTYPE INVISIBLE is admitted");
    let leader = the_leader(&app);
    let line = &leader.lines()[0];
    assert_eq!(line.path_type, MLeaderPathType::Invisible);
    assert_eq!(line.points, points);
    assert!(leader.display().iter().all(|child| !matches!(
        child,
        SemanticGeometry::Polyline { .. } | SemanticGeometry::Spline { .. }
    )));
    assert!(
        leader
            .display()
            .iter()
            .all(|child| !matches!(child, SemanticGeometry::Mesh(_))),
        "an invisible path also omits the arrowhead: {:?}",
        leader.display()
    );
}

#[test]
pub(crate) fn mleaderedit_pathtype_spline_refuses_budget_and_degenerate_paths_by_name() {
    let many: Vec<Point3> = (0..=MAX_SPLINE_LEADER_POINTS)
        .map(|index| p3(index as f64 * 0.01, (index % 7) as f64, 0.0))
        .collect();
    let (mut app, mut session) = app_with(vec![leader_with_points(
        1,
        p3(10.0, 5.0, 0.0),
        MLeaderPathType::StraightLineSegments,
        0,
        many,
    )]);
    select(&mut session, &[1]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        set_path(MLeaderPathType::Spline),
    )
    .expect_err("above the vertex budget is refused");
    assert!(
        error.to_string().contains("mleaderedit.spline_budget"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before, "the refusal writes nothing");
    assert_eq!(undo_depth(&app), 0, "and opens no transaction");
    let leader = the_leader(&app);
    assert_eq!(
        leader.lines()[0].path_type,
        MLeaderPathType::StraightLineSegments
    );
    assert_eq!(leader.lines()[0].override_flags, 0);

    let coincident = vec![p3(2.0, 2.0, 0.0); 3];
    let (mut app, mut session) = app_with(vec![leader_with_points(
        1,
        p3(10.0, 5.0, 0.0),
        MLeaderPathType::StraightLineSegments,
        0,
        coincident,
    )]);
    select(&mut session, &[1]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        set_path(MLeaderPathType::Spline),
    )
    .expect_err("an all-coincident spline is refused");
    assert!(
        error.to_string().contains("mleaderedit.spline_degenerate"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    let leader = the_leader(&app);
    assert_eq!(
        leader.lines()[0].path_type,
        MLeaderPathType::StraightLineSegments
    );
    assert_eq!(leader.lines()[0].override_flags, 0);
}

#[test]
pub(crate) fn mleaderalign_moves_the_annotation_and_keeps_a_spline_path() {
    let first_points = vec![
        p3(0.0, 5.0, 0.0),
        p3(3.0, 7.0, 0.0),
        p3(6.0, 4.0, 0.0),
        p3(9.0, 5.0, 0.0),
    ];
    let second_points = vec![
        p3(10.0, 0.0, 0.0),
        p3(13.0, 2.0, 0.0),
        p3(16.0, -1.0, 0.0),
        p3(19.0, 0.0, 0.0),
    ];
    let (mut app, mut session) = app_with(vec![
        leader_with_points(
            1,
            p3(10.0, 5.0, 0.0),
            MLeaderPathType::Spline,
            MLeaderLine::PATH_TYPE,
            first_points.clone(),
        ),
        leader_with_points(
            2,
            p3(20.0, 0.0, 0.0),
            MLeaderPathType::Spline,
            MLeaderLine::PATH_TYPE,
            second_points,
        ),
    ]);
    select(&mut session, &[1, 2]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderAlign),
        CommandPayload::MLeaderAlign(Box::new(MLeaderAlignCommand {
            mode: MLeaderAlignMode::Left,
            spacing: None,
            columns: None,
        })),
    )
    .expect("MLEADERALIGN moves the annotation of a spline-path leader");

    let entities = model_entities(&app);
    let first = leader_of(&entities[0]);
    let second = leader_of(&entities[1]);
    assert_eq!(first.lines()[0].points, first_points);
    let moved = &second.lines()[0];
    assert_eq!(moved.path_type, MLeaderPathType::Spline);
    assert_eq!(
        moved.override_flags & MLeaderLine::PATH_TYPE,
        MLeaderLine::PATH_TYPE,
        "the per-line path override survives the reshape"
    );
    // The arrow is anchored and the remaining spline vertices move with the
    // annotation, so the rebuilt spline keeps every control point updated.
    assert_eq!(
        moved.points,
        vec![
            p3(10.0, 0.0, 0.0),
            p3(3.0, 2.0, 0.0),
            p3(6.0, -1.0, 0.0),
            p3(9.0, 0.0, 0.0),
        ]
    );
    assert_eq!(second.text().location, p3(10.0, 0.0, 0.0));
    let (degree, control_points) =
        displayed_spline(&second).expect("the moved leader still displays a spline");
    assert_eq!(degree, 3);
    assert_eq!(control_points, moved.points);
}
