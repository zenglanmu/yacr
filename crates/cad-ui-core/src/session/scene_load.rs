//! Live scene-painting progress (`cad_status.sceneLoad`).
//!
//! The renderer draws a large scene in bounded progressive pages. A camera
//! change restarts that walk, and during an active pan/zoom gesture the walk is
//! paused after its first page so input stays responsive; the visible frame is
//! therefore **intentionally partial** until the view settles. This block is the
//! honest projection of that state so the chrome can label the wait instead of
//! leaving the user to guess why geometry is missing.
//!
//! Read-only: it is derived from the render session's live gate/plan ($O(1)$)
//! and never advances an upload, a revision or the progressive cursor.

use cad_engine::render::{RenderDiagnostics, RenderGateReason};
use serde::Serialize;

/// Stable phase key: the scene/upload gate is still preparing CPU geometry.
pub const SCENE_LOAD_PREPARING: &str = "preparing";
/// Stable phase key: the base/overlay upload is in flight.
pub const SCENE_LOAD_UPLOADING: &str = "uploading";
/// Stable phase key: the progressive walk is drawing pages.
pub const SCENE_LOAD_PAGINATING: &str = "paginating";
/// Stable phase key: an active camera gesture paused the walk after its first
/// page; the view is partial by design until the navigation settles.
pub const SCENE_LOAD_PAUSED: &str = "paused";
/// Stable phase key: the last presented frame is the complete current scene.
pub const SCENE_LOAD_COMPLETE: &str = "complete";

/// Counting unit of [`CadSceneLoad::done`]/[`CadSceneLoad::total`].
pub const SCENE_LOAD_UNIT: &str = "batches";

/// Live scene-painting progress for the frontend.
///
/// `None` (serialized `null`) means no renderer is attached (no document or a
/// detached/failed backend): there is nothing to paint. With a renderer the
/// block is always present; `phase == "complete"` is the settled frame and
/// every other phase is genuinely incomplete.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadSceneLoad {
    /// One of the `SCENE_LOAD_*` phase keys.
    pub phase: String,
    /// Batches of the current progressive plan already drawn.
    pub done: u64,
    /// Batches the current progressive plan will draw, or `null` when the plan
    /// is not built yet (preparing/uploading) or the renderer is not paging.
    pub total: Option<u64>,
    /// Counting unit of `done`/`total` ([`SCENE_LOAD_UNIT`]).
    pub unit: String,
    /// Whether the last presented frame is the complete current scene.
    pub complete: bool,
    /// Whether an active camera gesture paused the walk (partial by design).
    pub paused: bool,
}

impl CadSceneLoad {
    /// Project the render session's live gate and progressive plan.
    ///
    /// Returns `None` when there is no attached renderer; the caller projects
    /// that as `sceneLoad: null`.
    pub fn from_render_diagnostics(diagnostics: &RenderDiagnostics) -> Option<Self> {
        Self::from_parts(
            diagnostics.gate,
            diagnostics.runtime.progressive_cursor,
            diagnostics.runtime.progressive_total,
            diagnostics.runtime.progressive_pending,
            diagnostics.runtime.frame_dirty,
            diagnostics.navigation_pause_pending,
        )
    }

    /// Pure phase mapping used by [`Self::from_render_diagnostics`].
    ///
    /// Split out so the phase/complete rules are unit-testable without building
    /// a whole `RenderDiagnostics` snapshot.
    pub fn from_parts(
        gate: RenderGateReason,
        cursor: Option<usize>,
        total: Option<usize>,
        progressive_pending: bool,
        frame_dirty: bool,
        navigation_paused: bool,
    ) -> Option<Self> {
        let (phase, complete, paused) = match gate {
            RenderGateReason::Detached | RenderGateReason::Failed => return None,
            RenderGateReason::Preparing | RenderGateReason::BaseIdentityMismatch => {
                (SCENE_LOAD_PREPARING, false, false)
            }
            RenderGateReason::UploadingBase | RenderGateReason::UploadingOverlay => {
                (SCENE_LOAD_UPLOADING, false, false)
            }
            RenderGateReason::Ready => {
                if navigation_paused {
                    (SCENE_LOAD_PAUSED, false, true)
                } else if progressive_pending || frame_dirty {
                    (SCENE_LOAD_PAGINATING, false, false)
                } else {
                    (SCENE_LOAD_COMPLETE, true, false)
                }
            }
        };
        let total = total.map(|value| value as u64);
        let cursor = cursor.unwrap_or(0) as u64;
        let done = if complete {
            // A settled frame has drawn everything the current plan contains.
            total.unwrap_or(cursor)
        } else {
            cursor.min(total.unwrap_or(cursor))
        };
        Some(Self {
            phase: phase.to_string(),
            done,
            total,
            unit: SCENE_LOAD_UNIT.to_string(),
            complete,
            paused,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_renderer_projects_no_block() {
        assert_eq!(
            CadSceneLoad::from_parts(RenderGateReason::Detached, None, None, false, false, false),
            None
        );
        assert_eq!(
            CadSceneLoad::from_parts(RenderGateReason::Failed, None, None, false, false, false),
            None
        );
    }

    #[test]
    fn gate_phases_are_preparing_or_uploading_and_never_complete() {
        for gate in [
            RenderGateReason::Preparing,
            RenderGateReason::BaseIdentityMismatch,
        ] {
            let load = CadSceneLoad::from_parts(gate, None, None, false, true, false).unwrap();
            assert_eq!(load.phase, SCENE_LOAD_PREPARING);
            assert!(!load.complete);
            assert_eq!(load.total, None);
        }
        for gate in [
            RenderGateReason::UploadingBase,
            RenderGateReason::UploadingOverlay,
        ] {
            let load = CadSceneLoad::from_parts(gate, None, None, false, true, false).unwrap();
            assert_eq!(load.phase, SCENE_LOAD_UPLOADING);
            assert!(!load.complete);
        }
    }

    #[test]
    fn paginating_is_reported_with_the_live_cursor() {
        let load = CadSceneLoad::from_parts(
            RenderGateReason::Ready,
            Some(7),
            Some(40),
            true,
            true,
            false,
        )
        .unwrap();
        assert_eq!(load.phase, SCENE_LOAD_PAGINATING);
        assert_eq!(load.done, 7);
        assert_eq!(load.total, Some(40));
        assert!(!load.complete);
        assert!(!load.paused);
    }

    #[test]
    fn a_paused_navigation_gesture_is_partial_by_design() {
        let load = CadSceneLoad::from_parts(
            RenderGateReason::Ready,
            Some(1),
            Some(40),
            true,
            false,
            true,
        )
        .unwrap();
        assert_eq!(load.phase, SCENE_LOAD_PAUSED);
        assert_eq!(load.done, 1);
        assert!(!load.complete);
        assert!(load.paused);
    }

    #[test]
    fn a_settled_frame_completes_at_the_plan_total() {
        let load = CadSceneLoad::from_parts(
            RenderGateReason::Ready,
            Some(40),
            Some(40),
            false,
            false,
            false,
        )
        .unwrap();
        assert_eq!(load.phase, SCENE_LOAD_COMPLETE);
        assert!(load.complete);
        assert_eq!(load.done, 40);
        assert_eq!(load.total, Some(40));
    }

    #[test]
    fn wire_shape_is_camel_case_and_carries_the_unit() {
        let load = CadSceneLoad::from_parts(
            RenderGateReason::Ready,
            Some(3),
            Some(120),
            true,
            false,
            true,
        )
        .unwrap();
        let wire = serde_json::to_value(load).unwrap();
        assert_eq!(wire["phase"], SCENE_LOAD_PAUSED);
        assert_eq!(wire["done"], 3);
        assert_eq!(wire["total"], 120);
        assert_eq!(wire["unit"], SCENE_LOAD_UNIT);
        assert_eq!(wire["complete"], false);
        assert_eq!(wire["paused"], true);
    }
}
