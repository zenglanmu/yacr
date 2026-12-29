//! Vendor entity extraction for the WebView plugin pass.
//!
//! Tianzheng objects reach us in two shapes:
//!
//! * `EntityType::Unknown` with a `TCH_*` DXF name — every TCH object the reader
//!   could not model. `raw_dwg_data` is the **merged** DWG record (type prefix +
//!   common data + main + text + handle streams).
//! * `ACAD_PROXY_ENTITY` whose `class_id` (or R2004+ `dxf_subclass`) names a
//!   `TCH_*` class. `payload` / `text_payload` already hold the original class
//!   body and strings; this is the shape R2000 drawings saved without the
//!   Tianzheng ARX use.
//!
//! This module only copies bytes. It never interprets the TCH layout: the plugin
//! does. Records are bounded and sorted by handle, and every split failure is
//! counted so the import report can say how many were skipped.
//!
//! # Stream split
//!
//! `raw_dwg_data` is one merged blob. The DWG record layout is:
//!
//! ```text
//! [object type][common data][main][text][flag/size][handles]
//! ```
//!
//! For R2010+ the handle-stream length is the record framing's MC value
//! (`dwg_handle_bits`), so `handle_start = total_bits - handle_bits`. For
//! R2007 the RL after the object type is the handle start. Pre-R2007 text is
//! inline in main. `DwgBitReader::set_position_by_flag` gives the text start and
//! `text_stream_remaining_bits()` gives its exact bit length, which is why the
//! split does not guess byte boundaries.

use std::collections::{HashMap, HashSet};

use acadrust::document::CadDocument;
use acadrust::entities::{EntityCommon, EntityType, ExtendedEntityData};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::io::dwg::dwg_stream_readers::object_reader::DwgObjectReader;
use acadrust::io::dwg::dwg_version::DwgVersion;
use acadrust::types::DxfVersion;
use acadrust::xdata::XDataValue;
include!("max_vendor.rs");

// The record shape is part of the format-neutral import contract: the import
// copies bytes and the host/plugin decodes them, so the type lives in
// `cad-connector-core` and is re-exported here unchanged.
pub use cad_connector_core::{VendorRecord, VendorSource, VendorXData};
include!("copy_bits.rs");
