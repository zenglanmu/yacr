//! Typed-argument grammars for `MLEDIT`, `-MLEDIT`, `MLEADER`, `MLEADERALIGN`,
//! `MLEADEREDIT` and `TOLERANCE`.
//!
//! Every parser is pure and strict: it admits only the documented tokens and
//! never clamps, defaults or repairs. The command layer re-validates the payload
//! (the two selected lines, the selected MULTILEADERs, the picked point, the
//! spacing, the frame text, the creation options) and owns every semantic refusal
//! (`mledit.*` / `mleader.*` / `mleaderalign.*` / `mleaderedit.*` /
//! `tolerance.*`).
//!
//! * `MLEDIT MERGE|CLOSED|CROSS|TEE <x> <y>` — the closed clean-up spellings;
//! * `MLEDIT OPEN <x> <y>` — split both crossing lines at the intersection;
//! * `MLEDIT BREAK <x1> <y1> <x2> <y2>` — remove the picked band from two
//!   parallel lines;
//! * `-MLEDIT …` — the same grammar under the command-line spelling;
//! * `MLEADER [STYLE <name>] [DOGLEG <length>] [DOGLEGANGLE <degrees>]
//!   [ATTACH <1-3> <0-10>] [TEXTANGLE <mode>] [PATHTYPE LINE|SPLINE]
//!   [CONTENT MTEXT|BLOCK <name>|TOLERANCE] <arrow_x> <arrow_y> <landing_x>
//!   <landing_y> [text…]` — create one leader, optionally from a named
//!   `MLEADERSTYLE`, overriding the style's dogleg length/direction, text
//!   attachment pair, text angle mode, leader path type and annotation content
//!   kind; an empty text creates a content-less leader, and `CONTENT TOLERANCE`
//!   reads the trailing text as the frame string;
//! * `MLEADERALIGN LEFT|RIGHT|CENTER [spacing]` — align and optionally re-space
//!   the selected leaders' text; `MLEADERALIGN DISTRIBUTE [spacing]` — spread
//!   the text X positions evenly between the leftmost and rightmost (or at the
//!   typed pitch from the leftmost); `MLEADERALIGN COLUMN <count> <spacing>` —
//!   arrange the texts on a grid of the given column count and pitch. The three
//!   are alternatives of one invocation and cannot be combined;
//! * `MLEADEREDIT ADD <x> <y>` / `REMOVE <index>`, `PATHTYPE <index>
//!   LINE|SPLINE|INVISIBLE`, `ARROWSIZE <index> <size>`, `BYSTYLE <index>
//!   PATH|ARROW`, `TEXT <text…>` — add a leader line at the typed arrow, remove
//!   one by its 0-based index, set/clear one line's own path type and arrowhead
//!   size, or replace the MTEXT annotation string;
//! * `TOLERANCE <x> <y> <text>` — the frame's lower-left corner plus the
//!   `|`-separated compartment text (spaces inside the text are preserved).
//!
//! `MLEADERCOLLECT` takes no argument and is therefore **not** in
//! [`super::ARGUMENT_SELECTORS`]; it is an ordinary selector whose selection is
//! the whole input.

use cad_app::{
    MLeaderAlignCommand, MLeaderAlignMode, MLeaderAttachment, MLeaderContentSpec,
    MLeaderEditAction, MLeaderEditCommand, MLeaderLineOverrideField, MlEditCommand, MlEditMode,
    ToleranceCommand,
};
use cad_domain::{MLeaderPathType, MLeaderTextAngle, Point3, MAX_CREATED_LEADER_VERTICES};

use super::arguments::{parse_positive_decimal, parse_signed_decimal};
include!("mledit_selector.rs");
