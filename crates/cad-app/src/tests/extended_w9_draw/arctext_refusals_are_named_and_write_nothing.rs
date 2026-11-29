#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn arctext_refusals_are_named_and_write_nothing() {
    let cases: Vec<(&str, Vec<DbEntity>, Vec<u128>)> = vec![
        ("arctext.selection", Vec::new(), Vec::new()),
        (
            "arctext.no_arc",
            vec![text_at(2, "AB", p3(0.0, 6.0, 0.0))],
            vec![2],
        ),
        (
            "arctext.no_text",
            vec![arc(
                1,
                p3(0.0, 0.0, 0.0),
                p3(0.0, 0.0, 1.0),
                5.0,
                0.0,
                std::f64::consts::PI,
            )],
            vec![1],
        ),
        (
            "arctext.multiple_arcs",
            vec![
                arc(1, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0, 0.0, 1.0),
                arc(2, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 6.0, 0.0, 1.0),
                text_at(3, "AB", p3(0.0, 6.0, 0.0)),
            ],
            vec![1, 2, 3],
        ),
        (
            "arctext.unsupported_selection",
            vec![
                arc(1, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0, 0.0, 1.0),
                text_at(2, "AB", p3(0.0, 6.0, 0.0)),
                line(3, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
            ],
            vec![1, 2, 3],
        ),
        (
            "arctext.plane",
            vec![
                arc(1, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0), 5.0, 0.0, 1.0),
                text_at(2, "AB", p3(0.0, 6.0, 0.0)),
            ],
            vec![1, 2],
        ),
        (
            "arctext.multiline",
            vec![
                arc(1, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0, 0.0, 1.0),
                text_at(2, "A\\PB", p3(0.0, 6.0, 0.0)),
            ],
            vec![1, 2],
        ),
        (
            "arctext.text_empty",
            vec![
                arc(1, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0, 0.0, 1.0),
                text_at(2, "   ", p3(0.0, 6.0, 0.0)),
            ],
            vec![1, 2],
        ),
    ];
    for (code, rows, selection) in cases {
        let (mut app, mut session) = app_with(rows);
        select(&mut session, &selection);
        let before = revision(&app);
        let error = execute(
            &mut app,
            &mut session,
            ExtendedCommandId::ArcText,
            CommandPayload::None,
        )
        .expect_err("every refusal fails the command");
        let message = match error {
            CadError::Unsupported(message) | CadError::InvalidInput(message) => message,
            other => panic!("{code}: expected a named refusal, got {other:?}"),
        };
        assert!(message.contains(code), "{code}: {message}");
        assert_eq!(revision(&app), before, "{code} writes nothing");
        assert_eq!(undo_depth(&app), 0, "{code} records no undo");
    }
}
#[test]
pub(crate) fn arctext_is_work_only() {
    // The catalogue flag still calls ARCTEXT Viewer-legal (it used to be a named
    // refusal); the handler owns the refusal because the command now writes.
    let (mut app, mut session) = application_with_document();
    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is a legal mode");
    let error = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::ArcText,
        CommandPayload::None,
    )
    .expect_err("Viewer cannot place text");
    assert!(matches!(error, CadError::PermissionDenied));
    assert_eq!(undo_depth(&app), 0);
}
