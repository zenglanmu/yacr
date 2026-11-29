#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn rename_linetype_refusals_are_named_and_write_nothing() {
    let (mut app, mut session) = linetype_app();
    let start = revision(&app);
    let depth = undo_depth(&app);

    for (old, new, code) in [
        ("NOPE", "X", "linetype.unknown"),
        ("DASHED", "continuous", "linetype.duplicate_name"),
        ("Continuous", "Solid", "linetype.continuous_unrenameable"),
        ("DASHED", "A/B", "linetype.name_illegal_char"),
        ("DASHED", "  ", "linetype.name_empty"),
        ("  ", "X", "linetype.name_empty"),
    ] {
        let error = rename(&mut app, &mut session, NamedObjectKind::Linetype, old, new)
            .expect_err("named refusal");
        assert!(
            format!("{error}").contains(code),
            "RENAME LINETYPE '{old}' -> '{new}': {error}"
        );
        assert_eq!(revision(&app), start, "a refusal writes no revision");
        assert_eq!(undo_depth(&app), depth, "a refusal records no history");
    }

    // An authoritative no-op writes nothing and records nothing.
    let outcome = rename(
        &mut app,
        &mut session,
        NamedObjectKind::Linetype,
        "DASHED",
        "DASHED",
    )
    .expect("unchanged rename is a report");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "rename.unchanged"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(revision(&app), start);
    assert_eq!(undo_depth(&app), depth);

    // The write is Work-only, exactly like the other table commands.
    session.switch_mode(AppMode::Viewer).unwrap();
    let error = rename(
        &mut app,
        &mut session,
        NamedObjectKind::Linetype,
        "DASHED",
        "DASHED-X",
    )
    .unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), start);
    assert_eq!(undo_depth(&app), depth);
}
