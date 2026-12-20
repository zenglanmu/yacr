//! Bounded named layer-state storage (`LAYERSTATE`).
//!
//! A named layer state is a **snapshot of the layer table**: for every layer row
//! it records that row's [`LayerAttributes`], plus the session's active layer id
//! and its temporary visibility overrides. AutoCAD saves the named layer states
//! **in the drawing**, so this store is persisted through the `.ymodel` header
//! (`document.json` → `variables.layer_states`, see
//! `cad_db::DocumentLayerStates`): the session owns the live store, the save
//! path writes it (`SnapshotInput::build`) and an open restores it
//! (`install_snapshot`). The store is therefore still the single bounded
//! authority a command reads and writes; only the archive seed lives elsewhere.
//!
//! ## Bounds
//!
//! [`LAYER_STATE_CAP`] = **32** snapshots. When the store is full the oldest
//! snapshot is dropped. A session therefore cannot grow an unbounded store by
//! saving states in a loop.
//!
//! ## Names
//!
//! Names are stored trimmed and resolved **exactly first, then by a unique ASCII
//! case-insensitive match**, the same rule the layer table's own name resolution
//! uses. Saving an existing name (case-insensitively) replaces that snapshot and
//! moves it to the newest position, so a name always addresses one state.
//!
//! ## `LAYERPMODE`
//!
//! The `LAYERP` recording gate is **not** session state here: AutoCAD saves
//! `LAYERPMODE` in the drawing, so this build stores it in the document header
//! ([`cad_db::DrawingDatabase::layer_pmode`]) and writes it only when Off. The
//! snapshot push reads that document value at each mutation, so a loaded drawing
//! restores the gate without a second session copy.
//!
//! ## Restore writes record one undo step
//!
//! `RESTORE` writes the layer **table** through
//! [`cad_db::DrawingDatabase::set_layer_attributes`] (one revision bump per
//! changed row) and records every changed before/after row as one layer-patch
//! undo step. The same changed rows are pushed as one `LAYERP` snapshot (with
//! the pre-restore override set) before the session half is replaced. Only the
//! properties checked in the state's restore mask (or the supplied
//! `RESTORE ... MASK`) are applied; unchecked properties keep their current
//! value, saved rows whose layer is gone are skipped and reported, and a
//! supplied mask is written back to the state preserving unknown bits. The
//! restored active layer, override set and written-back mask are session/store
//! state and are not part of history.

use std::collections::{BTreeMap, VecDeque};

use cad_db::LayerAttributes;
use cad_domain::{CadError, CadResult, LayerId};

use crate::layers::LayerOverrideSet;

/// How many named layer states a session retains (`LAYERSTATE SAVE`).
pub const LAYER_STATE_CAP: usize = 32;

/// Validate and trim one state name for a `LAYERSTATE` store write.
///
/// The stored header block keeps trimmed, non-empty, single-line names; a name
/// carrying control characters is refused here before it could make the header
/// codec refuse the whole drawing on save.
pub(crate) fn validate_state_name(name: &str) -> CadResult<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(CadError::InvalidInput(
            "layerstate.name_empty: a named layer state needs a non-empty name".into(),
        ));
    }
    if trimmed.chars().any(char::is_control) {
        return Err(CadError::InvalidInput(
            "layerstate.name_control: a layer-state name cannot contain control characters".into(),
        ));
    }
    Ok(trimmed.to_string())
}

/// Validate and trim one optional state description.
///
/// Empty is the documented default and is omitted from `document.json`; leading
/// and trailing whitespace is dropped so the stored value and the `.las`
/// description agree. Control characters are refused because the header codec
/// refuses a multi-line description.
pub(crate) fn validate_description(description: &str) -> CadResult<String> {
    if description.chars().any(char::is_control) {
        return Err(CadError::InvalidInput(
            "layerstate.description_control: a layer-state description cannot contain control \
             characters"
                .into(),
        ));
    }
    Ok(description.trim().to_string())
}

/// The result of renaming one stored state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerStateRename {
    /// The state now has `new`; its order, layers, active layer, overrides and
    /// metadata are unchanged.
    Renamed {
        old: String,
        new: String,
        layer_count: usize,
    },
    /// `new` is exactly the stored name; nothing was written.
    Unchanged { name: String, layer_count: usize },
}

/// One saved named layer state.
#[derive(Debug, Clone, PartialEq)]
pub struct NamedLayerState {
    /// Stored name, trimmed (never empty: the command line parser refuses that).
    pub name: String,
    /// Optional description (empty for a state saved by `LAYERSTATE SAVE`).
    pub description: String,
    /// The `91` restore-property mask (full mask for a native save; verbatim
    /// for a `.las` import).
    pub restore_mask: i32,
    /// The raw `290` space value (`0` for a native save; verbatim on import).
    pub space_raw: u8,
    /// The attributes of every layer row at save time, keyed by layer id.
    pub attributes: BTreeMap<LayerId, LayerAttributes>,
    /// The session's active layer at save time.
    pub active_layer: LayerId,
    /// The session's temporary visibility overrides at save time.
    pub overrides: LayerOverrideSet,
}

/// The bounded named-layer-state store.
///
/// A plain value type: no database, no history, no I/O, no persistence.
#[derive(Debug, Clone, Default)]
pub struct LayerStates {
    snapshots: VecDeque<NamedLayerState>,
}

impl LayerStates {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// The maximum number of snapshots retained.
    pub fn cap(&self) -> usize {
        LAYER_STATE_CAP
    }

    /// How many snapshots are currently retained.
    pub fn len(&self) -> usize {
        self.snapshots.len()
    }

    /// Whether no snapshot is retained.
    pub fn is_empty(&self) -> bool {
        self.snapshots.is_empty()
    }

    /// The index of the snapshot `name` addresses (exact first, then unique
    /// case-insensitive), matching [`Self::resolve`].
    fn resolve_index(&self, name: &str) -> Option<usize> {
        let name = name.trim();
        if let Some(index) = self
            .snapshots
            .iter()
            .position(|snapshot| snapshot.name == name)
        {
            return Some(index);
        }
        let mut matches = self
            .snapshots
            .iter()
            .enumerate()
            .filter(|(_, snapshot)| snapshot.name.eq_ignore_ascii_case(name));
        let (index, _) = matches.next()?;
        matches.next().is_none().then_some(index)
    }

    /// The retained snapshots in save order, oldest first (for reports/tests).
    pub fn snapshots(&self) -> impl Iterator<Item = &NamedLayerState> + '_ {
        self.snapshots.iter()
    }

    /// Resolve a name: exact match first, then a unique case-insensitive one.
    ///
    /// `None` covers "unknown" and, defensively, "ambiguous" — the store never
    /// creates case-only duplicates through [`Self::save`], so a real caller only
    /// ever sees the unknown case.
    pub fn resolve(&self, name: &str) -> Option<&NamedLayerState> {
        let name = name.trim();
        if let Some(found) = self.snapshots.iter().find(|snapshot| snapshot.name == name) {
            return Some(found);
        }
        let mut matches = self
            .snapshots
            .iter()
            .filter(|snapshot| snapshot.name.eq_ignore_ascii_case(name));
        let first = matches.next()?;
        matches.next().is_none().then_some(first)
    }

    /// Save (or replace, case-insensitively) one named state and return whether
    /// an existing snapshot was replaced.
    ///
    /// A replacement is removed from its old position and appended as the newest
    /// snapshot, so `LIST` reflects save order. When the store is at
    /// [`LAYER_STATE_CAP`] the oldest remaining snapshot is dropped.
    pub fn save(
        &mut self,
        name: &str,
        attributes: BTreeMap<LayerId, LayerAttributes>,
        active_layer: LayerId,
        overrides: LayerOverrideSet,
    ) -> bool {
        self.save_with_metadata(
            name,
            String::new(),
            cad_db::LAYER_STATE_RESTORE_MASK_ALL,
            cad_db::LAYER_STATE_SPACE_MODEL,
            attributes,
            active_layer,
            overrides,
        )
    }

    /// Save one named state with its full metadata block.
    ///
    /// `LAYERSTATE SAVE` uses the documented defaults through [`Self::save`];
    /// `LAYERSTATE IMPORT` carries the description, restore mask and raw space
    /// value read from the `.las` file. The replacement/cap rules are identical.
    #[allow(clippy::too_many_arguments)]
    pub fn save_with_metadata(
        &mut self,
        name: &str,
        description: String,
        restore_mask: i32,
        space_raw: u8,
        attributes: BTreeMap<LayerId, LayerAttributes>,
        active_layer: LayerId,
        overrides: LayerOverrideSet,
    ) -> bool {
        let name = name.trim();
        if let Some(index) = self
            .snapshots
            .iter()
            .position(|snapshot| snapshot.name.eq_ignore_ascii_case(name))
        {
            self.snapshots.remove(index);
            self.snapshots.push_back(NamedLayerState {
                name: name.to_string(),
                description,
                restore_mask,
                space_raw,
                attributes,
                active_layer,
                overrides,
            });
            return true;
        }
        if self.snapshots.len() >= LAYER_STATE_CAP {
            self.snapshots.pop_front();
        }
        self.snapshots.push_back(NamedLayerState {
            name: name.to_string(),
            description,
            restore_mask,
            space_raw,
            attributes,
            active_layer,
            overrides,
        });
        false
    }

    /// Replace one stored state's restore mask **in place** without touching its
    /// captured rows, active layer, overrides, description, space value, name or
    /// save order.
    ///
    /// `LAYERSTATE RESTORE "<name>" MASK <mask>` uses this to keep the mask the
    /// user restored with as the state's stored mask (the Manager checkboxes are
    /// the state's restore mask). Returns whether the stored value changed; an
    /// unknown name changes nothing. The caller passes the already-merged value
    /// so unknown upper bits are preserved.
    pub fn set_restore_mask(&mut self, name: &str, restore_mask: i32) -> bool {
        let Some(index) = self.resolve_index(name) else {
            return false;
        };
        if self.snapshots[index].restore_mask == restore_mask {
            return false;
        }
        self.snapshots[index].restore_mask = restore_mask;
        true
    }

    /// Remove one named state, returning whether it existed.
    pub fn remove(&mut self, name: &str) -> bool {
        let Some(index) = self
            .snapshots
            .iter()
            .position(|snapshot| snapshot.name.eq_ignore_ascii_case(name.trim()))
        else {
            return false;
        };
        self.snapshots.remove(index);
        true
    }

    /// Rename one stored state **in place**.
    ///
    /// The old name resolves exactly first and then by a unique case-insensitive
    /// match, like [`Self::resolve`]. Refusals are named:
    ///
    /// * `layerstate.unknown_name` — no state has the old name;
    /// * `layerstate.name_empty` — the trimmed new name is empty;
    /// * `layerstate.name_control` — the trimmed new name contains a control
    ///   character;
    /// * `layerstate.name_conflict` — a different state already has the new name
    ///   (case-insensitively).
    ///
    /// A rename to the same stored spelling is [`LayerStateRename::Unchanged`];
    /// a case-only change is a real rename that keeps the stored position, the
    /// layer rows, the active layer, the overrides and the metadata block
    /// untouched. Nothing else is mutated on a refusal.
    pub fn rename(&mut self, old: &str, new: &str) -> CadResult<LayerStateRename> {
        let old_name = old.trim();
        let Some(index) = self.resolve_index(old_name) else {
            return Err(CadError::InvalidInput(format!(
                "layerstate.unknown_name: no named layer state is called '{old}'"
            )));
        };
        let new_name = validate_state_name(new)?;
        let stored_name = self.snapshots[index].name.clone();
        let layer_count = self.snapshots[index].attributes.len();
        if new_name == stored_name {
            return Ok(LayerStateRename::Unchanged {
                name: stored_name,
                layer_count,
            });
        }
        if self.snapshots.iter().enumerate().any(|(other, snapshot)| {
            other != index && snapshot.name.eq_ignore_ascii_case(&new_name)
        }) {
            return Err(CadError::InvalidInput(format!(
                "layerstate.name_conflict: a layer state named '{new_name}' already exists"
            )));
        }
        self.snapshots[index].name = new_name.clone();
        Ok(LayerStateRename::Renamed {
            old: stored_name,
            new: new_name,
            layer_count,
        })
    }

    /// Replace the whole store with the states decoded from an archive.
    ///
    /// The header codec already validated the names, their uniqueness and the
    /// cap, so this installs the rows in their stored order without a second
    /// validation pass; the documented cap is still enforced by dropping the
    /// oldest rows, exactly as [`Self::save`] does when the store is full.
    pub fn install(&mut self, snapshots: Vec<NamedLayerState>) {
        self.snapshots = snapshots.into();
        while self.snapshots.len() > LAYER_STATE_CAP {
            self.snapshots.pop_front();
        }
    }
}
