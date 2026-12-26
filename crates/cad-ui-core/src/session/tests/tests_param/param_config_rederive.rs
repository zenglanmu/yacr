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

#[test]
pub(crate) fn the_active_configuration_rederives_immediately_on_configset_and_configunset() {
    let session = param_session();
    assert_eq!(radius_of(&session), 5.0);
    let before = revision_of(&session);
    session
        .command("-PARAMETERS CONFIGSET mix r 12")
        .expect("set override on the active configuration");
    assert_eq!(
        revision_of(&session),
        Revision(before.0 + 1),
        "the table edit and the derived geometry share one revision"
    );
    assert_eq!(
        radius_of(&session),
        12.0,
        "the bound geometry follows without reactivation"
    );
    let list = session.param_list().expect("list");
    let r = row(&list, "r");
    assert_eq!(r.value, 12.0);
    assert_eq!(r.status, "overridden");

    let before = revision_of(&session);
    session
        .command("-PARAMETERS CONFIGUNSET mix r")
        .expect("unset the active override");
    assert_eq!(revision_of(&session), Revision(before.0 + 1));
    assert_eq!(
        radius_of(&session),
        20.0,
        "the base row returns to the geometry immediately"
    );
    let list = session.param_list().expect("list");
    let r = row(&list, "r");
    assert_eq!(r.value, 20.0);
    assert_eq!(r.status, "inherited");
}

#[test]
pub(crate) fn the_active_configuration_suppressed_binding_keeps_last_good_and_unsuppress_rederives()
{
    let session = param_session();
    assert_eq!(radius_of(&session), 5.0);
    session
        .command("-PARAMETERS CONFIGSUPPRESS mix r")
        .expect("suppress the bound parameter");
    assert_eq!(
        radius_of(&session),
        5.0,
        "the suppressed binding keeps its last-good geometry"
    );
    let list = session.param_list().expect("list");
    let r = row(&list, "r");
    assert_eq!(r.status, "suppressed");
    assert_eq!(r.value, 20.0, "a suppressed row falls back to the base");

    session
        .command("-PARAMETERS CONFIGSET mix r 9")
        .expect("override coexists with the suppression");
    assert_eq!(
        radius_of(&session),
        5.0,
        "suppression still wins over the stored override"
    );

    let before = revision_of(&session);
    session
        .command("-PARAMETERS CONFIGUNSUPPRESS mix r")
        .expect("unsuppress the bound parameter");
    assert_eq!(revision_of(&session), Revision(before.0 + 1));
    assert_eq!(
        radius_of(&session),
        9.0,
        "the retained override applies to the geometry immediately"
    );
    let list = session.param_list().expect("list");
    let r = row(&list, "r");
    assert_eq!(r.status, "overridden");
    assert_eq!(r.value, 9.0);
}

#[test]
pub(crate) fn the_active_configuration_parent_chain_edits_rederive_immediately() {
    let session = param_session();
    session.command("-PARAMETERS CONFIG").expect("base table");
    session
        .command("-PARAMETERS CONFIGNEW Base")
        .expect("create Base");
    session
        .command("-PARAMETERS CONFIGSET Base r 12")
        .expect("Base override");
    session
        .command("-PARAMETERS CONFIGNEW Child")
        .expect("create Child");
    session
        .command("-PARAMETERS CONFIGPARENT Child Base")
        .expect("link Child under Base");
    session
        .command("-PARAMETERS CONFIG Child")
        .expect("activate Child");
    assert_eq!(
        radius_of(&session),
        12.0,
        "the active child inherits the parent override"
    );

    session
        .command("-PARAMETERS CONFIGPARENT Child NONE")
        .expect("detach Child");
    assert_eq!(
        radius_of(&session),
        20.0,
        "detaching returns to the base immediately"
    );

    session
        .command("-PARAMETERS CONFIGPARENT Child Base")
        .expect("relink Child");
    assert_eq!(
        radius_of(&session),
        12.0,
        "relinking applies the parent override immediately"
    );

    session
        .command("-PARAMETERS CONFIGSET Base r 14")
        .expect("edit the active child's parent");
    assert_eq!(
        radius_of(&session),
        14.0,
        "the active child follows its parent immediately"
    );
}
