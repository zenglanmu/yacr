//! The stored-field grammars of `DIMSTYLE MODIFY` and `MLEADERSTYLE MODIFY`.
//!
//! Every field here exists on the domain row the table stores
//! ([`cad_db::DimStyle`] / [`cad_db::MLeaderStyle`]); a name outside these lists
//! is refused by name instead of being ignored, and a value outside its grammar
//! is refused before any write. Nothing is clamped or defaulted: `DIMTXT 0`
//! fails, it does not become `2.5`.
//!
//! Field names are accepted in the two spellings the repository already uses:
//! the AutoCAD variable (`DIMTXT`) and the stored field (`text_height`), both
//! ASCII case-insensitive.

use cad_db::{DimStyle, MLeaderStyle};
use cad_domain::{MLeaderColor, MLeaderPathType, MLeaderTextAngle};
include!("dim_style.rs");
include!("apply_mleader.rs");
