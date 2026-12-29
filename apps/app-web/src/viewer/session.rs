//! The live read-only viewer session: presenter + renderer + retained document.
//!
//! Only wasm targets compile this module (the presenter and wgpu device are
//! browser-only); the format loading, status JSON and property projection are
//! target-independent modules tested on the host.

use std::sync::Arc;

use cad_app::{pick_at_screen, BackFacePolicy, SelectionSet};
use cad_db::DrawingDatabase;
use cad_domain::{DocumentId, Point3, TolerancePolicy};
use cad_platform::fonts::{FontLoadReport, TextLocale};
use cad_render_wgpu::canvas::CanvasPresenter;
use cad_render_wgpu::{
    BackendPreference, Camera2d, PreparedUpload, RenderTarget, Renderer, FLAG_SELECTED,
};
use cad_representation::FontEngine;
use cad_scene::SceneDelta;
use serde_json::{json, Value};
use wasm_bindgen::JsCast;

use super::document::{self, ClockInstant, Loaded};
use super::error::{
    Failure, Metrics, STEP_CAMERA, STEP_DEVICE, STEP_EMPTY_SCENE, STEP_INPUT, STEP_NAVIGATION,
    STEP_PRESENT, STEP_RENDER, STEP_UPLOAD, STEP_WEBGL2, WEBGL2_MARKER,
};
use super::input::{
    wheel_factor, InputKind, InputState, Press, ProbeDevice, ProbeInput, CLICK_SLOP_PX,
    ZOOM_IN_FACTOR, ZOOM_OUT_FACTOR,
};
use super::status::{self, StatusFacts};
use crate::budget;
use crate::view::{fit_camera, DrawingBounds};
include!("upload_outcome.rs");

impl Session {}
include!("empty_open.rs");
include!("reinstall_fonts.rs");
include!("failure_status.rs");
