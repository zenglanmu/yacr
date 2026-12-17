//! The typed `POINTCLOUDATTACH` / `-POINTCLOUDATTACH` command-line grammar.
//!
//! `POINTCLOUDATTACH <path> [<x> <y> <z>] [<scale>]`
//!
//! The parser is pure and strict: exactly one, four or five whitespace-separated
//! tokens. `<path>` is a single whitespace-free token (a path with spaces cannot
//! be typed here); `<x> <y> <z>` are UCS-local signed decimals (default
//! `0,0,0`); `<scale>` is a finite decimal strictly greater than zero (default
//! `1.0`). The extension check and the host file read live in the session
//! handler (`session::pointcloud_attach_arguments`), which is also compiled to
//! wasm and therefore owns no filesystem.
//!
//! Stable refusals:
//! * `pointcloudattach.argument: …` — the line is outside the grammar;
//! * `pointcloudattach.format: …` — the path extension names no supported
//!   point-cloud decoder (checked **before** any host read);
//! * `pointcloudattach.no_document: …` — no drawing is open (checked before the
//!   host read and before any resource insert);
//! * `unsupported-runtime: pointcloudattach …` — the carrier has no named-file
//!   bridge / no point-cloud attach path (`dom-canvas`);
//! * `pointcloudattach.read_failed: …` — the platform could not read the path.

use cad_domain::Point3;

use super::arguments::parse_signed_decimal;

/// `POINTCLOUDATTACH <path> [<x> <y> <z>] [<scale>]`.
pub const POINTCLOUDATTACH_SELECTOR: &str = "POINTCLOUDATTACH";
/// `-POINTCLOUDATTACH <path> [<x> <y> <z>] [<scale>]`: the command-line
/// spelling of the same implementation.
pub const DASH_POINTCLOUDATTACH_SELECTOR: &str = "-POINTCLOUDATTACH";

/// One parsed `POINTCLOUDATTACH` line, before the extension check and host read.
#[derive(Debug, Clone, PartialEq)]
pub struct PointCloudAttachArguments {
    /// The raw whitespace-free path token.
    pub path: String,
    /// UCS-local insertion origin (default `0,0,0`).
    pub origin: Point3,
    /// Uniform finite positive scale (default `1.0`).
    pub scale: f64,
}

/// Parse one `POINTCLOUDATTACH` / `-POINTCLOUDATTACH` argument.
///
/// Exactly 1, 4 or 5 tokens are admitted; nothing is defaulted beyond the
/// documented omitted origin (`0,0,0`) and omitted scale (`1.0`).
pub fn parse_pointcloudattach_argument(argument: &str) -> Option<PointCloudAttachArguments> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    if !matches!(tokens.len(), 1 | 4 | 5) {
        return None;
    }
    let path = tokens[0];
    if path.is_empty() || path.contains('\0') {
        return None;
    }
    let origin = if tokens.len() == 1 {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    } else {
        Point3 {
            x: parse_signed_decimal(tokens[1])?,
            y: parse_signed_decimal(tokens[2])?,
            z: parse_signed_decimal(tokens[3])?,
        }
    };
    let scale = match tokens.get(4) {
        Some(token) => {
            let value = parse_signed_decimal(token)?;
            if value <= 0.0 {
                return None;
            }
            value
        }
        None => 1.0,
    };
    Some(PointCloudAttachArguments {
        path: path.to_string(),
        origin,
        scale,
    })
}

/// The stable refusal for a `POINTCLOUDATTACH` line outside the grammar.
pub fn invalid_pointcloudattach_argument_reason(text: &str) -> String {
    format!(
        "pointcloudattach.argument: `{}` is outside POINTCLOUDATTACH <path> [<x> <y> <z>] \
         [<scale>] (one whitespace-free path, three signed decimal coordinates and one positive \
         finite scale; nothing was read or attached)",
        text.trim()
    )
}

/// The stable refusal for a path whose extension names no supported point-cloud
/// format; checked before any host read.
pub fn pointcloudattach_format_reason(path: &str) -> String {
    format!(
        "pointcloudattach.format: `{path}` has no supported point-cloud extension (.las, .ply, \
         .pcd, .xyz, .asc, .pts, .ptx, .csv); nothing was read or attached"
    )
}

/// The stable refusal when no drawing is open; checked before the host read and
/// before any resource insert.
pub fn pointcloudattach_no_document_reason() -> String {
    "pointcloudattach.no_document: POINTCLOUDATTACH needs an open document; nothing was read or \
     attached"
        .to_string()
}

/// The stable `unsupported-runtime` marker for a carrier with no named-file
/// bridge / no point-cloud attach path.
pub fn pointcloudattach_unsupported_runtime_reason() -> String {
    "unsupported-runtime: pointcloudattach (this carrier has no point-cloud attach path or \
     filesystem for a user-named file; POINTCLOUDATTACH attaches nothing)"
        .to_string()
}

/// The stable refusal for a failed host read (missing/unreadable path).
pub fn pointcloudattach_read_failed_reason(path: &str, reason: &str) -> String {
    format!("pointcloudattach.read_failed: {path}: {reason}")
}
