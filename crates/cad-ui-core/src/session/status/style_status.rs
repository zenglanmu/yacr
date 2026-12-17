//! The style-table projections of `cad_status` (`dimStyles`, `mleaderStyles`).
//!
//! One row per stored `DIMSTYLE` / `MLEADERSTYLE` table entry; the values are
//! copied verbatim from the authoritative tables and the enum fields use their
//! canonical typed tokens. Nothing here derives a value or mutates a table.

use serde::Serialize;

/// One stored text-style row (`cad_status.textStyles[]`).
///
/// The stored name plus the logical font resource keys. This build has no
/// current text-style variable, so no `current` flag is invented.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadTextStyleStatus {
    /// The stored style name.
    pub name: String,
    /// The stored font resource keys, in table order.
    pub resource_keys: Vec<String>,
}

impl CadTextStyleStatus {
    /// Project one stored text style verbatim.
    pub(crate) fn from_style(style: &cad_db::Style) -> Self {
        Self {
            name: style.name.clone(),
            resource_keys: style.resource_keys.clone(),
        }
    }
}

/// One stored `DIMSTYLE` table row (`cad_status.dimStyles[]`).
///
/// The subset the Dimension Style Manager reads and edits: the display-driving
/// variables exposed in its modify form plus the current-style flag. Every
/// value is copied from `cad_db::DimStyle`; nothing is derived.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadDimStyleStatus {
    /// The stored style name.
    pub name: String,
    /// Whether the session's current dimension style resolves to this row.
    pub current: bool,
    /// `DIMTXT`: measurement text height.
    pub text_height: f64,
    /// `DIMASZ`: arrowhead size.
    pub arrow_size: f64,
    /// `DIMEXO`: extension-line offset from the origin.
    pub ext_offset: f64,
    /// `DIMEXE`: extension-line extension past the dimension line.
    pub ext_beyond: f64,
    /// `DIMGAP`: gap between dimension line and measurement text.
    pub text_gap: f64,
    /// `DIMSCALE`: overall size scale.
    pub scale: f64,
    /// `DIMDEC`: primary-unit decimal places.
    pub decimals: i16,
    /// `DIMCEN`: centre mark/line size.
    pub center_mark: f64,
    /// `DIMLFAC`: linear measurement scale factor.
    pub linear_factor: f64,
    /// `DIMRND`: distance rounding.
    pub rounding: f64,
    /// `DIMTXSTY`: resolved text-style name.
    pub text_style_name: String,
    /// `DIMTAD`: vertical text position (`0..=4`).
    pub text_vertical: i16,
    /// `DIMPOST`: measurement prefix/suffix template.
    pub postfix: String,
    /// `DIMSE1`: suppress the first extension line.
    pub suppress_ext1: bool,
    /// `DIMSE2`: suppress the second extension line.
    pub suppress_ext2: bool,
    /// `DIMSD1`: suppress the first dimension line and arrow.
    pub suppress_dim1: bool,
    /// `DIMSD2`: suppress the second dimension line and arrow.
    pub suppress_dim2: bool,
}

/// One stored `MLEADERSTYLE` table row (`cad_status.mleaderStyles[]`).
///
/// The subset the Multileader Style Manager reads and edits, copied verbatim
/// from `cad_db::MLeaderStyle` with the enum fields projected to their canonical
/// typed tokens.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadMLeaderStyleStatus {
    /// The stored style name.
    pub name: String,
    /// Whether the session's current multileader style resolves to this row.
    pub current: bool,
    /// `INVISIBLE`, `STRAIGHT` or `SPLINE`.
    pub path_type: String,
    /// Stored content type code (`0..=3`).
    pub content_type: i16,
    /// Annotation text height.
    pub text_height: f64,
    /// Arrowhead size.
    pub arrowhead_size: f64,
    /// Gap between dogleg end and content.
    pub landing_gap: f64,
    /// Dogleg (landing) length.
    pub dogleg_length: f64,
    /// Resolved text-style name.
    pub text_style_name: String,
    /// Left text attachment (`0..=10`).
    pub left_attachment: i16,
    /// `PARALLEL`, `HORIZONTAL` or `OPTIMIZED`.
    pub text_angle_type: String,
}

impl CadMLeaderStyleStatus {
    /// Project one stored multileader style against the session's current name.
    pub(crate) fn from_style(style: &cad_db::MLeaderStyle, current_name: &str) -> Self {
        let path_type = match style.path_type {
            cad_domain::MLeaderPathType::Invisible => "INVISIBLE",
            cad_domain::MLeaderPathType::StraightLineSegments => "STRAIGHT",
            cad_domain::MLeaderPathType::Spline => "SPLINE",
        };
        Self {
            name: style.name.clone(),
            current: style.name.trim().eq_ignore_ascii_case(current_name.trim()),
            path_type: path_type.to_string(),
            content_type: style.content_type,
            text_height: style.text_height,
            arrowhead_size: style.arrowhead_size,
            landing_gap: style.landing_gap,
            dogleg_length: style.dogleg_length,
            text_style_name: style.text_style_name.clone(),
            left_attachment: style.left_attachment,
            text_angle_type: style.text_angle_type.token().to_string(),
        }
    }
}

impl CadDimStyleStatus {
    /// Project one stored dimension style against the session's current name.
    pub(crate) fn from_style(style: &cad_db::DimStyle, current_name: &str) -> Self {
        Self {
            name: style.name.clone(),
            current: style.name.trim().eq_ignore_ascii_case(current_name.trim()),
            text_height: style.text_height,
            arrow_size: style.arrow_size,
            ext_offset: style.ext_offset,
            ext_beyond: style.ext_beyond,
            text_gap: style.text_gap,
            scale: style.scale,
            decimals: style.decimals,
            center_mark: style.center_mark,
            linear_factor: style.linear_factor,
            rounding: style.rounding,
            text_style_name: style.text_style_name.clone(),
            text_vertical: style.text_vertical,
            postfix: style.postfix.clone(),
            suppress_ext1: style.suppress_ext1,
            suppress_ext2: style.suppress_ext2,
            suppress_dim1: style.suppress_dim1,
            suppress_dim2: style.suppress_dim2,
        }
    }
}
