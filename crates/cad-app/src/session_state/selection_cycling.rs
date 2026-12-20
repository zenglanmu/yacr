//! The `SELECTIONCYCLING` session variable as its own `impl SessionState` block.
//!
//! Official definition (AutoCAD 2024/2027 Help, `SELECTIONCYCLING (System
//! Variable)`): Type **Integer**, Saved in **Registry**, Initial value **0**.
//!
//! | value | behaviour |
//! |---|---|
//! | `0` | the display options are turned off |
//! | `1` | a badge displays when hovering over objects that overlap |
//! | `2` | the badge displays **and** the Selection dialog box displays when one of the overlapping objects is selected (Windows only in the reference product) |
//! | negative | selection cycling is turned **off**, but the setting is stored |
//!
//! `Ctrl+W` toggles the current setting on and off. The documented negative-value
//! rule is what makes that toggle lossless: `1 -> -1 -> 1` (and `2 -> -2 -> 2`)
//! returns to the stored level instead of collapsing to a single "on" value.
//!
//! # What this build really models
//!
//! The **value** and its off/remembered semantics are real: the value is session
//! state (registry-style — it is never written into the drawing, never raises a
//! revision and never records a history entry), `SETVAR` reads and writes it,
//! and the interactive toggle and the status-bar chip write the very same token.
//! The overlapping-object query behind the badge is the real multi-candidate pick
//! ([`crate::picking::pick_candidates_at_screen`]); the candidate count the chrome
//! shows comes from it and is never fabricated.
//!
//! The host stores and reports `2` verbatim like any other value. The desktop
//! chrome projects the real overlapping candidate rows into a floating
//! candidate dialog for `2` (and a fixed-position candidate list box for `1`),
//! built from `cad_status.selectionCycling.candidateRows`; the reference
//! product's Windows-only dialog box is not reimplemented natively here.
//!
//! Accepted domain: exactly `-2 ..= 2`. AutoCAD documents the four meaningful
//! integers; any other integer is refused by name (`selectioncycling.invalid_value`)
//! rather than clamped, because the negative value's meaning **is** the remembered
//! positive level and an out-of-domain negative could not name one.

use super::*;

impl SessionState {
    /// The documented initial `SELECTIONCYCLING` value (`0`: display options off).
    pub const DEFAULT_SELECTION_CYCLING: i16 = 0;
    /// The smallest accepted `SELECTIONCYCLING` value (`-2`: off, remembers `2`).
    pub const SELECTION_CYCLING_MIN: i32 = -2;
    /// The largest accepted `SELECTIONCYCLING` value (`2`: badge + dialog).
    pub const SELECTION_CYCLING_MAX: i32 = 2;
    /// `SELECTIONCYCLING` `0`: the display options are turned off.
    pub const SELECTION_CYCLING_OFF: i16 = 0;
    /// `SELECTIONCYCLING` `1`: a badge displays when hovering over overlapping
    /// objects.
    pub const SELECTION_CYCLING_BADGE: i16 = 1;
    /// `SELECTIONCYCLING` `2`: the badge plus the candidate dialog. The host
    /// stores the value verbatim; the desktop chrome opens its floating
    /// candidate dialog from the real `candidateRows` (see the module docs).
    pub const SELECTION_CYCLING_BADGE_AND_DIALOG: i16 = 2;

    /// The session `SELECTIONCYCLING` value, verbatim.
    ///
    /// A negative value is the documented "off, but the setting is stored" state;
    /// it is never normalised, so `SETVAR SELECTIONCYCLING` reads back exactly what
    /// Ctrl+W stored.
    pub fn selection_cycling(&self) -> i16 {
        self.selection_cycling
    }

    /// Parse one `SELECTIONCYCLING` value: one ASCII integer in `-2..=2`.
    ///
    /// The optional leading `-` is the only sign accepted; a `+`, a fraction, an
    /// exponent, an extra word or an integer outside the closed domain is refused
    /// (`None`). Nothing is clamped.
    pub fn parse_selection_cycling(text: &str) -> Option<i16> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return None;
        }
        let digits = trimmed.strip_prefix('-').unwrap_or(trimmed);
        if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        trimmed
            .parse::<i32>()
            .ok()
            .filter(|value| {
                (Self::SELECTION_CYCLING_MIN..=Self::SELECTION_CYCLING_MAX).contains(value)
            })
            .map(|value| value as i16)
    }

    /// Set the session `SELECTIONCYCLING` value (`SETVAR SELECTIONCYCLING <n>`).
    ///
    /// Session state only: no database write, no revision bump, no history entry
    /// and no persisted preference. Every value in `-2..=2` is stored verbatim
    /// (including the negative "off but stored" values); anything else is refused
    /// explicitly, never clamped.
    pub fn set_selection_cycling(&mut self, value: i32) -> CadResult<()> {
        if !(Self::SELECTION_CYCLING_MIN..=Self::SELECTION_CYCLING_MAX).contains(&value) {
            return Err(CadError::InvalidInput(format!(
                "selectioncycling.invalid_value: SELECTIONCYCLING needs one integer in {}..={} \
                 (0 off, 1 badge + candidate list box, 2 opens the candidate dialog instead of \
                 the list box, negative = off but the setting is stored), got {value}; nothing \
                 was written",
                Self::SELECTION_CYCLING_MIN,
                Self::SELECTION_CYCLING_MAX
            )));
        }
        self.selection_cycling = value as i16;
        Ok(())
    }

    /// Whether selection cycling's display options are on (`SELECTIONCYCLING > 0`).
    ///
    /// `0` and the remembered-off negative values are both off; only a positive
    /// value means a badge/candidate query may run.
    pub fn selection_cycling_enabled(&self) -> bool {
        self.selection_cycling > 0
    }
}
