//! Stable failure vocabulary and canvas metrics for the web read-only viewer.
//!
//! Shared with the desktop `dom-canvas` carrier's step names so a host that keys
//! on `step` (evidence collection, the `webgl2` marker) reads one vocabulary.

use crate::budget::BudgetRefusal;

pub const STEP_VIEWPORT: &str = "viewport";
pub const STEP_CANVAS: &str = "canvas-element";
pub const STEP_WEBGL2: &str = "webgl2";
pub const STEP_IMPORT: &str = "import";
pub const STEP_EMPTY_SCENE: &str = "empty-scene";
pub const STEP_SCENE: &str = "scene";
pub const STEP_CAMERA: &str = "camera";
pub const STEP_BUDGET: &str = "budget";
pub const STEP_STATE: &str = "state";
pub const STEP_DEVICE: &str = "device";
pub const STEP_RENDER: &str = "render";
pub const STEP_PRESENT: &str = "present";
pub const STEP_UPLOAD: &str = "upload";
pub const STEP_INPUT: &str = "input";
pub const STEP_NAVIGATION: &str = "navigation";
pub const STEP_ISOLATION: &str = "isolation";
pub const WEBGL2_MARKER: &str = "yacr: unsupported-runtime: webgl2";

#[derive(Debug, Clone)]
pub struct Failure {
    pub step: &'static str,
    pub message: String,
    pub budget: Option<BudgetRefusal>,
}

impl Failure {
    pub fn new(step: &'static str, message: impl Into<String>) -> Self {
        Self {
            step,
            message: message.into(),
            budget: None,
        }
    }

    pub fn from_refusal(refusal: BudgetRefusal) -> Self {
        Self {
            step: STEP_BUDGET,
            message: refusal.message.clone(),
            budget: Some(refusal),
        }
    }

    pub fn describe(&self) -> String {
        format!("{}: {}", self.step, self.message)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub css: (f64, f64),
    pub dpr: f64,
}

impl Metrics {
    pub fn new(css_w: f64, css_h: f64, dpr: f64) -> Result<Self, String> {
        if !(css_w.is_finite() && css_h.is_finite() && dpr.is_finite()) {
            return Err(format!(
                "viewport must be finite: css={css_w}x{css_h}, dpr={dpr}"
            ));
        }
        if css_w <= 0.0 || css_h <= 0.0 {
            return Err(format!("canvas CSS size must be positive: {css_w}x{css_h}"));
        }
        if dpr <= 0.0 {
            return Err("devicePixelRatio must be positive".to_string());
        }
        Ok(Self {
            css: (css_w, css_h),
            dpr,
        })
    }

    pub fn physical(self) -> Result<(u32, u32), String> {
        let width = (self.css.0 * self.dpr).round();
        let height = (self.css.1 * self.dpr).round();
        if width < 1.0 || height < 1.0 {
            return Err(format!(
                "physical size rounds to zero: {width}x{height} (css {}x{} at dpr {})",
                self.css.0, self.css.1, self.dpr
            ));
        }
        if width > f64::from(u32::MAX) || height > f64::from(u32::MAX) {
            return Err(format!("physical size out of range: {width}x{height}"));
        }
        Ok((width as u32, height as u32))
    }
}
