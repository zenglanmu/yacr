//! The drawing-global maximum number of active layout viewports (`$MAXACTVP`).
//!
//! `$MAXACTVP` is **Saved in Drawing** (`document.json` → `variables.maxactvp`)
//! with initial value 64. The reference page for this build documents the
//! initial value 64 without an upper bound; the later reference page states a
//! maximum of 256, so this build accepts the documented range `1..=256` and
//! refuses anything outside it by name instead of clamping.
//!
//! The value is a **display** limit: at most that many on viewports in one
//! layout show model content. Plotting is explicitly not limited by
//! `$MAXACTVP` (see `cad-representation`'s plot builder), and an off viewport
//! does not consume the budget.
//!
//! Contract (mirrors `$LTSCALE`): one revision bump per real change, a no-op for
//! the already stored value, an empty-object header-only [`ChangeSet`], and no
//! undo step (`cad-history` has no header-variable patch kind).

use cad_domain::*;

use super::DrawingDatabase;
use crate::change::ChangeSet;
use crate::scope::ChangeScope;

/// Initial `$MAXACTVP` value (`64`).
pub const DEFAULT_MAX_ACT_VIEWPORTS: u16 = 64;
/// Smallest accepted `$MAXACTVP` value.
pub const MIN_MAX_ACT_VIEWPORTS: u16 = 1;
/// Largest accepted `$MAXACTVP` value.
pub const MAX_MAX_ACT_VIEWPORTS: u16 = 256;

impl DrawingDatabase {
    /// The stored drawing-global `$MAXACTVP` value.
    pub fn max_act_viewports(&self) -> u16 {
        self.max_act_viewports
    }

    /// Store the drawing-global `$MAXACTVP` value.
    ///
    /// `value` must be in `1..=256`; anything else is refused before anything is
    /// touched. Writing the already stored value does not bump the revision.
    pub fn set_max_act_viewports(
        &mut self,
        value: u16,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        if !(MIN_MAX_ACT_VIEWPORTS..=MAX_MAX_ACT_VIEWPORTS).contains(&value) {
            return Err(CadError::InvalidInput(format!(
                "maxactvp.out_of_range: MAXACTVP must be an integer in \
                 {MIN_MAX_ACT_VIEWPORTS}..={MAX_MAX_ACT_VIEWPORTS}, got {value}; nothing was \
                 written"
            )));
        }
        let before = self.revision;
        if self.max_act_viewports == value {
            return Ok(ChangeSet {
                database: self.id,
                before,
                after: before,
                transaction,
                reason: reason.to_string(),
                changes: Vec::new(),
                scope: ChangeScope::default(),
            });
        }
        self.max_act_viewports = value;
        self.invalidate_bounds_cache();
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.header();
        Ok(ChangeSet {
            database: self.id,
            before,
            after,
            transaction,
            reason: reason.to_string(),
            changes: Vec::new(),
            scope,
        })
    }
}

impl crate::DrawingDatabaseBuilder {
    /// Seed the drawing header's `$MAXACTVP` value on import.
    ///
    /// The same `1..=256` rule applies; a source value outside it is refused
    /// by name here, and the importer reports it instead of inventing 64.
    pub fn set_max_act_viewports(&mut self, value: u16) -> CadResult<()> {
        if !(MIN_MAX_ACT_VIEWPORTS..=MAX_MAX_ACT_VIEWPORTS).contains(&value) {
            return Err(CadError::InvalidInput(format!(
                "maxactvp.out_of_range: MAXACTVP must be an integer in \
                 {MIN_MAX_ACT_VIEWPORTS}..={MAX_MAX_ACT_VIEWPORTS}, got {value}"
            )));
        }
        self.database.max_act_viewports = value;
        Ok(())
    }
}
