//! Geometry collection and orthographic projection for `MAKE2D`.
//!
//! The command works from the stored display cache, never from a second kernel
//! evaluation: body display meshes provide occlusion triangles, stored
//! `BodyDisplay.edges` and mesh crease/silhouette edges provide candidate
//! curves, and ordinary curve entities are tessellated with the shared
//! `cad-geometry` sampler. This is the same data the renderer draws, so a
//! `MAKE2D` result is reproducible from the `.ymodel` without the source file.

use std::collections::HashMap;

use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{Body3d, Mesh, Point3, SemanticGeometry, SpaceId};
use cad_geometry::{tessellate_geometry, TessellationParams};
include!("crease_cos.rs");
include!("section_segments.rs");
