#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn julian_reports_a_day_number_for_the_current_instant() {
    let (mut app, mut session) = app_with_blocks();
    let before = revision(&app);
    let outcome =
        execute(&mut app, &mut session, ExtendedCommandId::JulianDate).expect("JULIAN is admitted");
    let value = report(&outcome, "julian.value");
    assert!(value.message.contains("integer day"), "{}", value.message);
    assert!(
        value.message.contains("current UTC instant"),
        "{}",
        value.message
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    // The typed date form converts a real calendar instant: 2000-01-01 12:00 UT
    // is the J2000 epoch (2451545.0), and the Unix epoch is 2440587.5.
    for (date, expected) in [
        ("2000-01-01T12:00:00", "2451545.000000"),
        ("1970-01-01", "2440587.500000"),
        ("2026/11/24", "2461368.500000"),
    ] {
        let outcome = app
            .execute(
                &mut session,
                command(
                    CommandId::Extended(ExtendedCommandId::JulianDate),
                    CommandPayload::JulianDate(date.into()),
                ),
            )
            .expect("a real date converts");
        let value = report(&outcome, "julian.value");
        assert!(
            value.message.contains(expected),
            "{date}: expected {expected}, got {}",
            value.message
        );
    }
    assert_eq!(revision(&app), before);

    // Impossible dates are named refusals; nothing is clamped.
    for date in [
        "2026-02-30",
        "2026-13-01",
        "2026-01-01T24:00",
        "not-a-date",
        "202601",
    ] {
        let error = app
            .execute(
                &mut session,
                command(
                    CommandId::Extended(ExtendedCommandId::JulianDate),
                    CommandPayload::JulianDate(date.into()),
                ),
            )
            .expect_err("an impossible date is refused");
        assert!(
            error.to_string().contains("julian.invalid_date"),
            "{date}: {error}"
        );
    }
    assert_eq!(revision(&app), before, "refusals write nothing");
}
#[test]
pub(crate) fn xlist_lists_block_definitions_and_declares_xdata_loss() {
    let (mut app, mut session) = app_with_blocks();
    let before = revision(&app);
    let outcome =
        execute(&mut app, &mut session, ExtendedCommandId::XList).expect("XLIST is admitted");
    let block_rows = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "xlist.block")
        .count();
    assert_eq!(block_rows, 2, "one row per block definition");
    assert!(report(&outcome, "xlist.summary")
        .message
        .contains("2 block definition"));
    assert!(report(&outcome, "xlist.xdata_not_retained")
        .message
        .contains("not retained"));
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn time_names_every_untracked_field_and_reports_only_real_values() {
    let (mut app, mut session) = app_with_blocks();
    let before = revision(&app);
    let outcome = app
        .execute(&mut session, command(CommandId::Time, CommandPayload::None))
        .expect("TIME is admitted");

    let document = report(&outcome, "time.document");
    assert!(
        document.message.contains("database"),
        "{}",
        document.message
    );
    assert!(
        document.message.contains("entities "),
        "{}",
        document.message
    );
    assert!(
        report(&outcome, "time.tracked").message.contains("tracked"),
        "the report names what it can measure"
    );
    // The clock is real; an unsaved document names both missing instants rather
    // than printing an epoch.
    assert!(report(&outcome, "time.utc").message.contains("current UTC"));
    let not_stored = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "time.not_stored")
        .count();
    assert_eq!(not_stored, 2, "creation and last-update are not stored yet");
    let untracked: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "time.not_tracked")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(untracked.len(), 2, "{untracked:?}");
    for field in ["elapsed command time", "elapsed timer"] {
        assert!(
            untracked.iter().any(|message| message.contains(field)),
            "missing {field}: {untracked:?}"
        );
    }
    assert!(report(&outcome, "time.uptime_not_tracked")
        .message
        .contains("uptime"));
    assert!(report(&outcome, "time.local_not_tracked")
        .message
        .contains("local-time"));
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn time_reports_the_stored_creation_and_update_instants() {
    let (mut app, mut session) = app_with_blocks();
    let drawing = Arc::make_mut(
        &mut app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .unwrap()
            .drawing,
    );
    // A first save, then a later one: creation stays, update moves.
    drawing.record_document_saved_at(1_700_000_000);
    drawing.record_document_saved_at(1_700_000_100);
    let outcome = app
        .execute(&mut session, command(CommandId::Time, CommandPayload::None))
        .expect("TIME is admitted");
    let creation = report(&outcome, "time.creation");
    assert!(
        creation.message.contains("2023-11-14T22:13:20Z"),
        "{}",
        creation.message
    );
    let updated = report(&outcome, "time.last_updated");
    assert!(
        updated.message.contains("2023-11-14T22:15:00Z"),
        "{}",
        updated.message
    );
    assert!(
        !outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "time.not_stored"),
        "both stored instants are reported"
    );
}
