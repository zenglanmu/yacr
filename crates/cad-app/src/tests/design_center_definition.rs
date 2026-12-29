//! Non-block `ADCINSERT` contracts (`LAYER`, `LINETYPE`, `STYLE`).
//!
//! The source DXF carries `DASHED` (dash/space), layer `WALLS` using `DASHED`,
//! layer `BROKEN` using the missing linetype `NOSUCH`, and text style `NOTES`.
//! The target starts with only layer `0`; tests cover the copied row and its
//! dependency, local linetype reuse, one revision / ChangeSet / undo step,
//! save/reopen, same-name refusal, missing dependency/source, non-block
//! `REDEFINE`, unsupported kinds and host file-source errors — all zero-write
//! on refusal.

use super::*;
use crate::{
    DesignCenterFileError, DesignCenterFileSource, DesignCenterInsertCommand, ExtendedCommandId,
};
use cad_connector_acadrust::design_center_definition::{
    DesignCenterDefinitionBundle, DesignCenterDefinitionKind,
};
use cad_connector_acadrust::design_center_insert::DesignCenterTextStyleCopy;
use cad_db::{
    DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder, Layer, LineType, LinetypePattern,
    Style, StyleAttributes, TableKind,
};
use cad_domain::{DatabaseId, DocumentIdentity, LayerId, LinetypeId, StyleId};
use std::path::Path;
use std::sync::Arc;
include!("design_center_definition_chunks/adcinsert_layer.rs");
include!("design_center_definition_chunks/adcinsert_text.rs");
