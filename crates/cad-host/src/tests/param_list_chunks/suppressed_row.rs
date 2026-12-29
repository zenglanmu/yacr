
#[test]
fn a_suppressed_row_keeps_the_base_value_in_both_columns() {
    let list = param_core(true).param_list().expect("active mix list");
    // `mix` overrides r=5 and suppresses s; the base rows are r=20, s=7.
    let r = &list.rows[0];
    assert_eq!((r.base, r.value), (20.0, 5.0));
    let s = &list.rows[2];
    assert_eq!(s.status, "suppressed");
    assert_eq!(
        (s.base, s.value),
        (7.0, 7.0),
        "a suppressed row falls back to the base value in value and keeps it in base"
    );
    let cell = &s.configs[0];
    assert_eq!(
        (cell.value, cell.status.as_str()),
        (7.0, "suppressed"),
        "the suppressed configuration cell also reports the base fallback"
    );
}

#[test]
fn a_child_configuration_without_its_own_override_still_reports_the_base_value() {
    let list = core_for_database(param_database_with_configs(
        child_of_small_configs(),
        Some("child"),
    ))
    .param_list()
    .expect("child active list");
    assert_eq!(list.active.as_deref(), Some("child"));
    let r = &list.rows[0];
    assert_eq!(
        r.base, 20.0,
        "inheriting an override does not move the base value"
    );
    assert_eq!(
        r.value, 12.0,
        "the child inherits the parent's r=12 override"
    );
    assert_eq!(r.status, "overridden");
    let child_cell = r
        .configs
        .iter()
        .find(|cell| cell.name == "child")
        .expect("child cell");
    assert_eq!(
        (child_cell.value, child_cell.status.as_str()),
        (12.0, "overridden"),
        "the inherited cell reports the parent's effective value"
    );
}
