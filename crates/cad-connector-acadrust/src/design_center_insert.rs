//! Extract one source block definition and its dependencies for `ADCINSERT`
//! (shared by the insert and `REDEFINE` forms).
//!
//! The source bytes are parsed into a **temporary** `ImportedDrawing` (the same
//! read-only import the DesignCenter content index uses) and the selected
//! ordinary block definition is projected into a neutral, copyable bundle:
//! the block members (with their display attributes), every nested ordinary
//! block it references, and the layer / linetype / text-style / dimension-style
//! rows those members resolve through. Nothing here touches the open document.
//!
//! Refusals are explicit and happen before any row is returned:
//!
//! * unknown block → `adcinsert.block_missing`;
//! * anonymous (`*...`/layout) block, dynamic block, external-reference block,
//!   hidden/invisible member, or a member geometry whose embedded identities
//!   cannot be remapped (leader/table/image/point-cloud/opaque) →
//!   `adcinsert.block_unsupported`;
//! * a dependency row the source cannot resolve →
//!   `adcinsert.dependency_missing`;
//! * non-drawing name/bytes → `adcinsert.unsupported_format` /
//!   `adcinsert.invalid_drawing` (the same checks as the content index).
//!
//! The returned rows keep their source ids; the merge path in `cad-app` allocates
//! target ids and remaps every reference before the single atomic write.

use std::collections::{BTreeSet, VecDeque};
use std::sync::Arc;

use cad_db::{
    BlockMetadata, DbEntity, DimStyle, DrawingDatabase, EntityDisplayState, LayerRow, LineType,
    Style, StyleAttributes,
};
use cad_domain::{
    BlockId, DatabaseId, DocumentId, EntityId, LayerId, Point3, SemanticGeometry, SpaceId, StyleId,
};

use crate::{AcadrustImporter, ImportLimits, ImportRequest, Importer};
include!("adcinsert_block.rs");
include!("extract_block.rs");
