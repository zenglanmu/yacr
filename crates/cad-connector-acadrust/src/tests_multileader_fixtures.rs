//! Shared fixtures for the MULTILEADER export tests (P7b-2).
//!
//! The builders are `pub(crate)` so the byte-level tests and the round-trip
//! tests can construct the same definition without duplication. Keeping them
//! here also keeps each test file under the repository's 1000-line limit.

#![allow(unused_imports, unused_macros)]
use std::io::Cursor;
use std::sync::Arc;

use acadrust::entities::multileader::LeaderLineBreakInfo;
use acadrust::entities::{
    LeaderContentType, LeaderLinePropertyOverrideFlags as AcadLineOverride,
    MultiLeader as AcadMultiLeader, MultiLeaderPathType as AcadPathType,
    MultiLeaderPropertyOverrideFlags as AcadMask, StartEndPointPair, TextAttachmentDirectionType,
    TextAttachmentPointType, TextAttachmentType,
};
use acadrust::objects::{MultiLeaderStyle as AcadStyle, ObjectType as AcadObjectType};
use acadrust::types::{Handle as AcadHandle, Vector3};
use acadrust::{CadDocument, DxfWriter};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};

use super::*;
use crate::export::ExportReport;
use crate::export::{AcisVersion, DxfTarget};

mod import_bytes;
mod p;
pub(crate) use import_bytes::{
    acad_multileaders, adversarial_source_bytes, adversarial_source_document, adversarial_style,
    empty_text_geometry, empty_text_source, import_bytes, imported_geometries, read_dxf,
    rich_geometry, rich_source, source_empty_text_multileader,
    source_model_with_inconsistent_break_mirrors, source_rich_multileader,
    with_inconsistent_break_mirrors, ADVERSARIAL_MASK_BITS,
};
pub(crate) use p::{
    contentless_multileader, db_with, db_with_block, export_db, export_one, multileader, p,
    rich_multileader, straight_multileader,
};
