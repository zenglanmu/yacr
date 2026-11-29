#![allow(unused_imports, unused_macros)]
use std::collections::HashMap;
use std::sync::Arc;

use cad_domain::{CadError, CadResult, Point3, TextAlignH, TextAlignV, TextLineSpacing};
use ttf_parser::OutlineBuilder;

use crate::shx::ShxFont;

use super::faces::{normalize_key, parse_face, stem_of, FaceData};
use super::finalize::{dedupe_issues, finalize_text, FinalizedText};
use super::layout::{layout_parsed, MeasuredRun};
use super::model::{ShapedText, TextFormatIssue, TextRun};
use super::mtext::parse_mtext;
use super::text_issue;

pub(crate) mod new;
mod outline;
mod resolved_face;
pub(crate) use outline::{layout_glyphs, OutlineToPolylines};
pub use resolved_face::FontEngine;
pub(crate) use resolved_face::ResolvedFace;
