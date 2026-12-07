//! Live `cad_status.recoveryProgress` — the background recovery-snapshot writer.
//!
//! The host encodes/stores a dirty document's recovery snapshot on a worker; this
//! additive block is present only while that job runs. `phase` is a stable
//! machine key (`snapshot`/`encode`/`write`), and `done`/`total` are both `0`
//! while the phase has no measured unit (the archive encoder does not expose
//! one). A terminal outcome is not a progress block: the host publishes the
//! existing one-per-document status line instead.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadRecoveryProgress {
    pub phase: String,
    pub done: u64,
    pub total: u64,
}

impl CadRecoveryProgress {
    pub(super) fn from_snapshot(snapshot: &cad_host::RecoveryProgressSnapshot) -> Self {
        Self {
            phase: snapshot.phase.clone(),
            done: snapshot.done,
            total: snapshot.total,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_running_block_serializes_the_stable_phase_and_indeterminate_units() {
        let snapshot = cad_host::RecoveryProgressSnapshot {
            phase: "encode".to_string(),
            done: 0,
            total: 0,
        };
        let progress = CadRecoveryProgress::from_snapshot(&snapshot);
        assert_eq!(
            serde_json::to_value(progress).expect("serializes"),
            serde_json::json!({ "phase": "encode", "done": 0, "total": 0 })
        );
    }
}
