#![allow(unused_imports, unused_macros)]
use super::*;

/// Bounded capacity of the typed tool-parameter queue. It reuses the CAD command
/// queue's capacity so both admissions share one bound.
pub const CAD_TOOL_PARAMETER_CAP: usize = CAD_COMMAND_CAP;
/// Parse the wire form of a `cad_set_tool_parameter` request into the typed pair.
///
/// The wire carries the parameter's **stable machine key** (camelCase, e.g.
/// `"polygonSides"`) plus **exactly one** of `number`/`flag`. An unknown key, or
/// neither/both value fields, is an explicit refusal (a malformed request never
/// reaches the queue). The parameter's own range/kind is **not** checked here:
/// that is the host session's authority (`CadSession::set_tool_parameter`), applied
/// on the owner thread when the tick drains the queue.
pub fn parse_tool_parameter(
    parameter: &str,
    number: Option<f64>,
    flag: Option<bool>,
) -> Result<(ToolParameter, ToolValue), String> {
    let parameter = ToolParameter::from_key(parameter)
        .ok_or_else(|| format!("unknown tool parameter '{parameter}'"))?;
    match (number, flag) {
        (Some(number), None) => Ok((parameter, ToolValue::Number(number))),
        (None, Some(flag)) => Ok((parameter, ToolValue::Flag(flag))),
        (None, None) => Err("cad_set_tool_parameter needs exactly one of number/flag".into()),
        (Some(_), Some(_)) => {
            Err("cad_set_tool_parameter takes exactly one of number/flag, not both".into())
        }
    }
}
/// The gate of the tool-parameter channel: CAD mode, then the bound.
///
/// Shared by [`admit_tool_parameter`] and
/// [`crate::session::wire::set_tool_parameter`], so the desktop queue and a
/// synchronous sink cannot diverge.
pub(crate) fn check_tool_parameter(cad_mode: bool, pending: usize) -> Result<(), String> {
    if !cad_mode {
        return Err("CAD is disabled in probe mode".into());
    }
    if pending >= CAD_TOOL_PARAMETER_CAP {
        return Err("CAD tool-parameter queue is full".into());
    }
    Ok(())
}
/// The gate of the typed tool-input channel (exact points and Close/Undo).
///
/// Reuses the tool-parameter bound: both are small owner-thread input queues and
/// one CAD mode gate is enough. The session validates the request itself (a
/// relative point needs a previous point, Close needs a LINE capture, …).
pub(crate) fn check_tool_input(cad_mode: bool, pending: usize) -> Result<(), String> {
    if !cad_mode {
        return Err("CAD is disabled in probe mode".into());
    }
    if pending >= CAD_TOOL_PARAMETER_CAP {
        return Err("CAD tool-input queue is full".into());
    }
    Ok(())
}
/// Admit one typed tool parameter into the bounded main-thread queue.
///
/// Pure and toolkit-free so the admission discipline (disabled CAD session,
/// bounded queue) is directly testable. The value is deliberately **not**
/// validated or clamped here: the parameter's own range/kind and the Viewer-mode
/// refusal are the host session's authority (`CadSession::set_tool_parameter`),
/// applied on the owner thread when the tick drains this queue, and the real
/// outcome surfaces through `cad_status.error` — exactly like `cad_command`.
pub fn admit_tool_parameter(
    queue: &mut Vec<(ToolParameter, ToolValue)>,
    cad_mode: bool,
    parameter: ToolParameter,
    value: ToolValue,
) -> Result<(), String> {
    check_tool_parameter(cad_mode, queue.len())?;
    queue.push((parameter, value));
    Ok(())
}
/// Bounded capacity of the dedicated tool-text queue (ADR 0019 decision A.1).
///
/// It reuses the CAD command queue's capacity so every admission shares one bound.
pub const CAD_TOOL_TEXT_CAP: usize = CAD_COMMAND_CAP;
/// The gate of the terminal tool-text channel: CAD mode, the bound, then the two
/// **static** content rules (empty/whitespace-only and the length bound).
///
/// The refusal text names the IPC channel (`channel` is the `cad_set_…` name), so
/// the two text channels keep their distinct, long-standing messages while
/// sharing one implementation.
pub(crate) fn check_text(
    channel: &str,
    cap: usize,
    cad_mode: bool,
    pending: usize,
    pending_reason: &str,
    text: &str,
) -> Result<(), String> {
    if !cad_mode {
        return Err("CAD is disabled in probe mode".into());
    }
    if pending >= cap {
        return Err(pending_reason.to_string());
    }
    if text.trim().is_empty() {
        return Err(format!("tool.text_empty: {channel} needs a non-empty text"));
    }
    let characters = text.chars().count();
    if characters > cad_app::MAX_TOOL_TEXT_CHARS {
        return Err(format!(
            "tool.text_too_long: {channel} allows at most {} characters, got {characters}",
            cad_app::MAX_TOOL_TEXT_CHARS
        ));
    }
    Ok(())
}
/// The gate of the `cad_set_tool_text` channel (see [`check_text`]).
pub(crate) fn check_tool_text(cad_mode: bool, pending: usize, text: &str) -> Result<(), String> {
    check_text(
        "cad_set_tool_text",
        CAD_TOOL_TEXT_CAP,
        cad_mode,
        pending,
        "CAD tool-text queue is full",
        text,
    )
}
/// The gate of the `cad_set_selected_text` channel (see [`check_text`]).
pub(crate) fn check_selected_text(
    cad_mode: bool,
    pending: usize,
    text: &str,
) -> Result<(), String> {
    check_text(
        "cad_set_selected_text",
        CAD_SELECTED_TEXT_CAP,
        cad_mode,
        pending,
        "CAD selected-text queue is full",
        text,
    )
}
/// Admit one terminal tool text into the bounded main-thread queue.
///
/// Modelled exactly on [`admit_tool_parameter`]: disabled CAD sessions, a full
/// queue and the two **static** content refusals (empty/whitespace-only, more
/// than [`cad_app::MAX_TOOL_TEXT_CHARS`] characters) are refused *before* the
/// queue.
/// Everything that needs live session state — whether a tool is awaiting text,
/// whether its points are complete — is the host session's authority
/// (`CadSession::set_tool_text`) applied on the owner thread, so this function
/// deliberately knows no session state.
pub fn admit_tool_text(
    queue: &mut Vec<String>,
    cad_mode: bool,
    text: String,
) -> Result<(), String> {
    check_tool_text(cad_mode, queue.len(), &text)?;
    queue.push(text);
    Ok(())
}
/// Bounded capacity of the dedicated selected-text queue (ADR 0020 amendment B).
///
/// It reuses the CAD command queue's capacity so every admission shares one bound.
pub const CAD_SELECTED_TEXT_CAP: usize = CAD_COMMAND_CAP;
/// Admit one replacement text for the **current single selection** into the
/// bounded main-thread queue.
///
/// Modelled exactly on [`admit_tool_text`]: a disabled CAD session, a full queue
/// and the two **static** content refusals (empty/whitespace-only, more than
/// [`cad_app::MAX_TOOL_TEXT_CHARS`] characters) are refused *before* the queue.
/// Whether the current selection is exactly one directly addressable `Text` is
/// live session state and therefore the host session's authority
/// (`CadSession::set_selected_text` → the `TextEdit` command) applied on the
/// owner thread; this function deliberately knows no session state.
pub fn admit_selected_text(
    queue: &mut Vec<String>,
    cad_mode: bool,
    text: String,
) -> Result<(), String> {
    check_selected_text(cad_mode, queue.len(), &text)?;
    queue.push(text);
    Ok(())
}
/// Bounded capacity of the dedicated selected-property queue.
///
/// It reuses the CAD command queue's capacity so every admission shares one bound.
pub const CAD_SELECTED_PROPERTY_CAP: usize = CAD_COMMAND_CAP;
/// Parse the wire form of a `cad_set_selected_property` request.
///
/// Both fields are strings: `key` is a stable machine key and `value` is that
/// key's documented grammar. Two key families are admitted:
///
/// * the five fixed properties of [`cad_app::property_value`]
///   (`layer`, `color`, `linetype`, `lineweight`, `transparency`);
/// * a canonical dynamic BIM property key, `bim.pset.{set}.{property}`
///   ([`cad_app::selection_bim::is_bim_property_key`]), which `cad-app` dispatches
///   to the BIM write path. It is deliberately **not** added to
///   `property_value::SUPPORTED_KEYS`: that module must never see a key that
///   addresses stored PSet data rather than a display attribute.
/// * a document parameter key, `param.<name>`
///   ([`cad_app::selection_param::is_param_property_key`], ADR-0043 D9), which
///   `cad-app` dispatches to the merged parametric write path. Like the BIM keys
///   it is deliberately **not** in `SUPPORTED_KEYS`.
///
/// Only the **key** is checked here, because it is database-independent
/// (`property.unsupported_key`, the same stable code the host write path uses
/// for `text` and for any other unknown or non-canonical key). The value's
/// grammar depends on the drawing's own tables (a layer/linetype name) or on the
/// stored property's type, so it is the host session's authority on the owner
/// thread — never guessed or clamped here. No human-readable text is produced for
/// a refused request: only stable codes.
pub fn parse_property_write(key: &str, value: &str) -> Result<(String, String), String> {
    if !cad_app::property_value::is_supported_key(key)
        && !cad_app::selection_bim::is_bim_property_key(key)
        && !cad_app::selection_param::is_param_property_key(key)
    {
        return Err("property.unsupported_key".to_string());
    }
    Ok((key.to_string(), value.to_string()))
}
/// The gate of the selected-property channel: the modal popup gate, CAD mode,
/// then the bound (the order [`admit_selected_property`] has always applied).
pub(crate) fn check_selected_property(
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
    if pending >= CAD_SELECTED_PROPERTY_CAP {
        return Err("CAD selected-property queue is full".into());
    }
    Ok(())
}
/// Admit one property write for the **current selection** into the bounded
/// main-thread queue.
///
/// The gates match the other CAD mutation admissions
/// ([`admit_standard_view`], [`crate::shell::admit_command`]): the modal popup
/// gate first (while a popup owns input, a CAD mutation is refused by name with
/// `popup.modal_open`), then a disabled CAD session (probe mode), then the bound.
/// ([`admit_selected_text`] deliberately has no modal gate because the text-edit
/// popup itself writes through it; this channel is the docked panel's, so it is
/// gated like every other CAD mutation.)
///
/// Nothing is applied here: the key/value pair only carries strings, and whether
/// the selection is addressable, whether the value is in the drawing's tables
/// and whether anything actually changes are all live session state resolved on
/// the owner thread (`CadSession::set_selected_property`) when the tick drains
/// the queue.
pub fn admit_selected_property(
    queue: &mut Vec<(String, String)>,
    cad_mode: bool,
    modal_open: bool,
    key: String,
    value: String,
) -> Result<(), String> {
    check_selected_property(cad_mode, modal_open, queue.len())?;
    queue.push((key, value));
    Ok(())
}
/// Bounded capacity of the dedicated selection-replacement queue.
///
/// It reuses the CAD command queue's capacity so every admission shares one bound.
pub const CAD_SELECTION_CAP: usize = CAD_COMMAND_CAP;
/// Stable refusal of an empty `cad_select_entities` request.
///
/// An empty id list is a malformed request, **not** "clear the selection": the
/// chrome owns clearing (an empty-space click / `Esc`), and silently turning an
/// empty request into a real selection change would hide a caller bug. The
/// refusal is checked before the gates, like every other content rule.
pub const SELECTION_EMPTY: &str = "selection.empty";
/// Parse the wire form of a `cad_select_entities` request.
///
/// The list must be non-empty ([`SELECTION_EMPTY`]); duplicates and order are the
/// caller's promise (the BIM panel already dedupes and keeps row order), and the
/// selection set itself dedupes by identity on apply. Whether every id exists in
/// the open document is **not** checked here: that needs the authoritative
/// `cad-db` and is the host session's authority on the owner thread.
pub fn parse_selection_request(ids: &[u64]) -> Result<Vec<u64>, String> {
    if ids.is_empty() {
        return Err(SELECTION_EMPTY.to_string());
    }
    Ok(ids.to_vec())
}
/// The gate of the selection-replacement channel: the modal popup gate, CAD
/// mode, then the bound (the order the other CAD mutations use).
pub(crate) fn check_select_entities(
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
    if pending >= CAD_SELECTION_CAP {
        return Err("CAD selection queue is full".into());
    }
    Ok(())
}
/// Bounded capacity of the dedicated standard-view queue.
///
/// It reuses the CAD command queue's capacity so every admission shares one
/// bound.
pub const CAD_STANDARD_VIEW_CAP: usize = CAD_COMMAND_CAP;
/// Parse the wire form of a `cad_standard_view` request into the typed view.
///
/// The wire carries the view's **stable machine key** (`StandardView::key`, e.g.
/// `"isometric"`), matched ASCII case-insensitively against
/// [`cad_app::StandardView::ALL`]. An empty request and an unknown name are
/// explicit refusals with distinct names; there is deliberately **no** default
/// view and no clamp to a neighbouring one, so a malformed request can never
/// silently change the camera.
pub fn parse_standard_view(view: &str) -> Result<StandardView, String> {
    let name = view.trim();
    if name.is_empty() {
        return Err("view.standard_empty: cad_standard_view needs a view name".into());
    }
    StandardView::ALL
        .iter()
        .copied()
        .find(|candidate| candidate.key().eq_ignore_ascii_case(name))
        .ok_or_else(|| {
            let expected = StandardView::ALL
                .iter()
                .map(|view| view.key())
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "view.standard_unknown: cad_standard_view has no view '{name}' (expected one of \
                 {expected})"
            )
        })
}
/// The gate of the standard-view channel: the modal popup gate, CAD mode, then
/// the bound (the same order as [`crate::shell::admit_command`]).
pub(crate) fn check_standard_view(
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
    if pending >= CAD_STANDARD_VIEW_CAP {
        return Err("CAD standard-view queue is full".into());
    }
    Ok(())
}
/// Admit one typed standard view into the bounded main-thread queue.
///
/// Pure and toolkit-free, with the **same** gates as
/// [`crate::shell::admit_command`]: the modal popup gate first (while a popup
/// owns input, every CAD command is refused by name), then a disabled CAD
/// session (probe mode), then the bound. The view is not applied here — the
/// owner tick drains the queue through `CadSession::standard_view`, so no camera
/// state is touched off the main thread and a real refusal surfaces through
/// `cad_status.error`.
pub fn admit_standard_view(
    queue: &mut VecDeque<StandardView>,
    cad_mode: bool,
    modal_open: bool,
    view: StandardView,
) -> Result<(), String> {
    check_standard_view(cad_mode, modal_open, queue.len())?;
    queue.push_back(view);
    Ok(())
}
/// Drain the standard-view queue in admission order, applying each view.
///
/// `apply` is the host session funnel (`CadSession::standard_view`), so the real
/// camera transition — and any real refusal — happens on the owner thread. The
/// last admitted view is the one left applied. Refusals are returned so the
/// caller can log them; the session has already recorded them for
/// `cad_status.error`, so nothing is swallowed and nothing is invented.
pub fn drain_standard_views(
    queue: &mut VecDeque<StandardView>,
    mut apply: impl FnMut(StandardView) -> Result<(), String>,
) -> Vec<String> {
    let mut refusals = Vec::new();
    while let Some(view) = queue.pop_front() {
        if let Err(error) = apply(view) {
            refusals.push(error);
        }
    }
    refusals
}
/// Bounded capacity of the dedicated orbit queue.
///
/// It reuses the standard-view queue's capacity (itself the CAD command queue's)
/// so every admission shares one bound.
pub const CAD_ORBIT_CAP: usize = CAD_STANDARD_VIEW_CAP;
/// Parse the optional `phase` token of one `cad_orbit` request.
///
/// Omitted is the legacy `{yaw, pitch}` shape and means [`OrbitPhase::Update`].
/// A present but unknown token is an explicit refusal, never a silent fallback to
/// `Update`, so a caller cannot think a drag boundary was applied when it was not.
pub fn parse_orbit_phase(phase: Option<&str>) -> Result<OrbitPhase, String> {
    match phase {
        None => Ok(OrbitPhase::Update),
        Some(raw) => OrbitPhase::parse(raw).ok_or_else(|| ORBIT_UNKNOWN_PHASE.to_string()),
    }
}

/// Parse one `cad_orbit` request into the typed delta.
///
/// The wire carries **no string form** for the angles: `{yaw, pitch}` arrive as
/// JSON numbers in radians and are carried verbatim (no clamp, no normalization to
/// a neighbouring angle). The only content rule is that both angles must be
/// **finite**; a NaN or an infinity is an explicit refusal with the stable
/// `orbit.angles_not_finite` code, because a non-finite delta would corrupt the
/// camera rather than orbit it. `phase` is the already-validated gesture boundary
/// (see [`parse_orbit_phase`]); an `End` frame may legitimately carry zero angles.
pub fn parse_orbit(yaw: f64, pitch: f64, phase: OrbitPhase) -> Result<OrbitDelta, String> {
    if !yaw.is_finite() || !pitch.is_finite() {
        return Err(ORBIT_ANGLES_NOT_FINITE.to_string());
    }
    Ok(OrbitDelta { yaw, pitch, phase })
}
