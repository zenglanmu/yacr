//! Entity conversion and insertion for the DGN mapper.

#![allow(unused_imports, unused_macros)]
use cad_db::{
    validate_geometry, DbEntity, DbObject, EntityColor, EntityLineType, EntityLineWeight,
    EntityRenderAttributes, LinetypePattern,
};
use cad_domain::{
    CadError, CadResult, EntityId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
    TextAlignH, TextAlignV,
};
use cadkit_core::{
    Attachment, Color as KitColor, Entity, EntityKind, HAlign, Lineweight as KitLineweight, VAlign,
};

use super::{domain_point, domain_vec, Inherit, LinetypeChoice, Mapped, Mapper, Resolved};
use crate::transform::{conic_sweep, insert_transform, is_world_z, length, normal_or_z};
use crate::{BLOCK_MISSING, ENTITY_LIMIT, GEOMETRY_REJECTED, SPLINE_FIT_POINTS};

mod geometry;
mod resolve_style;
mod unmodelled;
pub(crate) use unmodelled::{map_attachment, map_halign, map_valign};
