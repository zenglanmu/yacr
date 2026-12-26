#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn circle(id: u128, radius: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbCircle".to_string(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
        draw_order: 0,
    }
}
/// Base rows `r=20`, `q=10`, `s=7`; a circle bound to `r`; `mix` overrides
/// `r=5` and suppresses `s`.
pub(crate) fn param_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(11));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
    builder.insert_entity(circle(1, 20.0)).expect("circle");
    let table = ParamTable::from_rows([
        ParamRow::new(ParamSeq(1), "r", ParamKind::Length, Expr::Num(20.0)).expect("r"),
        ParamRow::new(ParamSeq(2), "q", ParamKind::Length, Expr::Num(10.0)).expect("q"),
        ParamRow::new(ParamSeq(3), "s", ParamKind::Length, Expr::Num(7.0)).expect("s"),
    ])
    .expect("table");
    builder.set_parameters(table).expect("parameters");
    let mut configs = ParamConfigTable::new();
    let mut mix = ParamConfig::new("mix").expect("name");
    mix.set_override(ParamSeq(1), Expr::Num(5.0))
        .expect("override");
    mix.suppress(ParamSeq(3));
    configs.insert(mix).expect("config");
    builder.set_param_configs(configs).expect("configs");
    builder
        .set_param_bindings(
            EntityId(1),
            ParamBindings::from_entries([("radius".to_string(), Expr::Ref(ParamSeq(1)))])
                .expect("bindings"),
        )
        .expect("bindings");
    let mut database = builder.finish().expect("param database");
    database
        .set_active_configuration(Some("mix".to_string()), "test", TransactionId(1))
        .expect("active config");
    database
}
pub(crate) fn param_session() -> CadSession {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    {
        let mut controller = session.core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the session's document")
            .drawing = Arc::new(param_database());
    }
    session
}
pub(crate) fn empty_session() -> CadSession {
    let mut options = options();
    options.document_at_start = StartDocument::Empty;
    CadSession::new(
        options,
        platform(Rc::new(FakeFiles {
            events: RefCell::new(Vec::new()),
        })),
        RenderSessionHandle::default(),
    )
    .expect("empty session builds")
}
#[test]
pub(crate) fn the_session_lists_the_active_configuration_statuses() {
    let session = param_session();
    let list = session.param_list().expect("the session answers");
    assert_eq!(list.active.as_deref(), Some("mix"));
    assert_eq!(list.total, 3);
    let rows: Vec<(&str, &str, f64)> = list
        .rows
        .iter()
        .map(|row| (row.name.as_str(), row.status.as_str(), row.value))
        .collect();
    assert_eq!(
        rows,
        vec![
            ("r", "overridden", 5.0),
            ("q", "inherited", 10.0),
            ("s", "suppressed", 7.0),
        ]
    );
}
#[test]
pub(crate) fn the_typed_config_line_switches_the_active_configuration_and_the_base_table() {
    let session = param_session();
    assert_eq!(
        session.param_list().expect("list").active.as_deref(),
        Some("mix")
    );
    session
        .command("-PARAMETERS CONFIG")
        .expect("the base table is a real switch");
    assert_eq!(session.param_list().expect("list").active, None);
    session
        .command("-PARAMETERS CONFIG mix")
        .expect("the named configuration is a real switch");
    let list = session.param_list().expect("list");
    assert_eq!(list.active.as_deref(), Some("mix"));
    assert_eq!(list.configurations.len(), 1);
    assert_eq!(list.configurations[0].name, "mix");
    assert!(list.configurations[0].active);
    let refused = session
        .command("-PARAMETERS CONFIG missing")
        .expect_err("an unknown configuration is refused");
    assert!(refused.contains("param.unknown_config"), "{refused}");
}
#[test]
pub(crate) fn the_generic_host_read_answers_the_same_parameter_list() {
    let session = param_session();
    let answer = session
        .host_read(&HostReadRequest::ParamList)
        .expect("the seam answers");
    let HostReadAnswer::ParamList(list) = answer else {
        panic!("a parameter-list request must answer a parameter list");
    };
    assert_eq!(list, session.param_list().expect("the session entry"));
    let value = serde_json::to_value(&list).expect("serialize");
    assert_eq!(value["active"], "mix");
    assert!(value["rows"].is_array());
}
#[test]
pub(crate) fn a_session_with_no_document_answers_an_empty_list() {
    let session = empty_session();
    assert!(
        session.core.controller.borrow().drawing().is_none(),
        "the fixture really starts with no document"
    );
    let expected = ParamListResponse::default();
    assert_eq!(session.param_list().expect("no document"), expected);
    let answer = session
        .host_read(&HostReadRequest::ParamList)
        .expect("no document is not an error");
    assert_eq!(answer, HostReadAnswer::ParamList(expected));
}
#[test]
pub(crate) fn the_request_kind_is_the_documented_spelling() {
    let value = serde_json::to_value(HostReadRequest::ParamList).expect("serialize");
    assert_eq!(value["kind"], PARAM_LIST_KIND);
}

// ---------------------------------------------------------------------------
// `-PARAMETERS`: the command-line Parameter Manager (ADR-0043 D9/D14).
// ---------------------------------------------------------------------------
/// A session whose document has a layer and one circle but **no** parameter rows.
pub(crate) fn plain_param_session() -> CadSession {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(11));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
    builder.insert_entity(circle(1, 20.0)).expect("circle");
    let drawing = builder.finish().expect("plain database");
    {
        let mut controller = session.core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the session's document")
            .drawing = Arc::new(drawing);
    }
    session
}
/// The three names graduated out of the refusal vocabulary.
#[test]
pub(crate) fn the_parameter_manager_names_are_real_commands_or_chrome_only() {
    assert_eq!(normalize_command("-PARAMETERS"), Some(CommandId::ParamList));
    assert!(ARGUMENT_SELECTORS.contains(&DASH_PARAMETERS_SELECTOR));
    // The read the panel uses is one registry row on both transports.
    assert!(
        crate::session::SHARED_WIRE_COMMAND_NAMES.contains(&"cad_param_list"),
        "cad_param_list must be a shared host-read wire row"
    );
    // `PARAMETERS`/`PARAMETERSCLOSE` are chrome-local: the panel and its close
    // word never reach the router, exactly like `PROPERTIES`/`PROPERTIESCLOSE`.
    assert_eq!(normalize_command("PARAMETERS"), None);
    assert_eq!(normalize_command("PARAMETERSCLOSE"), None);
    for selector in ["PARAMETERS", "-PARAMETERS", "PARAMETERSCLOSE"] {
        assert!(
            !RefusalId::ALL
                .iter()
                .any(|name| name.selector() == selector),
            "{selector} must no longer be a named refusal"
        );
    }
}
pub(crate) fn names(name: &str) -> Option<u64> {
    match name {
        "r" => Some(1),
        "q" => Some(2),
        "a" => Some(3),
        _ => None,
    }
}
#[test]
pub(crate) fn the_dash_parameters_grammar_parses_every_option() {
    assert_eq!(
        parse_dash_parameters_argument("?", names).expect("?"),
        DashParametersOps::List
    );
    assert_eq!(
        parse_dash_parameters_argument("LIST", names).expect("LIST"),
        DashParametersOps::List
    );

    let create =
        parse_dash_parameters_argument("NEW \"My width\" length 2 * (q + 1)", names).expect("NEW");
    assert_eq!(
        create,
        DashParametersOps::Create {
            name: "My width".into(),
            kind: ParamKind::Length,
            expr: Expr::Op {
                op: BinaryOp::Mul,
                lhs: Box::new(Expr::Num(2.0)),
                rhs: Box::new(Expr::Op {
                    op: BinaryOp::Add,
                    lhs: Box::new(Expr::Ref(ParamSeq(2))),
                    rhs: Box::new(Expr::Num(1.0)),
                }),
            },
        }
    );

    assert_eq!(
        parse_dash_parameters_argument("SET r pi / 2", names).expect("SET"),
        DashParametersOps::SetValue {
            target: ParamTarget::Seq(1),
            expr: Expr::Op {
                op: BinaryOp::Div,
                lhs: Box::new(Expr::Const(ParamConst::Pi)),
                rhs: Box::new(Expr::Num(2.0)),
            },
        }
    );
    // An unknown numeric token is a sequence, not an invented name.
    assert_eq!(
        parse_dash_parameters_argument("set 7 3", names).expect("SET seq"),
        DashParametersOps::SetValue {
            target: ParamTarget::Seq(7),
            expr: Expr::Num(3.0),
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("RENAME q \"Quoted name\"", names).expect("RENAME"),
        DashParametersOps::Rename {
            target: ParamTarget::Seq(2),
            name: "Quoted name".into(),
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("delete a", names).expect("DELETE"),
        DashParametersOps::Delete {
            target: ParamTarget::Seq(3),
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("CONFIG", names).expect("CONFIG base"),
        DashParametersOps::Config { name: None }
    );
    assert_eq!(
        parse_dash_parameters_argument("CONFIG \"Thin wall\"", names).expect("CONFIG name"),
        DashParametersOps::Config {
            name: Some("Thin wall".into()),
        }
    );
}
#[test]
pub(crate) fn the_dash_parameters_grammar_refuses_by_name() {
    for refused in [
        "NEW r length",
        "NEW r kelvin 1",
        "NEW r",
        "SET",
        "SET r",
        "RENAME r",
        "DELETE",
        "DELETE r extra",
        "LIST extra",
        "FROB r",
        "NEW r length sqrt(4)",
        "NEW r length unknown_name + 1",
        "NEW r length (1 + 2",
        "NEW r length 1 2",
        "NEW r length $",
    ] {
        assert!(
            parse_dash_parameters_argument(refused, names).is_err(),
            "{refused:?} must be refused"
        );
    }
    let error = parse_dash_parameters_argument("NEW r length missing + 1", names).unwrap_err();
    assert_eq!(error.code(), "param.unknown_reference");
    let error = parse_dash_parameters_argument("NEW r length 1..2", names).unwrap_err();
    assert_eq!(error.code(), "param.invalid_value");
}
#[test]
pub(crate) fn parse_expression_builds_the_domain_tree_with_precedence() {
    let expr = parse_expression("1 + 2 * 3", &names).expect("expression");
    assert_eq!(
        expr,
        Expr::Op {
            op: BinaryOp::Add,
            lhs: Box::new(Expr::Num(1.0)),
            rhs: Box::new(Expr::Op {
                op: BinaryOp::Mul,
                lhs: Box::new(Expr::Num(2.0)),
                rhs: Box::new(Expr::Num(3.0)),
            }),
        }
    );
    // Unary minus, power (right-associative) and parentheses.
    let expr = parse_expression("-2 ^ 3 + (4)", &names).expect("expression");
    assert_eq!(
        expr,
        Expr::Op {
            op: BinaryOp::Add,
            lhs: Box::new(Expr::Neg(Box::new(Expr::Pow {
                base: Box::new(Expr::Num(2.0)),
                exp: Box::new(Expr::Num(3.0)),
            }))),
            rhs: Box::new(Expr::Num(4.0)),
        }
    );
}

// ---------------------------------------------------------------------------
// `-PARAMETERS CONFIGNEW|CONFIGRENAME|CONFIGDELETE` (stored table edits).
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn the_configuration_management_grammar_parses_names_and_parents() {
    assert_eq!(
        parse_dash_parameters_argument("CONFIGNEW wall", names).expect("CONFIGNEW"),
        DashParametersOps::ConfigCreate {
            name: "wall".into(),
            parent: None,
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("confignew \"Wide wall\" PARENT \"Base wall\"", names)
            .expect("CONFIGNEW parent"),
        DashParametersOps::ConfigCreate {
            name: "Wide wall".into(),
            parent: Some("Base wall".into()),
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("CONFIGRENAME \"Wide wall\" \"Wider wall\"", names)
            .expect("CONFIGRENAME"),
        DashParametersOps::ConfigRename {
            name: "Wide wall".into(),
            next: "Wider wall".into(),
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("configdelete wall", names).expect("CONFIGDELETE"),
        DashParametersOps::ConfigDelete {
            name: "wall".into(),
        }
    );
}

#[test]
pub(crate) fn the_configuration_management_grammar_refuses_missing_and_extra_operands() {
    for refused in [
        "CONFIGNEW",
        "CONFIGNEW wall PARENT",
        "CONFIGNEW wall PARENT base extra",
        "CONFIGNEW wall extra",
        "CONFIGRENAME",
        "CONFIGRENAME wall",
        "CONFIGRENAME wall next extra",
        "CONFIGDELETE",
        "CONFIGDELETE wall extra",
    ] {
        assert!(
            parse_dash_parameters_argument(refused, names).is_err(),
            "{refused:?} must be refused"
        );
    }
}

#[test]
pub(crate) fn the_unknown_option_reason_lists_the_configuration_forms() {
    let reason = invalid_dash_parameters_argument_reason("FROB wall");
    assert!(reason.contains("unsupported CAD command"), "{reason}");
    for form in ["CONFIGNEW", "CONFIGRENAME", "CONFIGDELETE", "CONFIGDESC"] {
        assert!(reason.contains(form), "{form} missing from {reason}");
    }
}

// ---------------------------------------------------------------------------
// `-PARAMETERS CONFIGDESC` (stored description metadata).
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn the_configuration_description_grammar_takes_name_and_free_description() {
    assert_eq!(
        parse_dash_parameters_argument("CONFIGDESC wall", names).expect("clear"),
        DashParametersOps::ConfigDesc {
            name: "wall".into(),
            description: String::new(),
        }
    );
    assert_eq!(
        parse_dash_parameters_argument(
            "configdesc \"Wide wall\"   Wall thickness variant  ",
            names
        )
        .expect("quoted name with a description"),
        DashParametersOps::ConfigDesc {
            name: "Wide wall".into(),
            description: "Wall thickness variant".into(),
        }
    );
    assert_eq!(
        parse_dash_parameters_argument("CONFIGDESC wall note with spaces", names)
            .expect("bare name, description tail"),
        DashParametersOps::ConfigDesc {
            name: "wall".into(),
            description: "note with spaces".into(),
        }
    );
}

#[test]
pub(crate) fn the_configuration_description_grammar_refuses_bad_names_and_control_characters() {
    for refused in [
        "CONFIGDESC",
        "CONFIGDESC \"\"",
        "CONFIGDESC \"\" note",
        "CONFIGDESC \"unterminated",
        "CONFIGDESC wall two\nlines",
        "CONFIGDESC wall tab\there",
    ] {
        assert!(
            parse_dash_parameters_argument(refused, names).is_err(),
            "{refused:?} must be refused"
        );
    }
}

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
    // Derived geometry re-derives on activation; switch away and back.
    session
        .command("-PARAMETERS CONFIG")
        .expect("base table");
    session
        .command("-PARAMETERS CONFIG child")
        .expect("activate the child again");
    let list = session.param_list().expect("list");
    let r = list.rows.iter().find(|row| row.name == "r").expect("r");
    assert_eq!(r.status, "overridden");
    assert_eq!(r.value, 9.0, "the child override wins over the parent");
    assert_eq!(radius(), 9.0);

    session
        .command("-PARAMETERS CONFIGUNSET child r")
        .expect("unset the child override");
    session
        .command("-PARAMETERS CONFIG")
        .expect("base table");
    session
        .command("-PARAMETERS CONFIG child")
        .expect("activate the child again");
    let list = session.param_list().expect("list");
    let r = list.rows.iter().find(|row| row.name == "r").expect("r");
    assert_eq!(r.status, "overridden");
    assert_eq!(r.value, 5.0, "unset returns to the inherited parent value");
    assert_eq!(radius(), 5.0);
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
