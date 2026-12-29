//! `ADCINSERT <path> <kind> <name> [REDEFINE]`: copy one source block and its
//! dependencies into the current drawing (or redefine an existing block in place
//! when the trailing `REDEFINE` token is present), or copy one source layer,
//! linetype or text style through `design_center_definition`.
//!
//! The typed line is parsed in `cad-ui-core`, which carries the host file source
//! in the payload (the session never touches the filesystem). This handler:
//!
//! 1. validates the typed shape and refuses an unsupported kind
//!    (`adcinsert.kind_unsupported`), `REDEFINE` on a non-`BLOCK` kind
//!    (`adcinsert.redefine_unsupported`), an insert name that already exists in the
//!    current drawing (`adcinsert.block_exists`), a missing redefine target
//!    (`adcinsert.block_missing`), an unsupported redefine target (dynamic,
//!    anonymous or xref-dependent; `adcinsert.block_unsupported`), a carrier
//!    without a file source (`adcinsert.no-file-access`) and
//!    unreadable/oversized source bytes with stable `adcinsert.*` codes — all
//!    before touching the drawing;
//! 2. reads the source bytes through the payload's [`DesignCenterFileSource`] and
//!    asks the connector for the neutral block bundle (block definitions, nested
//!    blocks, layers, linetypes, text styles and dimension styles);
//! 3. builds a candidate copy of the current database: same-name local table rows
//!    are reused (reported as `adcinsert.dependency_reused`), missing rows are
//!    created, every copied block gets a fresh id, every member entity gets a
//!    fresh entity id and every layer/style/block reference is remapped. For
//!    `REDEFINE`, the target block keeps its **BlockId** and stored name:
//!    its old members are deleted and the copied members are installed in its
//!    space, the base point becomes the source base point, and nested blocks that
//!    do not exist locally are created with fresh ids (a same-name nested block
//!    is refused with `adcinsert.block_exists` instead of silently reused);
//! 4. commits the whole candidate in **one combined write** (one revision, one
//!    `ChangeSet` whose scope covers the new/changed blocks/tables/entities, one
//!    undo step) and only then replaces the open document.
//!
//! Refusals after the first mutation attempt still write nothing: all candidate
//! work happens on a clone that is dropped on error. Dimension styles stay
//! unsupported, and `REDEFINE` remains block-only.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Arc;

use super::*;
use crate::app_drawing::next_transaction_id;
use crate::app_utility::document_drawing;
use cad_connector_acadrust::design_center_definition::DesignCenterDefinitionKind;
use cad_connector_acadrust::design_center_insert::{
    DesignCenterBlockBundle, DesignCenterBlockCopy,
};
use cad_db::{
    BlockDefinition, BlockMetadata, BlockPatch, BlockRow, DbEntity, DbObject, DimStyle,
    EntityDisplayState, LayerPatch, LayerRow, LineType, LinetypePatch, Style, StyleAttributes,
    StyleAttributesPatch, StylePatch, StyleTableChanges,
};
use cad_domain::{
    BlockId, DimStyleId, DimensionGeometry, EntityId, LayerId, LinetypeId, ObjectId,
    SemanticGeometry, SpaceId, StyleId,
};
use cad_history::{DrawingPatch, DrawingUndoRecord};
include!("copied_dependencies.rs");
include!("merge_design.rs");
