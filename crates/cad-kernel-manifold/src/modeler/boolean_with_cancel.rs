#![allow(unused_imports, unused_macros)]
use super::*;

/// Run a boolean with a real kernel cancellation token on native targets.
///
/// The host's `cancelled` closure is not a kernel token, so a small watchdog
/// thread bridges it: when the closure turns true, it calls
/// `CancelToken::cancel()` and the kernel returns `Cancelled` at its next check.
/// The thread is scoped, so a panic in the kernel cannot leave it running.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn boolean_with_cancel(
    left: &Manifold,
    right: &Manifold,
    op: MeshBooleanOp,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Manifold {
    use manifold_rust::cancel::CancelToken;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    let token = CancelToken::new();
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let done = &done;
        let token = &token;
        scope.spawn(move || {
            while !done.load(Ordering::Relaxed) {
                if cancelled() {
                    token.cancel();
                    break;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        });
        let _finished = DoneGuard(done);
        left.boolean_with_engine_and_token(right, op_type(op), BooleanEngine::Auto, Some(token))
    })
}
/// wasm has no threads: only the pre/post checks in `execute` apply.
#[cfg(target_arch = "wasm32")]
pub(crate) fn boolean_with_cancel(
    left: &Manifold,
    right: &Manifold,
    op: MeshBooleanOp,
    _cancelled: &(dyn Fn() -> bool + Sync),
) -> Manifold {
    left.boolean_with_engine(right, op_type(op), BooleanEngine::Auto)
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn repair_with_cancel(
    source: &Manifold,
    mode: MeshRepairMode,
    rule: MeshWindingRule,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Manifold {
    use manifold_rust::cancel::CancelToken;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    let token = CancelToken::new();
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let done = &done;
        let token = &token;
        scope.spawn(move || {
            while !done.load(Ordering::Relaxed) {
                if cancelled() {
                    token.cancel();
                    break;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        });
        let _finished = DoneGuard(done);
        match mode {
            MeshRepairMode::Orientation => source.repair_orientation_with_token(Some(token)),
            MeshRepairMode::Rebuild => {
                source.rebuild_solid_with_token(winding_rule(rule), Some(token))
            }
        }
    })
}
#[cfg(target_arch = "wasm32")]
pub(crate) fn repair_with_cancel(
    source: &Manifold,
    mode: MeshRepairMode,
    rule: MeshWindingRule,
    _cancelled: &(dyn Fn() -> bool + Sync),
) -> Manifold {
    match mode {
        MeshRepairMode::Orientation => source.repair_orientation(),
        MeshRepairMode::Rebuild => source.rebuild_solid(winding_rule(rule)),
    }
}
/// Sets the watcher's stop flag even when the kernel panics.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct DoneGuard<'a>(&'a std::sync::atomic::AtomicBool);
#[cfg(not(target_arch = "wasm32"))]
impl Drop for DoneGuard<'_> {
    fn drop(&mut self) {
        self.0.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}
pub(crate) fn unsupported(
    operation: MeshOperationFamily,
    code: &'static str,
    detail: impl Into<String>,
) -> MeshOutcome {
    MeshOutcome::Unsupported {
        reason: MeshUnsupportedReason {
            code,
            operation,
            detail: detail.into(),
        },
    }
}
pub(crate) fn failed(code: &'static str, message: impl Into<String>) -> MeshOutcome {
    MeshOutcome::Failed {
        diagnostics: vec![Diagnostic {
            object: None,
            code: code.into(),
            message: message.into(),
        }],
    }
}
