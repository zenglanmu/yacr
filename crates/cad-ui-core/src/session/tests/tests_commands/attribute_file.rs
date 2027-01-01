//! `ATTOUT <path.csv>` / `ATTIN <path.csv>`: the host file half of the
//! block-attribute family (ADR-0055).
//!
//! The CSV helpers are pure, so they are pinned directly. The two commands are
//! pinned through the ordinary session funnel with a real file strategy and
//! with the browser's no-filesystem strategy, exactly like `TABLEEXPORT`:
//!
//! * `ATTOUT` is a read-only export (Viewer-legal, no revision/undo);
//! * `ATTIN` validates the whole file before writing and applies all rows as
//!   one transaction/one undo step;
//! * a refusal writes neither the drawing nor the file.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;

use std::path::{Path, PathBuf};

use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Style};
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeText, AttributeValue, BlockId, DatabaseId,
    InstancePath, LayerId, ObjectId, Revision, SelectionRef, SemanticGeometry, SpaceId, StyleId,
    TextAlignH, TextAlignV, TextLineSpacing, Transform3,
};
use cad_host::HostResources;
use cad_platform::NamedFileError;
include!("attin_csv.rs");
include!("attin_refuses.rs");
include!("attext_extract.rs");
include!("attext_dxf_extract.rs");
