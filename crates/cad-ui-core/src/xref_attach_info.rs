//! Read-only source-unit/path information for the XREF Attach dialog
//! (`cad_xref_attach_info` / `kind: "xrefAttachInfo"`).
//!
//! The dialog asks one question: for the typed source path and path type, what
//! source unit and unit factor would the real attach use, where does the file
//! resolve, and what path spelling will be stored? The session validates the
//! input, gets the host's external-reference policy (`HostResources::xref_options`,
//! the same policy and file source `-XREF ATTACH` uses), reads only the named
//! source drawing read-only, and projects the source's `$INSUNITS` and resolved
//! path into this response. Nothing is inserted, redefined, opened or written;
//! no revision, history or selection is touched and `read_only` is always true.
//!
//! Unknown units (`Unit::DrawingUnits` / `$INSUNITS` unitless or unmodelled)
//! travel as the token `"unknown"`, `factor` is `null` and `factor_known` is
//! `false`. A factor is only returned when both the source and the host drawing
//! have a known unit; the math is the connector's one `xref_unit_factor`.
//!
//! The optional `preview` is the connector's bounded real-geometry linework
//! projection (normalized points plus real world bounds); it is `null` when
//! the source has no drawable linework, for path type `none`, and on answers
//! from an older host that never sent the additively added field.

use cad_domain::Unit;
use serde::{Deserialize, Serialize};

/// The wire spelling of the XREF Attach source-info request kind.
pub const XREF_ATTACH_INFO_KIND: &str = "xrefAttachInfo";

/// Stable refusal for a carrier with no XREF Attach source-info lane.
pub const XREF_ATTACH_INFO_UNSUPPORTED: &str = "unsupported-runtime: xrefAttachInfo";

/// The wire token for a unit the source did not declare (or one this build does
/// not model). The dialog renders it as an empty/dash value and never guesses a
/// factor.
pub const XREF_ATTACH_UNIT_UNKNOWN: &str = "unknown";

/// One unit as the dialog's wire token: `mm`/`cm`/`m`/`in`/`ft` or `unknown`.
pub fn attach_unit_token(unit: &Unit) -> &'static str {
    match unit {
        Unit::DrawingUnits => XREF_ATTACH_UNIT_UNKNOWN,
        Unit::Millimeter => "mm",
        Unit::Centimeter => "cm",
        Unit::Meter => "m",
        Unit::Inch => "in",
        Unit::Foot => "ft",
    }
}

/// A path type's wire token (`full` / `relative` / `none`).
pub fn attach_path_type_token(path_type: &cad_db::XrefPathType) -> &'static str {
    match path_type {
        cad_db::XrefPathType::Full => "full",
        cad_db::XrefPathType::Relative => "relative",
        cad_db::XrefPathType::None => "none",
    }
}

/// One normalized linework path of the source drawing's preview.
///
/// Points are normalized `0..1` independently per axis: X runs left to right
/// and **Y runs bottom to top** (CAD Y up). The UI flips Y when it builds SVG
/// path data. `closed` means the path returns to its first point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XrefAttachPreviewPath {
    pub closed: bool,
    pub points: Vec<[f64; 2]>,
}

/// Bounded wireframe preview of one referenced drawing's model-space linework.
///
/// The geometry is the real source linework projected by the connector (never
/// a thumbnail or an invented sketch). `bounds` is the real world-space
/// `[minX, minY, maxX, maxY]` of the emitted geometry; each emitted path is
/// normalized to `0..1` against that box. `entityCount` is the number of drawn
/// entities, `segmentCount` the number of emitted segments (closed paths
/// include the closing segment), and `truncated` is `true` when a path/point
/// cap dropped further drawable geometry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XrefAttachPreview {
    pub entity_count: usize,
    pub segment_count: usize,
    pub truncated: bool,
    pub bounds: [f64; 4],
    pub paths: Vec<XrefAttachPreviewPath>,
}

/// Project the connector's preview into the wire shape.
pub fn attach_preview_from_source(
    preview: cad_app::xref_attach_info::XrefAttachPreview,
) -> XrefAttachPreview {
    XrefAttachPreview {
        entity_count: preview.entity_count,
        segment_count: preview.segment_count,
        truncated: preview.truncated,
        bounds: preview.bounds,
        paths: preview
            .paths
            .into_iter()
            .map(|path| XrefAttachPreviewPath {
                closed: path.closed,
                points: path.points,
            })
            .collect(),
    }
}

/// The read-only source-unit/path answer for one Attach-dialog source.
///
/// `path` is the requested path as typed (trimmed). `resolved_path`, `found_in`,
/// `saved_path` and `format` are `null` only for path type `none`, which never
/// reads or resolves the file. `source_unit`/`host_unit` are the wire tokens
/// (`"unknown"` when the unit is not declared/known). `factor` is the connector's
/// source-metres/host-metres ratio and `factor_known` mirrors `factor.is_some()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XrefAttachInfoResponse {
    /// Always `true`: this read never writes or edits anything.
    pub read_only: bool,
    /// The referenced path the dialog asked about (trimmed).
    pub path: String,
    /// The path type used for resolution/storage (`full`/`relative`/`none`).
    pub path_type: String,
    /// The normalized local path the host read, or `null` for `No path`.
    pub resolved_path: Option<String>,
    /// The containing folder of `resolved_path` (for "Found in"), or `null`.
    pub found_in: Option<String>,
    /// The path spelling the attach command stores, or `null` for `No path`.
    pub saved_path: Option<String>,
    /// Detected source format (`"dxf"` or `"dwg"`), or `null` for `No path`.
    pub format: Option<String>,
    /// Source drawing unit token (`mm`/`cm`/`m`/`in`/`ft`/`unknown`).
    pub source_unit: String,
    /// Open host drawing unit token (`mm`/`cm`/`m`/`in`/`ft`/`unknown`).
    pub host_unit: String,
    /// Source-to-host unit factor, or `null` when either unit is unknown.
    pub factor: Option<f64>,
    /// Whether `factor` is a real computed ratio (never guessed).
    pub factor_known: bool,
    /// Real-geometry linework preview, or `null` when there is no drawable
    /// linework (empty/text-only source, old host, or path type `none`).
    /// Absent on an older host's answer, which decodes as `null`.
    #[serde(default)]
    pub preview: Option<XrefAttachPreview>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_tokens_have_one_spelling_and_unknown_has_no_guessed_token() {
        assert_eq!(attach_unit_token(&Unit::Millimeter), "mm");
        assert_eq!(attach_unit_token(&Unit::Centimeter), "cm");
        assert_eq!(attach_unit_token(&Unit::Meter), "m");
        assert_eq!(attach_unit_token(&Unit::Inch), "in");
        assert_eq!(attach_unit_token(&Unit::Foot), "ft");
        assert_eq!(attach_unit_token(&Unit::DrawingUnits), "unknown");
        assert_eq!(attach_path_type_token(&cad_db::XrefPathType::Full), "full");
        assert_eq!(
            attach_path_type_token(&cad_db::XrefPathType::Relative),
            "relative"
        );
        assert_eq!(attach_path_type_token(&cad_db::XrefPathType::None), "none");
    }

    #[test]
    fn the_response_round_trips_with_camel_case_and_keeps_unknown_factor_null() {
        let response = XrefAttachInfoResponse {
            read_only: true,
            path: "refs/site.dxf".into(),
            path_type: "relative".into(),
            resolved_path: Some("/drawings/refs/site.dxf".into()),
            found_in: Some("/drawings/refs".into()),
            saved_path: Some("refs/site.dxf".into()),
            format: Some("dxf".into()),
            source_unit: "mm".into(),
            host_unit: "in".into(),
            factor: Some(1.0 / 25.4),
            factor_known: true,
            preview: None,
        };
        let value = serde_json::to_value(&response).expect("serialize");
        assert_eq!(value["readOnly"], true);
        assert_eq!(value["pathType"], "relative");
        assert_eq!(value["resolvedPath"], "/drawings/refs/site.dxf");
        assert_eq!(value["foundIn"], "/drawings/refs");
        assert_eq!(value["savedPath"], "refs/site.dxf");
        assert_eq!(value["sourceUnit"], "mm");
        assert_eq!(value["hostUnit"], "in");
        assert_eq!(value["factorKnown"], true);
        let decoded: XrefAttachInfoResponse = serde_json::from_value(value).expect("decode");
        assert_eq!(decoded, response);

        let unknown = XrefAttachInfoResponse {
            read_only: true,
            path: "refs/site.dxf".into(),
            path_type: "relative".into(),
            resolved_path: Some("/drawings/refs/site.dxf".into()),
            found_in: Some("/drawings/refs".into()),
            saved_path: Some("refs/site.dxf".into()),
            format: Some("dxf".into()),
            source_unit: "unknown".into(),
            host_unit: "mm".into(),
            factor: None,
            factor_known: false,
            preview: None,
        };
        let value = serde_json::to_value(&unknown).expect("serialize");
        assert_eq!(value["sourceUnit"], "unknown");
        assert_eq!(value["factor"], serde_json::Value::Null);
        assert_eq!(value["factorKnown"], false);
        assert_eq!(value["preview"], serde_json::Value::Null);
    }

    #[test]
    fn the_preview_wire_shape_is_camel_case_and_an_old_answer_decodes_without_it() {
        let response = XrefAttachInfoResponse {
            read_only: true,
            path: "refs/site.dxf".into(),
            path_type: "relative".into(),
            resolved_path: Some("/drawings/refs/site.dxf".into()),
            found_in: Some("/drawings/refs".into()),
            saved_path: Some("refs/site.dxf".into()),
            format: Some("dxf".into()),
            source_unit: "mm".into(),
            host_unit: "mm".into(),
            factor: Some(1.0),
            factor_known: true,
            preview: Some(XrefAttachPreview {
                entity_count: 2,
                segment_count: 5,
                truncated: false,
                bounds: [0.0, 0.0, 10.0, 10.0],
                paths: vec![
                    XrefAttachPreviewPath {
                        closed: false,
                        points: vec![[0.0, 0.0], [1.0, 0.5]],
                    },
                    XrefAttachPreviewPath {
                        closed: true,
                        points: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                    },
                ],
            }),
        };
        let value = serde_json::to_value(&response).expect("serialize");
        assert_eq!(value["preview"]["entityCount"], 2);
        assert_eq!(value["preview"]["segmentCount"], 5);
        assert_eq!(value["preview"]["truncated"], false);
        assert_eq!(value["preview"]["bounds"], serde_json::json!([0.0, 0.0, 10.0, 10.0]));
        assert_eq!(value["preview"]["paths"][0]["closed"], false);
        assert_eq!(
            value["preview"]["paths"][1]["points"][2],
            serde_json::json!([1.0, 1.0])
        );
        let decoded: XrefAttachInfoResponse = serde_json::from_value(value).expect("decode");
        assert_eq!(decoded, response);

        // An older host omits `preview` entirely; it must decode as null, not fail.
        let mut old = serde_json::to_value(&response).expect("serialize");
        old.as_object_mut()
            .expect("object")
            .remove("preview")
            .expect("preview was present");
        let decoded: XrefAttachInfoResponse =
            serde_json::from_value(old).expect("old answer decodes");
        assert_eq!(decoded.preview, None);
    }

    #[test]
    fn the_connector_preview_projects_into_the_wire_shape() {
        let projected = attach_preview_from_source(
            cad_app::xref_attach_info::XrefAttachPreview {
                entity_count: 1,
                segment_count: 1,
                truncated: true,
                bounds: [0.0, 0.0, 2.0, 1.0],
                paths: vec![cad_app::xref_attach_info::XrefAttachPreviewPath {
                    closed: false,
                    points: vec![[0.0, 0.0], [1.0, 1.0]],
                }],
            },
        );
        assert_eq!(projected.entity_count, 1);
        assert_eq!(projected.segment_count, 1);
        assert!(projected.truncated);
        assert_eq!(projected.bounds, [0.0, 0.0, 2.0, 1.0]);
        assert_eq!(projected.paths.len(), 1);
        assert_eq!(projected.paths[0].points, vec![[0.0, 0.0], [1.0, 1.0]]);
    }
}
