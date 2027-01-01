//! Typed command lines for the block-attribute family (ADR-0055 M3).
//!
//! The parsers are pure syntax: they return the same [`cad_app`] payload the
//! command layer validates, or `None` outside the grammar. The application is
//! always the semantic authority (unknown block/tag, constants, locked
//! positions, the selection and every limit are re-checked there).
//!
//! Grammar summary:
//!
//! * `ATTDEF` / `-ATTDEF` / `ATTREDEF`
//!   <block> <tag> <default> [PROMPT <text>] [POSITION <x> <y> [<z>]]
//!   [HEIGHT <h>] [ROTATION <degrees>] [STYLE <name>]
//!   [JUSTIFY <left|center|right> <baseline|bottom|middle|top>] [ORDER <n>]
//!   [WIDTH <factor>] [WRAP <width>] [OBLIQUE <degrees>] [CONSTANT]
//!   [INVISIBLE] [VERIFY] [PRESET] [LOCK] [ANNOTATIVE] [BACKWARDS]
//!   [UPSIDE_DOWN] [MULTILINE ON|OFF]`
//!   (`MULTI`/`MULTILINE ON|OFF`; content is the default/value with `\P`)
//! * `ATTEDIT` / `-ATTEDIT` / `ATTIPEDIT` / `GATTE <block> <tag> <value>`
//! * `EATTEDIT <block> <tag>=<value> [<tag>=<value> ...]
//!   [POSITION <x> <y> [<z>]] [HEIGHT <h>] [ROTATION <degrees>]
//!   [STYLE <name>] [JUSTIFY <h> <v>] [WIDTH <factor>]
//!   [OBLIQUE <degrees>] [WRAP <width>] [ANNOTATIVE ON|OFF]
//!   [BACKWARDS ON|OFF] [UPSIDE_DOWN ON|OFF]
//!   [LAYER <name>] [COLOR <token>] [LINETYPE <token>] [LINEWEIGHT <token>]`
//! * `ATTSYNC <block>`
//! * `BATTORDER <block> <tag>,<tag>,...`
//! * `BATTMAN EDIT <block> <tag> [TAG <new-tag>] [PROMPT <text>]
//!   [DEFAULT <text>] [MODES <mode>[,<mode>...]]` and
//!   `BATTMAN REMOVE <block> <tag>`, `BATTMAN APPLY <block>` and
//!   `BATTMAN SETTINGS APPLY ON|OFF`
//! * `ATTDISP NORMAL|ON|OFF`
//! * `ATTEXT` / `-EATTEXT` / `EATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]`
//!   (classic extraction to a file; grammar, template parser and CDF/SDF
//!   writers in `attribute_extract`; the template `C:QUOTE`/`C:DELIM`
//!   directives override the CDF quote character and field delimiter)
//!
//! Blocks, tags and values may be double-quoted when they contain whitespace;
//! an unbalanced quote is outside the grammar.

use cad_app::{
    AttributeAssignment, AttributeCommand, AttributeDefinitionCommand, AttributeDisplayMode,
    AttributeEditCommand, AttributeEditScope, AttributeManagerApplyCommand,
    AttributeManagerEditCommand, AttributeManagerRemoveCommand, AttributeOrderCommand,
    AttributeSyncCommand,
};
use cad_domain::{AttributeFlags, Point3, TextAlignH, TextAlignV};
include!("attdef_selector.rs");

mod attribute_csv;
mod attribute_extract;
mod attribute_extract_directive;
mod attribute_extract_dxf;
include!("parse_attribute.rs");
include!("parse_attribute_display.rs");

use super::arguments::split_quoted_tokens;
include!("attribute_definition.rs");
