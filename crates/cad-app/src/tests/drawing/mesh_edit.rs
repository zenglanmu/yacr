//! P-MESH-2/3 command contracts: mesh face move, press/pull, refine, smooth and
//! hole cap.
//!
//! These drive the real `cad-mesh-edit` layer through `Application::execute`; the
//! kernel is not involved. The drawing is a 2×2×2 cube whose two top triangles
//! carry the source face key `top`.

use super::*;
include!("move_mesh.rs");
include!("erase_coplanar.rs");
include!("concept_line.rs");
