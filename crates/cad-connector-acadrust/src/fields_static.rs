//! Field host import accounting (`AcDbField`).
//!
//! A `TEXT`/`MTEXT` host whose field wiring is one `_text` container with
//! direct, non-nested children is imported as a `tables/fields.json` row: the
//! template, each child's evaluator/code/format/evaluation option and the
//! cached display spans. Its cached display text is kept verbatim (fields are
//! never evaluated during import) and the host stays `Partial`, because
//! automatic update is not modeled: only an explicit `UPDATEFIELD` evaluates
//! the supported AcVar Date/Document-summary/AnnotationScale, AcExpr and
//! AcDiesel subsets (an `AcDiesel` child is modeled like any other child).
//!
//! `ATTDEF` fields are modeled on the definition entity itself, and a TABLE
//! cell's `_text` field is modeled on its table entity (host location: cell
//! row/column); `ATTRIB` fields are modeled on the owning `INSERT` (host
//! location: attribute index). Those rows keep the cached display text and
//! leave the host `Partial` (automatic update is not modeled; `UPDATEFIELD`
//! refreshes on demand). Structural shapes this build cannot represent
//! (a non-`_text` cell field, multiple field contents in one cell, a dangling
//! handle) stay static: the cached display text is kept, `import.field_static`
//! or `import.field_malformed` is reported and no row is written.
//!
//! Unknown evaluators and broken field wiring (a dangling handle, a missing
//! `_text` container, or a cached display that no longer matches the template)
//! get their own stable diagnostics instead of being folded into the plain
//! static notice. The report is aggregated once per import so a drawing with
//! many field hosts cannot flood the diagnostics list.

use super::*;
include!("field_static.rs");
include!("model_field.rs");
