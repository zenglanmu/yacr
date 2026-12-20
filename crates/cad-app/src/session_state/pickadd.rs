//! The `PICKADD` session variable as its own `impl SessionState` block.
//!
//! Official definition (Help, `PICKADD (System Variable)`): Type **Integer**,
//! Saved in **User-settings**, Initial value **2**.
//!
//! | value | behaviour |
//! |---|---|
//! | `0` | PICKADD off: the most recently selected objects replace the selection set; Shift adds |
//! | `1` | PICKADD on: each object selected (individually or by windowing) is added to the selection set; Shift removes |
//! | `2` | PICKADD on, like `1`; the SELECT command keeps objects selected after it ends |
//! | `3` | PICKADD off, like `0`; a Shift selection that selects no objects keeps the previous selection set |
//!
//! # What this build really models
//!
//! The value and its click-selection semantics are real: an ordinary primary
//! click adds to the selection set for `1`/`2` and replaces it for `0`/`3`,
//! with Shift inverting the mode (adds for `0`/`3`, removes for `1`/`2`). The
//! value is **session state** (User-settings / registry-style — it is never
//! written into the drawing, never raises a revision and never records a
//! history entry), `SETVAR`/`SYSVDLG` read and write it, and the Properties
//! palette toggle writes the same token.
//!
//! **Scoped:** the PICKADD rule governs ordinary idle click selection only.
//! Window/box selection, `SELECTALL` and a command's "Select objects"
//! pre-selection phase keep their existing additive/replace rules (the existing
//! Shift add/remove semantics stay unchanged there). The `0` vs `3` difference
//! is the documented Shift-on-empty nuance; both are replace mode for click
//! selection here.
//!
//! Accepted domain: exactly `0 ..= 3`. Any other integer (or non-integer
//! spelling) is refused by name (`pickadd.invalid_value`) rather than clamped.

use super::*;

impl SessionState {
    /// The documented initial `PICKADD` value (`2`: add mode, keeps objects
    /// selected after the SELECT command).
    pub const DEFAULT_PICKADD: i16 = 2;
    /// The smallest accepted `PICKADD` value (`0`: replace mode).
    pub const PICKADD_MIN: i32 = 0;
    /// The largest accepted `PICKADD` value (`3`: replace mode).
    pub const PICKADD_MAX: i32 = 3;
    /// `PICKADD` `0`: replace mode; Shift adds.
    pub const PICKADD_REPLACE: i16 = 0;
    /// `PICKADD` `1`: add mode; Shift removes.
    pub const PICKADD_ADD: i16 = 1;
    /// `PICKADD` `2`: add mode; the SELECT command keeps objects selected.
    pub const PICKADD_ADD_KEEP: i16 = 2;
    /// `PICKADD` `3`: replace mode; Shift adds.
    pub const PICKADD_REPLACE_SHIFT_KEEPS: i16 = 3;

    /// The session `PICKADD` value, verbatim.
    pub fn pickadd(&self) -> i16 {
        self.pickadd
    }

    /// Parse one `PICKADD` value: one unsigned ASCII integer in `0..=3`.
    ///
    /// A sign, a fraction, an exponent, an extra word or an integer outside the
    /// closed domain is refused (`None`). Nothing is clamped.
    pub fn parse_pickadd(text: &str) -> Option<i16> {
        let trimmed = text.trim();
        if trimmed.is_empty() || !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        trimmed
            .parse::<i32>()
            .ok()
            .filter(|value| (Self::PICKADD_MIN..=Self::PICKADD_MAX).contains(value))
            .map(|value| value as i16)
    }

    /// Set the session `PICKADD` value (`SETVAR PICKADD <n>`).
    ///
    /// Session state only: no database write, no revision bump, no history entry
    /// and no persisted preference. Every value in `0..=3` is stored verbatim;
    /// anything else is refused explicitly, never clamped.
    pub fn set_pickadd(&mut self, value: i32) -> CadResult<()> {
        if !(Self::PICKADD_MIN..=Self::PICKADD_MAX).contains(&value) {
            return Err(CadError::InvalidInput(format!(
                "pickadd.invalid_value: PICKADD needs one integer in {}..={} (0 replace, 1 add, \
                 2 add and keep objects selected after SELECT, 3 replace), got {value}; nothing \
                 was written",
                Self::PICKADD_MIN,
                Self::PICKADD_MAX
            )));
        }
        self.pickadd = value as i16;
        Ok(())
    }

    /// Whether an ordinary click adds to the current selection set (`PICKADD`
    /// `1` or `2`). `0` and `3` are replace mode.
    pub fn pickadd_adds(&self) -> bool {
        matches!(self.pickadd, 1 | 2)
    }
}
