
#[test]
fn named_purge_through_the_host_updates_candidates_and_undo_restores_the_row() {
    let core = core_with_purge_fixture();
    core.command(
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::Style, vec!["NOTES".into()]),
    )
    .expect("PURGE STYLE NOTES");
    let after = core.purge_candidates();
    assert!(
        after
            .candidates
            .iter()
            .all(|row| !(row.kind == "style" && row.name == "NOTES")),
        "the removed style is no longer a candidate: {:?}",
        after.candidates
    );
    assert_eq!(
        after
            .candidates
            .iter()
            .find(|row| row.kind == "style" && row.name == "TITLE")
            .and_then(|row| row.reason.as_deref()),
        Some("style.in_use")
    );

    core.command(CommandId::Undo, CommandPayload::None)
        .expect("undo the named purge");
    let restored = core.purge_candidates();
    assert!(
        restored
            .candidates
            .iter()
            .any(|row| row.kind == "style" && row.name == "NOTES" && row.purgeable),
        "undo restores the purged style"
    );
}

#[test]
fn named_purge_removes_dim_mleader_and_material_rows_and_keeps_refusals() {
    let core = core_with_purge_fixture();
    core.command(
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::DimStyle, vec!["ISO".into()]),
    )
    .expect("PURGE DIMSTYLE ISO");
    assert!(
        core.purge_candidates()
            .candidates
            .iter()
            .all(|row| !(row.kind == "dimstyle" && row.name == "ISO")),
        "the purged dimension style is gone"
    );
    core.command(
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::MLeaderStyle, vec!["LDR_UNUSED".into()]),
    )
    .expect("PURGE MLEADERSTYLE LDR_UNUSED");
    assert!(
        core.purge_candidates()
            .candidates
            .iter()
            .all(|row| !(row.kind == "mleaderstyle" && row.name == "LDR_UNUSED")),
        "the purged multileader style is gone"
    );
    core.command(
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::Material, vec!["Blue".into()]),
    )
    .expect("PURGE MATERIAL Blue");
    let after = core.purge_candidates();
    assert!(
        after
            .candidates
            .iter()
            .all(|row| !(row.kind == "material" && row.name == "Blue")),
        "the purged material is gone"
    );
    assert!(
        after
            .candidates
            .iter()
            .any(|row| row.kind == "material" && row.name == "Red" && !row.purgeable),
        "a painted material stays a refused candidate"
    );
    core.command(
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::Material, vec!["Red".into()]),
    )
    .expect("a refused material is a diagnostic, not a hard error");
    assert!(core
        .purge_candidates()
        .candidates
        .iter()
        .any(|row| { row.kind == "material" && row.name == "Red" && !row.purgeable }));
}

#[test]
fn purge_candidates_report_current_before_in_use_for_a_referenced_dimstyle() {
    let core = core_with_purge_fixture();
    {
        let mut controller = core.controller.borrow_mut();
        controller.session.current_dim_style = "USED_DIM".into();
    }
    let list = core.purge_candidates();
    let row = list
        .candidates
        .iter()
        .find(|row| row.kind == "dimstyle" && row.name == "USED_DIM")
        .expect("USED_DIM is a candidate");
    assert!(!row.purgeable);
    assert_eq!(
        row.reason.as_deref(),
        Some("dimstyle.current_undeletable"),
        "the current guard precedes the in-use guard for a referenced style"
    );
    let standard = list
        .candidates
        .iter()
        .find(|row| row.kind == "dimstyle" && row.name == "Standard")
        .expect("Standard is a candidate");
    assert_eq!(
        standard.reason.as_deref(),
        Some("dimstyle.standard_undeletable"),
        "Standard keeps its permanent protection when it is not current"
    );
    let iso = list
        .candidates
        .iter()
        .find(|row| row.kind == "dimstyle" && row.name == "ISO")
        .expect("ISO is a candidate");
    assert!(iso.purgeable, "the unused non-current row stays purgeable");
    assert_eq!(iso.reason.as_deref(), None);
}
