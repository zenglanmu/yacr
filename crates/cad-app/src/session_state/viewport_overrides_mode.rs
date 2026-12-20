//! The `VPLAYEROVERRIDESMODE` switch (`1` default, persisted in the host's
//! `preference.json` root `vplayerOverridesMode` leaf) and the live
//! `VPLAYEROVERRIDES` read-only query.
//!
//! `VPLAYEROVERRIDESMODE` is a registry-scoped setting: it is **not** a drawing
//! value. The session keeps a mirror of the host's persisted preference (seeded
//! on startup and after a document replacement); the display scene build reads
//! the mirror and the plot paths read the same effective preference. `SETVAR`/
//! `SYSVDLG` write back through the host's validated preference path.
//!
//! `1` (default) applies each paper viewport's stored `layer_overrides` freeze
//! state to display and plot; `0` ignores the stored overrides for display and
//! plot **without deleting them or preventing `VPLAYER`/`LAYVPI` from storing
//! them**.
//!
//! `VPLAYEROVERRIDES` is read-only and reports whether the current paper
//! layout's current viewport has any layer override. Model space, a layout with
//! no viewport, or a stale out-of-range marker reports `0`.

use super::SessionState;
use cad_db::DrawingDatabase;
use cad_domain::SpaceId;

/// The documented `VPLAYEROVERRIDESMODE` initial value (`1`: apply overrides).
pub const DEFAULT_VPLAYER_OVERRIDES_MODE: bool = true;

impl SessionState {
    /// Whether paper viewport layer overrides apply to display and plot.
    pub fn vplayer_overrides_mode(&self) -> bool {
        self.vplayer_overrides_mode
    }

    /// Set the session mirror (host seeding, `SYSVDLG`/`SETVAR` and rollback).
    pub fn set_vplayer_overrides_mode(&mut self, enabled: bool) {
        self.vplayer_overrides_mode = enabled;
    }

    /// Parse the `VPLAYEROVERRIDESMODE` value grammar: one ASCII-digit integer
    /// in `0..=1`. Every other shape (`2`, `-1`, `1.0`, `ON`, empty, embedded
    /// spaces) is refused by returning `None`; nothing is clamped.
    pub fn parse_vplayer_overrides_mode(text: &str) -> Option<bool> {
        let trimmed = text.trim();
        if trimmed.is_empty() || !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        trimmed
            .parse::<u32>()
            .ok()
            .filter(|value| *value <= 1)
            .map(|value| value == 1)
    }
}

/// The read-only `VPLAYEROVERRIDES` value: whether the current paper layout's
/// current viewport stores at least one layer override.
///
/// The current viewport is the `VPMAX`-maximized viewport of that layout when
/// one is set, otherwise the session `CVPORT` marker (default index `0`). Model
/// space, a missing layout, a layout with no viewport and a stale out-of-range
/// marker all answer `false` (`0`), never a fabricated viewport.
pub fn current_viewport_has_layer_overrides(
    drawing: &DrawingDatabase,
    session: &SessionState,
) -> bool {
    let SpaceId::Paper(layout) = &session.active_space else {
        return false;
    };
    let layout = *layout;
    let Some(row) = drawing.layout(layout) else {
        return false;
    };
    if row.viewports.is_empty() {
        return false;
    }
    let index = session
        .maximized_viewport()
        .filter(|target| target.layout == layout)
        .map(|target| target.index)
        .unwrap_or_else(|| session.viewport_marker(layout));
    row.viewports
        .get(index)
        .is_some_and(|viewport| viewport.layer_overrides.values().any(|frozen| *frozen))
}
