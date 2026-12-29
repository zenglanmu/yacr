
#[test]
pub(crate) fn the_typed_configdesc_line_sets_and_clears_a_description() {
    let session = param_session();
    session
        .command("-PARAMETERS CONFIGDESC mix Wall thickness variant")
        .expect("the description write is admitted");
    let list = session.param_list().expect("list");
    assert_eq!(list.configurations[0].description, "Wall thickness variant");
    assert!(
        list.configurations[0].active,
        "metadata never changes the active mode"
    );
    assert_eq!(list.configurations[0].overrides, 1);
    assert_eq!(list.configurations[0].suppressed, 1);

    session
        .command("-PARAMETERS CONFIGDESC mix")
        .expect("an empty description clears it");
    assert_eq!(
        session.param_list().expect("list").configurations[0].description,
        ""
    );

    let refused = session
        .command("-PARAMETERS CONFIGDESC missing note")
        .expect_err("an unknown configuration is refused");
    assert!(refused.contains("param.unknown_config"), "{refused}");

    let over = "x".repeat(257);
    let refused = session
        .command(&format!("-PARAMETERS CONFIGDESC mix {over}"))
        .expect_err("an over-budget description is refused by the domain");
    assert!(refused.contains("param.config_description"), "{refused}");
    assert_eq!(
        session.param_list().expect("list").configurations[0].description,
        "",
        "a refused description writes nothing"
    );
}

// ---------------------------------------------------------------------------
// `-PARAMETERS CONFIGSET|CONFIGUNSET` (stored configuration overrides).
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn the_configuration_override_grammar_parses_config_names_targets_and_expressions() {
    let resolve = |name: &str| match name {
        "radius" => Some(1),
        _ => names(name),
    };
    assert_eq!(
        parse_dash_parameters_argument("CONFIGSET Base radius 10", resolve).expect("name target"),
        DashParametersOps::ConfigSet {
            name: "Base".into(),
            target: ParamTarget::Seq(1),
            expr: Expr::Num(10.0),
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("configset \"Wide wall\" 2 q * 2", names)
            .expect("quoted config and sequence target"),
        DashParametersOps::ConfigSet {
            name: "Wide wall".into(),
            target: ParamTarget::Seq(2),
            expr: Expr::Op {
                op: BinaryOp::Mul,
                lhs: Box::new(Expr::Ref(ParamSeq(2))),
                rhs: Box::new(Expr::Num(2.0)),
            },
        }
    );
    // An unknown numeric token is a sequence, not an invented name.
    assert_eq!(
        parse_dash_parameters_argument("CONFIGSET mix 9 5", names).expect("unknown sequence"),
        DashParametersOps::ConfigSet {
            name: "mix".into(),
            target: ParamTarget::Seq(9),
            expr: Expr::Num(5.0),
        }
    );
    // An unknown name stays a name for the session's `param.unknown_name`.
    assert_eq!(
        parse_dash_parameters_argument("CONFIGSET mix missing 5", names).expect("unknown name"),
        DashParametersOps::ConfigSet {
            name: "mix".into(),
            target: ParamTarget::Name("missing".into()),
            expr: Expr::Num(5.0),
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("CONFIGUNSET mix r", names).expect("unset name"),
        DashParametersOps::ConfigUnset {
            name: "mix".into(),
            target: ParamTarget::Seq(1),
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("configunset \"Wide wall\" 2", names).expect("unset seq"),
        DashParametersOps::ConfigUnset {
            name: "Wide wall".into(),
            target: ParamTarget::Seq(2),
        }
    );
}

#[test]
pub(crate) fn the_configuration_override_grammar_refuses_missing_and_extra_operands() {
    for refused in [
        "CONFIGSET",
        "CONFIGSET mix",
        "CONFIGSET mix r",
        "CONFIGSET \"\" r 1",
        "CONFIGSET mix r 1 2",
        "CONFIGSET \"mix\tx\" r 1",
        "CONFIGUNSET",
        "CONFIGUNSET mix",
        "CONFIGUNSET mix r extra",
        "CONFIGUNSET \"\" r",
        "CONFIGUNSET \"mix\tx\" r",
    ] {
        assert!(
            parse_dash_parameters_argument(refused, names).is_err(),
            "{refused:?} must be refused"
        );
    }
    let error = parse_dash_parameters_argument("CONFIGSET mix r 1..2", names).unwrap_err();
    assert_eq!(error.code(), "param.invalid_value");
    let error =
        parse_dash_parameters_argument("CONFIGSET mix r unknown_name + 1", names).unwrap_err();
    assert_eq!(error.code(), "param.unknown_reference");
}

#[test]
pub(crate) fn the_typed_configset_and_configunset_round_trip_and_project_overrides() {
    let session = param_session();
    let revision = || {
        session
            .core
            .controller
            .borrow()
            .drawing()
            .map(|drawing| drawing.revision())
    };
    let list = session.param_list().expect("list");
    assert_eq!(list.configurations[0].overrides, 1);
    assert_eq!(
        list.rows
            .iter()
            .find(|row| row.name == "q")
            .expect("q")
            .value,
        10.0
    );

    session
        .command("-PARAMETERS CONFIGSET mix q 3")
        .expect("set override by name");
    let list = session.param_list().expect("list");
    assert!(list.configurations[0].active);
    assert_eq!(
        list.configurations[0].overrides, 2,
        "the stored override count projects the new override"
    );
    let q = list.rows.iter().find(|row| row.name == "q").expect("q");
    assert_eq!(q.status, "overridden");
    assert_eq!(q.value, 3.0);

    // A numeric sequence targets the same row and replaces the override.
    session
        .command("-PARAMETERS CONFIGSET mix 2 4")
        .expect("set override by sequence");
    let list = session.param_list().expect("list");
    assert_eq!(list.configurations[0].overrides, 2);
    let q = list.rows.iter().find(|row| row.name == "q").expect("q");
    assert_eq!(q.status, "overridden");
    assert_eq!(q.value, 4.0);

    let before = revision().expect("revision");
    session
        .command("-PARAMETERS CONFIGUNSET mix q")
        .expect("unset override");
    assert_eq!(
        revision(),
        Some(Revision(before.0 + 1)),
        "a real override removal is one revision"
    );
    let list = session.param_list().expect("list");
    assert_eq!(list.configurations[0].overrides, 1, "the override is gone");
    let q = list.rows.iter().find(|row| row.name == "q").expect("q");
    assert_eq!(q.status, "inherited");
    assert_eq!(q.value, 10.0);

    // A second unset has nothing to remove: no revision, still admitted.
    let before = revision();
    session
        .command("-PARAMETERS CONFIGUNSET mix q")
        .expect("a no-op unset is admitted");
    assert_eq!(revision(), before, "nothing to change bumps no revision");
    assert_eq!(
        session.param_list().expect("list").configurations[0].overrides,
        1
    );
}

#[test]
pub(crate) fn a_configuration_override_child_inherits_parent_and_unset_returns_to_it() {
    let session = param_session();
    let radius = || {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("drawing");
        match &drawing.entity(EntityId(1)).expect("circle").geometry {
            SemanticGeometry::Circle { radius, .. } => *radius,
            other => panic!("expected a circle, got {other:?}"),
        }
    };
    session
        .command("-PARAMETERS CONFIGNEW child PARENT mix")
        .expect("create the child");
    session
        .command("-PARAMETERS CONFIG child")
        .expect("activate the child");
    let list = session.param_list().expect("list");
    assert_eq!(list.active.as_deref(), Some("child"));
    let r = list.rows.iter().find(|row| row.name == "r").expect("r");
    assert_eq!(r.status, "overridden");
    assert_eq!(r.value, 5.0, "the child inherits the parent override");
    assert_eq!(radius(), 5.0, "the derived geometry follows the parent");

    session
        .command("-PARAMETERS CONFIGSET child r 9")
        .expect("child override");
    // The active configuration re-derives in the same revision: no reactivation.
    let list = session.param_list().expect("list");
    let r = list.rows.iter().find(|row| row.name == "r").expect("r");
    assert_eq!(r.status, "overridden");
    assert_eq!(r.value, 9.0, "the child override wins over the parent");
    assert_eq!(radius(), 9.0, "the bound geometry follows immediately");

    session
        .command("-PARAMETERS CONFIGUNSET child r")
        .expect("unset the child override");
    let list = session.param_list().expect("list");
    let r = list.rows.iter().find(|row| row.name == "r").expect("r");
    assert_eq!(r.status, "overridden");
    assert_eq!(r.value, 5.0, "unset returns to the inherited parent value");
    assert_eq!(radius(), 5.0, "the bound geometry returns immediately");
}

#[test]
pub(crate) fn the_typed_configset_refuses_unknown_names_and_kind_mismatches() {
    let session = param_session();
    let revision = || {
        session
            .core
            .controller
            .borrow()
            .drawing()
            .map(|drawing| drawing.revision())
    };
    let before = revision();
    let refused = session
        .command("-PARAMETERS CONFIGSET missing q 3")
        .expect_err("an unknown configuration is refused");
    assert!(refused.contains("param.unknown_config"), "{refused}");
    let refused = session
        .command("-PARAMETERS CONFIGSET mix nope 3")
        .expect_err("an unknown parameter name is refused");
    assert!(refused.contains("param.unknown_name"), "{refused}");
    let refused = session
        .command("-PARAMETERS CONFIGSET mix 9 3")
        .expect_err("an unknown sequence is refused");
    assert!(refused.contains("param.unknown_reference"), "{refused}");
    let refused = session
        .command("-PARAMETERS CONFIGSET mix 1.5 3")
        .expect_err("a non-integer target is not a sequence");
    assert!(refused.contains("param.unknown_name"), "{refused}");
    let refused = session
        .command("-PARAMETERS CONFIGSET mix q $")
        .expect_err("an unparsable expression is refused by the grammar");
    assert!(refused.contains("unsupported CAD command"), "{refused}");
    let refused = session
        .command("-PARAMETERS CONFIGSET mix q 1 2")
        .expect_err("extra expression tokens are refused");
    assert!(refused.contains("unsupported CAD command"), "{refused}");
    let refused = session
        .command("-PARAMETERS CONFIGUNSET missing q")
        .expect_err("an unknown configuration is refused");
    assert!(refused.contains("param.unknown_config"), "{refused}");
    let refused = session
        .command("-PARAMETERS CONFIGUNSET mix nope")
        .expect_err("an unknown parameter name is refused");
    assert!(refused.contains("param.unknown_name"), "{refused}");
    let refused = session
        .command("-PARAMETERS CONFIGUNSET mix 9")
        .expect_err("an unknown sequence is refused");
    assert!(refused.contains("param.unknown_reference"), "{refused}");
    assert_eq!(revision(), before, "every refusal writes nothing");
    assert_eq!(
        session.param_list().expect("list").configurations[0].overrides,
        1
    );

    // An angle-kind expression cannot override a length parameter.
    session
        .command("-PARAMETERS NEW ang angle 1")
        .expect("create an angle parameter");
    let before = revision();
    let refused = session
        .command("-PARAMETERS CONFIGSET mix r ang")
        .expect_err("a kind mismatch is refused");
    assert!(refused.contains("param.unit_mismatch"), "{refused}");
    assert_eq!(revision(), before, "the kind refusal writes nothing");
    assert_eq!(
        session.param_list().expect("list").configurations[0].overrides,
        1
    );

    // A self-reference is a cycle, not a silent base evaluation.
    let refused = session
        .command("-PARAMETERS CONFIGSET mix r r + 1")
        .expect_err("a self-referencing override is refused");
    assert!(refused.contains("param.cycle"), "{refused}");
    assert_eq!(revision(), before, "the cycle refusal writes nothing");
    assert_eq!(
        session.param_list().expect("list").configurations[0].overrides,
        1
    );
}
