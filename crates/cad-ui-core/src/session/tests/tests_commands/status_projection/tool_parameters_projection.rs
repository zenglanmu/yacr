//! The additive `cad_status.toolParameters` projection.
//!
//! The block publishes the session's **retained Flag tool parameters** — the
//! seven flags the session store keeps, including INTERFERE's `interfereCreate`
//! — so a command-scoped switch with no active capture has a host echo on the
//! status wire. A live session always publishes the real stored values (their
//! documented defaults before any write); NEW/CLOSE rebuild the session and
//! therefore return the block to those defaults; a status assembled without a
//! session omits the block rather than inventing off switches.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::session::status::CadToolParameters;

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn all_flags_off() -> CadToolParameters {
    CadToolParameters {
        align_scale: false,
        array_rotate_items: false,
        hatch_double: false,
        break_first_point: false,
        divide_use_block: false,
        divide_align_block: false,
        interfere_create: false,
    }
}

fn interfere_create_of(session: &CadSession) -> Option<bool> {
    session
        .snapshot(None, None, 0)
        .tool_parameters
        .map(|flags| flags.interfere_create)
}

#[test]
pub(crate) fn a_live_session_publishes_every_retained_flag_at_its_default() {
    let session = fresh_session();
    let initial = session.snapshot(None, None, 0);
    assert_eq!(
        initial.tool_parameters,
        Some(all_flags_off()),
        "a fresh session publishes every retained flag at its documented default (all off)"
    );
    let wire = serde_json::to_value(&initial).expect("the status serializes");
    assert_eq!(
        wire["toolParameters"],
        serde_json::json!({
            "alignScale": false,
            "arrayRotateItems": false,
            "hatchDouble": false,
            "breakFirstPoint": false,
            "divideUseBlock": false,
            "divideAlignBlock": false,
            "interfereCreate": false,
        }),
        "the wire carries the camelCase flag map: {wire}"
    );
}

#[test]
pub(crate) fn the_projection_covers_exactly_the_retained_flag_parameters() {
    let mut flags = ToolParameter::ALL
        .into_iter()
        .filter(|parameter| {
            parameter.kind() == cad_app::ToolValueKind::Flag && !parameter.is_dyn_lock()
        })
        .map(ToolParameter::key)
        .collect::<Vec<_>>();
    flags.sort_unstable();
    let mut projected = [
        "alignScale",
        "arrayRotateItems",
        "hatchDouble",
        "breakFirstPoint",
        "divideUseBlock",
        "divideAlignBlock",
        "interfereCreate",
    ];
    projected.sort_unstable();
    assert_eq!(
        flags, projected,
        "the block projects every retained Flag parameter and no numeric or transient key"
    );
}

#[test]
pub(crate) fn setting_interfere_create_projects_the_new_value_and_other_writes_leave_it_alone() {
    let session = fresh_session();
    // INTERFERE has no interactive capture, so the active-tool block stays absent
    // while the flag matters; the session projection is the only host echo.
    assert_eq!(session.snapshot(None, None, 0).tool, None);

    session
        .set_tool_parameter(ToolParameter::InterfereCreate, ToolValue::Flag(true))
        .expect("the flag write is admitted");
    let on = session.snapshot(None, None, 0);
    assert_eq!(
        interfere_create_of(&session),
        Some(true),
        "an accepted flag write shows up on the next snapshot"
    );
    assert_eq!(on.tool, None, "the flag write starts no capture");
    let wire = serde_json::to_value(&on).expect("the status serializes");
    assert_eq!(
        wire["toolParameters"]["interfereCreate"],
        serde_json::json!(true),
        "{wire}"
    );

    // A numeric parameter write (FILLET radius) never moves the flag.
    session
        .set_tool_parameter(ToolParameter::FilletRadius, ToolValue::Number(5.0))
        .expect("the numeric write is admitted");
    assert_eq!(
        interfere_create_of(&session),
        Some(true),
        "an unrelated numeric parameter write leaves interfereCreate untouched"
    );

    // Another Flag parameter's write moves only its own row.
    session
        .set_tool_parameter(ToolParameter::AlignScale, ToolValue::Flag(true))
        .expect("the align flag write is admitted");
    let flags = session
        .snapshot(None, None, 0)
        .tool_parameters
        .expect("a live session publishes the block");
    assert!(flags.align_scale, "the align flag write is projected");
    assert!(flags.interfere_create, "the interfere flag is unchanged");
    assert_eq!(
        flags,
        CadToolParameters {
            align_scale: true,
            interfere_create: true,
            ..all_flags_off()
        },
        "only the two written flags are on"
    );

    // A wrong-kind write is refused by name and leaves the projection unchanged.
    let refused =
        session.set_tool_parameter(ToolParameter::InterfereCreate, ToolValue::Number(1.0));
    assert!(
        refused.is_err(),
        "the flag refuses a numeric value, never coerces it"
    );
    assert_eq!(
        interfere_create_of(&session),
        Some(true),
        "a refused write leaves interfereCreate on"
    );

    // Clearing the flag is projected as false again.
    session
        .set_tool_parameter(ToolParameter::InterfereCreate, ToolValue::Flag(false))
        .expect("the clear write is admitted");
    let wire = serde_json::to_value(session.snapshot(None, None, 0)).expect("serializes");
    assert_eq!(
        wire["toolParameters"]["interfereCreate"],
        serde_json::json!(false),
        "clearing the flag projects false"
    );
}

#[test]
pub(crate) fn new_and_close_reset_the_projected_flags_to_their_defaults() {
    let session = fresh_session();
    session
        .set_tool_parameter(ToolParameter::InterfereCreate, ToolValue::Flag(true))
        .expect("the flag write is admitted");
    session
        .set_tool_parameter(ToolParameter::AlignScale, ToolValue::Flag(true))
        .expect("the align flag write is admitted");
    assert_eq!(
        session.snapshot(None, None, 0).tool_parameters,
        Some(CadToolParameters {
            align_scale: true,
            interfere_create: true,
            ..all_flags_off()
        })
    );

    // NEW replaces the document and rebuilds the session: the parameter store
    // starts at its documented defaults again.
    session.command("NEW").expect("NEW is admitted");
    assert_eq!(
        session.snapshot(None, None, 0).tool_parameters,
        Some(all_flags_off()),
        "NEW resets the projected flags"
    );
    assert_eq!(
        session.snapshot(None, None, 0).tool,
        None,
        "NEW leaves no capture active"
    );

    session
        .set_tool_parameter(ToolParameter::InterfereCreate, ToolValue::Flag(true))
        .expect("the flag write is admitted again");
    assert_eq!(interfere_create_of(&session), Some(true));

    // CLOSE rebuilds the session too; a live session still publishes the block at
    // its default (a no-session status is the only one that omits it).
    session.command("CLOSE").expect("CLOSE is admitted");
    let closed = session.snapshot(None, None, 0);
    assert_eq!(closed.document_label, None, "the document is closed");
    assert_eq!(
        closed.tool_parameters,
        Some(all_flags_off()),
        "CLOSE resets the projected flags to their defaults"
    );
    let wire = serde_json::to_value(&closed).expect("serializes");
    assert_eq!(
        wire["toolParameters"]["interfereCreate"],
        serde_json::json!(false),
        "{wire}"
    );
}

#[test]
pub(crate) fn a_status_without_a_session_omits_the_tool_parameters_block() {
    let idle = unsupported_status(None);
    assert_eq!(idle.tool_parameters, None);
    let wire = serde_json::to_value(&idle).expect("the status serializes");
    assert!(
        wire.get("toolParameters").is_none(),
        "an absent block must not serialize: {wire}"
    );
}
