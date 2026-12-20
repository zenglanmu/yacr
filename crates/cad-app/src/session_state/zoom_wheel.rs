//! The `ZOOMWHEEL` mouse-wheel zoom direction (`0` default, persisted in the
//! host's `preference.json` root `zoomWheel` leaf).
//!
//! `ZOOMWHEEL` is a registry-scoped setting: it is **not** a drawing value. The
//! session keeps a mirror of the host's persisted preference (seeded on startup
//! and after a document replacement); the host's wheel handler reads it to
//! decide the zoom direction, and `SETVAR`/`SYSVDLG` write back through the
//! host's validated preference path.
//!
//! The documented semantics: `0` (default) zooms in when the wheel rolls
//! forward and zooms out when it rolls backward; `1` reverses that direction.
//! Only `0` and `1` are accepted (one strict integer; no clamping and no
//! `ON`/`OFF` spelling).

use super::SessionState;

/// The documented `ZOOMWHEEL` initial value (`0`: forward zooms in).
pub const DEFAULT_ZOOM_WHEEL_REVERSED: bool = false;

impl SessionState {
    /// Whether the mouse-wheel zoom direction is reversed (`ZOOMWHEEL` = `1`).
    pub fn zoom_wheel_reversed(&self) -> bool {
        self.zoom_wheel_reversed
    }

    /// Set the session mirror (host seeding, `SYSVDLG`/`SETVAR` and rollback).
    pub fn set_zoom_wheel_reversed(&mut self, reversed: bool) {
        self.zoom_wheel_reversed = reversed;
    }

    /// Parse the `ZOOMWHEEL` value grammar: one ASCII-digit integer in `0..=1`.
    ///
    /// Returns `true` for `1` (reversed direction) and `false` for `0`. Every
    /// other shape (`2`, `-1`, `1.0`, `ON`, empty, embedded spaces) is refused
    /// by returning `None`; nothing is clamped.
    pub fn parse_zoom_wheel(text: &str) -> Option<bool> {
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
