//! The typed operations, each a thin sequence of upstream calls.
//!
//! Every kernel-facing operation passes the same gate: neutral body →
//! [`lift`] (record) → `Body::from_record(.., false)` → the upstream call →
//! `Body::to_record` → [`unlift`] (neutral body). A refusal at the gate is an
//! `Unsupported` outcome with a stable code, never a made-up body.

pub(crate) mod boolean;
pub(crate) mod chamfer;
pub(crate) mod extrude_profile;
pub(crate) mod fillet;
pub(crate) mod mass;
pub(crate) mod offset_face;
pub(crate) mod primitive;
pub(crate) mod revolve_profile;
pub(crate) mod transform;

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use cad_domain::{BrepData, Diagnostic};
use cad_kernel_adapter::{SolidOutcome, SolidProduct};
use solidcore_ops::cancel::{within, CancelToken};
use solidcore_record::brep::Brep as Record;

use crate::error::LiftRefusal;
use crate::record;

/// A pick's tolerance as a fraction of the body's bounding-box diagonal.
///
/// Shared by every point selector (a chamfer edge, a face to offset) so the same
/// body and the same point resolve with the same resolution.
pub(crate) const PICK_RELATIVE: f64 = 1e-3;

/// The pick tolerance floor, so a degenerate/zero-extent record still accepts a
/// point exactly on the geometry it names.
pub(crate) const PICK_FLOOR: f64 = 1e-9;

/// The diagonal of the record's vertex bounding box, or `0.0` when a vertex is
/// not finite (the floor then supplies the tolerance).
pub(crate) fn bbox_diagonal(record: &Record) -> f64 {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for vertex in &record.vertices {
        for (axis, value) in vertex.point.iter().enumerate() {
            min[axis] = min[axis].min(*value);
            max[axis] = max[axis].max(*value);
        }
    }
    let mut squared = 0.0;
    for axis in 0..3 {
        let extent = max[axis] - min[axis];
        if !extent.is_finite() {
            return 0.0;
        }
        squared += extent * extent;
    }
    squared.sqrt()
}

/// How often a watcher thread polls the seam's cancellation callback.
///
/// This is the **detection granularity** of cooperative cancellation while a
/// kernel call runs, not a claim of preemption.
pub(crate) const POLL: Duration = Duration::from_millis(50);

/// A neutral body as the seam's success product (no non-fatal diagnostics in P1).
pub(crate) fn body_outcome(brep: BrepData) -> SolidOutcome {
    SolidOutcome::Success(SolidProduct::Body {
        brep,
        diagnostics: Vec::<Diagnostic>::new(),
    })
}

/// Neutral body → kernel record: the single lift gate of this crate.
///
/// The record's tolerance is the body's own when the source states one (a length,
/// `BrepData::tolerance`), else the largest tolerance a face states, else
/// [`record::DEFAULT_TOLERANCE`] — **our** default, not a number any producer
/// stated (see `to_record::record_tolerance`). It is never derived from the
/// geometry.
pub(crate) fn lift(brep: &BrepData) -> Result<Record, LiftRefusal> {
    // A record read from the kernel is kept verbatim (keyed by content): its
    // pcurves are already exact and, for a revolved lateral band, recomputing
    // them from the neutral loops can flip the `(u, v)` winding. A body that was
    // edited is a different content key and is written afresh.
    // A placed body's record is in the body's own frame; the neutral writer
    // bakes the placement. Only an unplaced body can reuse it verbatim.
    if brep.placement.is_none() {
        if let Some(value) = &brep.kernel_record {
            if let Ok(record) = serde_json::from_value::<Record>(value.clone()) {
                return Ok(record);
            }
        }
        if let Some(record) = cached_record(brep) {
            return Ok(record);
        }
    }
    record::to_record(brep, brep.tolerance.unwrap_or(record::DEFAULT_TOLERANCE))
}
fn record_cache() -> &'static Mutex<HashMap<u64, Record>> {
    static CACHE: OnceLock<Mutex<HashMap<u64, Record>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}
fn cache_key(brep: &BrepData) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    format!("{brep:?}").hash(&mut hasher);
    hasher.finish()
}
fn cached_record(brep: &BrepData) -> Option<Record> {
    record_cache().lock().ok()?.get(&cache_key(brep)).cloned()
}
pub(crate) fn remember_record(brep: &BrepData, record: &Record) {
    // Only a single closed shell is a body this seam can carry. A multi-shell
    // result (a disjoint union) must keep being refused by its next lift, not be
    // served from a cache that would bypass the check.
    if brep.shells.len() != 1 || brep.placement.is_some() {
        return;
    }
    if let Ok(mut cache) = record_cache().lock() {
        cache.insert(cache_key(brep), record.clone());
    }
}

/// Keep the kernel's own record with a result this seam can carry.
///
/// The sidecar is written **only** for a single unplaced shell, the same guard
/// [`remember_record`] applies: [`lift`] reuses `brep.kernel_record` verbatim
/// *before* [`record::to_record`] checks the shell count, so attaching a record
/// to a multi-shell result would let its next lift bypass the refusal, and a
/// placed body's record is in the body's own frame rather than the world frame
/// the neutral writer bakes. Any other body is left exactly as it was and its
/// next lift keeps the existing refusal/recompute path.
pub(crate) fn keep_record(brep: &mut BrepData, record: &Record) {
    if brep.shells.len() != 1 || brep.placement.is_some() {
        return;
    }
    // Reuse the kernel's own record only when the neutral geometry lifts with
    // exact pcurves. An off-grid trim the neutral writer can only approximate
    // must keep being refused (`solid.pcurve_not_exact`) by its next lift
    // instead of being measured through a fitted pcurve from the record. A mere
    // structural ordering refusal of the neutral writer (the kernel record from
    // the result already carries its own use order) does not forbid the reuse.
    let tolerance = brep.tolerance.unwrap_or(record::DEFAULT_TOLERANCE);
    if let Err(refusal) = record::to_record(brep, tolerance) {
        if refusal.code != crate::LIFT_UNSUPPORTED {
            return;
        }
    }
    brep.kernel_record = serde_json::to_value(record).ok();
    remember_record(brep, record);
}

/// Kernel record → neutral body.
pub(crate) fn unlift(record: &Record) -> Result<BrepData, LiftRefusal> {
    record::from_record(record)
}

/// Run one kernel call under a cancellation watcher.
///
/// The seam's `cancelled` callback is polled every [`POLL`] on a scoped watcher
/// thread that cancels the kernel's [`CancelToken`]; the call itself runs inside
/// `solidcore_ops::cancel::within`, so the kernel stops at its next check. The
/// watcher is joined before this function returns, and the [`StopGuard`] is
/// created *before* the call so a panic inside it still stops the watcher while
/// `thread::scope` unwinds instead of hanging on a sleeper. Finishing wakes the
/// watcher immediately (`unpark`), so a completed call never waits a whole poll.
pub(crate) fn watched<T>(
    cancelled: &(dyn Fn() -> bool + Sync),
    call: impl FnOnce() -> solidcore_ops::Result<T>,
) -> solidcore_ops::Result<T> {
    let token = CancelToken::new();
    let stop = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let watcher_token = token.clone();
        let watcher_stop = &stop;
        let watcher = scope.spawn(move || {
            while !watcher_stop.load(Ordering::Relaxed) {
                if cancelled() {
                    watcher_token.cancel();
                    return;
                }
                // `StopGuard` unparks us when the call ends, so finishing never
                // waits a whole `POLL`; `POLL` is the cancellation-detection
                // granularity while the kernel runs.
                std::thread::park_timeout(POLL);
            }
        });
        let watcher_thread = watcher.thread().clone();
        let guard = StopGuard {
            stop: &stop,
            thread: &watcher_thread,
        };
        let result = within(&token, call);
        drop(guard);
        // Joined here (not at the end of the scope) so the caller's post-check
        // is about the call, not about the watcher.
        let _ = watcher.join();
        result
    })
}

/// Stops the watcher thread, including while unwinding.
///
/// Sets the flag and unparks the thread on `Drop`: a panic inside the kernel call
/// must not leave `thread::scope` waiting for a parked or sleeping watcher (the
/// scope joins before it resumes the unwind).
struct StopGuard<'a> {
    stop: &'a AtomicBool,
    thread: &'a std::thread::Thread,
}

impl Drop for StopGuard<'_> {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.thread.unpark();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_domain::Point3;

    fn box_brep() -> BrepData {
        crate::polyhedra::box_brep(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            1.0,
            1.0,
            1.0,
        )
    }

    fn record_of(brep: &BrepData) -> Record {
        crate::record::to_record(brep, crate::record::DEFAULT_TOLERANCE).expect("box lifts")
    }

    /// The guard runs on both sides of the write: a single unplaced shell keeps
    /// the record, a multi-shell result stays record-free so `lift` cannot serve
    /// it verbatim and bypass `to_record`'s shell-count refusal, and a placed
    /// body also stays record-free (its record is in the body's own frame).
    #[test]
    fn keep_record_writes_only_for_a_single_unplaced_shell() {
        let single = box_brep();
        let record = record_of(&single);

        let mut kept = single.clone();
        keep_record(&mut kept, &record);
        assert!(
            kept.kernel_record.is_some(),
            "a single unplaced shell keeps the kernel record"
        );
        assert!(lift(&kept).is_ok());

        let mut two_shells = single.clone();
        two_shells.shells.push(single.shells[0].clone());
        assert_eq!(two_shells.shells.len(), 2);
        keep_record(&mut two_shells, &record);
        assert!(
            two_shells.kernel_record.is_none(),
            "a multi-shell result must not carry a record its next lift would reuse"
        );
        assert!(
            lift(&two_shells).is_err(),
            "the multi-shell result is still refused by its next lift"
        );

        let mut placed = single;
        placed.placement = Some(cad_domain::BrepPlacement::identity());
        keep_record(&mut placed, &record);
        assert!(
            placed.kernel_record.is_none(),
            "a placed body must not carry a record in the body frame"
        );
    }
}
