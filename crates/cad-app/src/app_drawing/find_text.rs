//! `-FIND` / `FIND` (2026-11-07): report or replace text across the whole
//! drawing — model space and every paper-space layout.
//!
//! Search is a plain substring of what the viewport draws, ASCII
//! case-insensitive by default and **case-sensitive** when the session
//! `FINDMATCH` token is ON ([`crate::session_state::DraftingExtras::find_match_case`]).
//! The comparison mode is one flag threaded through every channel below, so the
//! report and the replace always agree. Every text channel is matched on the
//! **plain-text projection** of its stored value: MTEXT, a text-bearing
//! MULTILEADER (which stores the same `\P`/`\f…;` markup), single-line
//! `AcDbText` (and ATTRIB/ATTDEF, which the
//! importer stores as `Text` geometry) and table cells — because
//! `cad-representation`'s provider shapes all of them through the same
//! `parse_mtext` (see [`mtext_preview_text`]; a table's display children are
//! `SemanticGeometry::Text` values built by `TableGeometry::display`). The
//! projection is produced by that *same* tokenizer
//! ([`cad_representation::mtext_projection`]): formatting runs contribute no
//! characters, `\P`/`\N`/`^J`/literal newlines are one `'\n'` each, and escapes
//! (`\~`, `%%d`, `\U+XXXX`, `\S`) contribute the character they draw. A needle
//! that only exists in the markup (`\fArial|b1;`, `|b1;`) is therefore **not** a
//! match, and a hit is reported with its plain-text context.
//!
//! ## Traversal and the report
//!
//! Model space is searched first, then each layout in layout-id order (its
//! entities are those whose `SpaceId` is `Paper(layout)`). The `find.result`
//! message keeps the total and the per-entity ids but groups them per space
//! (`model space: 2 match(es) (ids: 13, 14) ; layout 'Sheet1': 1 match(es)
//! (ids: 21)`) so a hit's layout is visible, and still names the matched table
//! cells and shows the first plain-text preview.
//!
//! Text stored **inside block definitions** is a declared, read-only channel: it
//! is searched and **named** in the report with its per-block count
//! (`.block definition 'Frame': 1 match(es)`), but `FIND` never edits it. One
//! definition's text is shared by every INSERT in every space, so a replace there
//! would silently rewrite geometry the user never selected, and anonymous
//! definition blocks hold derived content (dimension/table/hatch displays) that
//! other channels own. `BEDIT` is the channel for that edit, not `FIND`.
//!
//! ## `FINDINCLUDE` scope
//!
//! The session token `FINDINCLUDE` decides whether that block channel is
//! searched at all. ON (AutoCAD's default) searches local block definitions and
//! the blocks a **loaded** external reference materialized, naming the latter as
//! `external reference 'STRUCT'`. OFF searches model space and every layout
//! only, and the report says `block-definition and external-reference text
//! excluded by FINDINCLUDE OFF` — a scope decision, never an empty result that
//! reads as "no such text". An external reference whose content was not attached
//! (missing, refused path, browser without a host bridge, cycle, overlay skipped,
//! unsupported, or a reference with no block) has no text in the model at all, so
//! it is **named with its recorded status** rather than silently missed; that
//! naming is independent of the token.
//!
//! Each projected character carries the byte range of the markup that produced
//! it, so a replace can rebuild the markup instead of rewriting the whole
//! value: the replacement is inserted at the **first** matched character's byte
//! range, every other matched character's own bytes are deleted, and every byte
//! in between — `\f…;`, `\H…;`, `{`/`}` — is copied verbatim. A hit that spans
//! two runs therefore lands where it starts (that run's codes are before the
//! match, so they still apply) and deletes the matched characters of the later
//! run *without touching that run's codes*, which keep styling what follows. A
//! single inserted string cannot honestly carry two formats, so the format at
//! the match start wins and no run's codes are rewritten or dropped. The inserted
//! text is escaped (`\`, `{`, `}` and line breaks), so a replacement cannot
//! inject control content.
//!
//! Two things are refused by name instead of being written approximately:
//! a match that covers only **part** of a structured code (`\S…;` stacked
//! fraction, `^I` tab) — `find.mtext_partial_code` — because neither grammar has
//! a partial form, and a replacement the control-content grammar would draw as
//! something other than the typed text (`%%d`, `^I`, …) —
//! `find.mtext_replacement_not_literal`. Replacing **all** of a structure's
//! drawn text is allowed and stored as literal text.
//!
//! A MULTILEADER's string is reached through
//! [`cad_domain::MultiLeaderGeometry::text`] and replaced with
//! [`cad_domain::MultiLeaderGeometry::with_text`], which rebuilds the derived
//! display; a TEXT/MTEXT keeps every other field of its `Text` geometry.
//!
//! ## One step, all spaces
//!
//! `-FIND` is report-only. `FIND <needle>` reports; `FIND <needle> => <text>`
//! replaces every occurrence on every match in **one** transaction / one undo
//! step — every space is planned first and only then staged, so a refusal (a
//! named code refusal, a locked layer, a failed validation) writes nothing in
//! **any** space and records no undo entry. A single-line target (`AcDbText`,
//! table cell) refuses a replacement containing `\r`/`\n`
//! (`text.single_line_newline`); MTEXT/MULTILEADER store line breaks as `\P` via
//! the one policy in [`super::text_policy`].

#![allow(unused_imports, unused_macros)]
use super::find_xref::{collect_xref_sources, XrefSourceNote};
use super::*;
use cad_domain::{MLeaderContentKind, SemanticGeometry};
use cad_representation::mtext_projection;
use cad_representation::text::ProjectedOrigin;
use text_policy::{has_line_break, newlines_to_paragraph_breaks};

mod id_list;
mod preview_chars;
mod replace_in_entity;
pub(crate) use id_list::{
    clip, contains, drawn_replacement, escape_mtext_insertion, id_list, mtext_preview_text,
    occurrences, push_mtext_escaped, replace_mtext_markup, report_outcome, stores_mtext_markup,
    structure_of, PARTIAL_CODE,
};
pub(crate) use preview_chars::{
    collect_block_hits, collect_hits, find_hits, space_groups, FindHit, FindSpace, PREVIEW_CHARS,
};
pub(crate) use replace_in_entity::{preview, replace_in_entity};
