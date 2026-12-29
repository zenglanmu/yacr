//! `DATAEXTRACTION <path.csv>`: the open document's top-level `INSERT` wide
//! table written through the host file channel.
//!
//! The path grammar is quote-aware and the CSV derivation is pure; the command
//! is pinned through the ordinary session funnel with a real file strategy, a
//! failing write and the browser's no-filesystem strategy. The drawing is never
//! modified (no revision, no undo entry) and a refusal writes nothing.

use std::path::{Path, PathBuf};

use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer, Style,
};
use cad_domain::{
    AttributeFlags, AttributeText, AttributeValue, BlockId, DatabaseId, EntityId, LayerId,
    ObjectId, Revision, SemanticGeometry, SpaceId, StyleId, TextAlignH, TextAlignV,
    TextLineSpacing, Transform3,
};
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;

use super::super::super::*;
use super::super::test_support::*;
include!("dataextraction_typed.rs");
include!("dataextraction_viewer.rs");
