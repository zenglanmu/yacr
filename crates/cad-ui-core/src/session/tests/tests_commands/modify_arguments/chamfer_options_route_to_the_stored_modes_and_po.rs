#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn chamfer_options_route_to_the_stored_modes_and_polyline_form() {
    use cad_app::ChamferMethod;

    assert_eq!(
        parse_chamfer_argument("D 2 3"),
        Some(ChamferArgument::Distances {
            first: 2.0,
            second: Some(3.0)
        })
    );
    assert_eq!(
        parse_chamfer_argument("DISTANCE 2"),
        Some(ChamferArgument::Distances {
            first: 2.0,
            second: None
        })
    );
    assert_eq!(
        parse_chamfer_argument("A 2 45"),
        Some(ChamferArgument::Angle {
            distance: 2.0,
            degrees: 45.0
        })
    );
    assert_eq!(
        parse_chamfer_argument("TRIM"),
        Some(ChamferArgument::Trim(true))
    );
    assert_eq!(
        parse_chamfer_argument("N"),
        Some(ChamferArgument::Trim(false))
    );
    assert_eq!(
        parse_chamfer_argument("METHOD ANGLE"),
        Some(ChamferArgument::Method(ChamferMethod::Angle))
    );
    assert_eq!(
        parse_chamfer_argument("POLYLINE"),
        Some(ChamferArgument::Polyline)
    );
    for refused in ["D", "D 1 2 3", "A 1", "METHOD SPLINE", "P 1", "42"] {
        assert_eq!(parse_chamfer_argument(refused), None, "{refused:?}");
    }
    let reason = invalid_chamfer_argument_reason("CHAMFER D");
    assert!(reason.contains("DISTANCE <d1> [d2]"), "{reason}");

    let session = fresh_session();
    session.command("CHAMFER D 2 3").expect("distances store");
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .tool_parameter(ToolParameter::ChamferDistanceA),
        ToolValue::Number(2.0)
    );
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .tool_parameter(ToolParameter::ChamferDistanceB),
        ToolValue::Number(3.0)
    );
    session.command("CHAMFER N").expect("TRIMMODE stores");
    assert!(!session
        .core
        .controller
        .borrow()
        .session
        .drafting_extras
        .corner_modes()
        .trim());
    session
        .command("CHAMFER A 2 45")
        .expect("angle method stores");
    assert_eq!(corner_modes(&session), ChamferMethod::Angle);
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .drafting_extras
            .corner_modes()
            .chamfer_angle_degrees(),
        45.0
    );
    // The polyline form is a real command dispatch (one selected polyline is
    // the input; the fresh fixture has none, so it is refused by the command).
    let error = session.command("CHAMFER POLYLINE").unwrap_err();
    assert!(!error.contains("CHAMFER needs"), "{error}");
    // `CHAMFER POLYLINE` is still the canonical name-only selector (the whole
    // line resolves before the argument splitter), so the splitter must not
    // reinterpret it as `CHAMFER` + `POLYLINE`; `CHAMFER P` is the typed spelling
    // of the same polyline mode.
    assert_eq!(typed_command_argument("CHAMFER POLYLINE"), None);
    assert_eq!(typed_command_argument("CHAMFER P"), Some(("CHAMFER", "P")));
    assert_eq!(
        typed_command_argument("CHAMFER D 2 3"),
        Some(("CHAMFER", "D 2 3"))
    );
}
#[test]
pub(crate) fn fillet_options_route_to_the_stored_modes_and_polyline_form() {
    assert_eq!(
        parse_fillet_argument("R 2.5"),
        Some(FilletArgument::Radius(2.5))
    );
    assert_eq!(
        parse_fillet_argument("RADIUS 2.5"),
        Some(FilletArgument::Radius(2.5))
    );
    assert_eq!(
        parse_fillet_argument("TRIM"),
        Some(FilletArgument::Trim(true))
    );
    assert_eq!(
        parse_fillet_argument("NOTRIM"),
        Some(FilletArgument::Trim(false))
    );
    assert_eq!(
        parse_fillet_argument("POLYLINE"),
        Some(FilletArgument::Polyline)
    );
    for refused in ["R", "R 1 2", "T 1", "P 1", "2.5"] {
        assert_eq!(parse_fillet_argument(refused), None, "{refused:?}");
    }
    let reason = invalid_fillet_argument_reason("FILLET R");
    assert!(reason.contains("RADIUS <r>"), "{reason}");

    let session = fresh_session();
    session.command("FILLET R 2.5").expect("radius stores");
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .tool_parameter(ToolParameter::FilletRadius),
        ToolValue::Number(2.5)
    );
    session.command("FILLET NOTRIM").expect("TRIMMODE stores");
    assert!(!session
        .core
        .controller
        .borrow()
        .session
        .drafting_extras
        .corner_modes()
        .trim());
    let error = session.command("FILLET POLYLINE").unwrap_err();
    assert!(!error.contains("FILLET needs"), "{error}");
    assert_eq!(typed_command_argument("FILLET POLYLINE"), None);
    assert_eq!(typed_command_argument("FILLET P"), Some(("FILLET", "P")));
    assert_eq!(
        typed_command_argument("FILLET R 2.5"),
        Some(("FILLET", "R 2.5"))
    );
}
#[test]
pub(crate) fn qselect_structured_request_is_reachable_and_legacy_line_still_works() {
    use cad_app::{SelectionApply, SelectionOperator, SelectionProperty, SelectionScope};

    let request = parse_qselect_request("LAYER = WALLS APPEND SELECTION").expect("request");
    assert_eq!(request.predicate.property, SelectionProperty::Layer);
    assert_eq!(request.predicate.operator, SelectionOperator::Equals);
    assert_eq!(request.predicate.value, "WALLS");
    assert_eq!(request.apply, SelectionApply::Append);
    assert_eq!(request.scope, SelectionScope::CurrentSelection);
    assert_eq!(request.object_type, None);

    let request = parse_qselect_request("LINEWEIGHT >= 25 EXCLUDE").expect("request");
    assert_eq!(
        request.predicate.operator,
        SelectionOperator::GreaterThanOrEqual
    );
    assert_eq!(request.apply, SelectionApply::ExcludeNew);
    assert_eq!(request.scope, SelectionScope::EntireDrawing);

    let request = parse_qselect_request("TEXT ~ Wall*").expect("wildcard");
    assert_eq!(request.predicate.operator, SelectionOperator::WildcardMatch);

    // No operator is the legacy `PROPERTY VALUE` form, which stays reachable.
    assert_eq!(parse_qselect_request("LAYER WALLS"), None);
    // Malformed structured lines are refused by name (not downgraded).
    let reason = invalid_qselect_argument_reason("QSELECT LAYER = WALLS APPEND APPEND");
    assert!(reason.contains("APPEND|EXCLUDE"), "{reason}");

    let session = fresh_session();
    session
        .command("QSELECT TYPE = LINE")
        .expect("structured query runs");
    session
        .command("QSELECT LAYER WALLS")
        .expect("legacy query runs");
    let error = session
        .command("QSELECT LAYER = WALLS APPEND APPEND")
        .unwrap_err();
    assert!(error.contains("APPEND|EXCLUDE"), "{error}");
    // A grammar-valid relative comparison on a non-numeric property is the
    // application's named refusal, never a silent empty success.
    let error = session.command("QSELECT TYPE >= LINE").unwrap_err();
    assert!(error.contains("relative_non_numeric"), "{error}");
}
#[test]
pub(crate) fn filter_logic_grammar_is_reachable_with_parenthesised_groups() {
    use cad_app::{FilterExpression, FilterLogic, SelectionOperator, SelectionProperty};

    let request = parse_filter_request("AND LAYER = WALLS TYPE = LINE").expect("and");
    match request.expression {
        FilterExpression::Group { logic, members } => {
            assert_eq!(logic, FilterLogic::And);
            assert_eq!(members.len(), 2);
            match &members[0] {
                FilterExpression::Predicate(predicate) => {
                    assert_eq!(predicate.property, SelectionProperty::Layer);
                    assert_eq!(predicate.operator, SelectionOperator::Equals);
                    assert_eq!(predicate.value, "WALLS");
                }
                other => panic!("expected a predicate, got {other:?}"),
            }
        }
        other => panic!("expected a group, got {other:?}"),
    }

    let request =
        parse_filter_request("AND (OR TYPE = LINE TYPE = ARC) LAYER = WALLS").expect("nested");
    let FilterExpression::Group { members, .. } = request.expression else {
        panic!("expected a group");
    };
    assert!(matches!(&members[0], FilterExpression::Group { .. }));
    assert!(matches!(&members[1], FilterExpression::Predicate(_)));

    assert!(parse_filter_request("NOT LAYER = WALLS").is_some());
    assert!(parse_filter_request("XOR TYPE = LINE TYPE = ARC").is_some());
    assert_eq!(parse_filter_request("XOR TYPE = LINE"), None);
    assert_eq!(parse_filter_request("AND"), None);
    // Legacy `PROPERTY VALUE` has no operator and is not a logic expression.
    assert_eq!(parse_filter_request("LAYER WALLS"), None);
    let reason = invalid_filter_logic_argument_reason("FILTER OR");
    assert!(reason.contains("AND|OR|XOR|NOT"), "{reason}");

    let session = fresh_session();
    session
        .command("FILTER AND LAYER = WALLS TYPE = LINE")
        .expect("logic query runs");
    session
        .command("FILTER LAYER WALLS")
        .expect("legacy query runs");
    let error = session.command("FILTER OR").unwrap_err();
    assert!(error.contains("AND|OR|XOR|NOT"), "{error}");
}
