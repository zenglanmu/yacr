//! `LAYDEL` (AutoCAD 2026): delete the selection's layers and everything on them.
//!
//! The source layers are the distinct layers of the current selection. `cad-db`
//! keeps model-space entities, paper-space layout entities and block-definition
//! members in one `entities` table, so every entity on those layers is deleted
//! regardless of its space, together with each paper viewport override that
//! names the layer, and the layer rows are deleted too — all in one candidate /
//! one transaction / one undo step; undo restores every entity, the pruned
//! override and the layer row. Refusals: empty selection, a payload, a source
//! equal to the active layer, the default layer `0`, and a reference the
//! database itself refuses to remove (a locked layer's entities: `layer.locked`).

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{BlockDefinition, PaperViewport};

mod laydel_one_undo_step_restores_every_space_and_th;
mod layers;
pub(crate) use laydel_one_undo_step_restores_every_space_and_th::{
    laydel_keeps_the_named_refusal_for_a_reference_it_cannot_delete,
    laydel_one_undo_step_restores_every_space_and_the_layer_table,
    laydel_prunes_a_viewport_layer_override_and_undo_restores_it,
    laydel_undo_restores_imported_zero_length_members, spaces_app,
};
pub(crate) use layers::{
    laydel_accepts_a_paper_space_selection_and_deletes_every_space,
    laydel_deletes_a_block_definition_member_and_drops_the_layer_row,
    laydel_deletes_a_paper_space_member_with_the_layer,
    laydel_deletes_the_model_entities_and_the_layer_rows,
    laydel_refuses_an_empty_selection_a_payload_and_block_instance_refs,
    laydel_refuses_the_active_layer_and_the_default_layer, layers,
};
