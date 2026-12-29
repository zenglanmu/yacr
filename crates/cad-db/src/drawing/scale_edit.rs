//! Post-import write for the drawing's **named annotation scales**
//! (`ACAD_SCALELIST`).
//!
//! The importer fills the table through
//! [`DrawingDatabaseBuilder::insert_scale`](crate::DrawingDatabaseBuilder::insert_scale)
//! and, until this module existed, that was the only writer: `SCALELISTEDIT`
//! could report the rows but every write was a named refusal. This module is the
//! sanctioned post-import path for the three writes AutoCAD's
//! `-SCALELISTEDIT` performs — **create**, **rename** and **delete**.
//!
//! # What a scale row is
//!
//! [`Scale`] is a complete row (`id`, `name`, `paper_units`, `drawing_units`),
//! unlike a layer or a block, which carry an attribute row beside them. So a
//! [`ScalePatch`] is just the before/after row pair and no second table has to be
//! kept in step.
//!
//! # Name rules
//!
//! A scale name is **not** a symbol-table name: AutoCAD's scale names are ratio
//! spellings such as `1:100` or `1" = 1'-0"`, so the layer/style illegal-character
//! set (which forbids `:` and `"`) must **not** be applied here. The rules are:
//!
//! * trimmed, non-empty, single line (no control characters);
//! * unique **case-insensitively** across the final table — the resolution rule
//!   [`DrawingDatabase::scale_by_name`] uses is exact-then-case-insensitive, so
//!   two rows whose names differ only by case would resolve ambiguously;
//! * a ratio whose two components are **finite and positive**. A zero or
//!   negative component cannot produce a usable factor, and
//!   [`Scale::factor`] deliberately falls back to `1.0` for imported data — a
//!   *new* row must not enter that fallback.
//!
//! # A rename cascades, and the database owns the cascade
//!
//! A scale **name** is stored in two other places:
//!
//! * [`ActiveAnnotationScale::name`] (the `CANNOSCALE` header value), the
//!   drawing-global active annotation scale;
//! * [`AnnotativeScaleOverride::scale`](crate::AnnotativeScaleOverride), the
//!   per-scale placement override an annotative entity carries for each imported
//!   context leaf.
//!
//! Renaming the row without retargeting both would leave dangling name
//! references that the exporter would write and a later read would resolve to
//! no scale (silently degrading to the header's fallback factor). The cascade is
//! therefore part of the same mutation as the row write, exactly like
//! `RENAME LINETYPE`'s layer/entity cascade. Every entity whose override was
//! retargeted is published as an `Update` with [`ChangeMask::STYLE`], so its
//! display representation is rebuilt.
//!
//! # A delete is refused while a name reference survives
//!
//! Both reference stores above are counted before the first mutation and the
//! delete is a named refusal (`scalelistedit.in_use`) when either is non-empty.
//!
//! There is deliberately **no** viewport or plot-settings reference check: this
//! build's [`PaperViewport`](crate::PaperViewport) stores a model↔paper
//! *transform* and [`PlotSettingsRecord`](crate::PlotSettingsRecord) stores the
//! raw `scale_numerator`/`scale_denominator` pair, so neither holds a scale
//! **name**. Deleting a row therefore cannot invalidate a viewport or a plot
//! setting, and the command layer says so instead of pretending to check them.
//!
//! # One revision, one `ChangeSet`
//!
//! The row write and the cascade raise the revision once and publish one
//! [`ChangeSet`]. Like the other header/table writes in this build, the module
//! records **no undo step**: `cad-history` has no scale-row patch kind, so the
//! command layer declares the write non-undoable rather than fabricating a
//! history entry that could not be replayed.

use cad_domain::*;

use super::DrawingDatabase;
use crate::change::{ChangeMask, ChangeSet, ObjectChange};
use crate::scope::{ChangeScope, TableKind};
use crate::tables::{ActiveAnnotationScale, Scale};
include!("scale_patch.rs");
