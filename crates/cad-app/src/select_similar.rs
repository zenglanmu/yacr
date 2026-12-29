//! Read-only `SELECTSIMILAR` over the pick-item catalogue of the active space.
//!
//! The match follows AutoCAD 2026 semantics. Only objects of the **same type**
//! ([`SemanticGeometry`] discriminant) are ever considered, and the default
//! similarity set is **layer + name** (AutoCAD's `SELECTSIMILARMODE` default
//! `130`). Every other modelled dimension is opt-in in
//! [`SelectSimilarSettings`]: colour, linetype, linetype scale, lineweight,
//! plot style, `Name` (block references) and `Object style` (text/dimension
//! style). Transparency is deliberately not an AutoCAD criterion and is not
//! compared.
//!
//! # Effective layer
//!
//! The `layer` dimension and the plot-style value use the entity's **effective
//! layer**, not its stored `entity.layer`: a block member on layer `0` follows
//! the containing `INSERT`'s layer, chained through nested blocks
//! ([`cad_db::LayerScope`], the same rule the display expansion and the
//! visibility walk use). A top-level entity's effective layer is simply its own
//! layer, so its behaviour is unchanged.
//!
//! # Declared limitation
//!
//! Plot style is modelled **only on the layer table**
//! ([`cad_db::LayerAttributes::plot_style`]); an entity in this build has no
//! entity-level plot style. The `plot style`
//! dimension therefore compares the effective layer's plot-style name, and two
//! entities that share an effective layer can never differ on it. Names are
//! compared as stored; the database itself does not resolve styles.
//!
//! `Name` applies to block-reference content: the pick catalogue expands an
//! `INSERT` into its members (the same expansion `SELECTALL` uses), and every
//! member carries the instance path of the reference. A member's `Name` is
//! therefore the **root `INSERT`'s block name**, resolved from that path, so two
//! members of different block references never match on `Name` while members of
//! the same reference always do. Block definitions are not drawing objects and
//! are never compared.
//!
//! `Object style` compares the resolved text-style name for `TEXT`/`MTEXT` and
//! the dimension style name for `DIMENSION`. A type that carries no style in the
//! database is simply not comparable on that dimension (the criterion is
//! skipped rather than treating a missing row as a value).
//!
//! The accepted set is reported through `selectsimilar.settings`, so a caller
//! never has to infer what was matched.
//!
//! Model space and paper space are both supported: the catalogue belongs to
//! [`SessionState::active_space`], every seed must live in that same space
//! (`selectsimilar.space` otherwise), and a paper-space layout is enumerated
//! from its own top-level entities with `INSERT`s expanded exactly like the
//! model-space pick builder. A block-space object is never addressable and is
//! refused by name.
//!
//! The catalogue is otherwise the same one `SELECTALL` uses: the shared
//! [`validate_branch_with_vendor`] preflight (cycles, depth limits, unresolved
//! dynamic visibility, missing block members and unsupported opaque geometry are
//! explicit refusals) and the same [`ref_visibility`] filter. Every currently
//! selected ref must resolve to a visible catalogue item; a ref that does not is
//! [`CadError::StaleResult`] rather than a silent no-op.
//!
//! The result is a **union** with the current selection (order preserved), never
//! a replacement. No database write, revision bump, history entry or `ChangeSet`
//! is produced, so the command is legal in Viewer and Work.

use crate::picking::{drawing_pick_items_with_vendor, ref_effective_layer, ref_visibility};
use crate::select_all::validate_branch_with_vendor;
use crate::{
    Application, Command, CommandOutcome, CommandPayload, SelectSimilarSettings, SelectionSet,
    SelectionToolPayload, SessionState,
};
use cad_db::{DbEntity, DrawingDatabase, EntityRenderAttributes, LayerScope, MAX_INSTANCE_DEPTH};
use cad_domain::{
    sanitize_linetype_scale, BlockId, CadError, CadResult, Diagnostic, EntityId, InstancePath,
    LayerId, SelectionRef, SemanticGeometry, SpaceId,
};
use cad_spatial::PickItem;
include!("similar_item.rs");
