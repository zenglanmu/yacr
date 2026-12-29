//! `PUBLISH PDF <path.pdf> [layout...]`: the selected paper layouts become one
//! multi-page PDF through the `EXPORTPDF` renderer/write path. The drawing is
//! never modified; every refusal writes nothing and leaves an existing target
//! untouched. Bare `PUBLISH`, `-PUBLISH` and the other batch-publish forms keep
//! their named refusals.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cad_engine::protocol::StatusMessage;
use cad_engine::render::RenderSessionHandle;
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;

use super::super::super::*;
use super::super::test_support::*;
use crate::session::publish::parse_publish_argument;
use crate::shell::check_command;
include!("publish_pdf.rs");
include!("publish_pdf_refuses.rs");
