#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn rename_of_an_unknown_name_is_a_named_refusal() {
    let (mut app, mut session) = app_with_purge_fixture();
    // Every RENAME kind now addresses a row; an unknown name is its own stable
    // refusal (the linetype write itself is pinned in `style_tables`).
    for (kind, code) in [
        (NamedObjectKind::Block, "block.unknown"),
        (NamedObjectKind::Style, "style.unknown"),
        (NamedObjectKind::DimStyle, "dimstyle.unknown"),
        (NamedObjectKind::MLeaderStyle, "mleaderstyle.unknown"),
        (NamedObjectKind::Linetype, "linetype.unknown"),
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Rename,
            CommandPayload::Rename(RenameCommand {
                kind,
                old: "A".into(),
                new: "B".into(),
            }),
        )
        .expect_err("unknown row");
        assert!(error.to_string().contains(code), "{kind:?}: {error}");
    }
}

// ---------------------------------------------------------------------------
// SETVAR (report half)
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn setvar_reports_the_closed_set_and_refuses_unknown_or_missing_names() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    for (name, expected) in [
        ("PDMODE", "0"),
        ("PDSIZE", "0"),
        ("SNAPUNIT", "10"),
        ("LTSCALE", "1"),
        ("GRID", "false"),
        ("SNAP", "false"),
        ("ORTHO", "false"),
        ("TEXTSIZE", "2.5"),
    ] {
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::SetVar,
            CommandPayload::SetVar(name.into()),
        )
        .expect("a modelled variable reports");
        let report = outcome
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "setvar.value")
            .expect("setvar.value diagnostic");
        assert!(
            report.message.contains(expected),
            "{name}: {}",
            report.message
        );
    }
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    let error = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::SetVar("NOT_A_VAR".into()),
    )
    .expect_err("unknown variable");
    assert!(
        error.to_string().contains("setvar.unknown_variable"),
        "{error}"
    );

    let error = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::None,
    )
    .expect_err("missing name");
    assert!(error.to_string().contains("setvar.needs_name"), "{error}");
}
/// The four Wave-31 additions are modelled but a fresh drawing stores no value,
/// so the report names the absence instead of printing a default.
#[test]
pub(crate) fn setvar_names_the_modelled_variables_a_fresh_drawing_cannot_value() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    for name in ["INSBASE", "LIMMIN", "LIMMAX", "CVPORT"] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::SetVar,
            CommandPayload::SetVar(name.into()),
        )
        .expect_err("a modelled value with no stored data is refused by name, not defaulted");
        let text = error.to_string();
        assert!(
            text.contains("setvar.not_stored"),
            "{name}: {text} must name the absence"
        );
        assert!(
            text.contains(name),
            "{name}: the refusal must name the variable: {text}"
        );
    }
    assert_eq!(revision(&app), before, "a report writes nothing");
    assert!(!app.can_undo(&DocumentId(1)));
}
/// After `BASE`/`LIMITS` write the header, the same four names report the real
/// stored values through the one reader.
#[test]
pub(crate) fn setvar_reports_the_header_values_base_and_limits_stored() {
    let (mut app, mut session) = app_with_purge_fixture();
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::BasePoint),
        CommandPayload::Points(vec![point(4.0, 5.0)]),
    )
    .expect("BASE writes the insertion base point");
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DrawingLimits),
        CommandPayload::Points(vec![point(0.0, 0.0), point(210.0, 297.0)]),
    )
    .expect("LIMITS writes both corners");
    for (name, expected) in [
        ("INSBASE", "4,5,0"),
        ("LIMMIN", "0,0"),
        ("LIMMAX", "210,297"),
    ] {
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::SetVar,
            CommandPayload::SetVar(name.into()),
        )
        .expect("the stored header value reports");
        let report = outcome
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "setvar.value")
            .expect("setvar.value diagnostic");
        assert!(
            report.message.contains(expected),
            "{name}: {}",
            report.message
        );
        assert!(
            report.message.contains("(point)"),
            "{name} must name its kind: {}",
            report.message
        );
    }
}
/// `CVPORT` reads the session's current-viewport marker of the **active paper
/// layout**, one-based, and has no value in model space.
#[test]
pub(crate) fn setvar_reports_cvport_only_inside_a_paper_layout_with_a_viewport() {
    let (mut app, mut session) = application_with_layouts();
    session.active_space = SpaceId::Paper(cad_domain::LayoutId(1));
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::SetVar("CVPORT".into()),
    )
    .expect("CVPORT reports inside a paper layout with a viewport");
    let report = &outcome.diagnostics[0];
    assert!(report.message.contains("CVPORT = 1"), "{}", report.message);
    assert!(report.message.contains("(integer)"), "{}", report.message);

    // Model space has no current viewport.
    session.active_space = SpaceId::Model;
    let error = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::SetVar("CVPORT".into()),
    )
    .expect_err("model space has no CVPORT");
    assert!(error.to_string().contains("setvar.not_stored"), "{error}");
}

// ---------------------------------------------------------------------------
// TIME / DBLIST / TREESTAT (read-only)
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn time_reports_the_document_and_clock_without_writing() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Time,
        CommandPayload::None,
    )
    .expect("TIME is read-only");
    let codes = codes(&outcome);
    assert!(codes.contains(&"time.document"), "{codes:?}");
    assert!(codes.contains(&"time.utc"), "{codes:?}");
    assert!(codes.contains(&"time.not_tracked"), "{codes:?}");
    assert!(codes.contains(&"time.uptime_not_tracked"), "{codes:?}");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn dblist_lists_top_level_entities_without_writing() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::DbList,
        CommandPayload::None,
    )
    .expect("DBLIST is read-only");
    let objects = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "dblist.object")
        .count();
    assert_eq!(objects, 1);
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "dblist.summary")
        .expect("summary");
    assert!(summary.message.contains("1 entity"), "{}", summary.message);
    assert!(
        summary.message.contains("1 model"),
        "the space split is reported: {}",
        summary.message
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "dblist.not_modelled"
                && diagnostic.message.contains("XDATA")),
        "unretained data is named"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn dblist_lists_block_definition_members_as_their_own_rows() {
    let (mut app, mut session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let mut member = entity(10, LayerId(0));
    member.space = SpaceId::Block(BlockId(2));
    builder.insert_entity(member).unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(2),
            entities: vec![EntityId(10)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(
            BlockId(2),
            "TABLE",
            cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        )
        .unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(builder.finish().unwrap());
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(CommandId::DbList, CommandPayload::None),
        )
        .expect("DBLIST is read-only");
    let member_rows: Vec<&Diagnostic> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "dblist.block_object")
        .collect();
    assert_eq!(member_rows.len(), 1, "the block member is a listed row");
    assert!(
        member_rows[0].message.contains("space=Block(TABLE)"),
        "{}",
        member_rows[0].message
    );
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "dblist.summary")
        .expect("summary");
    assert!(
        summary
            .message
            .contains("1 block member(s) in 1 definition"),
        "{}",
        summary.message
    );
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn treestat_reports_not_tracked_without_a_fake_count() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::TreeStat,
        CommandPayload::None,
    )
    .expect("TREESTAT is read-only");
    let report = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "treestat.not_tracked")
        .expect("not-tracked report");
    assert!(report.message.contains("not tracked"), "{}", report.message);
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

// ---------------------------------------------------------------------------
// MREDO
// ---------------------------------------------------------------------------
