//! Applied part-feature history: saved to `tables/feature-history.json`
//! (minor 38), installed on open, and filtered when its target body is gone.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{FeatureHistoryRow, PersistenceState};
include!("feature_history_roundtrip_chunks/applied_feature.rs");
