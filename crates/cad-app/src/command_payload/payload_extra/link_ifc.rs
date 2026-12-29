//! Typed payload of `LINKIFC`: link one IFC file as an external reference.
//!
//! The session reads the IFC bytes itself and hands them over together with
//! the path that is stored on the external-reference row; the command never
//! opens `path` on disk. Keeping the bytes in the payload means a browser or
//! sandboxed host can link a file it already holds without exposing a second
//! file-access policy.

/// `LINKIFC <path>` input: the stored path and the IFC file bytes.
///
/// `path` is trimmed and validated by [`crate::Application::link_ifc`] (a
/// non-empty, single-line path with a case-insensitive `.ifc` extension).
/// `bytes` must be non-empty and within the link import budget.
#[derive(Debug, Clone, PartialEq)]
pub struct LinkIfcCommand {
    pub path: String,
    pub bytes: Vec<u8>,
}
