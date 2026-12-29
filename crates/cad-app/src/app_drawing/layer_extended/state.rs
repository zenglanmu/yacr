//! `LAYERSTATE`, `LAYERPMODE` and `LTSCALE`: the bounded named layer-state store,
//! the `LAYERP` snapshot gate and the drawing-global linetype-scale header write.
//!
//! Split out of `layer_extended` so both files stay inside the code-size gate; the
//! per-command semantics, writes and undo behaviour are documented on each
//! method below.

use std::collections::BTreeMap;

use cad_db::{ChangeScope, LayerAttributes};

use super::*;
use crate::command_payload::LayerStateCommand;
use crate::layer_states::{validate_description, validate_state_name, LayerStateRename};

impl Application {}
include!("layer_state.rs");
include!("layer_pmode.rs");
include!("merge_restored.rs");
