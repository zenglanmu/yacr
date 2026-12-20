//! The `HPASSOC` hatch-associativity switch (`1` default, persisted in the
//! host's `preference.json` root `hatchAssoc` leaf).
//!
//! `HPASSOC` is a registry-scoped setting: it is **not** a drawing value. The
//! session keeps a mirror of the host's persisted preference (seeded on startup
//! and after a document replacement); the HATCH creation paths read the mirror
//! to decide whether a newly created hatch records its boundary source
//! association, and `SETVAR`/`SYSVDLG` write back through the host's validated
//! preference path.
//!
//! Only `0` and `1` are accepted (one strict integer; no clamping and no
//! `ON`/`OFF` spelling). Setting `HPASSOC 0` stops **new** hatches from
//! recording an association; it never clears an association a hatch already
//! stores.

use super::SessionState;

/// The documented `HPASSOC` initial value (`1`: record the source association).
pub const DEFAULT_HATCH_ASSOC: bool = true;

impl SessionState {
    /// Whether newly created hatches record their boundary source association.
    pub fn hatch_assoc(&self) -> bool {
        self.hatch_assoc
    }

    /// Set the session mirror (host seeding, `SYSVDLG`/`SETVAR` and rollback).
    pub fn set_hatch_assoc(&mut self, enabled: bool) {
        self.hatch_assoc = enabled;
    }

    /// Parse the `HPASSOC` value grammar: one ASCII-digit integer in `0..=1`.
    ///
    /// Every other shape (`2`, `-1`, `1.0`, `ON`, empty, embedded spaces) is
    /// refused by returning `None`; nothing is clamped.
    pub fn parse_hatch_assoc(text: &str) -> Option<bool> {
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
