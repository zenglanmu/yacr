//! The live `MAKE2D` progress block of the frozen wire.
//!
//! The host projects only a genuinely running job: a terminal poll removes the
//! manager slot, so the field is `null` again and the completion notice rides
//! the ordinary status message. Every number is a real work-unit count from the
//! worker's own loops; `total` stays `0` until the phase has measured it, which
//! the UI renders as an indeterminate step rather than a fabricated percentage.

use serde::Serialize;

/// Live Make 2D progress (`cad_status.make2dProgress`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadMake2DProgress {
    /// Stable machine phase key: `collect` or `classify`.
    pub phase: String,
    /// Work units finished in this phase.
    pub done: u64,
    /// Total work units, or `0` while the phase is still measuring.
    pub total: u64,
}

impl CadMake2DProgress {
    pub(super) fn from_snapshot(snapshot: &cad_app::Make2DProgressSnapshot) -> Self {
        CadMake2DProgress {
            phase: snapshot.phase.key().to_string(),
            done: snapshot.done,
            total: snapshot.total,
        }
    }
}
