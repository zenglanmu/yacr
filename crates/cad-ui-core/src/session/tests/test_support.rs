//! Shared fixtures and helpers for the session tests.
//!
//! Test-only; nothing here ships in a release build.
//! Items are `pub(super)` so the sibling test modules can glob-import them.

#![allow(unused_imports, unused_macros)]
use super::super::*;

#[allow(unused_imports)]
pub(super) use std::cell::{Cell, RefCell};
#[allow(unused_imports)]
pub(super) use std::rc::Rc;
#[allow(unused_imports)]
pub(super) use std::sync::Arc;

#[allow(unused_imports)]
pub(super) use crate::protocol::{
    InputKind, ProbeInput, BUTTON_MIDDLE, BUTTON_PRIMARY, BUTTON_SECONDARY,
};
#[allow(unused_imports)]
pub(super) use cad_app::input::DRAG_THRESHOLD_LOGICAL_PX;
#[allow(unused_imports)]
pub(super) use cad_app::interaction::{
    InteractionRequest, Modifiers, PointInput, PointerButton, PointerId, PointerKind, PointerPhase,
    SelectionMode,
};
#[allow(unused_imports)]
pub(super) use cad_app::{
    BackFacePolicy, Camera, CommandId, ImportProgressSnapshot, ImportTerminal, ToolParameter,
    ToolValue,
};
#[allow(unused_imports)]
pub(super) use cad_domain::{
    CadError, CadResult, DocumentId, EntityId, InstancePath, Point3, SelectionRef,
    SemanticGeometry, TolerancePolicy,
};
#[allow(unused_imports)]
pub(super) use cad_engine::protocol::{
    EngineClient, EngineRequest, RawDiagnostic, RawDiagnosticParameter, StatusMessage,
};
#[allow(unused_imports)]
pub(super) use cad_engine::render::RenderSessionHandle;
#[allow(unused_imports)]
pub(super) use cad_host::{HostCore, HostOptions, HostPlatform, HostResources, StartDocument};
#[allow(unused_imports)]
pub(super) use cad_platform::{
    ConfigLoad, ConfigStore, FileEvent, FilePurpose, FileTarget, HostCapabilities, PlatformFiles,
    SavePurpose, SurfaceMetrics, SurfaceSource,
};
mod fake_files;
mod picked_ref_at;
pub(crate) use fake_files::{
    canvas_logical_size, demo_circle_rim, hover_enabled_session, move_input, options, platform,
    pointer_at, primary_press, probe, screen_of, session, session_with_config,
    session_with_layouts, session_with_platform, session_with_references, session_with_surface,
    viewport_camera, FailingResources, FakeConfig, FakeFiles, FakeResources, FakeSurface,
    MutableSurface, PendingSaveFiles, ReferenceFixture, StaticConfig,
};
pub(crate) use picked_ref_at::{hovered_refs, picked_ref_at, picks_nothing};
