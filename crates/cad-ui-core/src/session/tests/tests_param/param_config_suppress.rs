#![allow(unused_imports, unused_macros)]
use super::*;

fn revision_of(session: &CadSession) -> Revision {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .map(|drawing| drawing.revision())
        .expect("the session has a drawing")
}

fn radius_of(session: &CadSession) -> f64 {
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("drawing");
    match &drawing.entity(EntityId(1)).expect("circle").geometry {
        SemanticGeometry::Circle { radius, .. } => *radius,
        other => panic!("expected a circle, got {other:?}"),
    }
}

fn row<'a>(list: &'a ParamListResponse, name: &str) -> &'a crate::param::ParamListRow {
    list.rows
        .iter()
        .find(|row| row.name == name)
        .expect("the row exists")
}

fn cell<'a>(row: &'a crate::param::ParamListRow, name: &str) -> &'a crate::param::ParamConfigCell {
    row.configs
        .iter()
        .find(|cell| cell.name == name)
        .expect("the configuration cell exists")
}

#[test]
pub(crate) fn the_configuration_suppression_grammar_parses_config_names_and_targets() {
    let resolve = |name: &str| match name {
        "radius" => Some(1),
        _ => names(name),
    };
    assert_eq!(
        parse_dash_parameters_argument("CONFIGSUPPRESS mix r", resolve).expect("suppress name"),
        DashParametersOps::ConfigSuppress {
            name: "mix".into(),
            target: ParamTarget::Seq(1),
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("configsuppress \"Wide wall\" 2", names)
            .expect("quoted config and sequence target"),
        DashParametersOps::ConfigSuppress {
            name: "Wide wall".into(),
            target: ParamTarget::Seq(2),
        }
    );
    // An unknown numeric token is a sequence, not an invented name.
    assert_eq!(
        parse_dash_parameters_argument("CONFIGSUPPRESS mix 9", names).expect("unknown sequence"),
        DashParametersOps::ConfigSuppress {
            name: "mix".into(),
            target: ParamTarget::Seq(9),
        }
    );
    // An unknown name stays a name for the session's `param.unknown_name`.
    assert_eq!(
        parse_dash_parameters_argument("CONFIGSUPPRESS mix missing", names).expect("unknown name"),
        DashParametersOps::ConfigSuppress {
            name: "mix".into(),
            target: ParamTarget::Name("missing".into()),
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("CONFIGUNSUPPRESS mix radius", resolve)
            .expect("unsuppress name"),
        DashParametersOps::ConfigUnsuppress {
            name: "mix".into(),
            target: ParamTarget::Seq(1),
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("configunsuppress \"Wide wall\" 2", names)
            .expect("unsuppress sequence"),
        DashParametersOps::ConfigUnsuppress {
            name: "Wide wall".into(),
            target: ParamTarget::Seq(2),
        }
    );
}

#[test]
pub(crate) fn the_configuration_suppression_grammar_refuses_missing_and_extra_operands() {
    for refused in [
        "CONFIGSUPPRESS",
        "CONFIGSUPPRESS mix",
        "CONFIGSUPPRESS mix r extra",
        "CONFIGSUPPRESS \"\" r",
        "CONFIGSUPPRESS \"mix\tx\" r",
        "CONFIGUNSUPPRESS",
        "CONFIGUNSUPPRESS mix",
        "CONFIGUNSUPPRESS mix r extra",
        "CONFIGUNSUPPRESS \"\" r",
        "CONFIGUNSUPPRESS \"mix\tx\" r",
    ] {
        let error = parse_dash_parameters_argument(refused, names).unwrap_err();
        assert_eq!(error.code(), "param.invalid_value", "{refused:?}");
    }
}

#[test]
pub(crate) fn the_unknown_option_reason_lists_the_suppression_forms() {
    let reason = invalid_dash_parameters_argument_reason("FROB wall");
    for form in ["CONFIGSUPPRESS", "CONFIGUNSUPPRESS"] {
        assert!(reason.contains(form), "{form} missing from {reason}");
    }
}

#[test]
pub(crate) fn the_typed_configsuppress_and_configunsuppress_round_trip_and_project_suppression() {
    let session = param_session();
    let before = revision_of(&session);
    session
        .command("-PARAMETERS CONFIGSUPPRESS mix q")
        .expect("suppress q");
    assert_eq!(
        revision_of(&session),
        Revision(before.0 + 1),
        "a real suppression edit is one revision"
    );
    let list = session.param_list().expect("list");
    assert_eq!(list.active.as_deref(), Some("mix"));
    assert_eq!(
        list.configurations[0].suppressed, 2,
        "mix now suppresses s and q"
    );
    assert_eq!(
        list.configurations[0].overrides, 1,
        "the unrelated override is untouched"
    );
    let q = row(&list, "q");
    assert_eq!(q.status, "suppressed");
    assert_eq!(
        q.value, 10.0,
        "a suppressed row falls back to the base value"
    );
    assert_eq!(cell(q, "mix").status, "suppressed");
    assert_eq!(cell(q, "mix").value, 10.0);

    // The inactive configuration's cell still projects its own suppression.
    session.command("-PARAMETERS CONFIG").expect("base table");
    let list = session.param_list().expect("list");
    assert_eq!(list.active, None);
    let q = row(&list, "q");
    assert_eq!(q.status, "inherited");
    assert_eq!(q.value, 10.0);
    assert_eq!(cell(q, "mix").status, "suppressed");
    assert_eq!(cell(q, "mix").value, 10.0);

    // Activating mix makes the main row suppressed with the base fallback.
    session
        .command("-PARAMETERS CONFIG mix")
        .expect("activate mix");
    let list = session.param_list().expect("list");
    let q = row(&list, "q");
    assert_eq!(q.status, "suppressed");
    assert_eq!(q.value, 10.0);
    assert_eq!(cell(q, "mix").status, "suppressed");

    let before = revision_of(&session);
    session
        .command("-PARAMETERS CONFIGUNSUPPRESS mix q")
        .expect("unsuppress q");
    assert_eq!(
        revision_of(&session),
        Revision(before.0 + 1),
        "a real unsuppression edit is one revision"
    );
    let list = session.param_list().expect("list");
    assert_eq!(list.configurations[0].suppressed, 1);
    let q = row(&list, "q");
    assert_eq!(q.status, "inherited");
    assert_eq!(q.value, 10.0);
    assert_eq!(cell(q, "mix").status, "inherited");

    // Both duplicate operations are admitted no-ops with no revision bump.
    let before = revision_of(&session);
    session
        .command("-PARAMETERS CONFIGUNSUPPRESS mix q")
        .expect("a no-op unsuppression is admitted");
    assert_eq!(
        revision_of(&session),
        before,
        "nothing to change bumps no revision"
    );
    let before = revision_of(&session);
    session
        .command("-PARAMETERS CONFIGSUPPRESS mix s")
        .expect("suppressing an already suppressed row is admitted");
    assert_eq!(
        revision_of(&session),
        before,
        "a no-op suppression bumps no revision"
    );
}

#[test]
pub(crate) fn the_typed_configsuppress_refuses_unknown_configurations_and_parameters() {
    let session = param_session();
    let before = revision_of(&session);
    for (line, code) in [
        (
            "-PARAMETERS CONFIGSUPPRESS missing q",
            "param.unknown_config",
        ),
        ("-PARAMETERS CONFIGSUPPRESS mix nope", "param.unknown_name"),
        (
            "-PARAMETERS CONFIGSUPPRESS mix 9",
            "param.unknown_reference",
        ),
        (
            "-PARAMETERS CONFIGUNSUPPRESS missing q",
            "param.unknown_config",
        ),
        (
            "-PARAMETERS CONFIGUNSUPPRESS mix nope",
            "param.unknown_name",
        ),
        (
            "-PARAMETERS CONFIGUNSUPPRESS mix 9",
            "param.unknown_reference",
        ),
        (
            "-PARAMETERS CONFIGSUPPRESS mix q extra",
            "unsupported CAD command",
        ),
        (
            "-PARAMETERS CONFIGUNSUPPRESS mix",
            "unsupported CAD command",
        ),
    ] {
        let refused = session.command(line).expect_err(line);
        assert!(refused.contains(code), "{line}: {refused}");
    }
    assert_eq!(
        revision_of(&session),
        before,
        "every refusal writes nothing"
    );
    let list = session.param_list().expect("list");
    assert_eq!(list.configurations[0].suppressed, 1);
    assert_eq!(list.configurations[0].overrides, 1);
}

#[test]
pub(crate) fn configuration_suppression_wins_over_an_override_and_child_override_re_enables_it() {
    let session = param_session();
    // mix already overrides r=5. Suppressing r keeps that override stored.
    session
        .command("-PARAMETERS CONFIGSUPPRESS mix r")
        .expect("suppress the overridden r");
    {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("drawing");
        let mix = drawing.param_configs().get("mix").expect("mix");
        assert_eq!(
            mix.overrides.get(&ParamSeq(1)),
            Some(&Expr::Num(5.0)),
            "suppression never clears the stored override"
        );
        assert!(mix.suppressed.contains(&ParamSeq(1)));
    }
    let list = session.param_list().expect("list");
    let r = row(&list, "r");
    assert_eq!(
        r.status, "suppressed",
        "suppression wins over the same configuration's override"
    );
    assert_eq!(
        r.value, 20.0,
        "a suppressed row falls back to its base value"
    );
    assert_eq!(
        radius_of(&session),
        5.0,
        "a binding to the suppressed parameter keeps its last-good geometry"
    );

    // The binding keeps last-good geometry when its parameter is suppressed.
    session.command("-PARAMETERS CONFIG").expect("base table");
    session
        .command("-PARAMETERS CONFIG mix")
        .expect("activate mix again");
    assert_eq!(radius_of(&session), 20.0);
    let list = session.param_list().expect("list");
    assert_eq!(row(&list, "r").status, "suppressed");

    // A child inherits the parent suppression.
    session
        .command("-PARAMETERS CONFIGNEW child PARENT mix")
        .expect("create the child");
    session
        .command("-PARAMETERS CONFIG child")
        .expect("activate the child");
    let list = session.param_list().expect("list");
    let r = row(&list, "r");
    assert_eq!(r.status, "suppressed");
    assert_eq!(cell(r, "child").status, "suppressed");

    // A child override re-enables the sequence its parent suppressed and the
    // active configuration re-derives the geometry in the same revision.
    session
        .command("-PARAMETERS CONFIGSET child r 9")
        .expect("child override");
    let list = session.param_list().expect("list");
    let r = row(&list, "r");
    assert_eq!(r.status, "overridden");
    assert_eq!(r.value, 9.0);
    assert_eq!(cell(r, "child").status, "overridden");
    assert_eq!(
        radius_of(&session),
        9.0,
        "the restored override moves the geometry immediately"
    );

    // Removing the child override returns to the parent suppression: the row is
    // suppressed again and the binding keeps its last-good geometry.
    session
        .command("-PARAMETERS CONFIGUNSET child r")
        .expect("unset the child override");
    let list = session.param_list().expect("list");
    let r = row(&list, "r");
    assert_eq!(r.status, "suppressed");
    assert_eq!(r.value, 20.0);
    assert_eq!(cell(r, "child").status, "suppressed");
    assert_eq!(
        radius_of(&session),
        9.0,
        "a suppressed binding keeps its last-good geometry"
    );

    // Unsuppressing in the parent makes its retained override effective again
    // and immediately moves the active child's geometry.
    session
        .command("-PARAMETERS CONFIGUNSUPPRESS mix r")
        .expect("unsuppress the parent parameter");
    let list = session.param_list().expect("list");
    let r = row(&list, "r");
    assert_eq!(r.status, "overridden");
    assert_eq!(r.value, 5.0, "the retained override returns");
    assert_eq!(cell(r, "child").status, "overridden");
    assert_eq!(cell(r, "mix").status, "overridden");
    assert_eq!(
        radius_of(&session),
        5.0,
        "geometry follows the restored value"
    );
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("drawing");
    let mix = drawing.param_configs().get("mix").expect("mix");
    assert_eq!(
        mix.overrides.get(&ParamSeq(1)),
        Some(&Expr::Num(5.0)),
        "unsuppression keeps the stored override"
    );
    assert!(!mix.suppressed.contains(&ParamSeq(1)));
}
