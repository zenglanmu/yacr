#![allow(unused_imports, unused_macros)]
use super::*;

/// The gate of the orbit channel: the modal popup gate, CAD mode, then the bound
/// (the same order as [`check_standard_view`]).
pub(crate) fn check_orbit(cad_mode: bool, modal_open: bool, pending: usize) -> Result<(), String> {
    if modal_open {
        return Err(POPUP_MODAL_OPEN.into());
    }
    if !cad_mode {
        return Err("CAD is disabled in probe mode".into());
    }
    if pending >= CAD_ORBIT_CAP {
        return Err("CAD orbit queue is full".into());
    }
    Ok(())
}
/// Admit one typed orbit delta into the bounded main-thread queue.
///
/// Modelled exactly on [`admit_standard_view`]: the modal popup gate first, then a
/// disabled CAD session (probe mode), then the bound. Nothing is applied here — the
/// owner tick drains the queue through `CadSession::orbit`, so the 3D/2D decision
/// and any real refusal stay on the main thread and surface through
/// `cad_status.error`.
pub fn admit_orbit(
    queue: &mut VecDeque<OrbitDelta>,
    cad_mode: bool,
    modal_open: bool,
    delta: OrbitDelta,
) -> Result<(), String> {
    check_orbit(cad_mode, modal_open, queue.len())?;
    queue.push_back(delta);
    Ok(())
}
/// Drain the orbit queue in admission order, applying each delta.
///
/// `apply` is the host session funnel (`CadSession::orbit`), so the real camera
/// transition — and any real refusal (a 2D view has no orbit) — happens on the
/// owner thread. Refusals are returned so the caller can log them; the session has
/// already recorded them for `cad_status.error`, so nothing is swallowed and
/// nothing is invented.
pub fn drain_orbits(
    queue: &mut VecDeque<OrbitDelta>,
    mut apply: impl FnMut(OrbitDelta) -> Result<(), String>,
) -> Vec<String> {
    let mut refusals = Vec::new();
    while let Some(delta) = queue.pop_front() {
        if let Err(error) = apply(delta) {
            refusals.push(error);
        }
    }
    refusals
}
/// Bounded capacity of the `cad_set_view` queue.
///
/// It reuses the standard-view capacity so every typed view request shares one
/// bound; the desktop queues and `dom-canvas` applies inline.
pub const CAD_SET_VIEW_CAP: usize = CAD_STANDARD_VIEW_CAP;
/// Parse one `cad_set_view` request into an accepted placement.
///
/// Exactly one of `preset`/`camera` is required; the preset name and the camera
/// (finite points, non-coincident eye/target, valid projection, mode/projection
/// agreement) are validated **before** anything is queued, so a malformed pose
/// never reaches the owner thread. `2d` needs an orthographic projection and `3d`
/// a perspective one — the 3D renderer is perspective-only.
pub fn parse_set_view(
    preset: Option<&str>,
    camera: Option<SetViewCameraArgs>,
) -> Result<ViewPlacement, String> {
    match (preset, camera) {
        (Some(name), None) => {
            let preset = ViewPreset::parse(name).ok_or_else(|| {
                let expected = ViewPreset::ALL
                    .iter()
                    .map(|entry| entry.key())
                    .collect::<Vec<_>>()
                    .join(", ");
                format!(
                    "view.set.unknown_preset: cad_set_view has no preset '{name}' (expected one                      of {expected})"
                )
            })?;
            Ok(ViewPlacement::Preset(preset))
        }
        (None, Some(camera)) => {
            let mode = match camera.mode.trim().to_ascii_lowercase().as_str() {
                "2d" => ViewModeRequest::Plan,
                "3d" => ViewModeRequest::ThreeD,
                _ => {
                    return Err(
                        "view.set.unknown_mode: cad_set_view mode must be \"2d\" or \"3d\"".into(),
                    )
                }
            };
            let projection = match camera.projection {
                SetViewProjectionArgs::Perspective {
                    vertical_fov_radians,
                } => Projection::perspective(vertical_fov_radians)
                    .map_err(|error| format!("view.set.invalid_projection: {error}"))?,
                SetViewProjectionArgs::Orthographic { scale } => Projection::orthographic(scale)
                    .map_err(|error| format!("view.set.invalid_projection: {error}"))?,
            };
            let matches_mode = match mode {
                ViewModeRequest::Plan => projection.is_orthographic(),
                ViewModeRequest::ThreeD => !projection.is_orthographic(),
            };
            if !matches_mode {
                return Err(match mode {
                    ViewModeRequest::Plan => {
                        "view.set.mode_projection_mismatch: a 2D placement needs an orthographic                          projection"
                    }
                    ViewModeRequest::ThreeD => {
                        "view.set.mode_projection_mismatch: a 3D placement needs a perspective                          projection"
                    }
                }
                .into());
            }
            let camera = Camera {
                eye: point3(camera.eye),
                target: point3(camera.target),
                up: point3(camera.up),
                projection,
            };
            camera
                .validate()
                .map_err(|error| format!("view.set.invalid_camera: {error}"))?;
            Ok(ViewPlacement::Camera { camera, mode })
        }
        _ => Err(
            "view.set.request_invalid: cad_set_view needs exactly one of preset or camera".into(),
        ),
    }
}
pub(crate) fn point3(value: [f64; 3]) -> Point3 {
    Point3 {
        x: value[0],
        y: value[1],
        z: value[2],
    }
}
/// The gate of the set-view channel: modal popup, CAD mode, then the bound.
pub fn check_set_view(cad_mode: bool, modal_open: bool, pending: usize) -> Result<(), String> {
    if modal_open {
        return Err(POPUP_MODAL_OPEN.into());
    }
    if !cad_mode {
        return Err("CAD is disabled in probe mode".into());
    }
    if pending >= CAD_SET_VIEW_CAP {
        return Err("CAD set-view queue is full".into());
    }
    Ok(())
}
/// Admit one typed placement into the bounded main-thread queue.
pub fn admit_set_view(
    queue: &mut VecDeque<ViewPlacement>,
    cad_mode: bool,
    modal_open: bool,
    placement: ViewPlacement,
) -> Result<(), String> {
    check_set_view(cad_mode, modal_open, queue.len())?;
    queue.push_back(placement);
    Ok(())
}
/// Drain the set-view queue in admission order, applying each placement.
pub fn drain_set_views(
    queue: &mut VecDeque<ViewPlacement>,
    mut apply: impl FnMut(ViewPlacement) -> Result<(), String>,
) -> Vec<String> {
    let mut refusals = Vec::new();
    while let Some(placement) = queue.pop_front() {
        if let Err(error) = apply(placement) {
            refusals.push(error);
        }
    }
    refusals
}
/// Bounded capacity of the typed settings queue.
///
/// It reuses the CAD command queue's capacity so every admission shares one bound.
pub const CAD_SETTING_CAP: usize = CAD_COMMAND_CAP;
/// A wire channel whose queued occupancy a sink can report.
///
/// The desktop queues every typed request and applies it on the owner tick; the
/// shared gate asks a sink how many requests of one channel it already holds, so
/// a full queue is refused before anything is stored. The enum lives here (with
/// the `check_*` gates) so the sink seam and the bounds have one home.
pub enum Channel {
    /// The name-only command queue (`shell.cad_commands`).
    Command,
    /// Typed tool parameters (ADR 0016 decision A).
    ToolParameter,
    /// Typed tool inputs (exact points, Close/Undo).
    ToolInput,
    /// Terminal tool texts (ADR 0019 decision A.1).
    ToolText,
    /// Replacement texts for the current single selection (ADR 0020 amendment B).
    SelectedText,
    /// Property writes for the current selection.
    SelectedProperty,
    /// Typed standard views.
    StandardView,
    /// Typed absolute/fitted camera placements (`cad_set_view`).
    SetView,
    /// Typed orbit deltas (the ViewCube's yaw/pitch request).
    Orbit,
    /// Typed settings writes.
    Setting,
    /// Typed layer writes (visibility, restore, active and the table writes).
    LayerWrite,
    /// Selection replacements (`cad_select_entities`).
    Selection,
    /// Document application-domain writes (`cad_set_application_domain`).
    ApplicationDomain,
}
/// The stable refusal of a sink with no application-domain write lane (ADR-0053
/// D2). The sink method's default answers this.
pub const APPLICATION_DOMAIN_UNAVAILABLE: &str = "unsupported-runtime: cad_set_application_domain";
/// Bounded capacity of the application-domain write queue (ADR-0053 D2).
pub const CAD_APPLICATION_DOMAIN_CAP: usize = CAD_COMMAND_CAP;
/// The gate of the application-domain channel (ADR-0053 D2).
///
/// A modal popup owns host input, so a domain switch is refused by name while
/// one is open (`domain.busy`) instead of queuing a chrome change under a dialog.
/// Probe mode has no document to rewrite; the bound keeps the queue finite. The
/// token itself is validated by the session (the one owner of the table), so this
/// gate never guesses which domains exist.
pub(crate) fn check_application_domain(
    cad_mode: bool,
    modal_open: bool,
    pending: usize,
    token: &str,
) -> Result<(), String> {
    if modal_open {
        return Err("domain.busy: a modal popup owns input".into());
    }
    if token.trim().is_empty() {
        return Err("domain.unknown: empty".into());
    }
    if !cad_mode {
        return Err("CAD is disabled in probe mode".into());
    }
    if pending >= CAD_APPLICATION_DOMAIN_CAP {
        return Err("domain.queue_full".into());
    }
    Ok(())
}
/// The gate of the settings channel: the closed key table first (so an illegal
/// value is refused before any host gate), then CAD mode, then the bound.
///
/// Deliberately **not** gated by the modal popup gate: the Options dialog runs
/// open, and persisting a user preference is not CAD input.
pub(crate) fn check_setting(
    cad_mode: bool,
    pending: usize,
    key: &CadSettingKey,
    value: &CadSettingValue,
) -> Result<(), String> {
    key.validate(value).map_err(str::to_string)?;
    if !cad_mode {
        return Err("CAD is disabled in probe mode".into());
    }
    if pending >= CAD_SETTING_CAP {
        return Err("settings queue is full".into());
    }
    Ok(())
}
/// Admit one typed setting into the bounded main-thread queue.
///
/// Deliberately **not** gated by the modal popup gate: the Options dialog runs
/// in its own window, and persisting a user preference is not CAD input. A
/// disabled CAD session (probe mode), a full queue and a value outside the
/// closed key table are refused before the queue.
pub fn admit_setting(
    queue: &mut VecDeque<(CadSettingKey, CadSettingValue)>,
    cad_mode: bool,
    key: CadSettingKey,
    value: CadSettingValue,
) -> Result<(), String> {
    check_setting(cad_mode, queue.len(), &key, &value)?;
    queue.push_back((key, value));
    Ok(())
}
/// Bounded capacity of the typed layer-write queue.
///
/// It reuses the CAD command queue's capacity so every admission shares one bound.
pub const CAD_LAYER_WRITE_CAP: usize = CAD_COMMAND_CAP;
/// Parse the wire form of a `cad_set_layer_property` request.
///
/// The three fields are strings: `layer` is a layer **name** (resolved on the
/// owner thread, never here), `key` is a stable machine key and `value` is that
/// key's documented grammar (see [`cad_app::layer_property`]). Only the **key**
/// is checked here, because it is database-independent: an unknown key and the
/// known-but-unimplemented `plotstyle` are refused statically with
/// `layer.property.unsupported`, naming the key. The value's grammar can depend
/// on the drawing's own tables (a linetype name must exist), so it is the owner
/// thread's authority — never guessed or clamped here.
pub fn parse_layer_property_write(
    layer: &str,
    key: &str,
    value: &str,
) -> Result<(String, String, String), String> {
    if !cad_app::layer_property::is_supported_key(key) {
        return Err(format!(
            "layer.property.unsupported: '{key}' is not a writable layer property"
        ));
    }
    Ok((layer.to_string(), key.to_string(), value.to_string()))
}
/// The gate of the layer-write channel: the modal popup gate, CAD mode, then the
/// bound (the same order as [`admit_selected_property`]).
pub(crate) fn check_layer_write(
    cad_mode: bool,
    modal_open: bool,
    pending: usize,
) -> Result<(), String> {
    if modal_open {
        return Err(POPUP_MODAL_OPEN.into());
    }
    if !cad_mode {
        return Err("CAD is disabled in probe mode".into());
    }
    if pending >= CAD_LAYER_WRITE_CAP {
        return Err("CAD layer queue is full".into());
    }
    Ok(())
}
/// Admit one typed layer write into the bounded main-thread queue.
///
/// The gates match [`admit_selected_property`]: the modal popup gate first (while
/// a popup owns input, a CAD mutation is refused by name with
/// `popup.modal_open`), then a disabled CAD session (probe mode), then the bound.
///
/// Nothing is resolved here: a layer name is matched against the drawing's own
/// layer table on the owner thread (`CadSession::set_layer_visibility` /
/// `set_active_layer`), so no name is guessed, trimmed or defaulted off the main
/// thread and a refusal is the session's real error.
pub fn admit_layer_write(
    queue: &mut VecDeque<CadLayerWrite>,
    cad_mode: bool,
    modal_open: bool,
    write: CadLayerWrite,
) -> Result<(), String> {
    check_layer_write(cad_mode, modal_open, queue.len())?;
    queue.push_back(write);
    Ok(())
}
/// Drain the layer-write queue in admission order, applying each write.
///
/// `apply` is the owner-thread funnel ([`CadLayerWrite::apply`]), so the real
/// resolution and any real refusal happen on the main thread. Refusals are
/// returned so the caller can log them; nothing is swallowed and nothing is
/// invented.
pub fn drain_layer_writes(
    queue: &mut VecDeque<CadLayerWrite>,
    mut apply: impl FnMut(&CadLayerWrite) -> Result<(), String>,
) -> Vec<String> {
    let mut refusals = Vec::new();
    while let Some(write) = queue.pop_front() {
        if let Err(error) = apply(&write) {
            refusals.push(error);
        }
    }
    refusals
}
