//! The `DIMASSOC` dimension-associativity switch (`2` default, registry-scoped,
//! persisted in the host's `preference.json` root `dimAssoc` leaf).
//!
//! `DIMASSOC` is a registry-scoped setting: it is **not** a drawing value. The
//! session keeps a mirror of the host's persisted preference (seeded on startup
//! and after a document replacement); the bounded creation paths of radial,
//! diameter, arc-length and jogged large-radius dimensions read the mirror to
//! decide whether a newly created dimension records its CIRCLE/ARC source, and
//! `SETVAR`/`SYSVDLG` write back through the host's validated preference path.
//!
//! Only the three documented integers are accepted (no clamping and no
//! `ON`/`OFF` spelling):
//!
//! * `2` (default) — an entity-picked radial/diameter/arc-length/jogged
//!   dimension records the bounded source association (R58 behaviour);
//! * `1` — creation records **no** association. AutoCAD's point-level
//!   association of dimension definition points is not modelled here;
//! * `0` — creation records **no** association. AutoCAD's "explode dimensions
//!   into separate entities" behaviour is not implemented in this build: the
//!   dimension is still created as a single non-associative entity, and the
//!   creation path reports the named `dimassoc.unsupported` diagnostic.
//!
//! Setting `DIMASSOC` never clears an association an existing dimension already
//! stores, and an explicit `DIMREASSOCIATE` still attaches one at every value.

use cad_domain::{CadError, CadResult};

use super::SessionState;

/// The documented `DIMASSOC` initial value (`2`: create associative dimensions).
pub const DEFAULT_DIM_ASSOC: u8 = 2;
/// The only value at which creation records the bounded source association.
pub const DIM_ASSOC_ADD_ASSOCIATIVE: u8 = 2;
/// The highest accepted `DIMASSOC` value.
pub const DIM_ASSOC_MAX: u8 = 2;

impl SessionState {
    /// The current `DIMASSOC` value (`0`/`1`/`2`; default `2`).
    pub fn dim_assoc(&self) -> u8 {
        self.dim_assoc
    }

    /// Set the session mirror; a value above `2` is refused, never clamped.
    pub fn set_dim_assoc(&mut self, value: u8) -> CadResult<()> {
        if value > DIM_ASSOC_MAX {
            return Err(CadError::InvalidInput(format!(
                "dimassoc.invalid_value: DIMASSOC needs 0, 1 or 2, got {value}"
            )));
        }
        self.dim_assoc = value;
        Ok(())
    }

    /// Whether a newly created entity-picked dimension records its bounded
    /// source association (`DIMASSOC = 2`).
    pub fn dim_assoc_creation_associates(&self) -> bool {
        self.dim_assoc == DIM_ASSOC_ADD_ASSOCIATIVE
    }

    /// Parse the `DIMASSOC` value grammar: one ASCII-digit integer in `0..=2`.
    ///
    /// Every other shape (`3`, `-1`, `1.0`, `ON`, empty, embedded spaces) is
    /// refused by returning `None`; nothing is clamped.
    pub fn parse_dim_assoc(text: &str) -> Option<u8> {
        let trimmed = text.trim();
        if trimmed.is_empty() || !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        trimmed
            .parse::<u32>()
            .ok()
            .filter(|value| *value <= u32::from(DIM_ASSOC_MAX))
            .map(|value| value as u8)
    }
}
