//! The `MLEADER` creation command (ADR 0019 decision F.2, P7c).
//!
//! Split out of `drawing_create.rs` to keep that module inside the code-size
//! limit. This is an inherent method on [`Application`], so the dispatch in
//! `drawing_create.rs` reads exactly like the other create commands.
//!
//! The command is the single construction point: it resolves the drawing's
//! `MLeaderStyle` table (decision D), runs the shared creation **option plan**
//! ([`crate::app_drawing::annot_batch::leader::plan_leader_options`] — the same
//! one `QLEADER`/`LEADER` use), asks [`MultiLeaderGeometry::created`] for the
//! definition (one root, one line, two vertices in the legacy form; the typed
//! `PATH <count> …` option adds bends for a multi-vertex line) and inserts one
//! `AcDbMultiLeader` through the shared create funnel — one transaction, one undo
//! step, the active layer. A refusal opens no transaction, so the drawing and the
//! history are untouched.
//!
//! ## Options (the modelled subset of AutoCAD's `Options` sub-prompt)
//!
//! * **leader type** — the resolved style's path type is honoured: a
//!   straight-segments style creates the derived two-vertex line, a **spline**
//!   style stores the spline path type (the definition is derived by the one
//!   [`MultiLeaderGeometry::created`] rule and only its stored path type is
//!   re-stamped, so there is no second derivation). With two vertices a spline and
//!   a straight run are geometrically identical, so the outcome says so
//!   (`mleader.spline_two_vertices`) instead of claiming a bend;
//! * **content kind** — `content` selects the annotation: `CONTENT MTEXT` (the
//!   default) stores MText, an empty text creates a content-less leader, and the
//!   two non-text kinds are `CONTENT BLOCK <name>` (the annotation is an inserted
//!   block, resolved against the drawing's block table — unknown name
//!   `mleader.block_missing`, and the text field must be empty or
//!   `mleader.block_text_unexpected`) and `CONTENT TOLERANCE` (the text field is
//!   the `|`-separated feature-control frame string, drawn by the same frame rule
//!   the `TOLERANCE` command uses). All four kinds are stored, drawn and written
//!   to entity `172` / style `170`; a text-bearing kind is bounded by the shared
//!   `tool.text_too_long` rule;
//! * **maximum points** — the legacy `QLEADER MAXPOINTS` plan is still the
//!   two-coordinate ceiling
//!   [`MAX_CREATED_LEADER_POINTS`](crate::app_drawing::annot_batch::leader::MAX_CREATED_LEADER_POINTS)
//!   (a higher request is the named `mleader.option_max_points` refusal). The
//!   typed `MLEADER ... PATH <count> <x1> <y1> …` form supplies a multi-vertex
//!   list (`bends` in the payload, 2..=64 points, named `mleader.point_budget`
//!   outside it); `LINE` draws the polyline and `SPLINE` a real B-spline with
//!   degree `min(3, n - 1)` (four vertices = cubic);
//! * **arrowhead** — the style's arrowhead size draws it; a style that disables the
//!   arrowhead (size `0`) is refused by name (`mleader.option_arrowhead_off`);
//! * **dogleg length** — `dogleg_length` overrides the style's landing distance
//!   for the created root; it lands on the root's `LEADER 40` and the dogleg
//!   start vertex is derived from it, so it round-trips
//!   (`mleader.options_applied`);
//! * **dogleg direction** — `dogleg_angle` (radians about `+Z`, the direction the
//!   dogleg travels toward the annotation) replaces the arrow/text side
//!   derivation; it lands on the root's `LEADER 11` and round-trips;
//! * **attachment pair** — `attachment` sets the horizontal (`179` /
//!   `CONTEXT_DATA 171`) and vertical (`173` / `CONTEXT_DATA 174`) text
//!   attachment codes; both are written verbatim, so they round-trip.
//! * **style selector** — `style_name` resolves that `MLEADERSTYLE` row instead
//!   of the session's current style; an unknown name is the named
//!   `mleader.style_missing` refusal and writes nothing;
//! * **text angle type** — `text_angle` is the DXF **mode** (`PARALLEL` `0`,
//!   `HORIZONTAL` `1`, `OPTIMIZED` `2`), stored on the entity's `174` with the
//!   `0x2000` override bit when it differs from the style's `175`;
//! * **content-less creation** — an empty text stores `MLeaderContent::None`
//!   with no annotation (arrow, leader line and dogleg only), the real AutoCAD
//!   case; the entity content kind `172` is written verbatim and the `0x400`
//!   override bit is set only when it differs from the style's `170`.
//!
//! ## The four content kinds (they are all creatable)
//!
//! | `CONTENT` token | entity `172` | stored payload | drawn |
//! |---|---|---|---|
//! | `MTEXT` (default) | `2` | [`cad_domain::MLeaderText`] | the annotation string |
//! | (empty text) | `0` | none | arrow, leader line, dogleg |
//! | `BLOCK <name>` | `1` | [`cad_domain::MLeaderBlockContent`] | the block instance, its **base point** on the content point (`T·R·S·T(−base)`, the `INSERT` rule) |
//! | `TOLERANCE` | `3` | [`cad_domain::MLeaderToleranceContent`] | the feature-control frame |
//!
//! Block content needs a real `BLOCK_RECORD` in the output, so `SAVE` writes the
//! definition too and refuses (flattening the leader with a named reason) when
//! the definition cannot be written. Tolerance content is `172 = 3` plus the
//! `CONTEXT_DATA` text fields; acadrust 0.6.8's DXF **reader** reports `172 = 3`
//! as "no content", so a reload resolves the kind from the `MLEADERSTYLE 170`
//! record the same writer sets to `3` (see `cad-connector-acadrust`'s multileader
//! module docs).
//!
//! Deliberate subset (see [`crate::CommandId::MLeader`]): the legacy typed line
//! has exactly two coordinates and creates two vertices
//! ([`MAX_CREATED_LEADER_POINTS`]); the **multi-vertex** form is the typed
//! `PATH <count> <x1> <y1> … <xcount> <ycount>` option (count 2..=64, the first
//! point is the arrow, the last the landing point and the points between are
//! typed bends; `bends` on the payload). A created line's vertices are stored
//! verbatim in the DXF `LEADER_LINE` vertex list and the domain `MLeaderLine`,
//! so the 64-point bound is an **input** limit, not a model limit; more leader
//! *lines* still come from `MLEADEREDIT ADD`.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::annot_batch::leader::{
    check_leader_points, options_report, plan_leader_options, plan_leader_options_with_path,
    MAX_CREATED_LEADER_POINTS,
};
use crate::command_payload::MLeaderContentSpec;
use cad_domain::{
    MLeaderContentKind, MLeaderCreateContent, MLeaderCreateOptions, MLeaderPathType,
    MultiLeaderGeometry, MultiLeaderParts, MASK_CONTENT_TYPE, MASK_TEXT_ANGLE,
};
// `MLEADERSTYLE SET <name>` writes `SessionState::current_mleader_style`, so
// creation reads the session name (default `Standard`, which the builder pins).
// A missing row is a named refusal rather than a silent fallback.

mod create_mleader;
mod resolve_mleader_content;
pub(crate) use create_mleader::{
    create_options_report, created_content_code, with_created_adjustments,
};
