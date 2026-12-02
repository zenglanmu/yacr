//! Typed session tool parameters (ADR 0016 decision A).
//!
//! This is the general parameter channel that replaces ADR 0015 decision C's
//! narrow, single-purpose `SetPolygonSides` path: a [`ToolValue`]
//! ([`ToolValue::Number`] / [`ToolValue::Flag`]) addressed by a [`ToolParameter`]
//! member that carries a **stable machine key**.
//!
//! Each parameter owns its legal range and its default. Validation refuses
//! **explicitly** (never a silent clamp) with a message naming the parameter and
//! the accepted range, and a value whose variant does not match the parameter's
//! expected kind is refused too. Nothing here writes state: this module is a pure
//! value model; the session is the single authority that authorizes and stores.
//!
//! Split out of [`super`] to keep the state-machine module inside the code-size
//! limit; re-exported from `cad_app` under the same names.

#![allow(unused_imports, unused_macros)]
use cad_domain::{CadError, CadResult};

mod validate;

mod closed_choice;
mod index;
#[cfg(test)]
mod tests;
mod tool_value_kind;
pub use closed_choice::ToolParameterStore;
pub(crate) use closed_choice::{closed_choice, fill_angle, predefined_pattern_choice};
pub(crate) use index::{
    finite, finite_at_least, finite_greater_than, finite_non_zero, integer_at_least,
    integer_in_range,
};
pub use tool_value_kind::{
    ToolParameter, ToolValue, ToolValueKind, HATCH_GRADIENT_DEFAULT_ACI_A,
    HATCH_GRADIENT_DEFAULT_ACI_B, HATCH_GRADIENT_LINEAR, HATCH_GRADIENT_SPHERICAL,
    HATCH_PATTERN_TYPE_GRADIENT, HATCH_PATTERN_TYPE_PREDEFINED, HATCH_PATTERN_TYPE_SOLID,
    HATCH_PATTERN_TYPE_USER_DEFINED, HATCH_STYLE_IGNORE, HATCH_STYLE_NORMAL, HATCH_STYLE_OUTER,
    LENGTHEN_MODE_DELTA, LENGTHEN_MODE_DYNAMIC, LENGTHEN_MODE_PERCENT, LENGTHEN_MODE_TOTAL,
    MTEXT_ATTACHMENT_MAX, MTEXT_ATTACHMENT_MIN, MTEXT_ATTACHMENT_TOP_LEFT, STRETCH_WINDOW_LASSO,
    STRETCH_WINDOW_POLYGON, STRETCH_WINDOW_RECT, SWEEP_TWIST_LAW_EASED, SWEEP_TWIST_LAW_LINEAR,
    SWEEP_TWIST_LAW_PER_SEGMENT, SWEEP_TWIST_MAX_DEGREES, TEXT_DEFAULT_HEIGHT,
    TEXT_DEFAULT_ROTATION_DEGREES,
};
