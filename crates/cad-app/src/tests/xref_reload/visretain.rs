//! `VISRETAIN` reload contracts.
//!
//! Reload keeps an existing xref-dependent layer row's host overrides when
//! `VISRETAIN` is 1 and replaces that same row's attributes and visibility
//! from the referenced drawing when it is 0, preserving the host `LayerId` so
//! host entities and viewport layer overrides keep referencing it. A non-xref
//! host layer with the target name still refuses the reload instead of being
//! overwritten. Old xref-dependent layers that the source no longer defines
//! are reported: rows still referenced by host content are retained,
//! unreferenced rows are removed.

use super::*;
use cad_db::{BlockDefinition, LayerColor};
include!("reload_visretain.rs");
include!("reload_visretain_mode.rs");
