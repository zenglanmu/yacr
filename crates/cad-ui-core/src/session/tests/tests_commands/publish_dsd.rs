//! `PUBLISH DSD <path.dsd> PDF <path.pdf>`: the current-drawing subset.
//!
//! The sheet list is read through the host named-file bridge, parsed with
//! `cad_app::dsd`, and published only when every sheet confirms the open
//! `.dwg` document and names a unique non-empty non-model layout with an empty
//! `Setup`. The pages use the DSD sheet order through the existing
//! `export_pdf_layouts_selected` + atomic write path; the drawing is never
//! modified and every refusal happens before rendering/writing.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cad_engine::protocol::StatusMessage;
use cad_engine::render::RenderSessionHandle;
use cad_host::{HostCore, HostResources};
use cad_platform::{FileTarget, NamedFileError};

use super::super::super::*;
use super::super::test_support::*;
include!("publish_dsd_publishes.rs");
include!("publish_dsd_refuses.rs");
