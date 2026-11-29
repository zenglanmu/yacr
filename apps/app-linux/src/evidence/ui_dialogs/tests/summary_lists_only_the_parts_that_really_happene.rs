#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn summary_lists_only_the_parts_that_really_happened() {
    let mut evidence = Evidence::default();
    evidence.set_document(Some("synthetic-four-lines.dwg".to_string()));
    evidence.set_main_xid("0x3a00007".to_string());
    evidence.set_palette(true, Some("1024x768".to_string()));
    evidence.set_selection(1, true);
    evidence.set_command_log(3, true, Some("3.1623".to_string()));
    evidence.set_popup(
        "options:yacr-options:true".to_string(),
        Some("options"),
        Some("0x3a00042".to_string()),
    );
    evidence.set_close_ack();
    evidence.set_popup_after_close("-".to_string());

    let summary = evidence.summary(30);
    assert!(
        summary.contains("ui_dialogs_trigger=probe_driver_not_a_real_click"),
        "{summary}"
    );
    assert!(summary.contains("ui_dialogs_synthetic=1"), "{summary}");
    assert!(
        summary.contains("document=synthetic-four-lines.dwg"),
        "{summary}"
    );
    assert!(summary.contains("main_xid=0x3a00007"), "{summary}");
    assert!(summary.contains("selection_count=1"), "{summary}");
    assert!(summary.contains("commandlog_dist_command=1"), "{summary}");
    assert!(
        summary.contains("commandlog_dist_value=3.1623"),
        "{summary}"
    );
    assert!(summary.contains("popup_xid=0x3a00042"), "{summary}");
    assert!(summary.contains("popup_native_handle=options"), "{summary}");
    assert!(summary.contains("ui_dialogs_hold_s=30"), "{summary}");
    assert_eq!(
        verified_list(&summary),
        "properties_palette_mounted,selection_rows,commandline_submitted,\
         commandline_dist_result,options_dialog_open,options_dialog_xid,\
         options_dialog_closed"
    );
    assert!(summary.contains("ui_dialogs_failed=-"), "{summary}");
}
#[test]
pub(crate) fn a_degraded_run_cannot_read_as_a_pass() {
    let mut evidence = Evidence::default();
    evidence.set_palette(true, Some("1024x768".to_string()));
    let summary = evidence.summary(10);
    assert!(
        summary.contains("ui_dialogs_verified=properties_palette_mounted"),
        "{summary}"
    );
    for absent in [
        "selection_rows",
        "commandline_submitted",
        "options_dialog_open",
        "options_dialog_xid",
        "options_dialog_closed",
    ] {
        assert!(!summary.contains(absent), "{summary} claims {absent}");
    }
    assert!(summary.contains("ui_dialogs_hold_s=10"), "{summary}");
}
#[test]
pub(crate) fn a_closed_first_popup_read_is_not_a_failure_because_one_retry_is_scheduled() {
    let mut evidence = Evidence::default();
    evidence.set_popup("-".to_string(), None, None);
    assert!(!evidence.popup_opened());
    let summary = evidence.summary(10);
    assert!(summary.contains("options_popup=-"), "{summary}");
    assert!(
        summary.contains("ui_dialogs_failed=-"),
        "a first read before the retry must not fail the run: {summary}"
    );
    assert!(
        !summary.contains("options_dialog_xid"),
        "{summary} claims an XID it never read"
    );

    // The retry read is the one that judges.
    evidence.fail_popup_never_opened("-");
    let summary = evidence.summary(10);
    assert!(
        summary.contains("options_popup=the_Options_dialog_never_opened_(last_read_-)"),
        "{summary}"
    );
}
#[test]
pub(crate) fn palette_absence_a_wrong_selection_and_a_null_popup_are_recorded_as_failures() {
    let mut evidence = Evidence::default();
    evidence.set_palette(false, None);
    evidence.set_selection(2, false);
    evidence.set_command_log(1, false, None);
    evidence.set_popup("-".to_string(), None, None);
    evidence.fail_popup_never_opened("-");
    evidence.set_popup_after_close("options:yacr-options:true".to_string());

    let summary = evidence.summary(10);
    assert!(summary.contains("properties_palette=0"), "{summary}");
    assert!(
        summary.contains("properties=the_palette_is_not_mounted_after_Ctrl+1"),
        "{summary}"
    );
    assert!(
        summary.contains("selection=expected_count=1,_read_2"),
        "{summary}"
    );
    assert!(
        summary.contains("commandlog=no_admitted_DIST_entry_in_commandLog"),
        "{summary}"
    );
    assert!(
        summary.contains("options_popup=the_Options_dialog_never_opened_(last_read_-)"),
        "{summary}"
    );
    assert!(
        summary.contains("popup_after_close=expected_-,_read_options:yacr-options:true"),
        "{summary}"
    );
    assert!(summary.contains("ui_dialogs_verified=-"), "{summary}");
    assert!(!evidence.popup_opened());
}
/// The `ui_dialogs_verified=` value of a summary line (the field is printed
/// between `popup_after_close=… ` and ` ui_dialogs_hold_s=`).
pub(crate) fn verified_list(summary: &str) -> &str {
    let start = summary
        .find("ui_dialogs_verified=")
        .expect("summary has no ui_dialogs_verified field")
        + "ui_dialogs_verified=".len();
    let rest = &summary[start..];
    let end = rest
        .find(" ui_dialogs_hold_s=")
        .expect("verified list is not followed by ui_dialogs_hold_s");
    &rest[..end]
}
