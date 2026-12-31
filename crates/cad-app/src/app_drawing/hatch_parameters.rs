//! The HATCH typed channel, the `.pat` pattern library, fill synthesis and the
//! summary diagnostic.
//!
//! Split out of `hatch.rs` to keep every file under the 1000-line gate; the
//! command itself (`create_hatch`) lives in the parent module and owns the
//! boundary work. Nothing here touches geometry: the typed parameters are read
//! from the session ([`SessionState::tool_parameter`]), validated, and turned into
//! the domain [`HatchFill`] / [`HatchPatternType`] pair, and the diagnostic echoes
//! what was actually written.
//!
//! ## Pattern library
//!
//! [`super::hatch_pattern::PatternLibrary`] is the single reader of AutoCAD
//! `.pat` definition text (name headers,
//! `angle, base-x, base-y, delta-x, delta-y [, dash …]` rows, `;` comments). The
//! three built-in patterns are themselves `.pat` text
//! (`super::hatch_pattern::BUILTIN_PATTERN_TEXT`, our ADR U-1 transcription),
//! parsed once per process, so every predefined HATCH runs through the loader and
//! the by-name / by-index resolution a user pattern would use. A user `acad.pat`
//! / `acadiso.pat` file is parsed by the same `PatternLibrary::parse` and
//! resolved by name (`PatternLibrary::resolve`).
//!
//! **The name channel**: `hatchPattern` is a closed **1-based index** over the
//! implemented library, so it cannot carry a name. The command line therefore
//! has a one-shot pattern-name spelling (`HATCH PATTERN <name>` /
//! `HATCH PATTERNFILE <path.pat> [<name>]`, dispatches
//! `CommandPayload::HatchPattern`) that resolves through the very same loader and
//! the very same by-name rules `HATCHEDIT` uses. The session fill *type* is not
//! read on that path (the command line decided the pattern), while the scale,
//! hatch angle, `HPDOUBLE` flag and style stay the session channel.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::hatch_stitch::STITCH_TOLERANCE;

use super::hatch_edit_pattern_file::PatternChoice;
use super::hatch_pattern::{PatternDefinition, PatternLibrary};

use cad_domain::hatch::{GradientDef, GradientKind, GradientStop};

use crate::draw_tool::{
    ToolParameter, HATCH_GRADIENT_DEFAULT_ACI_A, HATCH_GRADIENT_DEFAULT_ACI_B,
    HATCH_GRADIENT_LINEAR, HATCH_GRADIENT_SPHERICAL, HATCH_PATTERN_TYPE_GRADIENT,
    HATCH_PATTERN_TYPE_PREDEFINED, HATCH_PATTERN_TYPE_SOLID, HATCH_PATTERN_TYPE_USER_DEFINED,
    HATCH_STYLE_IGNORE, HATCH_STYLE_NORMAL, HATCH_STYLE_OUTER,
};

mod gradient_name_linear;
mod hatch_creation_refusal;
pub(crate) use gradient_name_linear::{
    default_gradient, gradient_parameters, gradient_stop, hatch_parameters, hatch_parameters_for,
    hatch_style, pattern_parameters, synthesized_user_defined_line, FillAxis, HatchFillMode,
    HatchParameters, GRADIENT_NAME_LINEAR, GRADIENT_NAME_SPHERICAL, GRADIENT_RESERVED,
    GRADIENT_SHIFT, USER_DEFINED_PATTERN_NAME,
};
pub(crate) use hatch_creation_refusal::{
    gap_bridged_diagnostic, hatch_creation_refusal, hatch_diagnostic, hatch_pattern_refusal,
    stitching_summary,
};
