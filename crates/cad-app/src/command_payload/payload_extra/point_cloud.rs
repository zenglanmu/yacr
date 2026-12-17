//! The typed `POINTCLOUDATTACH` / `-POINTCLOUDATTACH` payload data.
//!
//! Split out of `payload_extra.rs` to keep every code file inside the
//! 1000-line gate. The command enum still owns the variant; this module owns
//! the data, following the existing Boxed payload pattern.

use std::sync::Arc;

use cad_domain::Point3;

use crate::point_cloud::PointCloudFormat;

/// The input of one `POINTCLOUDATTACH` / `-POINTCLOUDATTACH` command.
///
/// The typed form is `POINTCLOUDATTACH <path> [<x> <y> <z>] [<scale>]`:
/// `<path>` is a single whitespace-free token whose extension selects the
/// decoder, `<x> <y> <z>` is the UCS-local insertion origin (default
/// `0,0,0`) and `<scale>` is a finite positive uniform scale (default `1`).
///
/// `bytes` is the file content the **host** read through
/// `cad_host::HostResources::read_named_file`; the session never touches a
/// filesystem and the command layer never re-reads the path. `format` is the
/// extension-admitted format, re-checked against `path` by the command so a
/// hand-built payload cannot smuggle a mismatched hint.
#[derive(Clone, PartialEq)]
pub struct PointCloudAttachCommand {
    /// The raw path as typed (diagnostics / resource source only).
    pub path: String,
    /// The extension-admitted point-cloud format.
    pub format: PointCloudFormat,
    /// The host-read file bytes, decoded once on the background worker.
    pub bytes: Arc<[u8]>,
    /// UCS-local insertion origin.
    pub origin: Point3,
    /// Uniform finite positive scale.
    pub scale: f64,
}

impl std::fmt::Debug for PointCloudAttachCommand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PointCloudAttachCommand")
            .field("path", &self.path)
            .field("format", &self.format)
            .field("bytes", &format_args!("<{} bytes>", self.bytes.len()))
            .field("origin", &self.origin)
            .field("scale", &self.scale)
            .finish()
    }
}
