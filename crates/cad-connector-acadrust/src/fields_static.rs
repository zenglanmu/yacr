//! Field host import accounting (`AcDbField`).
//!
//! A `TEXT`/`MTEXT` host whose field wiring is one `_text` container with
//! direct, non-nested children is imported as a `tables/fields.json` row: the
//! template, each child's evaluator/code/format/evaluation option and the
//! cached display spans. Its cached display text is kept verbatim (fields are
//! never evaluated during import) and the host stays `Partial`, because
//! automatic update is not modeled: only an explicit `UPDATEFIELD` evaluates
//! the supported AcVar Date/Document-summary subset.
//!
//! `ATTRIB`/`ATTDEF` and TABLE-cell fields are still static-only: they keep
//! the cached display text, report `import.field_static` and downgrade the
//! host to `Partial` without writing a field row.
//!
//! Unknown evaluators and broken field wiring (a dangling handle, a missing
//! `_text` container, or a cached display that no longer matches the template)
//! get their own stable diagnostics instead of being folded into the plain
//! static notice. The report is aggregated once per import so a drawing with
//! many field hosts cannot flood the diagnostics list.

use super::*;
include!("field_static.rs");
include!("model_field.rs");
