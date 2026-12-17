//! The live `POINTCLOUDATTACH` progress block of the frozen wire.
//!
//! The host projects only a genuinely running/held job: a terminal poll removes
//! the manager slot, so the field is absent again and the completion notice
//! rides the ordinary status message. The decoder exposes no work-unit count,
//! so `done`/`total` stay `0` (the UI renders an indeterminate step) instead of
//! a fabricated percentage.

use serde::Serialize;

/// Live point-cloud attach progress (`cad_status.pointCloudAttachProgress`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadPointCloudAttachProgress {
    /// Stable machine phase key: `decode` or `finalize`.
    pub phase: String,
    /// Work units finished in this phase.
    pub done: u64,
    /// Total work units, or `0` while the phase is indeterminate.
    pub total: u64,
}

impl CadPointCloudAttachProgress {
    pub(super) fn from_snapshot(snapshot: &cad_app::PointCloudAttachProgressSnapshot) -> Self {
        CadPointCloudAttachProgress {
            phase: snapshot.phase.key().to_string(),
            done: snapshot.done,
            total: snapshot.total,
        }
    }
}
