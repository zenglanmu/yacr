//! Shared shell state and the platform seams a desktop host plugs into.
//!
//! This crate owns the **toolkit-level but platform-neutral** half of the old
//! `apps/app-linux/src/host/mod.rs` `Shared` struct: everything the IPC commands
//! need (CAD admission state, the input tracker, the bounded queue family, the
//! live window handle and the DOM layout tracker). Renderer telemetry (frame
//! timings, pull state, redraw pump, post-load driver) stays in the concrete app
//! (`app-linux::host::RenderTelemetry`) because it names `cad-render-wgpu`/
//! `cad-engine`, which are forbidden here.
//!
//! # Lock-order invariant (frozen)
//!
//! After the split a desktop host owns **two** mutexes:
//!
//! 1. [`Shared`] (`Arc<Mutex<Shared>>`, managed as [`ProbeShared`]), and
//! 2. the app-side render telemetry (`Arc<Mutex<RenderTelemetry>>`).
//!
//! The acquisition order is **always `Shared` -> render telemetry, never the
//! reverse**. A [`ShellTelemetry`] implementation must **never** touch
//! [`Shared`] (it only reads/writes the app telemetry), which makes the reverse
//! order impossible by construction. Code that needs both acquires `Shared`
//! first, drops it, then calls the seam — or holds it while calling a seam that
//! never re-enters `Shared`. The wire output is equivalent to the pre-split
//! host (`probe_input`/`cad_status`/`probe_status` goldens); the concurrency
//! claim is **not** "unchanged", it is "equivalent under this lock order".

#![allow(unused_imports, unused_macros)]
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};

use cad_app::{StandardView, ToolParameter, ToolValue, ViewPlacement};
use cad_ui_core::host_read::{HostReadAnswer, HostReadHost, HostReadRequest};
use cad_ui_core::launch::LaunchOptions;
use cad_ui_core::layout::LayoutTracker;
use cad_ui_core::popup::PopupAck;
use cad_ui_core::protocol::InputKind;
use cad_ui_core::session::events::EventBus;
use cad_ui_core::session::{
    CadFonts, CadLayerWrite, CadLayers, CadRecentFiles, CadRecoveryFiles, CadSession,
    CadSettingKey, CadSettingValue, CadSettings, CadStatus, CadYmodelResources, EntityId,
    OrbitDelta, QueueFamily, QueueReads, QueueSink,
};
use cad_ui_core::shell::{modal_gate_open, ShellState};

/// Re-exported so a host's tick can name the sample it drains from
/// [`Shared::cad_pinches`] without depending on the wire module's internals.
pub use cad_ui_core::session::NativePinch;

#[cfg(test)]
mod pinch_queue_tests {
    use super::*;
    use cad_ui_core::launch::LaunchOptions;

    fn shared() -> Shared {
        Shared::new(LaunchOptions::default())
    }

    #[test]
    fn the_pinch_queue_starts_empty_and_keeps_every_sample_in_order() {
        let mut shared = shared();
        assert!(shared.cad_pinches.is_empty());
        for scale in [1.05, 1.10, 0.95] {
            assert!(
                !shared.push_native_pinch(NativePinch {
                    x: 10.0,
                    y: 20.0,
                    scale,
                }),
                "no drop while the queue is under its bound"
            );
        }
        let scales: Vec<f64> = shared.cad_pinches.iter().map(|pinch| pinch.scale).collect();
        assert_eq!(scales, vec![1.05, 1.10, 0.95], "FIFO, never reordered");
    }

    #[test]
    fn the_pinch_queue_drops_the_oldest_sample_and_reports_it() {
        let mut shared = shared();
        for index in 0..NATIVE_PINCH_CAP {
            assert!(!shared.push_native_pinch(NativePinch {
                x: index as f64,
                y: 0.0,
                scale: 1.0,
            }));
        }
        assert_eq!(shared.cad_pinches.len(), NATIVE_PINCH_CAP);
        assert!(
            shared.push_native_pinch(NativePinch {
                x: -1.0,
                y: 0.0,
                scale: 1.0,
            }),
            "the producer is told the oldest sample was dropped"
        );
        assert_eq!(shared.cad_pinches.len(), NATIVE_PINCH_CAP, "still bounded");
        assert_eq!(
            shared.cad_pinches.front().map(|pinch| pinch.x),
            Some(1.0),
            "the oldest sample left, the newest stayed"
        );
        assert_eq!(
            shared.cad_pinches.back().map(|pinch| pinch.x),
            Some(-1.0),
            "the newest sample is the one just pushed"
        );
    }
}
mod native_pinch_cap;
mod new;
pub use native_pinch_cap::{
    Shared, ShellPopupHost, ShellRecentHost, ShellRecoveryHost, ShellTelemetry, ShellYmodelHost,
    NATIVE_PINCH_CAP,
};
pub use new::{
    configure_directory_picker, configure_file_picker, configure_host_read_host,
    configure_recent_host, configure_recovery_host, configure_release_opener,
    configure_ymodel_host, drain_api_calls, drain_application_domains, drain_directory_pick,
    drain_embed_resources, drain_file_pick, lock, new_shared, HostReadFn, HostReadFnBody,
    ProbeShared,
};
