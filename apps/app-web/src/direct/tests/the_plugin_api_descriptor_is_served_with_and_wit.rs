#![allow(unused_imports, unused_macros)]
use super::*;

/// The secondary-development API descriptor is a compile-time contract, not
/// document state: a page whose canvas session has not started must still learn
/// what this build supports (and what it explicitly refuses) — never a false
/// `NO_SESSION`.
#[test]
pub(crate) fn the_plugin_api_descriptor_is_served_with_and_without_a_live_session() {
    let expected = serde_json::to_value(
        cad_ui_core::session::wire::api_status().expect("the descriptor parses"),
    )
    .expect("the descriptor serialises");
    assert_eq!(expected["apiVersion"], serde_json::json!(1));

    let without = without_session("cad_api_status").expect("served without a session");
    assert_eq!(without, expected);

    // Live session: the generated `dom-canvas` dispatch arm answers the same value.
    let session = session();
    let mut sink = DirectSink::new(&session);
    let reads = DirectReads::new(&session);
    let mut popups = NoPopups;
    let with = dispatch("cad_api_status", "{}", &mut sink, &reads, &mut popups)
        .expect("served by a live session");
    assert_eq!(with, expected);
    assert_eq!(with, without);

    // And through the native entry with no page session.
    let invoked: Value = serde_json::from_str(&invoke("cad_api_status", "{}")).expect("valid JSON");
    assert_eq!(invoked["ok"], Value::Bool(true));
    assert_eq!(invoked["value"], expected);
}
#[test]
pub(crate) fn the_wire_command_set_is_the_registrys_shared_set() {
    // Both lists are generated from the one registry (`SHARED_WIRE_COMMAND_NAMES`
    // here, `WIRE_COMMANDS` from the same rows in this module), so this test fails
    // if either emitter drifts from the table.
    assert_eq!(
        crate::direct::WIRE_COMMANDS,
        cad_ui_core::session::SHARED_WIRE_COMMAND_NAMES,
        "the dom-canvas list must be the registry's shared rows, in order"
    );
    for name in crate::direct::WIRE_COMMANDS {
        assert!(is_wire_command(name), "{name}");
        assert!(
            cad_ui_core::session::WIRE_COMMAND_NAMES.contains(name),
            "{name} is not in the full registry"
        );
    }
    // The desktop-only rows are the difference between the two sets; none of them
    // is a dom-canvas command (see the `cad_status` test below). The four
    // recent-/explicit-path rows and the two recovery-snapshot rows are host file
    // capabilities: a browser carrier answers `cad_recent_files` /
    // `cad_recovery_files` with `supported: false` and refuses `cad_open_recent` /
    // `cad_open_path` / `cad_set_recent_pinned` / `cad_open_recovery` by name,
    // so none of them may reach this transport. The ymodel pair asks about
    // *external* resource
    // embedding, which a page cannot resolve (its document archive itself is
    // supported), so both are refused by marker. The folder picker is refused
    // for the same reason (a page has no local directory).
    assert_eq!(
        cad_ui_core::session::TAURI_ONLY_WIRE_COMMAND_NAMES,
        &[
            "probe_status",
            "probe_input",
            "cad_status",
            "cad_recent_files",
            "cad_open_recent",
            "cad_open_path",
            "cad_set_recent_pinned",
            "cad_recovery_files",
            "cad_open_recovery",
            "cad_ymodel_resource_preview",
            "cad_set_embed_resources",
            "cad_pick_directory",
            "cad_pick_file",
        ]
    );
}
/// The host-seam commands refuse with **their own** markers, with and without a
/// live session.
///
/// The two ymodel embed commands are about external resources: a page has no
/// local directory to resolve a font/xref/image from, so the save dialog's
/// self-containment question is not offered (the archive itself is open/saveable
/// on this carrier). A page also has no local directory to pick for the fonts
/// row. The marker (not the generic "no such wire command") is what the chrome
/// keys on, and what an operator reads in the log. In particular the picker must
/// never answer `null`: that would read as "the user cancelled".
#[test]
pub(crate) fn the_host_seam_commands_refuse_with_their_own_markers() {
    for (name, marker) in [
        (
            cad_ui_core::session::YMODEL_PREVIEW_COMMAND,
            cad_ui_core::session::UNSUPPORTED_EMBED_RESOURCES,
        ),
        (
            cad_ui_core::session::EMBED_RESOURCES_COMMAND,
            cad_ui_core::session::UNSUPPORTED_EMBED_RESOURCES,
        ),
        (
            cad_ui_core::session::PICK_DIRECTORY_COMMAND,
            cad_ui_core::session::UNSUPPORTED_PICK_DIRECTORY,
        ),
        (
            cad_ui_core::session::PICK_FILE_COMMAND,
            cad_ui_core::session::UNSUPPORTED_PICK_FILE,
        ),
    ] {
        assert!(!is_wire_command(name), "{name} is desktop-only");

        let without = without_session(name).expect_err("refused without a session");
        assert_eq!(without, marker, "{name}");

        let session = session();
        let mut sink = DirectSink::new(&session);
        let reads = DirectReads::new(&session);
        let mut popups = NoPopups;
        let refused = dispatch(name, "{}", &mut sink, &reads, &mut popups)
            .expect_err("the host-seam command is refused");
        assert_eq!(refused, marker, "{name} on a live session");

        // The whole `invoke` envelope. The picker's success value would be a path
        // or `null`; a refusal must be an `ok:false` error instead.
        let invoked: Value = serde_json::from_str(&invoke(name, "{}")).expect("valid JSON");
        assert_eq!(invoked["ok"], Value::Bool(false), "{name}");
        assert_eq!(
            invoked["error"],
            Value::String(marker.to_string()),
            "{name}"
        );
    }
}
/// The Web carrier refuses the folder picker by name (the row is disabled in the
/// chrome; this is the backstop).
#[test]
pub(crate) fn the_web_carrier_refuses_the_directory_picker_by_name() {
    let marker = cad_ui_core::session::UNSUPPORTED_PICK_DIRECTORY;
    assert_eq!(marker, "unsupported-runtime: pick_directory");
    assert_eq!(
        refuse_host_seam_command(cad_ui_core::session::PICK_DIRECTORY_COMMAND),
        Some(marker.to_string())
    );
    // The no-session path and the live-session path agree, and neither is `null`.
    assert_eq!(
        without_session(cad_ui_core::session::PICK_DIRECTORY_COMMAND).expect_err("refused"),
        marker
    );
    let session = session();
    let mut sink = DirectSink::new(&session);
    let reads = DirectReads::new(&session);
    let mut popups = NoPopups;
    assert_eq!(
        dispatch(
            cad_ui_core::session::PICK_DIRECTORY_COMMAND,
            "{}",
            &mut sink,
            &reads,
            &mut popups,
        )
        .expect_err("refused"),
        marker
    );
}
/// The Web carrier refuses the local file chooser by name too. The XREF Attach
/// dialog disables Browse on `dom-canvas`; this is the backstop, and it must not
/// answer `null` (which would read as "the user cancelled").
#[test]
pub(crate) fn the_web_carrier_refuses_the_file_picker_by_name() {
    let marker = cad_ui_core::session::UNSUPPORTED_PICK_FILE;
    assert_eq!(marker, "unsupported-runtime: pick_file");
    assert_eq!(
        refuse_host_seam_command(cad_ui_core::session::PICK_FILE_COMMAND),
        Some(marker.to_string())
    );
    // The no-session path and the live-session path agree, and neither is `null`.
    assert_eq!(
        without_session(cad_ui_core::session::PICK_FILE_COMMAND).expect_err("refused"),
        marker
    );
    let session = session();
    let mut sink = DirectSink::new(&session);
    let reads = DirectReads::new(&session);
    let mut popups = NoPopups;
    assert_eq!(
        dispatch(
            cad_ui_core::session::PICK_FILE_COMMAND,
            "{}",
            &mut sink,
            &reads,
            &mut popups,
        )
        .expect_err("refused"),
        marker
    );
}
/// `cad_status` is deliberately **not** in this transport: it is a status
/// projection the carrier builds from its own session (`shell_status`), not a
/// command that carries a request. The exclusion is asserted so it can never sneak
/// back in as a silently different answer.
#[test]
pub(crate) fn cad_status_is_not_a_wire_command() {
    assert!(!is_wire_command("cad_status"));
    let refused: Value = serde_json::from_str(&invoke("cad_status", "{}")).expect("valid JSON");
    assert_eq!(refused["ok"], Value::Bool(false));
}
/// Every argument struct decodes to exactly the values the Tauri signature would
/// bind, so the transport cannot change a request on its way in.
#[test]
pub(crate) fn every_argument_struct_maps_to_the_tauri_signature_values() {
    let command: CommandArgs = serde_json::from_str(r#"{"command":"LINE"}"#).expect("decodes");
    assert_eq!(command.command, "LINE");

    let parameter: ToolParameterArgs =
        serde_json::from_str(r#"{"parameter":"polygonSides","number":4}"#).expect("decodes");
    assert_eq!(parameter.parameter, "polygonSides");
    assert_eq!(parameter.number, Some(4.0));
    assert_eq!(parameter.flag, None);
    let flag: ToolParameterArgs =
        serde_json::from_str(r#"{"parameter":"polygonSides","flag":true}"#).expect("decodes");
    assert_eq!(flag.number, None);
    assert_eq!(flag.flag, Some(true));

    let text: ToolTextArgs = serde_json::from_str(r#"{"text":"hi"}"#).expect("decodes");
    assert_eq!(text.text, "hi");
    let selected: SelectedTextArgs = serde_json::from_str(r#"{"text":"hi"}"#).expect("decodes");
    assert_eq!(selected.text, "hi");

    let property: PropertyArgs =
        serde_json::from_str(r#"{"key":"layer","value":"0"}"#).expect("decodes");
    assert_eq!(
        (property.key.as_str(), property.value.as_str()),
        ("layer", "0")
    );

    let view: StandardViewArgs = serde_json::from_str(r#"{"view":"top"}"#).expect("decodes");
    assert_eq!(view.view, "top");

    let orbit: OrbitArgs = serde_json::from_str(r#"{"yaw":0.5,"pitch":-0.25}"#).expect("decodes");
    assert_eq!((orbit.yaw, orbit.pitch), (0.5, -0.25));
    assert_eq!(
        orbit.phase, None,
        "the legacy {{yaw,pitch}} shape leaves the optional phase absent (update)"
    );
    let phased: OrbitArgs =
        serde_json::from_str(r#"{"yaw":0.5,"pitch":-0.25,"phase":"end"}"#).expect("decodes");
    assert_eq!(phased.phase.as_deref(), Some("end"));

    let setting: SettingArgs =
        serde_json::from_str(r#"{"key":"snapSpacing","value":2.5}"#).expect("decodes");
    assert_eq!(setting.key, "snapSpacing");
    assert_eq!(setting.value, serde_json::json!(2.5));

    let visible: LayerVisibleArgs =
        serde_json::from_str(r#"{"name":"0","visible":false}"#).expect("decodes");
    assert_eq!((visible.name.as_str(), visible.visible), ("0", false));

    let name: ActiveLayerArgs = serde_json::from_str(r#"{"name":"DOORS"}"#).expect("decodes");
    assert_eq!(name.name, "DOORS");
    let create: CreateLayerArgs = serde_json::from_str(r#"{"name":"DOORS"}"#).expect("decodes");
    assert_eq!(create.name, "DOORS");

    let rename: RenameLayerArgs =
        serde_json::from_str(r#"{"layer":"DOORS","name":"PARTITIONS"}"#).expect("decodes");
    assert_eq!(
        (rename.layer.as_str(), rename.name.as_str()),
        ("DOORS", "PARTITIONS")
    );

    let layer: DeleteLayerArgs = serde_json::from_str(r#"{"layer":"0"}"#).expect("decodes");
    assert_eq!(layer.layer, "0");

    let attribute: LayerPropertyArgs =
        serde_json::from_str(r#"{"layer":"0","key":"color","value":"aci:1"}"#).expect("decodes");
    assert_eq!(attribute.layer, "0");
    assert_eq!(attribute.key, "color");
    assert_eq!(attribute.value, "aci:1");

    let popup: PopupArgs = serde_json::from_str(r#"{"kind":"about"}"#).expect("decodes");
    assert_eq!(popup.kind, "about");
}
/// The ack the wire layer produces is the frozen `{accepted:true}` object.
#[test]
pub(crate) fn the_acknowledgement_is_the_frozen_wire_object() {
    assert_eq!(
        serde_json::to_value(CadCommandAck::accepted()).expect("serializes"),
        serde_json::json!({"accepted": true})
    );
    assert!(CadCommandAck::accepted().accepted);
}
/// The `cad_orbit` lane on both transports.
///
/// * **2D**: the gates admit the request and the **session** refuses it (an orbit
///   is only defined in the three-dimensional view). The desktop sees that refusal
///   when its owner tick drains the queue, the direct sink sees it in the same
///   call — the strings must be identical.
/// * **3D**: the same request is applied on both paths, and the wire answer stays
///   the frozen `{accepted:true}`.
///
/// The camera assertion (an orbit preserves the eye–target distance) lives in
/// `cad-ui-core`, where the session test helpers can read the viewport camera.
#[test]
pub(crate) fn the_orbit_lane_applies_in_3d_and_refuses_outside_it() {
    // ---- 2D: the session's real refusal, identically on both paths ----------
    let (desktop, canvas) = compare(
        "orbit/2d",
        "cad_orbit",
        r#"{"yaw":0.3,"pitch":0.2}"#,
        (true, false),
    );
    assert_eq!(desktop.admission, Admission::Admitted);
    let refusal = desktop
        .applied
        .as_ref()
        .expect_err("a 2D orbit is the host's refusal, never an empty success");
    assert!(
        refusal.contains("Orbit is only defined in the three-dimensional view"),
        "{refusal}"
    );
    assert_eq!(desktop.applied, canvas.applied);

    // ---- 3D: the same request is applied on both paths ----------------------
    let session = session();
    session
        .command("SWITCH2D3D")
        .expect("the host switches to the 3D view");

    // Direct sink: applied inline, answer is the frozen acknowledgement.
    let mut sink = DirectSink::new(&session);
    let direct = dispatch(
        "cad_orbit",
        r#"{"yaw":0.3,"pitch":0.2}"#,
        &mut sink,
        &DirectReads::new(&session),
        &mut NoPopups,
    )
    .expect("a 3D orbit is applied");
    assert_eq!(direct, serde_json::json!({"accepted": true}));
    assert!(
        sink.take_refusal().is_none(),
        "an applied orbit records no refusal"
    );
    assert!(
        session.snapshot(None, None, 0).error.is_none(),
        "a real orbit records no session error"
    );

    // The ViewCube's terminal frame is admitted but never rotates: the camera is
    // byte-identical after it, and this inline path applies it through the same
    // session rule the desktop drain uses.
    let before_end = session.snapshot(None, None, 0).camera;
    let end = dispatch(
        "cad_orbit",
        r#"{"yaw":0.5,"pitch":-0.5,"phase":"end"}"#,
        &mut sink,
        &DirectReads::new(&session),
        &mut NoPopups,
    )
    .expect("an End frame is admitted");
    assert_eq!(end, serde_json::json!({"accepted": true}));
    assert_eq!(
        session.snapshot(None, None, 0).camera,
        before_end,
        "an End frame never rotates"
    );

    // An unknown phase is refused before the session (and never queued).
    let unknown = dispatch(
        "cad_orbit",
        r#"{"yaw":0.1,"pitch":0.1,"phase":"bogus"}"#,
        &mut sink,
        &DirectReads::new(&session),
        &mut NoPopups,
    )
    .unwrap_err();
    assert!(
        unknown.contains("orbit.unknown_phase"),
        "the unknown phase is named: {unknown}"
    );

    // Queue sink: admitted, then applied by the owner-tick drain.
    let mut queues = Queues::new(true, false);
    {
        let mut sink = queues.sink();
        let ack = dispatch(
            "cad_orbit",
            r#"{"yaw":-0.4,"pitch":0.1}"#,
            &mut sink,
            &QueueReads::default(),
            &mut NoPopups,
        )
        .expect("the gate admits a 3D orbit");
        assert_eq!(ack, serde_json::json!({"accepted": true}));
    }
    assert_eq!(queues.orbits.len(), 1, "the delta is queued for the tick");
    queues
        .drain(&session)
        .expect("the owner tick applies the queued orbit");
}
