//! End-to-end click selection for vendor-backed (TCH-like) entities.
//!
//! These contracts drive the real host input funnel (`SelectAt` → the one pick
//! path → `CommandId::Select`) against a synthetic database plus a settled
//! [`VendorRepresentationStore`]. They pin the identity rule of ADR-0030 D1/D2:
//!
//! * a single click on one vendor-backed `Opaque` entity selects exactly one
//!   `SelectionRef`, even when its synthesized geometry is a multi-primitive
//!   `Compound` (Lines/Segments/Arc/Circle/Text mixed, with an ignored Block);
//! * a block-member vendor-backed entity is selected through its own
//!   `EntityId` plus the real `InstancePath` of the containing INSERT;
//! * the same holds under the ThreeD/spatial vendor snapshot;
//! * `SelectionProperties::count` is 1 so the plugin property panel's
//!   single-selection gate is available.

use super::*;
use cad_app::interaction::SelectionMode;
use cad_app::vendor::{
    VendorEntityPrimitives, VendorPrimitive, VendorRepresentationStore, VendorText,
};
use cad_app::{Camera, Projection};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    BlockId, DatabaseId, DocumentId, EntityId, InstancePath, LayerId, ObjectId, Revision,
    SelectionRef, SemanticGeometry, SpaceId, Transform3,
};
use std::sync::Arc;
include!("vendor_click_chunks/clicking_multi.rs");
include!("vendor_click_chunks/coincident_ordinary.rs");
