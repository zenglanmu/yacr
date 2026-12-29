//! Grip **Rotate / Scale / Mirror** host contracts.
//!
//! These drive the real `HostCore` pointer sequence (`Down`/`Move`/`Up` on a hot
//! grip) and read back the authoritative `cad-db` rows, the undo history, the
//! selection and the marker list. They are synthetic contracts (no window, no
//! GPU, no fresh-kernel run), not render or pixel evidence.
#![allow(unused_imports, unused_macros)]
use super::*;

use cad_app::grips::{GripMode, REASON_GRIP_COPY_PENDING};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId};
include!("grip_transform_session_chunks/rotate_commits.rs");
include!("grip_transform_session_chunks/mirror_refuses.rs");
