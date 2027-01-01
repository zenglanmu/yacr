//! Dynamic text field rows (`tables/fields.json`, `.ymodel` minor 72).
//!
//! A field host is a `TEXT`/`MTEXT` entity whose text was produced from a
//! `_text` template with `%<\_FldIdx N>%` child markers. One row records the
//! template, whether the host is MTEXT (its display escapes backslashes), and
//! each child field in template order:
//!
//! * `start`/`end` — the byte span of the child's cached display inside the
//!   host's current text (the span a UI highlights);
//! * `evaluator`/`code`/`format`/`evaluation_option` — the acadrust field
//!   definition as imported (never rewritten to a made-up evaluator);
//! * `display` — the raw cached display value of that child (for MTEXT the
//!   host text stores its backslashes escaped, so the span length can differ).
//!
//! One `_text` container with direct children is modeled. A direct child may
//! itself carry nested children (an `AcExpr` field's operand fields, stored in
//! `%<\_FldIdx N>%` order); each [`FieldSpan`] carries them as
//! [`FieldChild`] trees with their evaluator/code/format/evaluation option,
//! cached display and their own nested children. Nested children add the
//! optional `children` key to a field object and the `.ymodel` minor 125 tier;
//! a row without nested children omits the key and keeps its older payload.
//! A row is hosted either by a `TEXT`/`MTEXT` entity's own text, an `ATTDEF`'s
//! default value, or one `TABLE` cell / one `INSERT` attribute value
//! ([`FieldHostKind`]); the ATTDEF/table-cell/insert-attribute hosts add the
//! optional `host` key and the `.ymodel` minor 120 tier. Fields whose shape
//! this model cannot represent (for example a nested `_text` container) are
//! refused/diagnosed upstream instead of being flattened into this shape.
//!
//! The row is the persistence contract; it does not evaluate anything. The
//! evaluator lives in `cad-connector-acadrust` (acadrust owns the field
//! language) and updates a row's cached display text through [`FieldRow::with_values`].

use crate::EntityId;
include!("max_fields.rs");
include!("row_round.rs");
include!("field_object_refs.rs");
