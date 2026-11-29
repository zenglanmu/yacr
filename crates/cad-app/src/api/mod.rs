//! Controlled application API for atomic entity edits and validated selection.

#![allow(unused_imports, unused_macros)]
pub use crate::interaction::SelectionMode;
use crate::{
    app_drawing::{class_name, next_transaction_id},
    Application, Command, CommandId, CommandOutcome, SessionState,
};
use cad_db::{ChangeSet, DbEntity, DbObject, DrawingDatabase};
use cad_domain::{
    CadError, CadResult, DatabaseId, DocumentId, EntityId, LayerId, ObjectId, Point3, Revision,
    SelectionRef, SemanticGeometry, SpaceId, StyleId, TextAlignH, TextAlignV, TextLineSpacing,
    Transform3, ViewportId,
};
use cad_history::{drawing_patch, drawing_patch_deleted, DrawingUndoRecord};
use std::sync::Arc;

mod api_target;
mod execute_api;
#[cfg(test)]
mod tests;
mod validate_reference;
pub(crate) use api_target::traced_command;
pub use api_target::{
    ApiOutcome, ApiRequest, ApiTarget, EntityEdit, NewEntity, RawCommandTrace, TracedCommandOutcome,
};
pub(crate) use execute_api::{apply_selection, PlannedEdit};
pub(crate) use validate_reference::{
    finite_point, new_geometry, validate_new_entity, validate_reference,
    validate_top_level_edit_reference, zero_point,
};
