#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn execute(
    app: &mut Application,
    session: &mut SessionState,
    ext: ExtendedCommandId,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::Extended(ext), CommandPayload::None),
    )
}
pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
pub(crate) fn diagnostic<'a>(outcome: &'a CommandOutcome, code: &str) -> &'a Diagnostic {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("missing {code}"))
}
pub(crate) fn count_code(outcome: &CommandOutcome, code: &str) -> usize {
    outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == code)
        .count()
}
#[test]
pub(crate) fn sysvarmonitor_adds_lists_and_reports_a_real_change() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let added = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::SysVarMonitor),
                CommandPayload::SysVarMonitor(SysVarMonitorAction::Add("SNAPUNIT".into())),
            ),
        )
        .expect("SYSVARMONITOR ADD is admitted");
    assert!(added.changes.is_none());
    assert!(diagnostic(&added, "sysvarmonitor.added")
        .message
        .contains("SNAPUNIT = 10"));

    // The bare selector is the LIST form. Nothing changed yet.
    let first = execute(&mut app, &mut session, ExtendedCommandId::SysVarMonitor)
        .expect("SYSVARMONITOR is admitted");
    assert_eq!(count_code(&first, "sysvarmonitor.value"), 1);
    assert!(diagnostic(&first, "sysvarmonitor.value")
        .message
        .contains("unchanged since the snapshot"));

    // A real session-value change is reported against the snapshot.
    app.execute(
        &mut session,
        command(CommandId::SetSnapSpacing, CommandPayload::SnapSpacing(25.0)),
    )
    .expect("SNAPUNIT writes the session spacing");
    let changed = execute(&mut app, &mut session, ExtendedCommandId::SysVarMonitor)
        .expect("SYSVARMONITOR is admitted");
    let row = diagnostic(&changed, "sysvarmonitor.changed");
    assert!(row.message.contains("from 10 to 25"), "{}", row.message);
    assert!(diagnostic(&changed, "sysvarmonitor.summary")
        .message
        .contains("1 change(s)"));

    // The snapshot was updated, so the next query is the unchanged row again.
    let stable = execute(&mut app, &mut session, ExtendedCommandId::SysVarMonitor)
        .expect("SYSVARMONITOR is admitted");
    assert_eq!(count_code(&stable, "sysvarmonitor.changed"), 0);
    assert_eq!(count_code(&stable, "sysvarmonitor.value"), 1);

    let removed = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::SysVarMonitor),
                CommandPayload::SysVarMonitor(SysVarMonitorAction::Remove("SNAPUNIT".into())),
            ),
        )
        .expect("SYSVARMONITOR REMOVE is admitted");
    assert!(diagnostic(&removed, "sysvarmonitor.removed")
        .message
        .contains("no longer monitored"));

    let empty = execute(&mut app, &mut session, ExtendedCommandId::SysVarMonitor)
        .expect("SYSVARMONITOR is admitted");
    assert!(diagnostic(&empty, "sysvarmonitor.no_variables")
        .message
        .contains("no variables are monitored"));
    assert_eq!(revision(&app), before, "SYSVARMONITOR writes no drawing");
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn sysvarmonitor_refuses_an_unknown_variable_by_name() {
    let (mut app, mut session) = application_with_document();
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::SysVarMonitor),
                CommandPayload::SysVarMonitor(SysVarMonitorAction::Add("PLOTSTYLE".into())),
            ),
        )
        .expect_err("an unmodelled name is refused");
    assert!(
        error.to_string().contains("sysvarmonitor.unknown_variable"),
        "{error}"
    );
    let refused = app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::SysVarMonitor),
            CommandPayload::Points(vec![point(1.0, 2.0)]),
        ),
    );
    assert!(refused.is_err(), "SYSVARMONITOR rejects another payload");
}
#[test]
pub(crate) fn sysvar_dialog_lists_every_exposed_variable_and_marks_the_rest_not_tracked() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome = execute(&mut app, &mut session, ExtendedCommandId::SysVarDialog)
        .expect("SYSVDLG is admitted");
    // Nine pre-existing values plus the session tokens `ELEV`/`FSMODE`,
    // `EXPLMODE`/`EXPMODE`, the four current-property tokens
    // (`CECOLOR`/`CELTYPE`/`CELWEIGHT`/`CETRANSPARENCY`), `TEXTSTYLE` and the
    // session object-snap bitcode `OSMODE` plus the session Quick Properties
    // tokens `QPMODE`/`QPLOCATION` and the session selection-cycling token
    // `SELECTIONCYCLING` are modelled, always have a value, and are listed like
    // every other modelled variable.
    // `CVPORT`/`INSBASE`/`LIMMIN`/`LIMMAX` stay `not_stored` in the demo
    // document, so they add no `sysvdlg.value` row. The seven dynamic-input
    // preference tokens always have a value (the documented defaults), so they
    // each add one row.
    assert_eq!(count_code(&outcome, "sysvdlg.value"), 59);
    assert_eq!(count_code(&outcome, "sysvarmonitor.value"), 0);
    for name in [
        "PDMODE",
        "PDSIZE",
        "SNAPUNIT",
        "LTSCALE",
        "MAXACTVP",
        "GRID",
        "SNAP",
        "ORTHO",
        "TEXTSIZE",
        "WIPEOUTFRAME",
        "ELEV",
        "FSMODE",
        "EXPLMODE",
        "EXPMODE",
        "CECOLOR",
        "CELTYPE",
        "CELWEIGHT",
        "CETRANSPARENCY",
        "TEXTSTYLE",
        "OSMODE",
        "QPMODE",
        "QPLOCATION",
        "SELECTIONCYCLING",
        "PICKADD",
        "AUTOSNAP",
        "POLARANG",
        "POLARADDANG",
        "POLARMODE",
        "POLARDIST",
        "SNAPTYPE",
        "DYNPIVIS",
        "DYNPICOORDS",
        "DYNPIFORMAT",
        "DYNDIGRIP",
        "DYNDIVIS",
        "DYNTOOLTIPS",
        "DYNINFOTIPS",
        "HPASSOC",
        "VPLAYEROVERRIDESMODE",
        "VPLAYEROVERRIDES",
        "ZOOMWHEEL",
        "LAYEREVAL",
        "LAYERNOTIFY",
        "VISRETAIN",
        "XREFOVERRIDE",
        "LAYEREVALCTL",
        "SHOWLAYERUSAGE",
        "VISRETAINMODE",
        "GRIDMODE",
        "SNAPMODE",
        "ORTHOMODE",
        "CLAYER",
        "VIEWRES",
        "POLYSIDES",
        "FILLETRAD",
        "CHAMFERA",
        "CHAMFERB",
        "DIMASSOC",
        "HPGAPTOL",
    ] {
        assert!(
            outcome
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "sysvdlg.value"
                    && diagnostic.message.contains(name)),
            "SYSVDLG must report {name}"
        );
    }
    assert!(diagnostic(&outcome, "sysvdlg.not_tracked")
        .message
        .contains("not tracked"));
    assert!(diagnostic(&outcome, "sysvdlg.chrome_dialog")
        .message
        .contains("interactive System Variables dialog"));
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn sysvar_dialog_reads_one_variable_and_refuses_an_unknown_name() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let read = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::SysVarDialog),
                CommandPayload::SysVarDialog(SysVarDialogCommand::Read("pdmode".into())),
            ),
        )
        .expect("SYSVDLG reads one modelled variable");
    assert!(diagnostic(&read, "sysvdlg.value")
        .message
        .contains("PDMODE = 0"));
    assert_eq!(revision(&app), before);

    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::SysVarDialog),
                CommandPayload::SysVarDialog(SysVarDialogCommand::Read("PLOTSTYLE".into())),
            ),
        )
        .expect_err("an unmodelled name is refused by name");
    assert!(
        error.to_string().contains("sysvdlg.unknown_variable"),
        "{error}"
    );
}
#[test]
pub(crate) fn sysvar_dialog_applies_header_and_session_values() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::SysVarDialog),
                CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(vec![
                    SysVarAssignment {
                        name: "PDMODE".into(),
                        value: "3".into(),
                    },
                    SysVarAssignment {
                        name: "PDSIZE".into(),
                        value: "2.5".into(),
                    },
                    SysVarAssignment {
                        name: "SNAPUNIT".into(),
                        value: "25".into(),
                    },
                    SysVarAssignment {
                        name: "GRID".into(),
                        value: "OFF".into(),
                    },
                ])),
            ),
        )
        .expect("a mixed apply is admitted");
    assert!(outcome.changes.is_some());
    assert_eq!(revision(&app).0, before.0 + 1, "one header revision");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.point_display_mode(), 3);
    assert_eq!(drawing.point_display_size(), 2.5);
    assert_eq!(session.snap_spacing(), 25.0);
    assert!(!session.grid_enabled());
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|row| row.code == "sysvdlg.applied")
            .count(),
        4
    );
    assert!(diagnostic(&outcome, "sysvdlg.no_history")
        .message
        .contains("no undo step"));
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn sysvar_dialog_restores_header_values_in_one_revision() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::SysVarDialog),
                CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(vec![
                    SysVarAssignment {
                        name: "PDMODE".into(),
                        value: "35".into(),
                    },
                    SysVarAssignment {
                        name: "PDSIZE".into(),
                        value: "-3".into(),
                    },
                    SysVarAssignment {
                        name: "LTSCALE".into(),
                        value: "2.5".into(),
                    },
                    SysVarAssignment {
                        name: "INSBASE".into(),
                        value: "1,2,3".into(),
                    },
                    SysVarAssignment {
                        name: "LIMMIN".into(),
                        value: "0,0".into(),
                    },
                    SysVarAssignment {
                        name: "LIMMAX".into(),
                        value: "420,297".into(),
                    },
                ])),
            ),
        )
        .expect("a header restore is admitted");
    assert!(outcome.changes.is_some());
    assert_eq!(
        revision(&app).0,
        before.0 + 1,
        "all header values land in one revision"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.point_display_mode(), 35);
    assert_eq!(drawing.point_display_size(), -3.0);
    assert_eq!(drawing.linetype_scale(), 2.5);
    assert_eq!(
        drawing.insertion_base().map(|p| (p.x, p.y, p.z)),
        Some((1.0, 2.0, 3.0))
    );
    assert_eq!(drawing.limits_min(), Some([0.0, 0.0]));
    assert_eq!(drawing.limits_max(), Some([420.0, 297.0]));
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn sysvar_dialog_rejects_the_whole_apply_before_any_write() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    for assignments in [
        vec![SysVarAssignment {
            name: "NOT_A_VAR".into(),
            value: "1".into(),
        }],
        vec![
            SysVarAssignment {
                name: "PDMODE".into(),
                value: "1".into(),
            },
            SysVarAssignment {
                name: "PDMODE".into(),
                value: "2".into(),
            },
        ],
        vec![
            SysVarAssignment {
                name: "PDMODE".into(),
                value: "1".into(),
            },
            SysVarAssignment {
                name: "LTSCALE".into(),
                value: "0".into(),
            },
        ],
    ] {
        let error = app
            .execute(
                &mut session,
                command(
                    CommandId::Extended(ExtendedCommandId::SysVarDialog),
                    CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(assignments)),
                ),
            )
            .expect_err("a bad apply is refused as a whole");
        assert!(error.to_string().contains("sysvdlg."), "{error}");
        assert_eq!(revision(&app), before, "nothing was written");
        assert_eq!(
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .point_display_mode(),
            0
        );
    }
}
#[test]
pub(crate) fn sysvar_dialog_refuses_a_viewer_apply_and_model_space_cvport() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let cvport = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::SysVarDialog),
                CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(vec![
                    SysVarAssignment {
                        name: "PDMODE".into(),
                        value: "1".into(),
                    },
                    SysVarAssignment {
                        name: "CVPORT".into(),
                        value: "1".into(),
                    },
                ])),
            ),
        )
        .expect_err("CVPORT in model space is refused before the PDMODE write");
    assert!(
        cvport.to_string().contains("sysvdlg.cvport_requires_paper"),
        "{cvport}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .point_display_mode(),
        0
    );

    session.switch_mode(AppMode::Viewer).unwrap();
    let viewer = app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::SysVarDialog),
            CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(vec![SysVarAssignment {
                name: "PDMODE".into(),
                value: "1".into(),
            }])),
        ),
    );
    assert!(viewer.is_err(), "Viewer may not apply variables");
    assert_eq!(revision(&app), before);
}

#[test]
pub(crate) fn sysvdlg_and_monitor_cover_the_session_aliases_and_tool_parameter_variables() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let assignments: Vec<SysVarAssignment> = [
        ("GRIDMODE", "ON"),
        ("SNAPMODE", "ON"),
        ("ORTHOMODE", "ON"),
        ("CLAYER", "WALLS"),
        ("VIEWRES", "320"),
        ("POLYSIDES", "9"),
        ("FILLETRAD", "1.5"),
        ("CHAMFERA", "2"),
        ("CHAMFERB", "3"),
    ]
    .into_iter()
    .map(|(name, value)| SysVarAssignment {
        name: name.into(),
        value: value.into(),
    })
    .collect();
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::SysVarDialog),
                CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(assignments)),
            ),
        )
        .expect("SYSVDLG applies all nine session variables");
    assert!(
        outcome.changes.is_none(),
        "the nine new variables are session-only"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(session.grid_enabled());
    assert!(session.snap_grid_enabled());
    assert!(session.ortho_enabled());
    assert_eq!(session.active_layer, LayerId(3));
    assert_eq!(session.view_extras.viewres_percent, 320);
    assert_eq!(
        session.tool_parameter(ToolParameter::PolygonSides),
        ToolValue::Number(9.0)
    );
    assert_eq!(
        session.tool_parameter(ToolParameter::FilletRadius),
        ToolValue::Number(1.5)
    );
    assert_eq!(
        session.tool_parameter(ToolParameter::ChamferDistanceA),
        ToolValue::Number(2.0)
    );
    assert_eq!(
        session.tool_parameter(ToolParameter::ChamferDistanceB),
        ToolValue::Number(3.0)
    );

    // `SYSVDLG <name>` reads the new names through the one reader.
    let read = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::SysVarDialog),
                CommandPayload::SysVarDialog(SysVarDialogCommand::Read("clayer".into())),
            ),
        )
        .expect("SYSVDLG reads CLAYER");
    assert!(diagnostic(&read, "sysvdlg.value")
        .message
        .contains("CLAYER = WALLS"));
    let read = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::SysVarDialog),
                CommandPayload::SysVarDialog(SysVarDialogCommand::Read("POLYSIDES".into())),
            ),
        )
        .expect("SYSVDLG reads POLYSIDES");
    assert!(diagnostic(&read, "sysvdlg.value")
        .message
        .contains("POLYSIDES = 9"));

    // SYSVARMONITOR watches the alias and notices a real switch change.
    let added = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::SysVarMonitor),
                CommandPayload::SysVarMonitor(SysVarMonitorAction::Add("GRIDMODE".into())),
            ),
        )
        .expect("SYSVARMONITOR ADD GRIDMODE");
    assert!(diagnostic(&added, "sysvarmonitor.added")
        .message
        .contains("GRIDMODE = true"));
    let unchanged = execute(&mut app, &mut session, ExtendedCommandId::SysVarMonitor)
        .expect("SYSVARMONITOR LIST");
    assert_eq!(count_code(&unchanged, "sysvarmonitor.value"), 1);
    app.execute(
        &mut session,
        command(CommandId::ToggleGrid, CommandPayload::None),
    )
    .expect("the existing GRID switch changes the shared flag");
    let changed = execute(&mut app, &mut session, ExtendedCommandId::SysVarMonitor)
        .expect("SYSVARMONITOR LIST after the change");
    let row = diagnostic(&changed, "sysvarmonitor.changed");
    assert!(
        row.message.contains("GRIDMODE changed from true to false"),
        "{}",
        row.message
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    // A bad value in any assignment refuses the whole apply before its first
    // write (here the earlier GRIDMODE ON must not be published).
    let refused = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::SysVarDialog),
                CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(vec![SysVarAssignment {
                    name: "GRIDMODE".into(),
                    value: "2".into(),
                }])),
            ),
        )
        .expect_err("GRIDMODE accepts only ON/OFF/1/0");
    assert!(
        refused.to_string().contains("sysvdlg.invalid_value"),
        "{refused}"
    );
    assert!(!session.grid_enabled());
    for (name, value, expected) in [
        ("VIEWRES", "1001", "sysvdlg.invalid_value"),
        ("POLYSIDES", "2", "sysvdlg.invalid_value"),
        ("FILLETRAD", "-1", "sysvdlg.invalid_value"),
        ("CLAYER", "NOPE", "layer.unknown"),
    ] {
        let refused = app
            .execute(
                &mut session,
                command(
                    CommandId::Extended(ExtendedCommandId::SysVarDialog),
                    CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(vec![
                        SysVarAssignment {
                            name: "GRIDMODE".into(),
                            value: "ON".into(),
                        },
                        SysVarAssignment {
                            name: name.into(),
                            value: value.into(),
                        },
                    ])),
                ),
            )
            .expect_err("a bad new-variable value refuses the whole apply");
        assert!(
            refused.to_string().contains(expected),
            "{name} {value}: {refused}"
        );
        assert!(
            !session.grid_enabled(),
            "{name} {value}: the earlier assignment must not be written"
        );
    }
    assert_eq!(revision(&app), before);
    assert_eq!(
        session.tool_parameter(ToolParameter::PolygonSides),
        ToolValue::Number(9.0)
    );
    assert_eq!(session.active_layer, LayerId(3));
}
