//! The wasm exports of the browser read-only viewer.
//!
//! One session slot (`STATE`), the same single-owner contract as the desktop
//! carrier, but the session is deliberately the trimmed viewer: import, display,
//! pan/zoom/FIT, click-select and read-only property rows. Every mutating command
//! is refused by name (`unsupported-runtime: cad_command`).

use std::cell::{Cell, RefCell};

use cad_render_wgpu::canvas::CanvasPresenter;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use super::error::{
    Failure, Metrics, STEP_CANVAS, STEP_INPUT, STEP_ISOLATION, STEP_STATE, STEP_VIEWPORT,
    STEP_WEBGL2,
};
use super::input::ProbeInput;
use super::session::{failure_status_value, reject_failure, wasm_heap_bytes, Session};
use super::status::{self, VIEWER_COMMANDS};
use crate::capability::{self, Context};
include!("synthetic_dwg.rs");
include!("start_offscreen.rs");
