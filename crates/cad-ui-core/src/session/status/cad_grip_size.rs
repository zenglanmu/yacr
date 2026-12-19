//! The additive `cad_status.gripSize` block (the effective `GRIPSIZE`).
//!
//! Split out of `session/status/cad_status.rs` for the code-size gate, exactly
//! like the other per-block status types.
//!
//! `GRIPSIZE` (`view.grip.size`) is one persisted preference with two consumers:
//! the handle marker the renderer draws and the press region a drag arms
//! through. Both derive their world size from this value with the **one**
//! function (`cad_app::grips::grip_half_extent_world`), so publishing it here is
//! the chrome's read of the same number, never a second size rule. The block is
//! optional on the wire: a carrier without a settings surface omits it.

use serde::Serialize;

/// The effective grip square size (`cad_status.gripSize`, additive block).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadGripSize {
    /// `view.grip.size` in **logical pixels** (`1..=255`, initial `5`): the side
    /// of the square a handle is drawn with and a press can grab.
    pub size_dip: u32,
}
