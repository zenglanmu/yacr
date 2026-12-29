//! The typed P3 option lines (`OVERKILL`, `REVCLOUD`, `WIPEOUT`, `TEXTMASK`,
//! `TXT2MTXT`) at the router boundary.
//!
//! Each form is an **argument of its canonical selector**, never a new name, and
//! a bare selector keeps the previous payload path. Malformed arguments are
//! refused by their stable grammar reason and record nothing. The dispatch tests
//! drive the real host application through `CadSession::command` so the built
//! payload is what the option-aware entry point actually consumes.

use super::super::super::commands::{
    invalid_overkill_argument_reason, invalid_revcloud_argument_reason,
    invalid_textmask_argument_reason, invalid_txt2mtext_argument_reason,
    invalid_wipeout_argument_reason, parse_overkill_argument, parse_revcloud_argument,
    parse_textmask_argument, parse_txt2mtext_argument, parse_wipeout_argument, RevCloudArgument,
    RevCloudConstruction, TextMaskArgument, Txt2MTextArgument, WipeoutArgument, OVERKILL_SELECTOR,
    REVCLOUD_SELECTOR, TEXTMASK_SELECTOR, TXT2MTXT_SELECTOR, WIPEOUT_SELECTOR,
};
use super::super::super::*;
use super::super::test_support::*;

use cad_app::{OverkillSettings, RevCloudStyle, TextMaskKind, TextOrder, WipeoutFrames};
use cad_domain::Point3;
include!("overkill_grammar.rs");
include!("malformed_option.rs");
