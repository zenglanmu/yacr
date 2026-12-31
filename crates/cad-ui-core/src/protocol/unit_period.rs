#![allow(unused_imports, unused_macros)]
use super::*;

/// Marker/offset wrap period: offsets are always kept in `[0, 1)`.
pub(crate) const UNIT_PERIOD: f32 = 1.0;
/// Marker movement per wheel notch, as a fraction of the surface width.
pub(crate) const WHEEL_STEP: f32 = 0.02;
/// Wire encoding of [`ProbeInput::button`]: the DOM `MouseEvent.button` numbers,
/// so a frontend forwards the event value unchanged.
///
/// * [`BUTTON_PRIMARY`] (`0`) — primary/left.
/// * [`BUTTON_MIDDLE`] (`1`) — middle/wheel.
/// * [`BUTTON_SECONDARY`] (`2`) — secondary/right.
///
/// Any other value (including the DOM's `-1` "no button changed") is **refused
/// explicitly** by the session's mapping; it is never silently treated as the
/// primary button. A caller with no button information omits the field, which
/// means primary.
pub const BUTTON_PRIMARY: i32 = 0;
/// See [`BUTTON_PRIMARY`]: middle/wheel button.
pub const BUTTON_MIDDLE: i32 = 1;
/// See [`BUTTON_PRIMARY`]: secondary/right button.
pub const BUTTON_SECONDARY: i32 = 2;
/// The stable refusal of a `pinch` input whose `phase` token is unknown.
///
/// Omitting `phase` keeps the legacy stateless pinch, which is **not** an
/// error. Only a present-but-unrecognized token is refused, before anything is
/// applied, so a frontend cannot believe a gesture boundary took effect when it
/// did not.
pub const PINCH_UNKNOWN_PHASE: &str =
    "pinch.unknown_phase: pinch phase must be begin, update or end";
/// The probe status returned by `probe_status`.
///
/// `backend`/`adapter` are `None` until the GPU probe has initialized.
/// `error` is present only while the probe is in an error state; it is never
/// cleared by faking a successful frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
pub struct ProbeStatus {
    /// Stable lowercase graphics backend (`"vulkan"`) once initialized.
    pub backend: Option<String>,
    /// Adapter/driver name (`"Quadro P620"`) once initialized.
    pub adapter: Option<String>,
    /// Last surface width in physical pixels (`0` while minimized/unmapped).
    pub width: u32,
    /// Last surface height in physical pixels (`0` while minimized/unmapped).
    pub height: u32,
    /// Number of frames actually presented.
    pub frames: u64,
    /// `true` once the probe has been stopped (destroy/exit) and released.
    pub stopped: bool,
    /// Current error, when the probe is not healthy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}
/// The kind of a frontend input event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputKind {
    /// Primary pointer pressed.
    PointerDown,
    /// Pointer moved (only moves the marker while the pointer is down).
    PointerMove,
    /// Pointer released; a terminal event.
    PointerUp,
    /// Pointer interaction cancelled; a terminal event.
    PointerCancel,
    /// Wheel/scroll delta.
    Wheel,
    /// Surface size / device-pixel-ratio update.
    Resize,
    /// Window lost focus; a terminal event.
    Blur,
    /// Pointer left the surface.
    ///
    /// A **transient** event, not a terminal one (see [`InputKind::is_terminal`]):
    /// it clears the cursor overlay for a surface the pointer is no longer over,
    /// but it ends no interaction — the pointer may re-enter and continue. The
    /// React host emits it only while no button is held (`pointerleave` with
    /// `active === null`), so it never arrives mid-drag; the session nonetheless
    /// leaves any in-flight press untouched (`session::plan_input`).
    PointerLeave,
    /// A DOM `dblclick` on the CAD surface: SketchUp's PressPull repeat.
    ///
    /// The first click of the pair already ran the ordinary selection, so this
    /// event carries only the position and re-applies the last PressPull distance
    /// to the now-selected face/body. It is not a terminal pointer event (the
    /// clicks themselves were `pointer_down`/`pointer_up`).
    PointerDouble,
    /// Two-finger pinch: midpoint pan plus incremental zoom.
    ///
    /// **Continuous**, like [`InputKind::Wheel`], but a frontend that knows the
    /// gesture's boundary brackets it with the optional
    /// [`ProbeInput::phase`] field: `begin` on the first committed sample,
    /// `update` on continuations, and a final `end` sample (`dx: 0`, `dy: 0`,
    /// `scale: 1`) when the contacts lift, cancel or blur — the host closes one
    /// navigation-history segment and never moves the camera on an `end` frame.
    /// Omitting `phase` is the legacy stateless pinch, which records no history
    /// step. A pinch session without a bracketed `end` still ends with
    /// `pointer_cancel` (the UI sends one once, when it drops to fewer than two
    /// contacts), and that cancel closes any open segment too.
    ///
    /// Fields (all in logical CSS pixels for `dx`/`dy`):
    /// * `x`,`y` — the midpoint of the two contacts (canvas-local), the zoom
    ///   anchor;
    /// * `dx`,`dy` — the midpoint movement since the **previous pinch event**;
    /// * `scale` — the **incremental** zoom multiplier since the previous event
    ///   (`1.0` = no zoom, `> 1.0` = zoom in).
    ///
    /// Coalescing rule (if a carrier ever merges two consecutive pinch events it
    /// must use this, and nothing may simply drop one): midpoint deltas **add**
    /// and scale multipliers **multiply** —
    /// `dx' = dx1 + dx2`, `dy' = dy1 + dy2`, `scale' = scale1 * scale2`. The
    /// product, never the sum: applying the merged event must zoom exactly as
    /// much as applying both in order (two `1.1` events are `1.21`, not `2.2`).
    Pinch,
    /// `Shift+Space`: step to the next overlapping candidate under the live
    /// cursor.
    ///
    /// Coordinate-free on purpose: the host resolves the candidate stack at the
    /// last cursor position it validated, so a stale or invented point can never
    /// travel on this event. While `SELECTIONCYCLING` is off (or no stack was
    /// found) the host answers with a named status sentence, never a fabricated
    /// selection.
    CycleSelection,
}
/// The physical device a pointer event came from.
///
/// Wire spellings are `mouse`, `touch` and `pen` ([`Self::as_str`]). The field is
/// optional on [`ProbeInput`]; an absent `device` means [`Self::Mouse`], so every
/// pre-existing frontend keeps mouse semantics byte-for-byte. `pen` behaves like
/// `mouse` everywhere in the host (the contract's default rule).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProbeDevice {
    /// Mouse (or trackpad/trackpoint): the default when `device` is omitted.
    #[default]
    Mouse,
    /// Direct touch (finger): one-finger drag pans, a tap selects.
    Touch,
    /// Stylus/pen: mouse semantics.
    Pen,
}
impl ProbeDevice {
    /// Stable lowercase name, matching the wire value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mouse => "mouse",
            Self::Touch => "touch",
            Self::Pen => "pen",
        }
    }
}
impl InputKind {
    /// Whether this event ends an interaction.
    ///
    /// A **terminal** kind closes the input marker/sequence (`pointer_up`,
    /// `pointer_cancel`, `blur`). `pointer_leave` is deliberately **not**
    /// terminal: leaving the surface is transient and ends nothing, so the
    /// marker/sequence policy stays open across it. `pinch` is continuous and is
    /// not terminal either: a bracketed pinch's `phase: "end"` closes its
    /// navigation-history segment but not the press/sequence policy, and a pinch
    /// session ends with `pointer_cancel`, never with a pinch event of its own.
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::PointerUp | Self::PointerCancel | Self::Blur)
    }

    /// Stable lowercase name, matching the wire value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PointerDown => "pointer_down",
            Self::PointerMove => "pointer_move",
            Self::PointerUp => "pointer_up",
            Self::PointerCancel => "pointer_cancel",
            Self::Wheel => "wheel",
            Self::Resize => "resize",
            Self::Blur => "blur",
            Self::PointerLeave => "pointer_leave",
            Self::PointerDouble => "pointer_double",
            Self::Pinch => "pinch",
            Self::CycleSelection => "cycle_selection",
        }
    }
}
/// A frontend input event.
///
/// Every geometric field is optional; only the fields relevant to `kind` are
/// consumed. All present values must be finite.
#[derive(Debug, Clone, Deserialize)]
pub struct ProbeInput {
    /// Monotonic per-interaction sequence number; must strictly increase.
    pub sequence: u64,
    /// The event kind.
    pub kind: InputKind,
    /// Pointer X, in CSS/device pixels depending on the caller's convention.
    #[serde(default)]
    pub x: Option<f32>,
    /// Pointer Y. Carried for completeness; the probe marker is 1D horizontally.
    #[serde(default)]
    pub y: Option<f32>,
    /// Wheel delta X. Carried but not consumed (the marker is horizontal via `dy`).
    #[serde(default)]
    pub dx: Option<f32>,
    /// Wheel delta Y, used to advance the marker.
    #[serde(default)]
    pub dy: Option<f32>,
    /// Pinch scale: the **incremental** zoom multiplier since the previous pinch
    /// event (`1.0` = no zoom, `> 1.0` = zoom in). Consumed by
    /// [`InputKind::Pinch`] only; an absent value means `1.0` (no zoom).
    ///
    /// A present value must be finite and strictly positive; `0`, a negative
    /// value and a non-finite value are refused explicitly (never treated as
    /// "no zoom"), so a malformed pinch can never invert or destroy the view.
    #[serde(default)]
    pub scale: Option<f32>,
    /// Surface width, used to normalize `x` into a marker offset.
    #[serde(default)]
    pub width: Option<f32>,
    /// Surface height, carried for `resize`.
    #[serde(default)]
    pub height: Option<f32>,
    /// Device pixel ratio, carried for `resize`.
    #[serde(default)]
    pub dpr: Option<f32>,
    /// The pressed button of a pointer event, in the DOM `MouseEvent.button`
    /// numbers ([`BUTTON_PRIMARY`] `0` / [`BUTTON_MIDDLE`] `1` /
    /// [`BUTTON_SECONDARY`] `2`).
    ///
    /// The field is optional: an omitted `button` (or an explicit `null`) means
    /// the primary button, so a frontend that does not report buttons keeps its
    /// existing primary-button behavior. The session **prefers the button the
    /// press went down with** for `pointer_move`/`pointer_up`, so a caller may
    /// omit the field on a move.
    ///
    /// A value outside the three defined numbers — including the DOM's `-1`
    /// ("no button changed") — is refused with a stable reason by the session's
    /// mapping; it is never silently treated as primary.
    #[serde(default)]
    pub button: Option<i32>,
    /// Whether Shift was held on a pointer event (ADR 0014 B.4).
    ///
    /// Optional like [`ProbeInput::button`]: an omitted `shift` (or an explicit
    /// `null`) means "not held", so a frontend that does not report modifiers
    /// keeps its existing `Replace` behaviour. The React host sends it on
    /// `pointer_down`/`pointer_up` only; a move does not re-report a modifier
    /// change.
    ///
    /// A value of any other JSON type (for example the string `"true"` or the
    /// number `1`) is **refused** by the decoder, never coerced to `false` or
    /// `true`. `shift` is the only modifier on the wire this round; there is no
    /// general modifier bundle.
    #[serde(default)]
    pub shift: Option<bool>,
    /// Whether Ctrl was held on a pointer event (PressPull face copy).
    ///
    /// Optional and additive, exactly like [`ProbeInput::shift`]: an omitted
    /// value means "not held". The React host sends it on `pointer_down` so the
    /// face pick can mark the capture as a copy; it is never guessed.
    #[serde(default)]
    pub control: Option<bool>,
    /// The physical device of a pointer event (see [`ProbeDevice`]).
    ///
    /// Optional and additive: an omitted `device` (or an explicit `null`) means
    /// [`ProbeDevice::Mouse`], so an old frontend/host keeps its exact mouse
    /// behaviour. The wire values are `"mouse"`, `"touch"` and `"pen"`; any other
    /// string is **refused by the decoder** (an unknown enum variant), never
    /// silently mapped to a device.
    ///
    /// The value travels on every pointer phase (`pointer_down|pointer_move|
    /// pointer_up|pointer_cancel`); the host records it at press time and uses
    /// the recorded kind for the gesture, so a move that omits it cannot change
    /// the device mid-gesture. Other kinds ignore it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<ProbeDevice>,
    /// Optional gesture boundary of a [`InputKind::Pinch`] input.
    ///
    /// The only accepted tokens are the lowercase `begin`, `update` and `end`;
    /// any other string is refused with [`PINCH_UNKNOWN_PHASE`], never treated
    /// as `update`. Omitted (or `null`) means the legacy stateless pinch sample,
    /// so an old frontend and the native toolkit pinch intake keep their exact
    /// behaviour (the camera moves and no view-history step is recorded).
    /// Every other input kind ignores this field.
    #[serde(default)]
    pub phase: Option<String>,
}
/// The acknowledgement for `probe_input`.
///
/// `accepted = false` always carries a `reason`; a rejection is never an empty
/// success.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProbeInputAck {
    /// Whether the input was accepted.
    pub accepted: bool,
    /// Echo of the input sequence number.
    pub sequence: u64,
    /// The marker offset after applying the input, in `[0, 1)`.
    pub marker_offset: f32,
    /// Whether this input was a terminal event.
    pub terminal: bool,
    /// Stable rejection reason, present only when `accepted = false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}
/// Tracks probe input: sequence ordering, the marker offset and interaction
/// state. Pure and GPU-free, so it is fully unit-testable.
#[derive(Debug, Clone)]
pub struct InputTracker {
    pub(crate) last_sequence: Option<u64>,
    pub(crate) active: bool,
    pub(crate) marker_offset: f32,
    pub(crate) dirty: bool,
    pub(crate) surface: Option<(f32, f32)>,
    pub(crate) dpr: f32,
    /// The most recent accepted `resize` rect (CAD viewport, logical px) for the
    /// host's layout tracker.
    pub(crate) rect: Option<crate::layout::CadMetrics>,
}
impl Default for InputTracker {
    fn default() -> Self {
        Self {
            last_sequence: None,
            active: false,
            marker_offset: 0.0,
            dirty: false,
            surface: None,
            dpr: 1.0,
            rect: None,
        }
    }
}
