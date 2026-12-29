//! Pure creation-intent mapping for [`HostController::command_for_draw_intent`].
//!
//! Split out of `host/draw_intent_map.rs` so each intent family stays in a file
//! below the line limit. These are the same inherent `HostController` methods;
//! no public path changed.

use super::*;
include!("create_intent.rs");
include!("tangent_circle.rs");
