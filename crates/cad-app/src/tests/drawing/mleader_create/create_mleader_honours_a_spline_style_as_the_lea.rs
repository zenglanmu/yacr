#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn create_mleader_honours_a_spline_style_as_the_leader_line_type() {
    let mut standard = MLeaderStyle::standard_metric(MLeaderStyleId(0));
    standard.path_type = MLeaderPathType::Spline;
    let (mut app, mut session) = mleader_app(Vec::new(), Some(standard));
    let rev = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), "Note"),
    )
    .expect("a spline leader type is representable");
    assert_eq!(revision(&app), Revision(rev.0 + 1), "exactly one revision");
    assert_eq!(outcome.objects.len(), 1);
    let (_, leader) = the_leader(&app);
    // The stored style snapshot and the line both carry the requested type; the
    // per-line override bit stays clear so the style value is what a reload reads.
    assert_eq!(leader.style().path_type, MLeaderPathType::Spline);
    assert_eq!(leader.lines()[0].path_type, MLeaderPathType::Spline);
    assert_eq!(
        leader.lines()[0].override_flags,
        0,
        "the path type comes from the style, not a per-line override"
    );
    assert_eq!(leader.lines()[0].points.len(), 2);
    assert!(
        leader
            .display()
            .iter()
            .any(|child| matches!(child, SemanticGeometry::Spline { .. })),
        "the derived display uses the spline path: {:?}",
        leader.display()
    );
    // The one derivation rule is untouched: the dogleg start is still derived from
    // the style's dogleg length.
    assert!(approx_point(
        leader.lines()[0].points[1],
        p3(10.0 - 0.36, 2.0, 0.0)
    ));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleader.options"));
    let spline_note = outcome
        .diagnostics
        .iter()
        .find(|row| row.code == "mleader.spline_two_vertices")
        .expect("the two-vertex spline limit is reported, never hidden");
    assert!(spline_note.message.contains("three or more vertices"));

    // The leader type is real model data, not a display-only flag: it survives the
    // export/import round trip on both the entity and its MLEADERSTYLE record.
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
    .expect("the drawing exports");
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
        .expect("the created spline leader re-imports as a MULTILEADER");
    assert_eq!(reimported.style().path_type, MLeaderPathType::Spline);
    assert_eq!(reimported.lines()[0].path_type, MLeaderPathType::Spline);
    assert_eq!(reimported.lines()[0].override_flags, 0);
}
#[test]
pub(crate) fn create_mleader_refuses_an_arrowhead_off_style_without_writing() {
    let mut standard = MLeaderStyle::standard_metric(MLeaderStyleId(0));
    standard.arrowhead_size = 0.0;
    let (mut app, mut session) = mleader_app(Vec::new(), Some(standard));
    let rev = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), "Note"),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::Unsupported(ref message)
            if message.contains("mleader.option_arrowhead_off")),
        "{error:?}"
    );
    assert_eq!(revision(&app), rev);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn qleader_and_leader_inherit_the_shared_option_plan() {
    for command_id in [CommandId::QLeader, CommandId::Leader] {
        let mut standard = MLeaderStyle::standard_metric(MLeaderStyleId(0));
        standard.path_type = MLeaderPathType::Spline;
        let (mut app, mut session) = mleader_app(Vec::new(), Some(standard));
        let outcome = execute(
            &mut app,
            &mut session,
            command_id,
            CommandPayload::Annotation(Box::new(AnnotationBatchPayload::Leader(LeaderCommand {
                arrow: p3(0.0, 0.0, 0.0),
                landing: p3(10.0, 2.0, 0.0),
                text: "Note".into(),
                content: None,
                arrowhead: None,
                max_points: None,
            }))),
        )
        .unwrap_or_else(|error| panic!("{command_id:?} creates a leader: {error:?}"));
        assert_eq!(outcome.objects.len(), 1);
        let (_, leader) = the_leader(&app);
        assert_eq!(leader.style().path_type, MLeaderPathType::Spline);
        assert!(
            outcome
                .diagnostics
                .iter()
                .any(|row| row.code == "mleader.options"),
            "{command_id:?} reports the shared option set"
        );
        assert!(app.can_undo(&DocumentId(1)));
    }
}
#[test]
pub(crate) fn leader_option_plan_names_the_point_limit_and_the_vertex_carrier() {
    use crate::app_drawing::annot_batch::leader::{
        check_leader_points, plan_leader_options, MAX_CREATED_LEADER_POINTS,
    };

    assert!(check_leader_points(MAX_CREATED_LEADER_POINTS).is_ok());
    let error = check_leader_points(MAX_CREATED_LEADER_POINTS + 1).unwrap_err();
    let message = match error {
        CadError::Unsupported(ref message) if message.contains("mleader.option_max_points") => {
            message.clone()
        }
        other => panic!("{other:?}"),
    };
    // The refusal states *why* the ceiling exists: the typed input's two
    // coordinates, not a limit of DXF LEADER_LINE or of the stored line.
    assert!(message.contains("exactly two coordinates"), "{message}");
    assert!(message.contains("MLEADEREDIT ADD"), "{message}");
    assert!(
        message.contains("vertex list"),
        "the row must say the format carries a multi-vertex line: {message}"
    );

    // The plan reads the **stored** row (the resolution clamps a `0` arrowhead
    // size to the pinned default), so an arrowhead-off style is named, not drawn.
    let row = MLeaderStyle::standard_metric(MLeaderStyleId(0));
    let resolution = row.resolved("Standard".into(), StyleId(0), None);
    let options = plan_leader_options(&row, &resolution, None).expect("the pinned row plans");
    assert_eq!(options.path, MLeaderPathType::StraightLineSegments);
    assert_eq!(options.max_points, MAX_CREATED_LEADER_POINTS);
    assert!(options.arrowhead);
    assert_eq!(
        options.style_content,
        MLeaderContentKind::Text,
        "the plan reports the style's declared content kind"
    );
    let mut off = row.clone();
    off.arrowhead_size = 0.0;
    let resolution = off.resolved("Standard".into(), StyleId(0), None);
    let error = plan_leader_options(&off, &resolution, None).unwrap_err();
    assert!(
        matches!(error, CadError::Unsupported(ref message)
            if message.contains("mleader.option_arrowhead_off")),
        "{error:?}"
    );
    // ...but an explicit `ARROW OFF` request is representable on that same row:
    // the created line stores size 0 with the per-line override bit.
    let options = plan_leader_options(&off, &resolution, Some(false))
        .expect("ARROW OFF plans on an arrowhead-off style");
    assert!(!options.arrowhead);
    // An invisible leader path has no line at all and stays a named refusal.
    let mut invisible = row.clone();
    invisible.path_type = MLeaderPathType::Invisible;
    let resolution = invisible.resolved("Standard".into(), StyleId(0), None);
    let error = plan_leader_options(&invisible, &resolution, None).unwrap_err();
    assert!(
        matches!(error, CadError::Unsupported(ref message)
            if message.contains("mleader.path_type")),
        "{error:?}"
    );
    // A content-less style is *not* refused any more: the typed text decides the
    // content kind and the plan reports the style's declared kind.
    let mut none = row.clone();
    none.content_type = MLeaderStyle::CONTENT_NONE;
    let resolution = none.resolved("Standard".into(), StyleId(0), None);
    let options =
        plan_leader_options(&none, &resolution, None).expect("a content-less style plans");
    assert_eq!(options.style_content, MLeaderContentKind::None);
}
#[test]
pub(crate) fn a_block_or_tolerance_style_row_is_no_longer_a_refusal() {
    use crate::app_drawing::annot_batch::leader::plan_leader_options;
    // The style's `170` content kind is a **default**: all four kinds are
    // creatable, so a block/tolerance row plans the same way an MText row does.
    // The typed `CONTENT` option decides what is actually created (the command
    // tests in `mleader_content` pin that per kind).
    for content in [MLeaderStyle::CONTENT_BLOCK, MLeaderStyle::CONTENT_TOLERANCE] {
        let mut standard = MLeaderStyle::standard_metric(MLeaderStyleId(0));
        standard.content_type = content;
        let resolution = standard.resolved("Standard".into(), StyleId(0), None);
        let options =
            plan_leader_options(&standard, &resolution, None).expect("every stored kind plans");
        assert_eq!(
            options.style_content,
            MLeaderContentKind::from_dxf(content).expect("a stored code"),
            "the plan reports the style's declared kind for {content}"
        );
    }
    // A code outside the four known kinds stays a named refusal.
    let mut unknown = MLeaderStyle::standard_metric(MLeaderStyleId(0));
    unknown.content_type = 9;
    let resolution = unknown.resolved("Standard".into(), StyleId(0), None);
    let error = plan_leader_options(&unknown, &resolution, None).unwrap_err();
    assert!(
        matches!(error, CadError::Unsupported(ref message)
            if message.contains("mleader.content_unsupported")),
        "{error:?}"
    );
}
#[test]
pub(crate) fn a_content_less_style_row_creates_text_and_sets_the_content_override_bit() {
    // The style's content kind is a *default*: a typed text overrides it through
    // entity `172` plus the `0x400` mask bit, so the reload reads what was made.
    let mut standard = MLeaderStyle::standard_metric(MLeaderStyleId(0));
    standard.content_type = MLeaderStyle::CONTENT_NONE;
    let (mut app, mut session) = mleader_app(Vec::new(), Some(standard));
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), "Note"),
    )
    .expect("a typed text wins over the style's content kind");
    let (_, leader) = the_leader(&app);
    assert_eq!(*leader.content(), MLeaderContent::Text);
    assert_eq!(leader.text().string, "Note");
    assert_ne!(
        leader.override_mask() & MASK_CONTENT_TYPE,
        0,
        "the content kind overrides the style's, so the mask names it"
    );
}
#[test]
pub(crate) fn create_mleader_refuses_a_missing_layer_and_viewer_mode_without_writing() {
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    let rev = revision(&app);
    execute(
        &mut app,
        &mut session,
        CommandId::SetActiveLayer,
        CommandPayload::ActiveLayer(LayerId(99)),
    )
    .unwrap();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), "Note"),
    )
    .unwrap_err();
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert_eq!(revision(&app), rev);
    assert!(!app.can_undo(&DocumentId(1)));

    // Viewer mode refuses the Work-only command before any write.
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    let rev = revision(&app);
    session.switch_mode(AppMode::Viewer).unwrap();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), "Note"),
    )
    .unwrap_err();
    assert!(
        matches!(
            error,
            CadError::PermissionDenied | CadError::InvalidInput(_)
        ),
        "{error:?}"
    );
    assert_eq!(revision(&app), rev);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn a_content_less_command_stores_an_empty_text_and_renders_arrow_and_dogleg() {
    // An empty (or whitespace-only) text is the real AutoCAD content-less case:
    // the leader keeps its arrow, leader line and dogleg and carries no
    // annotation. It is *not* a refusal any more.
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), "   "),
    )
    .expect("an empty text creates a content-less leader");
    assert_eq!(outcome.objects.len(), 1);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "mleader.content_none"),
        "the content-less outcome is reported: {:?}",
        outcome.diagnostics
    );
    let (_, leader) = the_leader(&app);
    assert_eq!(*leader.content(), MLeaderContent::None);
    assert_eq!(
        leader.text().string,
        "",
        "the whitespace is normalised away"
    );
    // The style declares MText, so the entity's own content kind overrides it.
    assert_ne!(leader.override_mask() & MASK_CONTENT_TYPE, 0);
    // The display is the arrow path, the arrowhead and the dogleg — no text.
    assert_eq!(leader.display().len(), 3, "{:?}", leader.display());
    assert!(
        leader
            .display()
            .iter()
            .all(|child| !matches!(child, SemanticGeometry::Text { .. })),
        "{:?}",
        leader.display()
    );
    assert!(app.can_undo(&DocumentId(1)));

    // It round-trips as a content-less MULTILEADER (entity 172 = 0), not as an
    // MText with an empty string.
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
    .expect("the drawing exports");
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
        .expect("the content-less leader re-imports as a MULTILEADER");
    assert_eq!(*reimported.content(), MLeaderContent::None);
    assert_eq!(reimported.text().string, "");
    assert_eq!(reimported.lines().len(), 1);
    assert_eq!(reimported.lines()[0].points.len(), 2);
}
#[test]
pub(crate) fn the_interactive_capture_still_requires_the_text() {
    // The **typed command** accepts a content-less leader; the interactive
    // capture (a different contract, driven by the desktop UI) still needs the
    // terminal text before it can produce an intent, and says so by name.
    let mut tool = crate::DrawTool::new(crate::draw_tool::DrawToolKind::MLeader, 0);
    tool.push_point(p3(0.0, 0.0, 0.0)).unwrap();
    tool.push_point(p3(10.0, 2.0, 0.0)).unwrap();
    assert!(!tool.preview().can_confirm(), "text is terminal");
    let error = tool.intent().unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("tool.text_required")),
        "{error:?}"
    );
}

fn with_path_type(mut request: CommandPayload, path_type: MLeaderPathType) -> CommandPayload {
    match &mut request {
        CommandPayload::MLeader {
            path_type: slot, ..
        } => *slot = Some(path_type),
        _ => panic!("expected an MLeader payload"),
    }
    request
}

#[test]
pub(crate) fn create_mleader_pathtype_spline_stores_and_displays_a_spline_path() {
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        with_path_type(
            payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), "Spline"),
            MLeaderPathType::Spline,
        ),
    )
    .expect("PATHTYPE SPLINE creates a spline leader line");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one transaction");
    assert!(app.can_undo(&DocumentId(1)), "one undo step");

    let (_, leader) = the_leader(&app);
    assert_eq!(leader.style().path_type, MLeaderPathType::Spline);
    let line = &leader.lines()[0];
    assert_eq!(line.path_type, MLeaderPathType::Spline);
    assert_eq!(
        line.override_flags & MLeaderLine::PATH_TYPE,
        MLeaderLine::PATH_TYPE,
        "the typed option is stored as a per-line override, so a reload prefers it"
    );
    assert_eq!(
        line.points.len(),
        2,
        "a created leader still has two vertices"
    );
    assert!(
        leader.display().iter().any(|child| matches!(
            child,
            SemanticGeometry::Spline {
                degree: 1,
                control_points,
                ..
            } if control_points == &line.points
        )),
        "the derived display path is the spline through the created vertices: {:?}",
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
    assert!(outcome.diagnostics.iter().any(
        |row| row.code == "mleader.options_applied" && row.message.contains("LEADER_LINE 170")
    ));
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "mleader.spline_two_vertices"),
        "the two-vertex spline limit is reported, never hidden"
    );
}

#[test]
pub(crate) fn create_mleader_pathtype_line_overrides_a_spline_style() {
    let mut standard = MLeaderStyle::standard_metric(MLeaderStyleId(0));
    standard.path_type = MLeaderPathType::Spline;
    let (mut app, mut session) = mleader_app(Vec::new(), Some(standard));
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        with_path_type(
            payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), "Line"),
            MLeaderPathType::StraightLineSegments,
        ),
    )
    .expect("PATHTYPE LINE overrides a spline style");
    assert_eq!(outcome.objects.len(), 1);

    let (_, leader) = the_leader(&app);
    assert_eq!(
        leader.style().path_type,
        MLeaderPathType::StraightLineSegments
    );
    let line = &leader.lines()[0];
    assert_eq!(line.path_type, MLeaderPathType::StraightLineSegments);
    assert_eq!(
        line.override_flags & MLeaderLine::PATH_TYPE,
        MLeaderLine::PATH_TYPE
    );
    assert_eq!(line.points.len(), 2);
    assert!(
        leader.display().iter().any(|child| matches!(
            child,
            SemanticGeometry::Polyline { points, .. } if points == &line.points
        )),
        "the explicit LINE option displays a polyline: {:?}",
        leader.display()
    );
    assert!(
        leader
            .display()
            .iter()
            .all(|child| !matches!(child, SemanticGeometry::Spline { .. })),
        "the spline style no longer leaks into the display: {:?}",
        leader.display()
    );
}

#[test]
pub(crate) fn create_mleader_without_pathtype_keeps_the_straight_default() {
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), "Default"),
    )
    .expect("the plain creation path is unchanged");
    let (_, leader) = the_leader(&app);
    assert_eq!(
        leader.style().path_type,
        MLeaderPathType::StraightLineSegments
    );
    let line = &leader.lines()[0];
    assert_eq!(line.path_type, MLeaderPathType::StraightLineSegments);
    assert_eq!(
        line.override_flags, 0,
        "no typed path option invents a per-line override"
    );
    assert!(
        leader
            .display()
            .iter()
            .any(|child| matches!(child, SemanticGeometry::Polyline { .. })),
        "the default leader path stays a straight polyline: {:?}",
        leader.display()
    );
    assert!(leader
        .display()
        .iter()
        .all(|child| !matches!(child, SemanticGeometry::Spline { .. })));
}

#[test]
pub(crate) fn create_mleader_pathtype_invisible_is_refused_by_name() {
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        with_path_type(
            payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), "Hidden"),
            MLeaderPathType::Invisible,
        ),
    )
    .expect_err("an invisible created path is refused");
    assert!(error.to_string().contains("mleader.path_type"), "{error:?}");
    assert_eq!(revision(&app), before, "the refusal writes nothing");
    assert!(!app.can_undo(&DocumentId(1)), "and opens no transaction");
}
