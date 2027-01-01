//! `MLEADERALIGN`, `MLEADEREDIT` and `MLEADERCOLLECT`: real 2D edits of the
//! stored MULTILEADER model.
//!
//! All three commands use the **existing** `MultiLeaderGeometry` definition
//! (style snapshot, `MLeaderText`, `MLeaderRoot`s, `MLeaderLine`s): no new
//! geometry variant is introduced. Each edit rebuilds the definition through the
//! single constructor ([`MultiLeaderGeometry::new`]), which re-derives the
//! display from `style + text + roots + lines`, so a stored display can never
//! disagree with the definition.
//!
//! ## `MLEADERALIGN <LEFT|RIGHT|CENTER> [spacing]`
//!
//! The current selection is the object input (at least two model-space
//! MULTILEADERs with text content). The target X is the minimum (`LEFT`), maximum
//! (`RIGHT`) or the midpoint of the two extremes (`CENTER`) of the selected
//! leaders' **existing** text X positions. With an explicit `spacing`, the texts
//! are additionally re-spaced top-to-bottom at that pitch, anchored on the
//! topmost current text Y; without it, every current Y is kept.
//!
//! ## `MLEADERALIGN DISTRIBUTE [spacing]`
//!
//! A bounded subset of AutoCAD's `Distribute` option (which, interactively, spaces
//! content evenly between two picked points — this build has no pick step, so the
//! endpoints are the selected texts themselves). The selected leaders are ordered
//! left-to-right by their **existing** text X (ties keep the selection order; the
//! order is stable and deterministic). Without `spacing`, the leftmost and
//! rightmost text X stay fixed and the intermediate X positions are interpolated
//! at equal gaps `(max - min) / (n - 1)`. With `spacing`, the leftmost text X is
//! the anchor and every rank steps by that positive pitch (`min + spacing * rank`);
//! the rightmost text may then move. Every current Y is kept. Sorted X order means
//! the leader that was leftmost is rank 0 and the one that was rightmost is rank
//! `n - 1`; two leaders without a pitch are already at their own extremes, so
//! `DISTRIBUTE` is the declared no-op (`mleaderalign.unchanged`).
//!
//! ## `MLEADERALIGN COLUMN <count> <spacing>`
//!
//! A **declared extension** of this build: the 2026 AutoCAD `MLEADERALIGN` Options
//! prompt offers `Distribute` / `Make leader segments parallel` / `Specify
//! spacing` / `Use current spacing` (column arrangement belongs to
//! `MLEADERCOLLECT` in AutoCAD). Here `COLUMN` arranges the selected annotation
//! texts on a grid of `<count>` columns at a uniform `<spacing>` pitch (finite,
//! strictly positive): leaders are ordered top-to-bottom by their existing text Y
//! (ties keep the selection order), the grid's top-left cell is `(minimum current
//! text X, maximum current text Y)`, and rank fills the rows row-major —
//! `column = rank % count`, `row = rank / count`, target
//! `(anchor_x + column * spacing, anchor_y - row * spacing)`. A leader already on
//! its grid cell is not rewritten; if all are, the command is the declared no-op
//! (`mleaderalign.unchanged`, no transaction). `<count>` must be between `1` and
//! the number of selected leaders (`mleaderalign.column_count` otherwise); the
//! pitch is mandatory (`mleaderalign.spacing` when absent or non-positive).
//!
//! The four modes are alternatives of one invocation — they cannot be combined
//! (`MLEADERALIGN DISTRIBUTE LEFT` is outside the grammar and refused as
//! `mleaderalign.argument`), matching the single-choice Options prompt.
//!
//! Each moved leader keeps its **arrow position** (the first vertex of every
//! leader line) fixed and translates the annotation: the remaining leader
//! vertices, every root's landing point and the text location all move by the
//! same delta. That is a real leader reshape, not a whole-entity move.
//!
//! ## `MLEADEREDIT ADD <x> <y>` / `REMOVE <index>`
//!
//! `ADD` appends one leader line to the first root, from the typed arrow position
//! to that root's existing dogleg vertex (the last vertex of its first line), so
//! the derived dogleg is exactly the same as the sibling lines'. `REMOVE` drops
//! one line by its 0-based index. It may empty a root — that root then keeps its
//! landing point and dogleg length (`LEADER` `40`/`11`) and draws no leader line,
//! which the `LEADER{}` record can carry on export (no `LEADER_LINE{}` child).
//! The only structural floor is the multileader itself: its **last** remaining
//! line is refused by name (`mleaderedit.last_line`), because
//! [`MultiLeaderGeometry::new`] requires at least one line.
//!
//! ## `MLEADEREDIT ADDVERTEX <line> <index> <x> <y>` / `REMOVEVERTEX <line> <index>`
//!
//! Per-**vertex** edits of one leader line's stored path
//! `[arrow, bends…, dogleg_start]`, never whole lines (`ADD`/`REMOVE` keep that
//! meaning). `ADDVERTEX` inserts one finite, coplanar bend at a 0-based index in
//! `1..=len-1` (strictly after the arrow, at/before the derived dogleg start);
//! `REMOVEVERTEX` removes one **interior** vertex. The first (arrow) and last
//! (derived dogleg start) vertices are structural and refused by name
//! (`mleaderedit.vertex_endpoint`): the dogleg start is what connects to the
//! root's landing point and text, so removing a middle vertex reconnects its
//! neighbours — when it was the last bend, the previous bend now connects
//! directly to the dogleg start — while the root landing, dogleg start and text
//! stay unchanged. Both edits rebuild through [`MultiLeaderGeometry::new`], so
//! the display follows the line's own path type with the creation rule
//! (`LINE` polyline through the vertices; `SPLINE` B-spline with degree
//! `min(3, n-1)`). Refusals: `mleaderedit.vertex` (non-finite),
//! `mleaderedit.plane` (off the line plane), `mleaderedit.vertex_index`
//! (insert index outside `1..=len-1`), `mleaderedit.vertex_endpoint` (removing
//! the arrow or dogleg start), `mleaderedit.vertex_degenerate` (a new
//! consecutive coincidence) and `mleaderedit.vertex_budget` (above the
//! 1024-vertex model bound; the creation budget of 64 stays the creation input
//! bound).
//!
//! ## `MLEADEREDIT PATHTYPE <index> LINE|SPLINE|INVISIBLE`
//!
//! Sets one line's **own** path type (`LEADER_LINE 170`) and stamps override word
//! (`93`) bit `1`. DXF carries that override per line and the exporter writes both
//! verbatim, so the requested path survives a reload instead of re-resolving from
//! the entity/style value. `INVISIBLE` is admitted: it is a real per-line DXF
//! state (the line draws no path and no arrowhead) and the display honours it.
//!
//! ## `MLEADEREDIT ARROWSIZE <index> <size>`
//!
//! Sets one line's **own** arrowhead size (`LEADER_LINE 40`) and stamps override
//! word bit `16`. The size must be finite and strictly positive
//! (`mleaderedit.arrowhead_size`); a stored per-line `0` has no unambiguous
//! meaning in the format — this display would draw no arrowhead, AutoCAD's own
//! reading is unverified — so it is refused rather than guessed.
//!
//! ## `MLEADEREDIT BYSTYLE <index> PATH|ARROW`
//!
//! Clears the line's override bit (`1` / `16`) and re-stamps the stored value from
//! the resolved style snapshot, so the entity/style value applies again and the
//! field never keeps a stale value. Without it the override word would be
//! one-way: a line forced to `SPLINE` could never follow its style again.
//!
//! ## `MLEADEREDIT TEXT <text…>`
//!
//! Replaces the annotation string of every selected leader's MTEXT content through
//! the same single write path `TEXTEDIT` uses
//! (`MultiLeaderGeometry::with_text`), which rebuilds the derived display from
//! the new string. The newline policy is the shared `text_policy` rule
//! (`\r\n`/`\r`/`\n` → `\P`, every other code verbatim), an empty/whitespace
//! draft is `mleaderedit.text`, the length bound is the shared
//! `MAX_TOOL_TEXT_CHARS` (`mleaderedit.text_too_long`) and a string the leader
//! already stores is the declared no-op. Content-less, block and tolerance
//! leaders have no replaceable string model and are refused by name
//! (`mleaderedit.content`).
//!
//! Every action edits **one stored definition per selected leader** and stages all
//! of them in one transaction / one undo step; a refusal on any selected leader
//! refuses the whole command and writes nothing. An action whose requested state
//! a leader already stores is a declared no-op (`mleaderedit.unchanged`, no
//! transaction).
//!
//! The other per-line data this build stores is **not** editable here and is not
//! silently dropped, because it has no editable semantic model: per-line colour /
//! linetype / lineweight and the break records live in the opaque `reserved` bag as
//! verbatim source data, and the custom arrowhead **block** handle (`341`) names a
//! block this build cannot create or reference. The typed grammar therefore refuses
//! those tokens by name (`mleaderedit.argument`) instead of accepting a value it
//! could not write.
//!
//! ## `MLEADERCOLLECT`
//!
//! Collects two or more selected MULTILEADERs into **one**: all roots and leader
//! lines are concatenated, the annotation strings are joined with `\P` (MTEXT's
//! paragraph break) and the first leader's style snapshot/plane/attachment is
//! used. Every collected root's landing point is retargeted to the base text
//! position, because a multileader carries exactly one annotation. The sources
//! are deleted and the collected leader inserted in one transaction / one undo
//! step.
//!
//! A differing style, `90` override mask or plane frame is **accepted**, not
//! refused — collecting is what the command is for — and nothing is lost
//! silently:
//!
//! * the per-line **path type** (leader-line `170` with override word `93` bit
//!   `1`) and **arrowhead size** (`40` with bit `16`) of every collected line are
//!   carried as per-line overrides whenever they differ from the base snapshot,
//!   so those lines keep the appearance they had in their own leader;
//! * the fields with **no per-line group in DXF** (annotation text height
//!   `CONTEXT_DATA 41`, landing gap `145`, text style `343`, entity scale `45`)
//!   and the one plane frame (`110`/`111`/`112`/`297`) are adopted from the base
//!   leader, and the report names every adopted value and the entity it came
//!   from (`mleadercollect.style_adopted` / `mleadercollect.plane_adopted`);
//! * stored `reserved` data (break pairs, background fill, columns) still
//!   refuses by name: it is per-source data with no merge semantics, and writing
//!   a base root's break indices onto merged lines would be a lie.
//!
//! Every refusal is named (`mleaderalign.*`, `mleaderedit.*`,
//! `mleadercollect.*`), happens before anything is staged, and the whole edit is
//! all-or-nothing.
#![allow(unused_imports, unused_macros)]
use super::mleader_collect::{
    effective_line_arrowhead, effective_line_path, same_measure, CollectAdoption,
};
use super::mleader_line_override::{
    clear_line_override, line_index_refusal, set_line_arrowhead_size, set_line_path_type,
};
use super::*;
use crate::app_extended_w9_reports::text_explode::{replace_entities, ProducedEntity};
use crate::command_payload::{MLeaderAlignMode, MLeaderEditAction};
use cad_db::DbEntity;
use cad_domain::{
    MLeaderContent, MLeaderContentKind, MLeaderLine, MLeaderReserved, MLeaderText,
    MultiLeaderGeometry, MultiLeaderParts,
};

mod add_leader_line;
mod mleader_collect;
mod mleader_edit_eps;
mod set_leader_text;
mod vertex_edit;
pub(crate) use add_leader_line::{
    add_leader_line, has_reserved_breaks, parts_of, remove_leader_line, reserved_is_empty,
};
pub(crate) use mleader_collect::{edit_leader_lines, move_annotation, resolve_leader};
pub(crate) use mleader_edit_eps::{invalid, unsupported, ResolvedLeader, MLEADER_EDIT_EPS};
pub(crate) use set_leader_text::set_leader_text;
pub(crate) use vertex_edit::{add_leader_vertex, remove_leader_vertex};
