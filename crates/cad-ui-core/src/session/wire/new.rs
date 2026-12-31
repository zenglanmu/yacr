#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::Point3;

impl<'a> QueueReads<'a> {
    /// Reads over one host's mirrored projections (`None` = no tick yet).
    pub fn new(
        settings: Option<&'a CadSettings>,
        layers: Option<&'a Result<CadLayers, String>>,
        fonts: Option<&'a Result<CadFonts, String>>,
        api_snapshot: Option<&'a CadApiSnapshot>,
    ) -> Self {
        Self {
            settings,
            layers,
            fonts,
            api_snapshot,
            host_read: crate::host_read::HostReadSeam::default(),
        }
    }
}
impl ControlReads for QueueReads<'_> {
    fn settings(&self) -> Option<CadSettings> {
        self.settings.cloned()
    }

    fn layers(&self) -> Option<Result<CadLayers, String>> {
        self.layers.cloned()
    }

    fn fonts(&self) -> Option<Result<CadFonts, String>> {
        self.fonts.cloned()
    }

    fn api_snapshot(&self) -> Option<&CadApiSnapshot> {
        self.api_snapshot
    }
}

// ---------------------------------------------------------------------------
// The wire commands. One function per IPC name; the desktop `#[tauri::command]`
// wrappers and the `dom-canvas` dispatcher both call exactly these.
// ---------------------------------------------------------------------------
/// `cad_commands`: every selector the router admits (`admissible_names`).
pub fn commands() -> Vec<&'static str> {
    admissible_names()
}
/// `cad_api_status`: the plugin API capability descriptor.
///
/// Delegates to [`super::super::api::status`], which parses the one checked-in document
/// (`api/plugin-api.json`) and pins its version. Pure: no host state, no document
/// read, identical answer on both transports.
pub fn api_status() -> Result<CadApiStatus, String> {
    super::super::api::status()
}
/// `cad_api_call`: perform one plugin-API operation against the reflected
/// snapshot.
///
/// Served by the host through [`ControlReads::api_snapshot`]: the desktop reads
/// its owner-tick mirror (the session is `!Send`), a synchronous carrier reads
/// the live session. The served operations, the argument grammar and every
/// refusal marker live in [`super::super::api_call`].
///
/// `parameters` is the operation's argument object (`None` when the caller sent
/// none); only `DatabaseServices.database.revision` reads it, and the document
/// reads answer identically with or without it.
pub fn api_call(
    reads: &dyn ControlReads,
    namespace: &str,
    operation: &str,
    parameters: Option<&serde_json::Value>,
) -> Result<CadApiOutcome, String> {
    Ok(dispatch_api_call(
        reads.api_snapshot(),
        namespace,
        operation,
        parameters,
    ))
}
/// `cad_api_submit`: queue (desktop) or apply (`dom-canvas`) one mutation.
///
/// The reply is only the admission acknowledgement
/// ([`CadCommandAck`]: `{accepted:true}`); the operation's result is polled
/// through [`api_poll`]. The request-id grammar is the shared rule here, so both carriers
/// refuse a bad id identically before any queue or session is touched.
pub fn api_submit(
    target: &mut dyn AdmissionTarget,
    submission: CadApiSubmission,
) -> Result<CadCommandAck, String> {
    // Probe mode has no CAD session to mutate: refuse with the same word every
    // other admitted command uses, before the request-id grammar.
    if !target.cad_mode() {
        return Err("CAD is disabled in probe mode".to_string());
    }
    validate_request_id(&submission.request_id)?;
    target.api_submit(submission)?;
    Ok(CadCommandAck::accepted())
}
/// `cad_api_poll`: drain every completed mutation outcome, oldest first.
///
/// Empty is the valid "nothing completed since the last poll" answer.
pub fn api_poll(target: &mut dyn AdmissionTarget) -> Result<CadApiResults, String> {
    target.api_results()
}
/// `cad_command_aliases`: the alias table the chrome offers (`alias_pairs`).
pub fn aliases() -> Vec<CadCommandAlias> {
    alias_pairs()
        .into_iter()
        .map(|(alias, command)| CadCommandAlias {
            alias: alias.to_string(),
            command: command.to_string(),
        })
        .collect()
}
/// `cad_command`: admit one command line into the bounded command channel.
///
/// An unknown name is refused immediately (never queued). The one argument form
/// is admitted by its base selector (see [`crate::shell::check_command`]).
pub fn command(target: &mut dyn AdmissionTarget, text: &str) -> Result<CadCommandAck, String> {
    let aliases = target.runtime_aliases();
    let normalized = check_command_with_aliases(
        target.cad_mode(),
        target.modal_open(),
        target.pending(Channel::Command),
        text,
        &aliases,
    )?;
    target.command(normalized)?;
    Ok(CadCommandAck::accepted())
}
/// `cad_set_tool_parameter`: admit one typed tool parameter.
///
/// The wire form is exactly one of `number`/`flag`; a malformed request (an
/// unknown key, neither or both) is refused before the queue. The parameter's own
/// range/kind is the session's authority on apply.
pub fn set_tool_parameter(
    target: &mut dyn AdmissionTarget,
    parameter: &str,
    number: Option<f64>,
    flag: Option<bool>,
) -> Result<CadCommandAck, String> {
    let (parameter, value) = parse_tool_parameter(parameter, number, flag)?;
    check_tool_parameter(target.cad_mode(), target.pending(Channel::ToolParameter))?;
    target.tool_parameter(parameter, value)?;
    Ok(CadCommandAck::accepted())
}
/// `cad_tool_point`: admit one exact or relative world coordinate.
///
/// `z` defaults to `0` (the flat work plane), and `relative` defaults to `false`.
/// The session resolves a relative point against its own last captured point;
/// this function only validates finiteness and the queue bound.
pub fn tool_point(
    target: &mut dyn AdmissionTarget,
    x: f64,
    y: f64,
    z: Option<f64>,
    relative: Option<bool>,
) -> Result<CadCommandAck, String> {
    let point = Point3 {
        x,
        y,
        z: z.unwrap_or(0.0),
    };
    if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
        return Err("tool.point_not_finite: a typed coordinate must be finite".into());
    }
    check_tool_input(target.cad_mode(), target.pending(Channel::ToolInput))?;
    target.tool_input(ToolInputRequest::Point {
        point,
        relative: relative.unwrap_or(false),
    })?;
    Ok(CadCommandAck::accepted())
}
/// `cad_tool_option`: admit a capture prompt option.
///
/// `Close` is LINE's next-point option (closing the chain to its first point);
/// `Undo` is LINE's segment undo **and** HATCH's *Pick points* internal-point undo
/// (the official `-HATCH` `Pick internal point or [Select objects/Undo/settings]`);
/// a SLICE plane option (`3points`/`xy`/`yz`/`zx`/`zaxis`/`view`/`object`/
/// `surface`) selects the cutting-plane construction on the live `draw.slice`
/// capture. Whether the live capture really accepts it is the capture state
/// machine's answer, never assumed here.
pub fn tool_option(
    target: &mut dyn AdmissionTarget,
    option: &str,
) -> Result<CadCommandAck, String> {
    let normalized = option.trim().to_ascii_lowercase();
    let request = match normalized.as_str() {
        "close" | "c" => ToolInputRequest::Close,
        "undo" | "u" => ToolInputRequest::Undo,
        other => match cad_app::SlicePlane::from_key(other) {
            Some(plane) => ToolInputRequest::SlicePlane(plane),
            None => {
                return Err(format!(
                    "tool.option_unknown: cad_tool_option takes close, undo, or a SLICE plane \
                     option (3points, xy, yz, zx, zaxis, view, object, surface), got '{other}'"
                ))
            }
        },
    };
    check_tool_input(target.cad_mode(), target.pending(Channel::ToolInput))?;
    target.tool_input(request)?;
    Ok(CadCommandAck::accepted())
}
/// `cad_tool_value`: apply a typed numeric value and confirm the capture.
pub fn tool_value(target: &mut dyn AdmissionTarget, number: f64) -> Result<CadCommandAck, String> {
    if !number.is_finite() {
        return Err("tool.value_not_finite: a typed value must be finite".into());
    }
    check_tool_input(target.cad_mode(), target.pending(Channel::ToolInput))?;
    target.tool_input(ToolInputRequest::Value { number })?;
    Ok(CadCommandAck::accepted())
}
/// `cad_set_tool_text`: admit one terminal tool text.
pub fn set_tool_text(
    target: &mut dyn AdmissionTarget,
    text: &str,
) -> Result<CadCommandAck, String> {
    check_tool_text(target.cad_mode(), target.pending(Channel::ToolText), text)?;
    target.tool_text(text.to_string())?;
    Ok(CadCommandAck::accepted())
}
/// `cad_set_selected_text`: admit one replacement text for the current selection.
///
/// Deliberately **not** behind the modal popup gate: this is the text-edit
/// popup's own write channel.
pub fn set_selected_text(
    target: &mut dyn AdmissionTarget,
    text: &str,
) -> Result<CadCommandAck, String> {
    check_selected_text(
        target.cad_mode(),
        target.pending(Channel::SelectedText),
        text,
    )?;
    target.selected_text(text.to_string())?;
    Ok(CadCommandAck::accepted())
}
/// `cad_set_selected_property`: queue one property write for the selection.
///
/// Only the key is checked here (`property.unsupported_key`); the value's grammar
/// can depend on the drawing's own tables, so it is the session's authority.
pub fn set_selected_property(
    target: &mut dyn AdmissionTarget,
    key: &str,
    value: &str,
) -> Result<CadCommandAck, String> {
    let (key, value) = parse_property_write(key, value)?;
    check_selected_property(
        target.cad_mode(),
        target.modal_open(),
        target.pending(Channel::SelectedProperty),
    )?;
    target.selected_property(key, value)?;
    Ok(CadCommandAck::accepted())
}
/// `cad_select_entities`: replace the current selection with these entities.
///
/// The only content rule here is non-emptiness (`selection.empty`); whether every
/// id exists in the open document is the host session's authority on apply. An
/// unknown id refuses the **whole** request and leaves the previous selection
/// untouched — never a silent partial selection.
pub fn select_entities(
    target: &mut dyn AdmissionTarget,
    ids: Vec<u64>,
) -> Result<CadCommandAck, String> {
    let ids: Vec<EntityId> = super::super::admission::parse_selection_request(&ids)?
        .into_iter()
        .map(|id| EntityId(u128::from(id)))
        .collect();
    super::super::admission::check_select_entities(
        target.cad_mode(),
        target.modal_open(),
        target.pending(Channel::Selection),
    )?;
    target.select_entities(ids)?;
    Ok(CadCommandAck::accepted())
}
/// `cad_standard_view`: admit one typed standard view.
pub fn standard_view(
    target: &mut dyn AdmissionTarget,
    view: &str,
) -> Result<CadCommandAck, String> {
    let view = parse_standard_view(view)?;
    check_standard_view(
        target.cad_mode(),
        target.modal_open(),
        target.pending(Channel::StandardView),
    )?;
    target.standard_view(view)?;
    Ok(CadCommandAck::accepted())
}
/// `cad_orbit`: admit one typed orbit delta (the ViewCube's yaw/pitch request).
///
/// The angles travel as radians and must be finite ([`ORBIT_ANGLES_NOT_FINITE`]);
/// `phase` is the optional ViewCube gesture boundary (`begin`/`update`/`end`, with
/// omitted meaning `update`). An unknown phase token is refused by
/// [`ORBIT_UNKNOWN_PHASE`] before the gate, so it can never reach the queue. Both
/// content checks run before the gate, exactly like the standard view's name parse.
/// The gates are then the standard-view ones, in the same order: the modal popup
/// gate, CAD mode (probe), then the orbit queue bound. Nothing is applied here: the
/// desktop queues the delta for its owner tick, a synchronous sink applies it
/// inline, and the 2D refusal is the session's own error.
pub fn orbit(
    target: &mut dyn AdmissionTarget,
    yaw: f64,
    pitch: f64,
    phase: Option<&str>,
) -> Result<CadCommandAck, String> {
    let phase = parse_orbit_phase(phase)?;
    let delta = parse_orbit(yaw, pitch, phase)?;
    check_orbit(
        target.cad_mode(),
        target.modal_open(),
        target.pending(Channel::Orbit),
    )?;
    target.orbit(delta)?;
    Ok(CadCommandAck::accepted())
}
/// `cad_settings`: the effective settings snapshot, or [`CAD_WAITING`].
///
/// Served by the host: the desktop mirrors the owner thread's snapshot (the
/// session is `!Send`), a synchronous carrier reads `CadSession::settings()`
/// directly. See [`ControlReads`].
pub fn settings(reads: &dyn ControlReads) -> Result<CadSettings, String> {
    reads.settings().ok_or_else(|| CAD_WAITING.to_string())
}
/// `cad_set_setting`: admit one typed setting for the owner thread.
///
/// Deliberately **not** behind the modal popup gate, so the Options dialog can
/// write while it is open.
pub fn set_setting(
    target: &mut dyn AdmissionTarget,
    key: &str,
    value: &serde_json::Value,
) -> Result<CadCommandAck, String> {
    let (key, value) = parse_setting_request(key, value)?;
    check_setting(
        target.cad_mode(),
        target.pending(Channel::Setting),
        &key,
        &value,
    )?;
    target.setting(key, value)?;
    Ok(CadCommandAck::accepted())
}
/// `cad_layers`: the layer-panel projection, or [`CAD_WAITING`].
///
/// A mirror refusal (`Some(Err(..))`) is relayed, never replaced by stale rows.
pub fn layers(reads: &dyn ControlReads) -> Result<CadLayers, String> {
    reads.layers().ok_or_else(|| CAD_WAITING.to_string())?
}
/// `cad_fonts`: the read-only font-report projection, or [`CAD_WAITING`].
///
/// Same shape as [`layers`]: `cad_waiting` until the host has a snapshot, and a
/// mirror refusal is relayed rather than replaced by an empty registry.
pub fn fonts(reads: &dyn ControlReads) -> Result<CadFonts, String> {
    reads.fonts().ok_or_else(|| CAD_WAITING.to_string())?
}
/// `cad_set_layer_visible`: queue one temporary layer visibility.
pub fn set_layer_visible(
    target: &mut dyn AdmissionTarget,
    name: &str,
    visible: bool,
) -> Result<CadCommandAck, String> {
    layer_write(
        target,
        CadLayerWrite::SetVisible {
            name: name.to_string(),
            visible,
        },
    )
}
/// `cad_restore_layers`: queue a restore of every temporary layer override.
pub fn restore_layers(target: &mut dyn AdmissionTarget) -> Result<CadCommandAck, String> {
    layer_write(target, CadLayerWrite::Restore)
}
/// `cad_set_active_layer`: queue one active-layer change.
pub fn set_active_layer(
    target: &mut dyn AdmissionTarget,
    name: &str,
) -> Result<CadCommandAck, String> {
    layer_write(
        target,
        CadLayerWrite::SetActive {
            name: name.to_string(),
        },
    )
}
/// `cad_create_layer`: queue one layer-table create.
pub fn create_layer(target: &mut dyn AdmissionTarget, name: &str) -> Result<CadCommandAck, String> {
    layer_write(
        target,
        CadLayerWrite::Create {
            name: name.to_string(),
        },
    )
}
/// `cad_rename_layer`: queue one layer rename.
pub fn rename_layer(
    target: &mut dyn AdmissionTarget,
    layer: &str,
    name: &str,
) -> Result<CadCommandAck, String> {
    layer_write(
        target,
        CadLayerWrite::Rename {
            layer: layer.to_string(),
            name: name.to_string(),
        },
    )
}
/// `cad_delete_layer`: queue one layer delete.
pub fn delete_layer(
    target: &mut dyn AdmissionTarget,
    layer: &str,
) -> Result<CadCommandAck, String> {
    layer_write(
        target,
        CadLayerWrite::Delete {
            layer: layer.to_string(),
        },
    )
}
/// `cad_set_layer_property`: queue one layer attribute write.
///
/// The key is checked before the queue (`layer.property.unsupported`, naming the
/// key); the value is the session's call, because it may depend on the drawing's
/// linetype table.
pub fn set_layer_property(
    target: &mut dyn AdmissionTarget,
    layer: &str,
    key: &str,
    value: &str,
) -> Result<CadCommandAck, String> {
    let (layer, key, value) = parse_layer_property_write(layer, key, value)?;
    layer_write(target, CadLayerWrite::SetProperty { layer, key, value })
}
/// Every layer mutation shares this one admission and admission order.
pub(crate) fn layer_write(
    target: &mut dyn AdmissionTarget,
    write: CadLayerWrite,
) -> Result<CadCommandAck, String> {
    check_layer_write(
        target.cad_mode(),
        target.modal_open(),
        target.pending(Channel::LayerWrite),
    )?;
    target.layer_write(write)?;
    Ok(CadCommandAck::accepted())
}
/// `cad_open_popup`: open the allowlisted modal popup, or report the open one.
pub fn open_popup(popups: &mut dyn PopupTarget, kind: &str) -> Result<PopupAck, String> {
    popups.open(kind)
}
/// `cad_close_popup`: close the open popup (an idempotent success).
pub fn close_popup(popups: &mut dyn PopupTarget) -> Result<CadCommandAck, String> {
    popups.close()?;
    Ok(CadCommandAck::accepted())
}
