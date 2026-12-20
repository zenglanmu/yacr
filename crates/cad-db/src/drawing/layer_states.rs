//! Named layer states saved in the drawing header (`document.json` →
//! `variables.layer_states`).
//!
//! A named layer state is a **snapshot of the layer table**: for every layer row
//! its stored [`LayerAttributes`], plus the session's active layer and its
//! temporary visibility overrides. This build used to keep that store as
//! session-only state; it is now an opt-in header block exactly like
//! `file_settings`/`named_ucs`/`multiline_styles`: an **empty** store writes no
//! key, so an old archive stays byte-identical and decodes to an empty store.
//!
//! The block is the archive seed only. During a live session the session store
//! (`cad_app::LayerStates`) is the owner — `SnapshotInput::build` overrides the
//! header from it — and `install_snapshot` restores the session from the hydrated
//! database.
//!
//! # Shape
//!
//! ```text
//! layer_states  absent | [ {name, active_layer,
//!                          layers: [{layer, attributes}],
//!                          overrides?: [{layer, visible}]} ]
//! ```
//!
//! Layer references are **persistent** layer ids (never bare sequences) and
//! `attributes` is the exact object `tables/layers.json` stores for a row, so a
//! saved state's per-layer values are the same values the drawing itself
//! round-trips.
//!
//! # Validation
//!
//! Names are stored trimmed, non-empty, single-line and unique
//! case-insensitively; the store keeps at most [`LAYER_STATE_CAP`] states; the
//! active layer must be one of the captured rows and every override must name a
//! captured row. Nothing is repaired or clamped: a document outside these rules
//! is refused by the decoder rather than read back as a different state.
//!
//! A state may name a layer the drawing no longer has: deleting a layer after a
//! state was saved is a real user action, and `LAYERSTATE RESTORE` already
//! refuses such a snapshot with `layerstate.dangling_layer` at restore time. The
//! codec therefore validates the block's own structure, not the live layer table.

use std::collections::BTreeMap;

use cad_domain::{CadError, CadResult, LayerId};

use super::DrawingDatabase;
use crate::tables::LayerAttributes;
use crate::DrawingDatabaseBuilder;

/// How many named layer states the header block carries.
///
/// Matches `cad_app::LAYER_STATE_CAP` (the session store's own bound and the
/// `LAYERSTATE` command's documented cap).
pub const LAYER_STATE_CAP: usize = 32;

/// The restore-property mask a state saved by `LAYERSTATE SAVE` reports: all
/// eleven bounded layer properties (bits `0..=10`, `0x7FF`). `LAYERSTATE
/// RESTORE` always applies the whole snapshot, so this is the mask of a native
/// state; a `.las` import keeps the mask it read verbatim.
pub const LAYER_STATE_RESTORE_MASK_ALL: i32 = 2047;

/// The raw `290` space value of a state saved by `LAYERSTATE SAVE` (`0`, the
/// value every observed export uses). The value is stored verbatim, never
/// interpreted as a layout reference.
pub const LAYER_STATE_SPACE_MODEL: u8 = 0;

/// One named layer state: the captured per-layer attributes, the active layer
/// and the temporary visibility overrides at save time.
#[derive(Debug, Clone, PartialEq)]
pub struct NamedLayerStateRecord {
    /// Stored name, trimmed and unique case-insensitively in the block.
    pub name: String,
    /// Optional description; empty is the default and is not written.
    pub description: String,
    /// The `91` restore-property mask, kept verbatim (default
    /// [`LAYER_STATE_RESTORE_MASK_ALL`]; a `.las` import stores what it read).
    pub restore_mask: i32,
    /// The raw `290` space value (`0` or `1`), stored verbatim and never
    /// interpreted as a layout id.
    pub space_raw: u8,
    /// Every captured layer row, keyed by its layer id.
    pub attributes: BTreeMap<LayerId, LayerAttributes>,
    /// The session's active layer at save time (always one of `attributes`).
    pub active_layer: LayerId,
    /// The session's temporary visibility overrides at save time.
    pub overrides: BTreeMap<LayerId, bool>,
}

impl NamedLayerStateRecord {
    /// Validate one stored state.
    ///
    /// The rules are the ones the session store and the `LAYERSTATE` command
    /// enforce: a non-empty, trimmed, single-line name, a captured row for the
    /// active layer and an override set inside the captured rows.
    pub fn validate(&self) -> CadResult<()> {
        let trimmed = self.name.trim();
        if trimmed.is_empty() {
            return Err(CadError::InvalidInput(
                "layer_states.name_empty: a named layer state needs a non-empty name".into(),
            ));
        }
        if trimmed != self.name {
            return Err(CadError::InvalidInput(
                "layer_states.name_untrimmed: a stored layer-state name has surrounding \
                 whitespace"
                    .into(),
            ));
        }
        if self.name.contains('\n') || self.name.contains('\r') {
            return Err(CadError::InvalidInput(
                "layer_states.name_control: a layer-state name cannot contain a line break".into(),
            ));
        }
        if self.description.contains('\n') || self.description.contains('\r') {
            return Err(CadError::InvalidInput(
                "layer_states.description_control: a layer-state description cannot contain a \
                 line break"
                    .into(),
            ));
        }
        if self.space_raw > 1 {
            return Err(CadError::InvalidInput(format!(
                "layer_states.space_raw: the raw space value must be 0 or 1, got {}",
                self.space_raw
            )));
        }
        if !self.attributes.contains_key(&self.active_layer) {
            return Err(CadError::InvalidInput(format!(
                "layer_states.active_layer_missing: the state captures no row for active layer \
                 {}",
                self.active_layer.0
            )));
        }
        if let Some(layer) = self
            .overrides
            .keys()
            .find(|layer| !self.attributes.contains_key(layer))
        {
            return Err(CadError::InvalidInput(format!(
                "layer_states.override_missing: the state overrides layer {} which it does not \
                 capture",
                layer.0
            )));
        }
        Ok(())
    }
}

/// The named layer-state block plus the store's own bound.
///
/// Empty is the documented default: a document that never saved a state writes no
/// key at all and decodes to [`Self::default`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocumentLayerStates {
    states: Vec<NamedLayerStateRecord>,
}

impl DocumentLayerStates {
    /// Build the block from rows in save order (oldest first).
    ///
    /// Every value is validated here; an out-of-cap store, a duplicate name
    /// (case-insensitively) or a structurally inconsistent snapshot is a
    /// refusal, never a silent repair.
    pub fn new(states: Vec<NamedLayerStateRecord>) -> CadResult<Self> {
        let block = DocumentLayerStates { states };
        block.validate()?;
        Ok(block)
    }

    /// The stored states, in save order (oldest first).
    pub fn states(&self) -> &[NamedLayerStateRecord] {
        &self.states
    }

    /// How many states the block carries.
    pub fn len(&self) -> usize {
        self.states.len()
    }

    /// Whether the block carries no state (the opt-in default).
    pub fn is_empty(&self) -> bool {
        self.states.is_empty()
    }

    /// Whether the block is the documented default and is therefore not written.
    pub fn is_default(&self) -> bool {
        self.states.is_empty()
    }

    /// Validate the whole block: cap, per-state rules and unique names.
    pub fn validate(&self) -> CadResult<()> {
        if self.states.len() > LAYER_STATE_CAP {
            return Err(CadError::InvalidInput(format!(
                "layer_states.capacity: the block holds {} states, at most {} is supported",
                self.states.len(),
                LAYER_STATE_CAP
            )));
        }
        let mut seen: Vec<&str> = Vec::with_capacity(self.states.len());
        for state in &self.states {
            state.validate()?;
            if seen
                .iter()
                .any(|name| name.eq_ignore_ascii_case(&state.name))
            {
                return Err(CadError::InvalidInput(format!(
                    "layer_states.name_duplicate: the block already contains `{}`",
                    state.name
                )));
            }
            seen.push(&state.name);
        }
        Ok(())
    }
}

impl DrawingDatabase {
    /// The named layer states decoded from the header (empty for an old archive
    /// or a document that never saved one).
    pub fn layer_states(&self) -> &DocumentLayerStates {
        &self.layer_states
    }
}

impl DrawingDatabaseBuilder {
    /// Set the named layer-state seed written to the header by the snapshot.
    pub fn set_layer_states(&mut self, states: DocumentLayerStates) -> CadResult<()> {
        states.validate()?;
        self.database.layer_states = states;
        Ok(())
    }
}
