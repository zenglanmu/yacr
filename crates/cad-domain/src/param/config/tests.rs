use super::*;
use crate::param::ParamKind;

fn seq(value: u64) -> ParamSeq {
    ParamSeq(value)
}

fn base() -> ParamTable {
    ParamTable::from_rows([
        ParamRow::new(seq(1), "thickness", ParamKind::Length, Expr::num(10.0)).unwrap(),
        ParamRow::new(seq(2), "hole", ParamKind::Length, Expr::num(5.0)).unwrap(),
    ])
    .unwrap()
}

fn config(name: &str) -> ParamConfig {
    ParamConfig::new(name).unwrap()
}

#[test]
fn an_override_replaces_the_expression_and_marks_the_status() {
    let base = base();
    let mut thin = config("thin");
    thin.set_override(seq(1), Expr::num(4.0)).unwrap();
    let mut configs = ParamConfigTable::new();
    configs.insert(thin).unwrap();

    let (effective, status) = resolve_active(&base, &configs, Some("thin")).unwrap();
    assert_eq!(effective.get(seq(1)).unwrap().expr, Expr::num(4.0));
    assert_eq!(effective.get(seq(1)).unwrap().name, "thickness");
    assert_eq!(status.overridden, BTreeSet::from([seq(1)]));
    assert_eq!(status.inherited, BTreeSet::from([seq(2)]));
    assert_eq!(status.name.as_deref(), Some("thin"));
    // The base table is untouched (overlays are derived).
    assert_eq!(base.get(seq(1)).unwrap().expr, Expr::num(10.0));
}

#[test]
fn clearing_an_override_removes_it_and_returns_to_the_base_value() {
    let base = base();
    let mut thin = config("thin");
    assert!(!thin.clear_override(seq(1)), "no override yet: no-op");
    thin.set_override(seq(1), Expr::num(4.0)).unwrap();
    thin.set_override(seq(2), Expr::num(1.0)).unwrap();
    assert!(
        thin.clear_override(seq(1)),
        "the stored override is removed"
    );
    assert!(!thin.clear_override(seq(1)), "a second clear is a no-op");
    assert_eq!(thin.overrides.len(), 1);
    assert_eq!(thin.overrides.get(&seq(2)), Some(&Expr::num(1.0)));

    let mut configs = ParamConfigTable::new();
    configs.insert(thin).unwrap();
    let (effective, status) = resolve_active(&base, &configs, Some("thin")).unwrap();
    assert_eq!(
        effective.get(seq(1)).unwrap().expr,
        Expr::num(10.0),
        "the cleared sequence falls back to the base expression"
    );
    assert!(!status.overridden.contains(&seq(1)));
    assert!(status.inherited.contains(&seq(1)));
    assert!(status.overridden.contains(&seq(2)));
}

#[test]
fn clearing_an_unknown_sequence_is_a_no_op() {
    let mut thin = config("thin");
    thin.set_override(seq(1), Expr::num(4.0)).unwrap();
    assert!(!thin.clear_override(seq(9)));
    assert_eq!(thin.overrides.len(), 1);
    assert_eq!(thin.overrides.get(&seq(1)), Some(&Expr::num(4.0)));
}

#[test]
fn a_child_wins_over_its_parent() {
    let base = base();
    let mut parent = config("parent");
    parent.set_override(seq(1), Expr::num(8.0)).unwrap();
    let mut child = config("child");
    child.set_override(seq(1), Expr::num(2.0)).unwrap();
    child.parent = Some("parent".to_string());
    let mut configs = ParamConfigTable::new();
    configs.insert(parent).unwrap();
    configs.insert(child).unwrap();

    let (effective, _) = resolve_active(&base, &configs, Some("child")).unwrap();
    assert_eq!(effective.get(seq(1)).unwrap().expr, Expr::num(2.0));
}

#[test]
fn suppression_removes_the_row_and_marks_the_status() {
    let base = base();
    let mut configs = ParamConfigTable::new();
    let mut without_hole = config("without_hole");
    without_hole.suppress(seq(2));
    configs.insert(without_hole).unwrap();

    let (effective, status) = resolve_active(&base, &configs, Some("without_hole")).unwrap();
    assert!(effective.get(seq(2)).is_none());
    assert_eq!(status.suppressed, BTreeSet::from([seq(2)]));
}

#[test]
fn suppressing_a_referenced_parameter_is_refused() {
    let base = ParamTable::from_rows([
        ParamRow::new(seq(1), "a", ParamKind::Length, Expr::num(10.0)).unwrap(),
        ParamRow::new(seq(2), "b", ParamKind::Length, Expr::reference(seq(1))).unwrap(),
    ])
    .unwrap();
    let mut configs = ParamConfigTable::new();
    let mut broken = config("broken");
    broken.suppress(seq(1));
    configs.insert(broken).unwrap();

    let error = resolve_active(&base, &configs, Some("broken")).unwrap_err();
    assert_eq!(error.code(), super::super::PARAM_UNKNOWN_REFERENCE);
}

#[test]
fn a_parent_cycle_is_refused_even_when_unused() {
    let base = base();
    let mut a = config("a");
    a.parent = Some("b".to_string());
    let mut b = config("b");
    b.parent = Some("a".to_string());
    let mut configs = ParamConfigTable::new();
    configs.insert(a).unwrap();
    configs.insert(b).unwrap();
    let error = configs.validate(&base).unwrap_err();
    assert_eq!(error.code(), PARAM_CONFIG_CYCLE);
}

#[test]
fn renaming_a_config_renames_the_row_and_every_child_parent_link() {
    let base = base();
    let mut parent = config("parent");
    parent.set_override(seq(1), Expr::num(4.0)).unwrap();
    parent.suppress(seq(2));
    let mut child = config("child");
    child.parent = Some("parent".to_string());
    let mut second = config("second");
    second.parent = Some("parent".to_string());
    let mut table = ParamConfigTable::new();
    table.insert(parent).unwrap();
    table.insert(child).unwrap();
    table.insert(second).unwrap();

    table.rename("parent", "renamed").unwrap();
    assert!(table.get("parent").is_none());
    let renamed = table.get("renamed").expect("the row moved");
    assert_eq!(renamed.name, "renamed");
    assert_eq!(
        renamed.overrides,
        BTreeMap::from([(seq(1), Expr::num(4.0))])
    );
    assert_eq!(renamed.suppressed, BTreeSet::from([seq(2)]));
    for child in ["child", "second"] {
        assert_eq!(
            table.get(child).expect("child").parent.as_deref(),
            Some("renamed"),
            "{child} follows its parent's new name"
        );
    }
    table
        .validate(&base)
        .expect("the renamed table still validates");
}

#[test]
fn a_rename_refusal_leaves_the_table_exactly_as_it_was() {
    let mut child = config("child");
    child.parent = Some("parent".to_string());
    let mut parent = config("parent");
    parent.set_override(seq(1), Expr::num(4.0)).unwrap();
    let mut table = ParamConfigTable::new();
    table.insert(parent).unwrap();
    table.insert(child).unwrap();
    let before = table.clone();

    let error = table.rename("parent", "child").unwrap_err();
    assert_eq!(error.code(), super::super::PARAM_DUPLICATE_NAME);
    assert_eq!(table, before, "a duplicate refusal writes nothing");

    let error = table.rename("parent", "   ").unwrap_err();
    assert_eq!(error.code(), super::super::PARAM_INVALID_VALUE);
    assert_eq!(table, before, "an empty name writes nothing");

    let error = table.rename("missing", "other").unwrap_err();
    assert_eq!(error.code(), PARAM_UNKNOWN_CONFIG);
    assert_eq!(table, before, "an unknown source writes nothing");

    let mut unchanged = table.clone();
    unchanged
        .rename("parent", "parent")
        .expect("renaming to the stored spelling is a no-op");
    assert_eq!(unchanged, table, "a same-name rename writes nothing");
}

#[test]
fn an_unknown_parent_or_configuration_is_refused() {
    let base = base();
    let mut configs = ParamConfigTable::new();
    let mut child = config("child");
    child.parent = Some("missing".to_string());
    configs.insert(child).unwrap();
    assert_eq!(
        configs.validate(&base).unwrap_err().code(),
        PARAM_UNKNOWN_CONFIG
    );
    assert_eq!(
        resolve_active(&base, &configs, Some("nope"))
            .unwrap_err()
            .code(),
        PARAM_UNKNOWN_CONFIG
    );
}

#[test]
fn an_override_of_a_missing_parameter_is_refused() {
    let base = base();
    let mut configs = ParamConfigTable::new();
    let mut broken = config("broken");
    broken.set_override(seq(9), Expr::num(1.0)).unwrap();
    configs.insert(broken).unwrap();
    assert_eq!(
        configs.validate(&base).unwrap_err().code(),
        super::super::PARAM_UNKNOWN_REFERENCE
    );
}

#[test]
fn a_child_override_re_enables_a_parent_suppression() {
    let base = base();
    let mut parent = config("parent");
    parent.suppress(seq(1));
    let mut child = config("child");
    child.set_override(seq(1), Expr::num(3.0)).unwrap();
    child.parent = Some("parent".to_string());
    let mut configs = ParamConfigTable::new();
    configs.insert(parent).unwrap();
    configs.insert(child).unwrap();

    let (effective, status) = resolve_active(&base, &configs, Some("child")).unwrap();
    assert_eq!(effective.get(seq(1)).unwrap().expr, Expr::num(3.0));
    assert_eq!(status.overridden, BTreeSet::from([seq(1)]));
    assert!(!status.suppressed.contains(&seq(1)));
}

#[test]
fn unsuppressing_removes_the_row_mask_and_keeps_a_coexisting_override() {
    let base = base();
    let mut thin = config("thin");
    thin.set_override(seq(1), Expr::num(4.0)).unwrap();
    assert!(!thin.unsuppress(seq(1)), "no suppression yet: no-op");
    thin.suppress(seq(1));
    thin.suppress(seq(1));
    assert_eq!(thin.suppressed, BTreeSet::from([seq(1)]));
    assert_eq!(
        thin.overrides.get(&seq(1)),
        Some(&Expr::num(4.0)),
        "suppression does not clear the stored override"
    );

    let mut configs = ParamConfigTable::new();
    configs.insert(thin.clone()).unwrap();
    let (effective, status) = resolve_active(&base, &configs, Some("thin")).unwrap();
    assert!(
        effective.get(seq(1)).is_none(),
        "suppression wins over the override in the same configuration"
    );
    assert_eq!(status.suppressed, BTreeSet::from([seq(1)]));
    assert!(status.overridden.is_empty());

    assert!(thin.unsuppress(seq(1)), "the stored suppression is removed");
    assert!(!thin.unsuppress(seq(1)), "a second unsuppress is a no-op");
    assert_eq!(
        thin.overrides.get(&seq(1)),
        Some(&Expr::num(4.0)),
        "unsuppression leaves the override in place"
    );

    let mut configs = ParamConfigTable::new();
    configs.insert(thin).unwrap();
    let (effective, status) = resolve_active(&base, &configs, Some("thin")).unwrap();
    assert_eq!(effective.get(seq(1)).unwrap().expr, Expr::num(4.0));
    assert_eq!(status.overridden, BTreeSet::from([seq(1)]));
    assert!(status.suppressed.is_empty());
}

#[test]
fn a_child_suppression_toggle_returns_to_the_parent_suppression() {
    let base = base();
    let mut parent = config("parent");
    parent.suppress(seq(1));
    let mut child = config("child");
    child.parent = Some("parent".to_string());
    let mut configs = ParamConfigTable::new();
    configs.insert(parent).unwrap();
    configs.insert(child).unwrap();

    let (effective, status) = resolve_active(&base, &configs, Some("child")).unwrap();
    assert!(effective.get(seq(1)).is_none());
    assert_eq!(
        status.suppressed,
        BTreeSet::from([seq(1)]),
        "the child inherits its parent's suppression"
    );

    assert!(
        !configs.get_mut("child").unwrap().unsuppress(seq(1)),
        "the child has no suppression of its own"
    );
    configs.get_mut("child").unwrap().suppress(seq(1));
    assert!(configs.get_mut("child").unwrap().unsuppress(seq(1)));
    let (effective, status) = resolve_active(&base, &configs, Some("child")).unwrap();
    assert!(
        effective.get(seq(1)).is_none(),
        "clearing the child's own entry leaves the parent's suppression in force"
    );
    assert_eq!(status.suppressed, BTreeSet::from([seq(1)]));
}

#[test]
fn a_child_suppression_wins_over_a_parent_override() {
    let base = base();
    let mut parent = config("parent");
    parent.set_override(seq(1), Expr::num(8.0)).unwrap();
    let mut child = config("child");
    child.suppress(seq(1));
    child.parent = Some("parent".to_string());
    let mut configs = ParamConfigTable::new();
    configs.insert(parent).unwrap();
    configs.insert(child).unwrap();

    let (effective, status) = resolve_active(&base, &configs, Some("child")).unwrap();
    assert!(effective.get(seq(1)).is_none());
    assert_eq!(status.suppressed, BTreeSet::from([seq(1)]));
    assert!(!status.overridden.contains(&seq(1)));
}

#[test]
fn no_active_configuration_returns_the_base_table() {
    let base = base();
    let configs = ParamConfigTable::new();
    let (effective, status) = resolve_active(&base, &configs, None).unwrap();
    assert_eq!(effective, base);
    assert_eq!(status, ConfigStatus::default());
}

#[test]
fn an_override_must_still_match_the_base_kind() {
    let base = ParamTable::from_rows([
        ParamRow::new(seq(1), "thickness", ParamKind::Length, Expr::num(10.0)).unwrap(),
        ParamRow::new(seq(3), "angle", ParamKind::Angle, Expr::num(1.0)).unwrap(),
    ])
    .unwrap();
    let mut configs = ParamConfigTable::new();
    let mut wrong = config("wrong");
    wrong.set_override(seq(1), Expr::reference(seq(3))).unwrap();
    configs.insert(wrong).unwrap();
    let error = resolve_active(&base, &configs, Some("wrong")).unwrap_err();
    assert_eq!(error.code(), super::super::PARAM_UNIT_MISMATCH);
}

#[test]
fn a_description_is_trimmed_and_an_empty_text_clears_it() {
    let mut thin = config("thin");
    assert_eq!(
        thin.description, "",
        "a new configuration has no description"
    );
    thin.set_description("  Wall thickness variant  ").unwrap();
    assert_eq!(thin.description, "Wall thickness variant");
    thin.set_description("   ").unwrap();
    assert_eq!(
        thin.description, "",
        "whitespace-only clears the description"
    );
}

#[test]
fn a_description_with_a_control_character_or_over_budget_is_refused() {
    let mut thin = config("thin");
    thin.set_description("kept").unwrap();
    for bad in ["two\nlines", "tab\there", "trailing\r"] {
        let error = thin.set_description(bad).unwrap_err();
        assert_eq!(error.code(), PARAM_CONFIG_DESCRIPTION, "{bad:?}");
        assert_eq!(thin.description, "kept", "a refusal writes nothing");
    }
    let over = "x".repeat(PARAM_MAX_CONFIG_DESCRIPTION_BYTES + 1);
    let error = thin.set_description(&over).unwrap_err();
    assert_eq!(error.code(), PARAM_CONFIG_DESCRIPTION);
    assert_eq!(thin.description, "kept");
    let exact = "x".repeat(PARAM_MAX_CONFIG_DESCRIPTION_BYTES);
    thin.set_description(&exact).unwrap();
    assert_eq!(thin.description.len(), PARAM_MAX_CONFIG_DESCRIPTION_BYTES);
}

#[test]
fn validate_refuses_a_description_assigned_past_the_setter() {
    let base = base();
    let mut broken = config("broken");
    broken.description = "two\nlines".to_string();
    assert_eq!(
        broken.validate(&base).unwrap_err().code(),
        PARAM_CONFIG_DESCRIPTION
    );
    broken.description = "x".repeat(PARAM_MAX_CONFIG_DESCRIPTION_BYTES + 1);
    assert_eq!(
        broken.validate(&base).unwrap_err().code(),
        PARAM_CONFIG_DESCRIPTION
    );
}

#[test]
fn set_parent_sets_and_clears_the_parent_link() {
    let mut child = config("child");
    assert_eq!(child.parent, None);
    child.set_parent(Some("parent".to_string())).unwrap();
    assert_eq!(child.parent.as_deref(), Some("parent"));
    // Setting the same parent again is admitted and leaves the link intact.
    child.set_parent(Some("parent".to_string())).unwrap();
    assert_eq!(child.parent.as_deref(), Some("parent"));
    child.set_parent(None).unwrap();
    assert_eq!(child.parent, None, "None clears the parent link");
    child.set_parent(None).unwrap();
    assert_eq!(child.parent, None, "clearing an absent parent is a no-op");
}

#[test]
fn set_parent_validates_the_parent_name_and_keeps_the_old_link_on_refusal() {
    let mut child = config("child");
    child.set_parent(Some("parent".to_string())).unwrap();
    let over = "x".repeat(super::super::PARAM_MAX_NAME_BYTES + 1);
    for bad in [String::new(), "   ".to_string(), over] {
        let error = child.set_parent(Some(bad.clone())).unwrap_err();
        assert_eq!(error.code(), super::super::PARAM_INVALID_VALUE, "{bad:?}");
        assert_eq!(
            child.parent.as_deref(),
            Some("parent"),
            "a refused parent name leaves the stored link unchanged"
        );
    }
}

#[test]
fn set_parent_refuses_a_self_reference() {
    let mut looped = config("looped");
    let error = looped.set_parent(Some("looped".to_string())).unwrap_err();
    assert_eq!(error.code(), PARAM_CONFIG_CYCLE);
    assert_eq!(looped.parent, None, "a refused self-parent writes nothing");
}

#[test]
fn a_three_level_parent_chain_resolves_grandparent_then_parent_then_child() {
    let base = base();
    let mut grandparent = config("grandparent");
    grandparent.set_override(seq(1), Expr::num(30.0)).unwrap();
    let mut parent = config("parent");
    parent.set_parent(Some("grandparent".to_string())).unwrap();
    parent.set_override(seq(2), Expr::num(4.0)).unwrap();
    let mut child = config("child");
    child.set_parent(Some("parent".to_string())).unwrap();
    let mut configs = ParamConfigTable::new();
    configs.insert(grandparent).unwrap();
    configs.insert(parent).unwrap();
    configs.insert(child).unwrap();
    configs.validate(&base).expect("the chain is acyclic");

    let (effective, status) = resolve_active(&base, &configs, Some("child")).unwrap();
    assert_eq!(
        effective.get(seq(1)).unwrap().expr,
        Expr::num(30.0),
        "the grandparent override reaches the child"
    );
    assert_eq!(
        effective.get(seq(2)).unwrap().expr,
        Expr::num(4.0),
        "the parent override reaches the child"
    );
    assert_eq!(
        status.overridden,
        BTreeSet::from([seq(1), seq(2)]),
        "both inherited overrides are reported"
    );
}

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
