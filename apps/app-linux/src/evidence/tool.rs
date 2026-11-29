//! `YACR_PROBE_TOOL_EVIDENCE`: the interactive-tool evidence driver. Split out
//! of `evidence.rs` verbatim (names, env vars, log prefixes and scheduling
//! unchanged).

#![allow(unused_imports, unused_macros)]
use std::time::{Duration, Instant};

#[cfg(test)]
mod perf_tests {
    use super::large_drawing_evidence_enabled;

    #[test]
    fn large_drawing_driver_requires_explicit_opt_in() {
        for value in [None, Some(""), Some("0"), Some("false")] {
            assert!(!large_drawing_evidence_enabled(value));
        }
        assert!(large_drawing_evidence_enabled(Some("1")));
    }
}
mod tool_click_template;
mod tool_evidence_enabled;
pub(crate) use tool_click_template::{TOOL_CLICK_TEMPLATE, TOOL_HOVER_TEMPLATE, TOOL_REPORT_JS};
pub(crate) use tool_evidence_enabled::{
    decode_tool_report, large_drawing_evidence_enabled, run_large_drawing_evidence,
    run_tool_evidence, schedule_tool, tool_click_world_js, tool_hover_world_js, TOOL_AFTER_JS,
    TOOL_BEFORE_JS, TOOL_CONFIRM_JS, TOOL_START_JS,
};
pub use tool_evidence_enabled::{maybe_spawn_tool_evidence, tool_evidence_enabled};
