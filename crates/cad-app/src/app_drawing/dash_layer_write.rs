//! The typed `-LAYER <option> …` write forms: AutoCAD's command-line layer
//! editor (`-LAYER`, not the `LAYER` dialog).
//!
//! One option per typed line, all through the same validated layer-table path
//! (`cad-db`'s `create_layer` / `rename_layer` / `delete_layer` /
//! `set_layer_attributes`) the panel commands use. The contracts:
//!
//! * **atomic per line**: every name is resolved and every value is parsed
//!   against the authoritative drawing before the *candidate* database clone is
//!   published, so a refusal at any point leaves the drawing, its revision, the
//!   session and the history exactly as they were — the whole line is refused,
//!   never a partially applied prefix;
//! * **one undo step per real line**: every `LayerPatch` the line produced is
//!   published through one [`Application::publish_layer_record`] with one
//!   transaction id, so undo/redo replays the whole line in one revision. Each
//!   row's validated database setter raises the revision itself (the `cad-db`
//!   rule), so a multi-row line's reported change set spans those bumps — the
//!   same documented limitation [`Application::write_layer_flags`] has;
//! * a line that changes nothing records no patch, publishes nothing (the
//!   database's own no-op rule already keeps the revision still) and reports
//!   `layer.unchanged`;
//! * `MAKE` / `SET` apply the existing active-layer admission rule
//!   ([`Application::ensure_layer_can_be_current`]) **before** any mutation, and
//!   `OFF` / `FREEZE` on the session's current layer are refused through the
//!   existing [`ensure_current_layer_stays_visible`](super::layer_edit) rule, so
//!   the current layer never becomes invisible;
//! * a created layer gets the documented default attribute row (on, thawed,
//!   unlocked), which is why `MAKE` on a missing name passes that rule;
//! * names resolve with [`resolve_layer`](super::layer_edit::resolve_layer), the
//!   same exact-then-unique case-insensitive rule the panel uses; `MAKE` asks it
//!   through `lookup_layer` so "unknown" is a decision (create) while
//!   "ambiguous" stays a refusal.
//!
//! Names in a list option are **comma-separated** (a name may contain spaces, so
//! `NEW A B` is one layer called `A B`); a layer name may not contain a comma —
//! the database refuses it (`layer.name_illegal_char`) — which is what makes the
//! list unambiguous. Whitespace around each entry is trimmed.

#![allow(unused_imports, unused_macros)]
use super::layer_record::layer_row;
use super::{layer_edit, *};
use crate::command_payload::DashLayerOps;
use crate::layer_property::LayerPropertyValue;
use cad_db::{ChangeScope, LayerAttributes};

mod dash_layer_write_2;
mod resolve_names;
pub(crate) use resolve_names::{
    create_layer_on, diagnostic, resolve_names, stored_name, write_attribute,
};
