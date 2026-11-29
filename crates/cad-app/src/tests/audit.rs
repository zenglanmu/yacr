//! `AUDIT` contract tests: the detect-only report and the provable repairs.
//!
//! Pinned here: a valid drawing in **Fix = No** reports `audit.clean` and changes
//! nothing; a stored invalid entity is reported as `audit.invalid_entity` behind
//! an `audit.summary` (the import builder is deliberately permissive, so this
//! state is constructible through the ordinary builder without bypassing a
//! validated write); the command refuses a payload and a stale document; and
//! every **Fix = No** path is read-only — no revision bump, no `ChangeSet`, no
//! undo entry, no repair.
//!
//! The **Fix = Yes** tests pin the sectioned report (header variables, block
//! definitions, object passes 1 and 2, `Total errors found N fixed M`), the
//! repair of geometry-invalid entities in one transaction / one undo step, the
//! unfixable reference-error path, the Viewer refusal, and the named `AUDITCTL`
//! log refusal.

#![allow(unused_imports, unused_macros)]
use super::*;

mod audit_fix_yes_reports_an_invalid_header_variable;
mod entity;
pub(crate) use audit_fix_yes_reports_an_invalid_header_variable::{
    audit_auditctl_log_is_a_named_refusal,
    audit_fix_no_payload_is_byte_compatible_with_the_bare_command,
    audit_fix_yes_is_refused_in_viewer_mode, audit_fix_yes_reports_an_invalid_header_variable,
};
pub(crate) use entity::{
    a_payload_is_refused_explicitly, a_stale_document_is_refused,
    a_valid_drawing_reports_clean_and_changes_nothing,
    an_invalid_stored_entity_is_reported_and_not_repaired, app_with, app_with_builder,
    assert_ascii, audit, audit_fix_yes_normalizes_fixable_fields_atomically,
    audit_fix_yes_on_a_clean_drawing_reports_a_zero_total,
    audit_fix_yes_reports_reference_errors_it_cannot_repair, audit_with, circle, entity,
    entity_count, line, revision, undo_depth,
};
