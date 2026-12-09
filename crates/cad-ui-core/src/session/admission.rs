//! Typed admission for the dedicated CAD IPC channels (UI-framework-free).
//!
//! Every CAD mutation that is not a bare command name has its own typed channel
//! (`cad_set_tool_parameter`, `cad_set_tool_text`, `cad_set_selected_text`,
//! `cad_set_selected_property`, `cad_standard_view`, `cad_orbit`, `cad_set_setting`,
//! `cad_set_layer_visible` / `cad_restore_layers` / `cad_set_active_layer` /
//! `cad_set_layer_property`). Those channels share one discipline, which lives
//! here so every host applies it identically:
//!
//! - the wire form is parsed into a typed value, with **named** refusals and no
//!   silent fallback;
//! - static content rules (non-empty, bounded length), the modal popup gate,
//!   probe mode and the queue bound are checked *before* the queue;
//! - everything that needs **live session state** (a tool awaiting text, the
//!   current selection, the drawing's own name tables, the parameter's range) is
//!   the owner-thread session's authority on drain. Nothing is applied, clamped
//!   or validated against session state here.
//!
//! `{accepted:true}` on the wire therefore means **queued**, never completed.
//!
//! # One rule, two store shapes
//!
//! Each channel's rule is a `check_*` function: it takes the **host gate inputs**
//! (CAD mode, the modal gate, the occupancy of that channel) plus the parsed
//! value, and returns the byte-identical refusal the desktop has always produced.
//! The `admit_*` functions below are the concrete-queue store shape
//! (`check_*` + push); [`crate::session::wire`] is the sink seam shape
//! (`check_*` + `AdmissionTarget::…`). The rules — gate order, bounds and every
//! diagnostic string — live here and only here.

#![allow(unused_imports, unused_macros)]
use std::collections::VecDeque;

use cad_app::{
    Camera, Projection, StandardView, ToolParameter, ToolValue, ViewModeRequest, ViewPlacement,
    ViewPreset,
};
use cad_domain::Point3;

use crate::session::wire::{
    OrbitDelta, OrbitPhase, SetViewCameraArgs, SetViewProjectionArgs, ORBIT_ANGLES_NOT_FINITE,
    ORBIT_UNKNOWN_PHASE,
};
use crate::session::{CadLayerWrite, CadSettingKey, CadSettingValue};
use crate::shell::{CAD_COMMAND_CAP, POPUP_MODAL_OPEN};

mod cad_tool_parameter_cap;
mod check_orbit;
pub use cad_tool_parameter_cap::{
    admit_selected_property, admit_selected_text, admit_standard_view, admit_tool_parameter,
    admit_tool_text, drain_standard_views, parse_orbit, parse_orbit_phase, parse_property_write,
    parse_selection_request, parse_standard_view, parse_tool_parameter, CAD_ORBIT_CAP,
    CAD_SELECTED_PROPERTY_CAP, CAD_SELECTED_TEXT_CAP, CAD_SELECTION_CAP, CAD_STANDARD_VIEW_CAP,
    CAD_TOOL_PARAMETER_CAP, CAD_TOOL_TEXT_CAP, SELECTION_EMPTY,
};
pub(crate) use cad_tool_parameter_cap::{
    check_select_entities, check_selected_property, check_selected_text, check_standard_view,
    check_text, check_tool_input, check_tool_parameter, check_tool_text,
};
pub use check_orbit::{
    admit_layer_write, admit_orbit, admit_set_view, admit_setting, check_set_view,
    drain_layer_writes, drain_orbits, drain_set_views, parse_layer_property_write, parse_set_view,
    Channel, APPLICATION_DOMAIN_UNAVAILABLE, CAD_APPLICATION_DOMAIN_CAP, CAD_LAYER_WRITE_CAP,
    CAD_SETTING_CAP, CAD_SET_VIEW_CAP,
};
pub(crate) use check_orbit::{
    check_application_domain, check_layer_write, check_orbit, check_setting, point3,
};
