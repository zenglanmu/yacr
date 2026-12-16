//! Contract tests for the host dispatcher.
//!
//! The refusal/vocabulary rules are pure, so they are unit-tested here; the
//! routing order is pinned by reading the dispatcher source (the one place the
//! order is written).

use super::*;
use cad_desktop_shell::commands::COMMAND_NAMES;
use cad_desktop_shell::plugins::{
    CAD_PLUGIN_ENABLE_COMMAND, CAD_PLUGIN_INSTALL_COMMAND, CAD_PLUGIN_READ_ENTRY_COMMAND,
    CAD_PLUGIN_STATUS_COMMAND, CAD_PLUGIN_UNINSTALL_COMMAND,
};
use cad_desktop_shell::vendor::{
    CAD_VENDOR_APPLY_COMMAND, CAD_VENDOR_RECORDS_COMMAND, CAD_VENDOR_STATUS_COMMAND,
};
use cad_ui_core::session::WIRE_COMMAND_NAMES;

#[test]
fn native_session_commands_refuse_only_on_dom_canvas() {
    for command in NATIVE_SESSION_COMMANDS {
        let refusal = native_session_refusal(command, SurfaceMode::DomCanvas)
            .unwrap_or_else(|| panic!("{command} must be refused on dom-canvas"));
        assert!(
            refusal.contains("unsupported_on_surface_mode"),
            "the reason must be machine-readable: {refusal}"
        );
        assert!(
            refusal.contains(command),
            "the reason must name the command: {refusal}"
        );
        assert!(
            refusal.contains("dom-canvas"),
            "the reason must name the carrier: {refusal}"
        );
        // `native-below` keeps the shared behaviour byte for byte.
        assert_eq!(
            native_session_refusal(command, SurfaceMode::NativeBelow),
            None
        );
    }
}

#[test]
fn shell_policy_commands_are_not_refused() {
    // Popup gates, the settings read and the command vocabulary are host
    // policy (ADR 0024 D2) and must keep working on the canvas carrier.
    for command in [
        "cad_status",
        "cad_commands",
        "cad_command_aliases",
        "cad_settings",
        "cad_open_popup",
        "cad_close_popup",
        "probe_input",
        "probe_status",
    ] {
        assert_eq!(
            native_session_refusal(command, SurfaceMode::DomCanvas),
            None,
            "{command} is shell policy, not native-session work"
        );
    }
    assert_eq!(
        native_session_refusal("canvas_runtime_failed", SurfaceMode::DomCanvas),
        None,
        "the refusal channel itself must never be refused"
    );
}

#[test]
fn the_dom_canvas_carrier_advertises_no_vocabulary() {
    // Defence in depth: the chrome now asks the wasm session as soon as the
    // carrier is reported, but a caller that still asks this host must not get
    // a catalogue of commands this carrier refuses (every native CAD name is in
    // `NATIVE_SESSION_COMMANDS`; the host-file commands answer their own
    // capability instead). Empty is the honest answer - the same shape
    // a browser or an Android WebView receives.
    assert!(command_vocabulary(SurfaceMode::DomCanvas).is_empty());
    assert!(command_aliases(SurfaceMode::DomCanvas).is_empty());
    // `native-below` stays byte for byte the shared table: the Wayland and
    // Windows vocabulary is unchanged.
    assert_eq!(
        command_vocabulary(SurfaceMode::NativeBelow),
        cad_ui_core::session::admissible_names()
    );
    assert_eq!(
        command_aliases(SurfaceMode::NativeBelow),
        cad_desktop_shell::commands::cad_command_aliases_impl()
    );
    assert!(!command_vocabulary(SurfaceMode::NativeBelow).is_empty());
}

#[test]
fn the_vocabulary_override_is_routed_only_on_dom_canvas() {
    // Source contract: both names must reach the host handler *inside* the
    // `dom-canvas` branch, so `native-below` keeps the shared command untouched
    // (no duplicated registration on the carrier that has a native session).
    let source = include_str!("../dispatch.rs");
    let branch = source
        .split_once("if mode == SurfaceMode::DomCanvas {")
        .expect("the carrier branch must exist")
        .1;
    assert!(branch.contains("command == CAD_COMMANDS_COMMAND"));
    assert!(branch.contains("command == CAD_COMMAND_ALIASES_COMMAND"));
    assert!(branch.contains("return host(invoke);"));
}

#[test]
fn every_decided_command_exists_in_the_shared_registry() {
    // No drift: both lists name real shared commands (or the host-only
    // ones), so a rename in `cad-desktop-shell` breaks this test instead of
    // silently turning a refusal into a pass-through.
    for command in NATIVE_SESSION_COMMANDS {
        // The policy list is a **subset** of the shared registry: it may decide
        // that a shared command is native-only on this carrier, but it must
        // never name a command the registry does not own.
        assert!(
            WIRE_COMMAND_NAMES.contains(command),
            "{command} is not in the shared wire registry"
        );
        assert!(
            COMMAND_NAMES.contains(command),
            "{command} is not a registered desktop command"
        );
    }
    for command in [
        CANVAS_RUNTIME_FAILED_HOST_COMMAND,
        CANVAS_SESSION_STATUS_COMMAND,
        CAD_STATUS_COMMAND,
        CAD_COMMANDS_COMMAND,
        CAD_COMMAND_ALIASES_COMMAND,
        CAD_VENDOR_RECORDS_COMMAND,
        CAD_VENDOR_APPLY_COMMAND,
        CAD_VENDOR_STATUS_COMMAND,
        CAD_PLUGIN_STATUS_COMMAND,
        CAD_PLUGIN_INSTALL_COMMAND,
        CAD_PLUGIN_ENABLE_COMMAND,
        CAD_PLUGIN_UNINSTALL_COMMAND,
        CAD_PLUGIN_READ_ENTRY_COMMAND,
        cad_desktop_shell::plugins::CAD_PLUGIN_CONFIG_READ_COMMAND,
        cad_desktop_shell::plugins::CAD_PLUGIN_CONFIG_WRITE_COMMAND,
    ] {
        let host_only = command == CANVAS_RUNTIME_FAILED_HOST_COMMAND
            || command == CANVAS_SESSION_STATUS_COMMAND
            || command == CAD_VENDOR_RECORDS_COMMAND
            || command == CAD_VENDOR_APPLY_COMMAND
            || command == CAD_VENDOR_STATUS_COMMAND
            || is_plugin_command(command);
        assert!(
            host_only || COMMAND_NAMES.contains(&command),
            "{command} is neither host-only nor shared"
        );
    }
    assert!(COMMAND_NAMES.contains(&CAD_STATUS_COMMAND));
    // The two vocabulary commands are shared: this module only overrides the
    // answer on the carrier that has no native session.
    assert!(COMMAND_NAMES.contains(&CAD_COMMANDS_COMMAND));
    assert!(COMMAND_NAMES.contains(&CAD_COMMAND_ALIASES_COMMAND));
    // `canvas_session_status` is host-only on purpose: it exists only on the
    // `dom-canvas` seam, so the shared registry must not own it.
    assert!(!COMMAND_NAMES.contains(&CANVAS_SESSION_STATUS_COMMAND));
}

#[test]
fn every_plugin_command_is_host_owned_and_routed_on_both_carriers() {
    for command in [
        CAD_PLUGIN_STATUS_COMMAND,
        CAD_PLUGIN_INSTALL_COMMAND,
        CAD_PLUGIN_ENABLE_COMMAND,
        CAD_PLUGIN_UNINSTALL_COMMAND,
        CAD_PLUGIN_READ_ENTRY_COMMAND,
        cad_desktop_shell::plugins::CAD_PLUGIN_CONFIG_READ_COMMAND,
        cad_desktop_shell::plugins::CAD_PLUGIN_CONFIG_WRITE_COMMAND,
    ] {
        assert!(is_plugin_command(command));
        // Shell capability, not a CAD wire command: the shared registry must
        // not grow a second registration for it.
        assert!(!COMMAND_NAMES.contains(&command));
        assert!(!WIRE_COMMAND_NAMES.contains(&command));
        // It is not part of the native-session refusal table either; the
        // command answers the frontend wire shape itself on `dom-canvas`.
        assert_eq!(
            native_session_refusal(command, SurfaceMode::DomCanvas),
            None
        );
    }
    // Source contract: the dispatcher forwards the five names to the host
    // handler before the vendor/native branches, on every carrier.
    let source = include_str!("../dispatch.rs");
    assert!(source.contains("if is_plugin_command(&command) {"));
    assert!(source.contains("return host(invoke);"));
}

#[test]
fn the_release_command_is_host_owned_and_routed_on_both_carriers() {
    let command = cad_desktop_shell::release::CAD_OPEN_RELEASE_PAGE_COMMAND;
    assert!(cad_desktop_shell::release::is_release_command(command));
    // Shell capability, not a CAD wire command: no second registration in the
    // shared registry, and no native-session refusal (it does no CAD work).
    assert!(!COMMAND_NAMES.contains(&command));
    assert!(!WIRE_COMMAND_NAMES.contains(&command));
    assert_eq!(
        native_session_refusal(command, SurfaceMode::DomCanvas),
        None
    );
    // Source contract: the dispatcher forwards it to the host handler before
    // the surface-mode branch, on every carrier.
    let source = include_str!("../dispatch.rs");
    assert!(source.contains("cad_desktop_shell::release::is_release_command(&command)"));
    assert!(source.contains("cad_desktop_shell::release::cad_open_release_page"));
}

#[test]
fn the_dsh_config_command_is_host_owned_and_routed_on_both_carriers() {
    let command = cad_desktop_shell::dsh_config::CAD_AI_AGENT_DSH_CONFIG_COMMAND;
    assert!(cad_desktop_shell::dsh_config::is_dsh_config_command(
        command
    ));
    // Shell capability, not a CAD wire command: no second registration in the
    // shared registry, and no native-session refusal (it does no CAD work).
    assert!(!COMMAND_NAMES.contains(&command));
    assert!(!WIRE_COMMAND_NAMES.contains(&command));
    assert_eq!(
        native_session_refusal(command, SurfaceMode::DomCanvas),
        None
    );
    // Source contract: the dispatcher forwards it to the host handler before
    // the surface-mode branch, on every carrier.
    let source = include_str!("../dispatch.rs");
    assert!(source.contains("cad_desktop_shell::dsh_config::is_dsh_config_command(&command)"));
    assert!(source.contains("cad_desktop_shell::dsh_config::cad_ai_agent_dsh_config"));
}

#[test]
fn the_dom_canvas_status_uses_the_typed_host_profile() {
    let base = cad_ui_core::unsupported_status(None);
    let base_json = serde_json::to_value(&base).expect("status serializes");
    let profile = HostProfile::dom_canvas();
    let decorated: WireStatus<'_, CanvasSessionDescriptor> = WireStatus::new(&base, &profile, None);
    let wire = serde_json::to_value(&decorated).expect("decorated status serializes");

    let wire_object = wire.as_object().expect("object");
    let base_object = base_json.as_object().expect("object");
    // Exactly one carrier key on top of the untouched shared snapshot.
    assert_eq!(wire_object.len(), base_object.len() + 1);
    for (key, value) in base_object {
        assert_eq!(wire_object.get(key), Some(value), "key {key} changed");
    }
    assert_eq!(
        wire_object.get("hostProfile"),
        Some(&serde_json::json!({
            "surfaceMode": "dom-canvas",
            "documentOwner": "wasm",
            "palettesAvailable": true,
            "standardViews": [
                "top", "bottom", "front", "back", "left", "right", "isometric"
            ],
            "orbit": true,
        }))
    );
    // The old top-level carrier keys are gone, not merely duplicated.
    for key in ["surfaceMode", "palettesAvailable", "standardViews"] {
        assert!(
            !wire_object.contains_key(key),
            "{key} must only appear inside hostProfile: {wire}"
        );
    }
    // Before the first report the session key is absent, not a null name.
    assert!(
        !wire_object.contains_key("canvasSession"),
        "no descriptor measured yet: {wire}"
    );
    // The frozen field set is preserved (spot-check the camelCase spelling the
    // frontend validates).
    assert!(wire_object.contains_key("documentLabel"));
    assert!(wire_object.contains_key("importProgress"));
}

#[test]
fn the_dom_canvas_status_relays_the_session_descriptor() {
    let base = cad_ui_core::unsupported_status(None);
    let base_json = serde_json::to_value(&base).expect("status serializes");
    let descriptor = CanvasSessionDescriptor {
        label: "plan.dwg".into(),
        batches: 2,
        draws: 5,
    };
    let profile = HostProfile::dom_canvas();
    let decorated: WireStatus<'_, CanvasSessionDescriptor> =
        WireStatus::new(&base, &profile, Some(&descriptor));
    let wire = serde_json::to_value(&decorated).expect("decorated status serializes");

    let wire_object = wire.as_object().expect("object");
    let base_object = base_json.as_object().expect("object");
    // Exactly the carrier keys on top of the untouched shared snapshot.
    assert_eq!(
        wire_object.len(),
        base_object.len() + 2,
        "hostProfile + canvasSession only: {wire}"
    );
    for (key, value) in base_object {
        assert_eq!(wire_object.get(key), Some(value), "key {key} changed");
    }

    let session = wire_object
        .get("canvasSession")
        .and_then(|value| value.as_object())
        .expect("canvasSession is the relayed descriptor");
    let mut keys: Vec<&str> = session.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["batches", "draws", "label"],
        "the relay carries no document field beyond the session's own report"
    );
    assert_eq!(
        session.get("label").and_then(|value| value.as_str()),
        Some("plan.dwg")
    );
    assert_eq!(session.get("batches"), Some(&serde_json::json!(2)));
    assert_eq!(session.get("draws"), Some(&serde_json::json!(5)));
}
