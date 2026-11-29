#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn typed_parameter_writes_round_trip_through_the_session() {
    let session = plain_param_session();

    session
        .command("-PARAMETERS NEW \"My width\" length 2 * 3")
        .expect("create");
    let list = session.param_list().expect("list");
    assert_eq!(list.total, 1);
    assert_eq!(list.rows[0].name, "My width");
    assert_eq!(list.rows[0].kind, "length");
    assert_eq!(list.rows[0].value, 6.0);
    assert_eq!(list.rows[0].seq, 1);

    session
        .command("-PARAMETERS SET \"My width\" 10")
        .expect("set value");
    assert_eq!(session.param_list().expect("list").rows[0].value, 10.0);

    session
        .command("-PARAMETERS NEW q length 4")
        .expect("create q");
    session
        .command("-PARAMETERS SET \"My width\" q * 5")
        .expect("set expression");
    assert_eq!(
        session.param_list().expect("list").rows[0].value,
        20.0,
        "the expression follows its referenced row"
    );

    session
        .command("-PARAMETERS RENAME \"My width\" w")
        .expect("rename");
    let list = session.param_list().expect("list");
    assert_eq!(list.rows[0].name, "w");
    assert_eq!(list.rows[0].value, 20.0, "rename keeps the values");

    // `w` still references `q`, so `q` is not deletable until that edge is gone.
    let error = session
        .command("-PARAMETERS DELETE q")
        .expect_err("a referenced row is refused");
    assert!(error.contains("param.referenced"), "got {error}");
    session
        .command("-PARAMETERS SET w 20")
        .expect("replace the expression with a literal");
    session.command("-PARAMETERS DELETE q").expect("delete q");
    session.command("-PARAMETERS DELETE w").expect("delete w");
    assert_eq!(session.param_list().expect("list").total, 0);
}
#[test]
pub(crate) fn typed_parameter_writes_refuse_by_name_and_change_nothing() {
    let session = plain_param_session();
    session
        .command("-PARAMETERS NEW r length 2")
        .expect("create");

    let error = session
        .command("-PARAMETERS NEW r length 3")
        .expect_err("duplicate create");
    assert!(error.contains("param.duplicate_name"), "got {error}");

    let error = session
        .command("-PARAMETERS SET missing 1")
        .expect_err("unknown name");
    assert!(error.contains("param.unknown_name"), "got {error}");

    let error = session
        .command("-PARAMETERS SET 9 1")
        .expect_err("unknown sequence");
    assert!(error.contains("param.unknown_reference"), "got {error}");

    let error = session
        .command("-PARAMETERS NEW y length nope + 1")
        .expect_err("unknown expression name");
    assert!(error.contains("param.unknown_reference"), "got {error}");

    let error = session
        .command("-PARAMETERS FROB r")
        .expect_err("bad grammar");
    assert!(error.contains("unsupported CAD command"), "got {error}");

    // A duplicate **rename** target is the same atomic refusal as a duplicate
    // create: the table's insert validates the whole batch before it commits.
    session
        .command("-PARAMETERS NEW q length 3")
        .expect("create q");
    let error = session
        .command("-PARAMETERS RENAME r q")
        .expect_err("duplicate rename");
    assert!(error.contains("param.duplicate_name"), "got {error}");

    let list = session.param_list().expect("list");
    assert_eq!(list.total, 2, "every refusal wrote nothing");
    let rows: Vec<(&str, f64)> = list
        .rows
        .iter()
        .map(|row| (row.name.as_str(), row.value))
        .collect();
    assert_eq!(
        rows,
        vec![("r", 2.0), ("q", 3.0)],
        "the rename did not write"
    );
}
#[test]
pub(crate) fn the_bare_dash_parameters_report_is_admitted_and_read_only() {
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
    session
        .command("-PARAMETERS")
        .expect("the list report runs");
    assert_eq!(revision(), before, "the report never bumps the revision");
}
