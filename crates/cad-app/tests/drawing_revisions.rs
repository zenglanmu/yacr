//! Drawing revision rows (`REVISION`) and their static paper table
//! (`REVISIONTABLE`): label assignment, persistence, no-op clear, the table's
//! own draw-order band and the documented undo boundary (paper geometry only).

use cad_app::host::HostController;
use cad_app::{
    next_revision_label, Command, CommandId, CommandPayload, PersistenceState, RevisionInput,
    RevisionRow,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, TableKind};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};
use std::sync::Arc;
include!("drawing_revisions_chunks/revision_label.rs");
include!("drawing_revisions_chunks/revision_table.rs");
