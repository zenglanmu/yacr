//! `AUDIT`: report invalid stored entities, and (on `Fix = Yes`) repair the
//! provably repairable ones.
//!
//! ## The prompt and the two modes
//!
//! AutoCAD asks **`Fix any errors detected? [Yes/No]`**, default **No**. The
//! answer is the typed [`AuditRequest`] payload; `CommandPayload::None` is the
//! default **No**.
//!
//! * **No** — the detect-only report, byte-compatible with the original v1: one
//!   `audit.clean` diagnostic on a clean drawing, or an `audit.summary` followed
//!   by one `audit.invalid_entity` per stored entity that fails
//!   [`cad_db::validate_entity`]. Nothing is repaired, rewritten or deleted; the
//!   command is read-only (no transaction, revision bump or undo entry).
//! * **Yes** — the documented report structure: a header-variable pass, a block
//!   definition pass, object pass 1 (identity/references) and object pass 2
//!   (geometry), the repairs, and a final
//!   `Total errors found N fixed M` diagnostic. Each repair is reported with the
//!   entity id and the action taken; the batch is one transaction.
//!
//! ## What is actually repairable
//!
//! A repair is written only when the database's own write validator
//! ([`cad_db::validate_entity`]) **accepts the repaired row** — the authority
//! proves repairability, so there is no second error catalogue here. Two
//! normalizations meet that bar:
//!
//! * an `EntityId`/`ObjectId` disagreement is normalized to the documented shared
//!   value (the importer allocates both from one counter);
//! * a `TEXT`/`MTEXT` run whose stored wrap width is non-finite or `<= 0` gets
//!   `wrap_width: None`, the documented "no wrap" form.
//!
//! Everything else the validator rejects is **not repairable** here and is
//! reported only: degenerate geometry (a zero-length LINE, a zero radius, an
//! empty polyline — there is no canonical value to write back), a missing
//! layer/layout/block reference, a missing block name, an inconsistent block
//! member list, and a non-finite or non-positive header variable. Recreating a
//! missing layer or renaming a block would invent data; RECOVER is out of scope.
//!
//! ### Why a repair is not an undo step
//!
//! The project's undo path restores the recorded *before* row through the same
//! validated write path (`cad-db`'s `apply_drawing_changes…`). A repaired row's
//! before-state is invalid **by definition** (that is why AUDIT found it), so an
//! undo step could never be applied: it would be refused by the validator midway
//! through the history. The repair is therefore applied atomically in one
//! transaction and **not** placed on the undo stack, and the command says so
//! (`audit.repairs_not_undoable`). Deleting invalid entities as a "purge" would
//! hit the exact same undo wall, which is why this build repairs fields instead.
//!
//! ## Previous selection set
//!
//! AutoCAD places the objects with errors in their **current space** into the
//! `Previous` selection set. This build has no `Previous` set, so the mapped
//! behaviour is: when at least one error object exists in the current space, the
//! session selection is replaced by those objects (the still-existing ones after
//! a repair). A clean audit leaves the selection untouched.
//!
//! ## `AUDITCTL`
//!
//! AutoCAD's `AUDITCTL=1` writes the `.adt` audit log. That is host file I/O and
//! this command layer has no file handle for it, so
//! [`AuditRequest::auditctl_log`] is the named `audit.auditctl_log` refusal.
//! Neither mode writes a log here.

#![allow(unused_imports, unused_macros)]
use cad_db::{validate_entity, validate_geometry, DbEntity, DrawingDatabase};
use cad_domain::{CadError, CadResult, Diagnostic, EntityId, InstancePath, ObjectId, SelectionRef};

use crate::app_drawing::next_transaction_id;
use crate::{
    AppMode, Application, Command, CommandOutcome, CommandPayload, SelectionSet,
    SelectionToolPayload, SessionState,
};

mod audit_request;
mod reference_error;
pub use audit_request::AuditRequest;
pub(crate) use audit_request::{audit_request, planned_repair};
pub(crate) use reference_error::{ascii_safe, block_findings, header_findings, reference_error};
