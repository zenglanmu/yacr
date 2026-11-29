#![allow(unused_imports, unused_macros)]
use super::finalize::dedupe_issues;
use super::model::{
    MTextProjection, ParsedText, ProjectedChar, ProjectedOrigin, StackedFraction, TextColor,
    TextFormatIssue, TextLine, TextRun,
};
use super::text_issue;

mod caret;
pub(crate) mod new;
mod tab_step;
pub(crate) use caret::{split_fraction, split_relative};
pub use tab_step::{mtext_projection, parse_mtext};
pub(crate) use tab_step::{skip_param_code, MTextParser, ParseState, TAB_STEP};
