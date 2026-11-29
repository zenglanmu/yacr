//! Layer **selection** commands (AutoCAD 2026).
//!
//! These are the layer operations that act on the current selection rather than
//! on a layer name typed into the palette: `LAYCUR` in this commit, with the
//! rest of the run (`LAYM C U R`, `LAYFRZ`, `LAYTHW`, `LAYLCK`, `LAYULK`,
//! `SETBYLAYER`) added beside it.
//!
//! ## Declared divergence: pre-selection instead of "Select objects"
//!
//! AutoCAD prompts *Select objects:* after these commands start. This build's
//! fixed-step capture machine cannot ask that prompt, so every command here uses
//! the **current session selection** as its whole input
//! ([`crate::CommandPayload::None`]), exactly like `MATCHPROP`, `LAYISO` and the
//! Object mode of `REVCLOUD`. A bare invocation with nothing selected is an
//! explicit refusal (`<command>.selection`), never an empty success.
//!
//! ## What "selected object" means here
//!
//! Two preflights, because the two families of command need different things
//! from a selection:
//!
//! * commands that **write entity rows** (`LAYCUR`) need a directly
//!   addressable top-level drawing-space identity, so they keep
//!   [`ensure_drawing_space_addressable`]: a ref from another document, a
//!   block-instance member or a sub-element, an unresolvable entity are refused
//!   by name (`<command>.not_addressable`), and a block-definition member is
//!   refused as `<command>.block_space` (there is no in-place block-editing
//!   session). Model-space **and paper-space** entities are accepted, including a
//!   top-level `INSERT` in either space — only its own `layer` moves, never a
//!   member.
//! * commands that only **write a layer row** (`LAYLCK`, `LAYULK`, `LAYFRZ`)
//!   need nothing more than the layer the pick names, so they use
//!   [`layer_named_by`]: `cad-db` keeps model-space entities, every paper
//!   layout's entities and every block definition's members in one `entities`
//!   table, and every row carries its `layer` — the same single-table fact
//!   `LAYDEL`'s selection rule rests on. A top-level object in model space **or**
//!   a paper-space layout, and a block-definition member, all name their layer;
//!   a **nested pick** (`InstancePath`) resolves through the one effective-layer
//!   walk the visibility answer uses, so a member drawn on layer `0` inside an
//!   `INSERT` names the INSERT's layer — the layer its geometry is actually
//!   displayed on. Still refused by name: another document's ref and a
//!   sub-element (sub-object selection is not a layer input in this build).
//!
//! ## Writes
//!
//! Entity-layer writes (`LAYCUR`) go through one
//! `begin_drawing_transaction` + `update_entity` per changed entity + one
//! `commit`, recorded as **one** undo step with `DrawingUndoRecord` entity
//! patches, exactly like `app_drawing::revision_cloud` / `properties`.
//!
//! Layer-**table** writes use
//! [`cad_db::DrawingDatabase::set_layer_attributes`]. Each changed row is one
//! database call (so the revision still moves once per changed layer), but the
//! whole command records **one** undo step through
//! [`Application::publish_layer_record`]: undo/redo restores every changed
//! row's exact before/after attribute set in one transaction.
//!
//! The **per-viewport** write (`LAYFRZ`'s Viewports form) goes through
//! [`cad_db::DrawingDatabase::set_layout_viewports`] on the active paper layout —
//! one revision, one [`cad_db::LayoutPatch`], one undo step, the same path
//! `VPLAYER`/`LAYVPI` use, so there is no second per-viewport model.
//!
//! Every refusal happens before anything is published: the original drawing
//! keeps its revision, its layer rows and its history. A locked destination
//! layer is refused by the database's own entity-write rule (`layer.locked`);
//! there is no second lock check here.
//!
//! ## `LAYCUR`
//!
//! "Changes the layer property of selected objects to the current layer." Sets
//! every selected **top-level** entity's `layer` to `SessionState::active_layer`
//! — in model space or any paper-space layout, including a top-level `INSERT`
//! (only the reference's own layer moves). Nested block members, block-definition
//! members and sub-elements are refused by name (`laycur.not_addressable` /
//! `laycur.block_space`), because there is no in-place block-editing session.
//! The active layer must exist in the drawing (`laycur.active_layer_missing`).
//! Entities
//! already on it are not staged; when the whole batch is already there the
//! command opens no transaction and reports `laycur.unchanged`. Success is
//! `laycur.applied` with the layer name and the entity count. Work-only.
//!
//! ## `LAYM C U R`
//!
//! "Sets the current layer to that of a selected object." Uses the **first**
//! selected entity's layer (`laymcur.first_pick` names the extra picks when more
//! than one object is selected) and resolves the row (`laymcur.unknown_layer`
//! when it is absent). The layer is named through any drawing space —
//! model-space or paper-space object, block-definition member, or a nested pick's
//! effective layer (`layer_named_by`, the same rule `LAYLCK`/`LAYFRZ` use),
//! because the command only reads it. It then reuses the one
//! current-layer rule, [`Application::ensure_layer_can_be_current`], so a
//! locked/frozen/off layer is refused with the existing
//! `layer.current_locked` / `layer.current_frozen` / `layer.current_off` codes
//! before the session is touched. Session-only: no database write, no revision
//! bump, no history. Success is `laymcur.applied` with the layer name. Work-only.
//!
//! ## `LAYFRZ`
//!
//! "Freezes the layer of selected objects." Applies to **every distinct layer**
//! in the selection, named through any drawing space (see above).
//!
//! The current layer follows AutoCAD's own two rules:
//!
//! * at **drawing level** it can never be frozen, so when the selection contains
//!   it the whole command is refused (`layfrz.current_layer`) rather than
//!   partially applied;
//! * in the **Viewports** form it may be frozen in the layout's *other*
//!   viewports, but not in the current one (`layfrz.current_layer` again, naming
//!   that viewport) — the viewport being worked in keeps the current layer
//!   visible.
//!
//! Two scopes, one transaction / one undo step each:
//!
//! * bare `LAYFRZ` ([`crate::CommandPayload::None`]) freezes at **drawing
//!   level**: each distinct layer's `frozen` flag, one
//!   `set_layer_attributes` call per changed layer, so one revision bump per
//!   layer and **one** [`crate::DrawingUndoRecord`] for the command. The
//!   `frozen_in_new_viewport` flag and every other attribute are untouched.
//! * the **Viewports** form ([`crate::SelectionToolPayload::LayFrzViewports`],
//!   AutoCAD's Settings ▸ Viewports / `Vpfreeze`) freezes the same layers in
//!   the named viewports of the **active paper layout** by writing each
//!   viewport's [`cad_db::PaperViewport::layer_overrides`] (`true` = frozen
//!   there). The layer table is not touched at all — no row write, no `Layer`
//!   revision — and the whole form is one `set_layout_viewports` call with one
//!   layout patch, so `LAYTHW`, `VPLAYER` and `LAYVPI` see and clear exactly
//!   what it wrote. An empty viewport list is the whole layout; an index outside
//!   the layout is refused (`layfrz.unknown_viewport`), never clamped. The typed
//!   line `LAYFRZ VP [<index>,<index>,...]` drives this form (bare `LAYFRZ VP`
//!   is every viewport; `VP` may also be spelled `VIEWPORTS`), with the
//!   **zero-based** `Layout::viewports` numbering `VPLAYER`'s `[n]` token and
//!   every payload index already use — no one-based conversion at this boundary.
//!
//! Success is `layfrz.applied` with the changed-layer count and the scope; an
//! all-frozen selection (all overrides already `true` in the targeted viewports,
//! for the Viewports form) is `layfrz.unchanged`. Work-only.
//!
//! ## `LAYTHW`
//!
//! "Thaws all layers in the drawing." Takes **no selection** (a payload is
//! refused with `laythw.payload`) and thaws in two places at once, like AutoCAD:
//! every drawing-level `frozen` flag, and every per-viewport frozen override
//! ([`cad_db::PaperViewport::layer_overrides`] — the state `LAYVPI`/`VPLAYER`
//! write) in **every** layout. Only frozen state is cleared: viewport geometry,
//! views and `frozen_in_new_viewport` are untouched, and an all-thawed drawing is
//! `laythw.unchanged` with no write. Layer and layout rows are staged into one
//! `DrawingUndoRecord`, so one undo restores every flag and override exactly
//! (one revision per changed row). Success is `laythw.applied` with the
//! changed-layer, cleared-override and changed-layout counts. Work-only.
//!
//! ## `LAYLCK` / `LAYULK`
//!
//! "Locks/unlocks the layer of a selected object." Applies to every distinct
//! layer in the selection, named through any drawing space (see above), and
//! **including the current layer** (locking is a write permission, not
//! visibility; creating on a locked current layer is then refused by `cad-db`'s
//! own `layer.locked` rule). Only `locked` changes; every other attribute is
//! preserved. Already-locked (or already-unlocked) rows are not staged, and an
//! all-unchanged selection reports `laylck.unchanged` / `layulk.unchanged`
//! without a write. Unknown layer rows are refused by name.
//! One revision bump per changed layer, but exactly **one** undo step for the
//! command. Success is `laylck.applied` / `layulk.applied` with the changed-layer
//! count. Work-only.
//!
//! ## `SETBYLAYER`
//!
//! Resets the four modelled display overrides — **colour, linetype, lineweight
//! and transparency** — to symbolic `ByLayer` through `update_entity_display`
//! in one transaction / one undo step. Materials, text/dimension/hatch/polyline
//! properties are not modelled and are named by
//! `setbylayer.properties_not_reset`.
//!
//! The typed [`SetByLayerSettings::include_blocks`] option (AutoCAD's
//! **Include blocks**) recurses into selected `INSERT`s and rewrites block
//! members' display attributes through the same transaction; only display state
//! changes, so no block row/member list or block write path is touched.
//! `linetype_scale`, layer, space and geometry are preserved. Any target on a
//! locked layer — selected or block member — refuses the whole command
//! (`setbylayer.locked`), because the display path bypasses the lock. Work-only.

#![allow(unused_imports, unused_macros)]
mod current_layer;
mod setbylayer;
mod viewport_freeze;

use super::*;

use super::layer_record::layer_row;
use crate::SelectionToolPayload;
use cad_db::{ChangeScope, LayerAttributes};

mod invalid;
mod layer_selection_command;
pub(crate) use invalid::{
    ensure_drawing_space_addressable, ensure_model_space_addressable, ensure_no_payload, invalid,
    layer_named_by, layfrz_viewport_scope, selected_distinct_layers,
    selected_distinct_layers_across_spaces, selection_snapshot, selection_snapshot_across_spaces,
    unsupported,
};
