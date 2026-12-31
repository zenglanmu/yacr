//! The `HPGAPTOL` hatch gap tolerance (`0.0` default, registry-scoped, persisted
//! in the host's `preference.json` root `hpgapTol` leaf).
//!
//! `HPGAPTOL` is a registry-scoped setting: it is **not** a drawing value. The
//! session keeps a mirror of the host's persisted preference (seeded on startup
//! and after a document replacement); the HATCH creation paths read the mirror
//! to bridge open `LINE`/`ARC` boundary chains whose free endpoints are within
//! the tolerance, and `SETVAR`/`SYSVDLG` write back through the host's validated
//! preference path.
//!
//! The value grammar is the narrow plain-decimal shape this build uses for the
//! real session tokens (`SNAPUNIT`/`LTSCALE`/`PDSIZE`), widened to allow zero:
//! `digits[.digits]` with no sign, no exponent, no bare `.`/`5.` and no embedded
//! whitespace. Every other shape (`-0.5`, `+0.5`, `.5`, `5.`, `1e-3`, `ON`,
//! empty) is refused; nothing is clamped. A stored value is always finite and
//! `>= 0.0`; negative zero is normalised to `0.0`.
//!
//! Rendering is the shortest round-trip decimal with no meaningless trailing
//! zeros: `0.0` prints `0`, `0.5` prints `0.5`, `10.0` prints `10`.
//!
//! `0.0` (the documented initial value) bridges nothing, so the creation paths
//! keep the exact pre-`HPGAPTOL` behaviour. A positive value only affects both
//! **new** hatches (selection and pick-points/HATCHPOINT creation); it never
//! modifies the source entities and never touches an already created hatch.

use cad_domain::{CadError, CadResult};

use super::SessionState;

/// The documented `HPGAPTOL` initial value (`0.0`: no gap is bridged).
pub const DEFAULT_HPGAPTOL: f64 = 0.0;

impl SessionState {
    /// The current `HPGAPTOL` value (default `0.0`; never negative or non-finite).
    pub fn hpgap_tol(&self) -> f64 {
        self.hpgap_tol
    }

    /// Set the session mirror; a negative or non-finite value is refused, never
    /// clamped. `-0.0` is normalised to `0.0` so the rendered value is `0`.
    pub fn set_hpgap_tol(&mut self, value: f64) -> CadResult<()> {
        if !value.is_finite() || value < 0.0 {
            return Err(CadError::InvalidInput(format!(
                "hpgaptol.invalid_value: HPGAPTOL needs one non-negative finite decimal, got \
                 {value}"
            )));
        }
        self.hpgap_tol = if value == 0.0 { 0.0 } else { value };
        Ok(())
    }

    /// Parse the `HPGAPTOL` value grammar: one plain non-negative finite decimal
    /// (`digits[.digits]`).
    ///
    /// Signs, exponents, a bare `.`/`5.` and embedded spaces are refused by
    /// returning `None`; nothing is clamped or rounded.
    pub fn parse_hpgap_tol(text: &str) -> Option<f64> {
        let trimmed = text.trim();
        if trimmed.is_empty() || trimmed.starts_with(['+', '-']) {
            return None;
        }
        let (whole, fraction) = match trimmed.split_once('.') {
            Some((whole, fraction)) => (whole, Some(fraction)),
            None => (trimmed, None),
        };
        let digits_only = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
        if !digits_only(whole) {
            return None;
        }
        if let Some(fraction) = fraction {
            if !digits_only(fraction) {
                return None;
            }
        }
        let value: f64 = trimmed.parse().ok()?;
        (value.is_finite() && value >= 0.0).then_some(if value == 0.0 { 0.0 } else { value })
    }

    /// Render a tolerance the way `SETVAR`/`SYSVDLG` report it: shortest
    /// round-trip decimal with no meaningless trailing zeros (`0`, `0.5`, `10`).
    pub fn format_hpgap_tol(value: f64) -> String {
        let normalized = if value == 0.0 { 0.0 } else { value };
        normalized.to_string()
    }
}
