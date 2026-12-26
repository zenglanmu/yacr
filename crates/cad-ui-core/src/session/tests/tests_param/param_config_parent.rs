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

fn config<'a>(list: &'a ParamListResponse, name: &str) -> &'a crate::param::ParamConfigRow {
    list.configurations
        .iter()
        .find(|config| config.name == name)
        .expect("the configuration exists")
}

// ---------------------------------------------------------------------------
// Grammar.
// ---------------------------------------------------------------------------

#[test]
pub(crate) fn the_configparent_grammar_parses_names_parents_and_bare_none() {
    assert_eq!(
        parse_dash_parameters_argument("CONFIGPARENT Child Base", names).expect("parent"),
        DashParametersOps::ConfigParent {
            name: "Child".into(),
            parent: Some("Base".into()),
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("configparent \"Wide wall\" \"Base wall\"", names)
            .expect("quoted names"),
        DashParametersOps::ConfigParent {
            name: "Wide wall".into(),
            parent: Some("Base wall".into()),
        }
    );
    // A bare NONE clears the parent; the option and the keyword are
    // case-insensitive.
    assert_eq!(
        parse_dash_parameters_argument("CONFIGPARENT Child NONE", names).expect("bare NONE"),
        DashParametersOps::ConfigParent {
            name: "Child".into(),
            parent: None,
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("configparent Child none", names)
            .expect("lowercase bare NONE"),
        DashParametersOps::ConfigParent {
            name: "Child".into(),
            parent: None,
        }
    );
    // A quoted "NONE" is the literal configuration name NONE.
    assert_eq!(
        parse_dash_parameters_argument("CONFIGPARENT Child \"NONE\"", names)
            .expect("quoted NONE is a name"),
        DashParametersOps::ConfigParent {
            name: "Child".into(),
            parent: Some("NONE".into()),
        }
    );
    // A configuration called NONE can also be the config being edited.
    assert_eq!(
        parse_dash_parameters_argument("CONFIGPARENT NONE Base", names)
            .expect("config literally named NONE"),
        DashParametersOps::ConfigParent {
            name: "NONE".into(),
            parent: Some("Base".into()),
        }
    );
}

#[test]
pub(crate) fn the_configparent_grammar_refuses_missing_extra_and_empty_operands() {
    for refused in [
        "CONFIGPARENT",
        "CONFIGPARENT Child",
        "CONFIGPARENT Child Base extra",
        "CONFIGPARENT Child NONE extra",
        "CONFIGPARENT \"\" Base",
        "CONFIGPARENT Child \"\"",
        "CONFIGPARENT \"Child\tx\" Base",
        "CONFIGPARENT Child \"Base\tx\"",
        "CONFIGPARENT Child \"unterminated",
    ] {
        let error = parse_dash_parameters_argument(refused, names).unwrap_err();
        assert_eq!(error.code(), "param.invalid_value", "{refused:?}");
    }
}

#[test]
pub(crate) fn the_unknown_option_reason_lists_the_configparent_form() {
    let reason = invalid_dash_parameters_argument_reason("FROB Child");
    assert!(reason.contains("CONFIGPARENT"), "{reason}");
    assert!(
        reason.contains("CONFIGPARENT <config> <parent|NONE>"),
        "{reason}"
    );
    let detail = parse_dash_parameters_argument("", names)
        .unwrap_err()
        .detail()
        .to_string();
    assert!(detail.contains("CONFIGPARENT"), "{detail}");
}

// ---------------------------------------------------------------------------
// Session round trip.
// ---------------------------------------------------------------------------

#[test]
pub(crate) fn the_typed_configparent_links_inherits_and_none_clears_the_parent() {
    let session = param_session();
    session.command("-PARAMETERS CONFIG").expect("base table");
    session
        .command("-PARAMETERS CONFIGNEW Base")
        .expect("create Base");
    session
        .command("-PARAMETERS CONFIGNEW Child")
        .expect("create Child");
    session
        .command("-PARAMETERS CONFIGSET Base r 12")
        .expect("base override");
    let list = session.param_list().expect("list");
    assert_eq!(config(&list, "Child").parent, None);
    let r = row(&list, "r");
    assert_eq!(cell(r, "Child").value, 20.0, "Child inherits the base row");
    assert_eq!(cell(r, "Child").status, "inherited");

    // Clearing an absent parent is a no-op: no revision bump.
    let before = revision_of(&session);
    session
        .command("-PARAMETERS CONFIGPARENT Child NONE")
        .expect("clearing an absent parent is admitted");
    assert_eq!(revision_of(&session), before);
    assert_eq!(
        config(&session.param_list().expect("list"), "Child").parent,
        None
    );

    // Link Child to Base: one revision, and the child cell inherits the parent
    // override without the base row moving.
    let before = revision_of(&session);
    session
        .command("-PARAMETERS CONFIGPARENT Child Base")
        .expect("link Child to Base");
    assert_eq!(
        revision_of(&session),
        Revision(before.0 + 1),
        "a real parent edit is one revision"
    );
    let list = session.param_list().expect("list");
    assert_eq!(config(&list, "Base").parent, None);
    assert_eq!(config(&list, "Child").parent.as_deref(), Some("Base"));
    let r = row(&list, "r");
    assert_eq!(r.value, 20.0, "the base table is still in force");
    assert_eq!(r.status, "inherited");
    assert_eq!(
        cell(r, "Child").value,
        12.0,
        "the Child column inherits Base's override"
    );
    assert_eq!(cell(r, "Child").status, "overridden");
    assert_eq!(cell(r, "Base").value, 12.0);

    // Activating Child derives the inherited value.
    session
        .command("-PARAMETERS CONFIG Child")
        .expect("activate Child");
    let list = session.param_list().expect("list");
    assert_eq!(list.active.as_deref(), Some("Child"));
    let r = row(&list, "r");
    assert_eq!(r.value, 12.0);
    assert_eq!(r.status, "overridden");
    assert_eq!(radius_of(&session), 12.0);

    // Setting the parent it already has is a no-op: no revision bump.
    let before = revision_of(&session);
    session
        .command("-PARAMETERS CONFIGPARENT Child Base")
        .expect("the same parent is admitted");
    assert_eq!(
        revision_of(&session),
        before,
        "nothing to change bumps no revision"
    );
    assert_eq!(
        config(&session.param_list().expect("list"), "Child")
            .parent
            .as_deref(),
        Some("Base")
    );

    // NONE detaches the child again. The stored edit lands in one revision and
    // the list projects the base value immediately; the bound geometry follows
    // the next activation.
    let before = revision_of(&session);
    session
        .command("-PARAMETERS CONFIGPARENT Child NONE")
        .expect("clear the parent");
    assert_eq!(revision_of(&session), Revision(before.0 + 1));
    let list = session.param_list().expect("list");
    assert_eq!(config(&list, "Child").parent, None);
    let r = row(&list, "r");
    assert_eq!(
        r.value, 20.0,
        "an independent Child returns to the base value"
    );
    assert_eq!(r.status, "inherited");
    assert_eq!(cell(r, "Child").value, 20.0);
    assert_eq!(cell(r, "Child").status, "inherited");
    assert_eq!(
        radius_of(&session),
        12.0,
        "the stored table edit does not re-derive geometry by itself"
    );
    session.command("-PARAMETERS CONFIG").expect("base table");
    session
        .command("-PARAMETERS CONFIG Child")
        .expect("activate the detached Child again");
    assert_eq!(radius_of(&session), 20.0);
}

#[test]
pub(crate) fn the_typed_configparent_builds_a_three_level_chain() {
    let session = param_session();
    session.command("-PARAMETERS CONFIG").expect("base table");
    for name in ["Grand", "Parent", "Child"] {
        session
            .command(&format!("-PARAMETERS CONFIGNEW {name}"))
            .expect("create a configuration");
    }
    session
        .command("-PARAMETERS CONFIGSET Grand r 12")
        .expect("grandparent override");
    session
        .command("-PARAMETERS CONFIGSET Parent q 4")
        .expect("parent override");
    session
        .command("-PARAMETERS CONFIGSET Child s 3")
        .expect("child override");
    session
        .command("-PARAMETERS CONFIGPARENT Parent Grand")
        .expect("link Parent to Grand");
    session
        .command("-PARAMETERS CONFIGPARENT Child Parent")
        .expect("link Child to Parent");

    let list = session.param_list().expect("list");
    assert_eq!(config(&list, "Grand").parent, None);
    assert_eq!(config(&list, "Parent").parent.as_deref(), Some("Grand"));
    assert_eq!(config(&list, "Child").parent.as_deref(), Some("Parent"));
    // Every cell of the chain sees each level's own override.
    let child_r = cell(row(&list, "r"), "Child");
    assert_eq!(child_r.value, 12.0);
    assert_eq!(child_r.status, "overridden");
    let child_q = cell(row(&list, "q"), "Child");
    assert_eq!(child_q.value, 4.0);
    assert_eq!(child_q.status, "overridden");
    let child_s = cell(row(&list, "s"), "Child");
    assert_eq!(child_s.value, 3.0);
    assert_eq!(child_s.status, "overridden");
    // The middle level sees the grandparent override and its own.
    let parent_r = cell(row(&list, "r"), "Parent");
    assert_eq!(parent_r.value, 12.0);
    assert_eq!(parent_r.status, "overridden");

    // Activating the leaf derives all three levels.
    session
        .command("-PARAMETERS CONFIG Child")
        .expect("activate Child");
    let list = session.param_list().expect("list");
    assert_eq!(row(&list, "r").value, 12.0);
    assert_eq!(row(&list, "q").value, 4.0);
    assert_eq!(row(&list, "s").value, 3.0);
    assert_eq!(radius_of(&session), 12.0);
}

#[test]
pub(crate) fn the_typed_configparent_keeps_quoted_names_and_a_literal_none_configuration() {
    let session = param_session();
    session.command("-PARAMETERS CONFIG").expect("base table");
    session
        .command("-PARAMETERS CONFIGNEW \"Base wall\"")
        .expect("quoted parent config");
    session
        .command("-PARAMETERS CONFIGNEW \"Wide wall\"")
        .expect("quoted child config");
    session
        .command("-PARAMETERS CONFIGNEW NONE")
        .expect("a configuration literally named NONE");
    session
        .command("-PARAMETERS CONFIGSET \"Base wall\" r 12")
        .expect("quoted config override");
    session
        .command("-PARAMETERS CONFIGPARENT \"Wide wall\" \"Base wall\"")
        .expect("quoted names link");
    let list = session.param_list().expect("list");
    assert_eq!(
        config(&list, "Wide wall").parent.as_deref(),
        Some("Base wall")
    );
    assert_eq!(cell(row(&list, "r"), "Wide wall").value, 12.0);

    // A quoted "NONE" names the literal configuration NONE, not the clear keyword.
    session
        .command("-PARAMETERS CONFIGPARENT \"Wide wall\" \"NONE\"")
        .expect("literal NONE parent");
    let list = session.param_list().expect("list");
    assert_eq!(config(&list, "Wide wall").parent.as_deref(), Some("NONE"));
    assert_eq!(cell(row(&list, "r"), "Wide wall").value, 20.0);

    // The bare keyword detaches it again.
    session
        .command("-PARAMETERS CONFIGPARENT \"Wide wall\" NONE")
        .expect("bare NONE clears");
    let list = session.param_list().expect("list");
    assert_eq!(config(&list, "Wide wall").parent, None);
}

#[test]
pub(crate) fn the_typed_configparent_refuses_unknown_names_self_references_and_cycles() {
    let session = param_session();
    session.command("-PARAMETERS CONFIG").expect("base table");
    for name in ["Base", "Child"] {
        session
            .command(&format!("-PARAMETERS CONFIGNEW {name}"))
            .expect("create a configuration");
    }
    session
        .command("-PARAMETERS CONFIGPARENT Child Base")
        .expect("link Child to Base");
    let before = revision_of(&session);

    for (line, code) in [
        (
            "-PARAMETERS CONFIGPARENT missing Base",
            "param.unknown_config",
        ),
        (
            "-PARAMETERS CONFIGPARENT Child missing",
            "param.unknown_config",
        ),
        // Self-reference and the longer Base -> Child -> Base loop both close a
        // parent cycle.
        ("-PARAMETERS CONFIGPARENT Base Base", "param.config_cycle"),
        ("-PARAMETERS CONFIGPARENT Base Child", "param.config_cycle"),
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
    assert_eq!(config(&list, "Base").parent, None);
    assert_eq!(config(&list, "Child").parent.as_deref(), Some("Base"));

    // Grammar refusals keep the shared unsupported-command marker and write
    // nothing either.
    for line in [
        "-PARAMETERS CONFIGPARENT Child",
        "-PARAMETERS CONFIGPARENT Child Base extra",
    ] {
        let refused = session.command(line).expect_err(line);
        assert!(
            refused.contains("unsupported CAD command"),
            "{line}: {refused}"
        );
    }
    assert_eq!(revision_of(&session), before);
}
