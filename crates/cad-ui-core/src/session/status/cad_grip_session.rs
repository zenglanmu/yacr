//! The additive `cad_status.gripSession` block (a hot grip and its mode).
//!
//! Split out of `session/status/cad_status.rs` for the code-size gate, exactly
//! like `cad_grip_size.rs`.
//!
//! The block is the **projection** of the host's live grip session
//! (`cad_app::grips::GripSession`, held by `cad_host::HostCore`): which mode the
//! hot grip is in, whether `Copy` is on, the resolved base point and how many
//! handles are hot. It is not a second session: the host owns the state, one
//! `Esc` ends it, and the chrome only reads.
//!
//! Two keys deserve their own sentence:
//!
//! * `availableModes` is the **capability** answer
//!   (`cad_app::grips::grip_mode_is_wired`): the modes whose commit this build
//!   really implements. It travels beside `mode` so a menu can disable the modes
//!   that would only report `grip.mode_pending` — the chrome never guesses which
//!   ones are real, and a mode that is listed as unavailable must not be offered
//!   as if it worked.
//! * `base` is `null` while the base point is still the hot handle itself. A
//!   resolved point is only reported once the user picked one, so "no base point
//!   chosen" is never confused with "the base point is the handle" (whose
//!   coordinates the chrome does not need to re-derive).
//!
//! The block is optional on the wire: a carrier without a grip path (the
//! read-only Web viewer) and every idle moment omit it entirely.

use serde::Serialize;

/// One hot grip session (`cad_status.gripSession`, additive block).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadGripSession {
    /// The active mode token: `stretch` | `move` | `rotate` | `scale` | `mirror`.
    ///
    /// These are the stable names behind `cad_app::grips::GripMode::key`
    /// (`grip.mode.<token>` is the catalog key), never localized text.
    pub mode: String,
    /// The modes this build can actually commit, in cycle order. All five are
    /// wired today (`stretch`, `move`, `rotate`, `scale`, `mirror`); the list is
    /// still derived from `grip_mode_is_wired`, so a host that leaves a mode
    /// unwired reports the reduced list instead of advertising a refusal.
    pub available_modes: Vec<String>,
    /// Whether the `Copy` option is on (an option **inside** the mode, never a
    /// mode of its own).
    pub copy: bool,
    /// The picked base point, or `null` while the base point is the hot handle.
    pub base: Option<[f64; 3]>,
    /// Whether the `Base point` option is waiting for a point pick (the next
    /// primary click in the drawing supplies it). Pure session state: no command
    /// and no transaction.
    pub base_picking: bool,
    /// How many handles are hot (one after a plain click; more after the host's
    /// `Shift`-click toggles add handles). Always `>= 1` while the block exists.
    pub hot_count: u32,
}
