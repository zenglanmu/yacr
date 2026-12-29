//! Typed-argument forms of the 2026-11-07 annotation/group batch:
//! `GROUP`, `-GROUP`, `UNGROUP`, `GROUPEDIT`, `QLEADER`, `LEADER`, `TEXTFIT`
//! and `HATCHSETORIGIN`.
//!
//! Each is an **argument form of its base selector**, not a second command:
//! `-GROUP` normalises onto `GROUP` before this module sees it, and every other
//! selector keeps its one [`CommandId`]. The selection (where relevant) is still
//! the input; this module only parses the typed argument and dispatches the
//! matching [`CommandPayload::Annotation`].
//!
//! A bare selector keeps the name-only funnel. For `GROUP` that funnel is the
//! read-only list; for `UNGROUP`/`GROUPEDIT`/`TEXTFIT`/`HATCHSETORIGIN` the
//! application refuses it with `*.needs_*`, never a fabricated argument. An
//! argument outside a grammar is refused before IPC with
//! [`invalid_annot_argument_reason`] and changes nothing.
//!
//! Group names are one non-whitespace token in this build (a space-separated
//! name would make `GROUPEDIT <name> ADD` ambiguous). `LEADER`/`QLEADER` text is
//! the whole trimmed remainder and may contain spaces (or be empty: an empty
//! text is a content-less leader, and `CONTENT BLOCK` requires it).

use cad_app::{
    AnnotationBatchPayload, CenterArm, CenterEditPayload, CenterLineCommand, CenterMarkCommand,
    CommandId, CommandPayload, ExtendedCommandId, GroupCommand, GroupEditCommand,
    HatchOriginCommand, LeaderCommand, MLeaderContentSpec, SlotCenterMode, TextFitCommand,
};

use super::diagnostics::cad_error_text;
use super::CadSession;
include!("centermark_selector.rs");
