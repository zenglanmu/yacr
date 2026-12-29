
#[test]
fn a_cycle_built_through_set_parent_is_refused_by_validate() {
    let base = base();
    let mut a = config("a");
    // The setter cannot see the other row, so it admits the link; the table is
    // the authority that refuses the closed loop.
    a.set_parent(Some("b".to_string())).unwrap();
    let mut b = config("b");
    b.set_parent(Some("a".to_string())).unwrap();
    let mut configs = ParamConfigTable::new();
    configs.insert(a).unwrap();
    configs.insert(b).unwrap();
    assert_eq!(
        configs.validate(&base).unwrap_err().code(),
        PARAM_CONFIG_CYCLE
    );
    assert_eq!(
        resolve_active(&base, &configs, Some("a"))
            .unwrap_err()
            .code(),
        PARAM_CONFIG_CYCLE
    );
}
