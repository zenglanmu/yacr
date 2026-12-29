//! `DRAWVIEW FRONT`: a second paper viewport plus its projected layer copies,
//! persisted and restored on open.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, DrawingViewInput, PersistenceState};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
include!("drawing_projected_view_chunks/drawview_front.rs");
include!("drawing_projected_view_chunks/drawview_standard.rs");
