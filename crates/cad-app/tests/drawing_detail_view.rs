//! `DETAILVIEW`: the detail layer, circle and viewport persist and restore.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, PersistenceState};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
include!("drawing_detail_view_chunks/detail_view.rs");
include!("drawing_detail_view_chunks/detail_view_copies.rs");
include!("drawing_detail_view_chunks/exact_ellipse.rs");
