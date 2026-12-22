//! The open pipeline: picker/read → begin_async_open (or sync) → poll → install.
#![allow(unused_imports, unused_macros)]
use super::*;
use cad_app::host::{
    Make2DJobPoll, MeshJobPoll, PointCloudAttachPoll, SolidBooleanPoll, XrefOptions,
};
use cad_app::AsyncOpenPoll;
#[cfg(not(target_arch = "wasm32"))]
use cad_platform::FsXrefSource;
use cad_platform::{FileEvent, FilePurpose};
use std::path::Path;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    fn target(opaque: &str) -> FileTarget {
        FileTarget {
            display_name: "plan.dwg".to_string(),
            opaque: opaque.to_string(),
        }
    }

    #[test]
    fn a_uri_opaque_handle_has_no_filesystem_xref_policy() {
        // A SAF `content://` URI (or any other scheme handle) is not a path: the
        // loader must not be rooted at a directory derived from it.
        for opaque in [
            "content://com.android.providers.downloads.documents/document/1",
            "https://example.com/plan.dwg",
            "file:///tmp/plan.dwg",
        ] {
            assert!(
                xref_options_for(&target(opaque), 0).is_none(),
                "a scheme handle must not produce an xref policy: {opaque}"
            );
        }
        // A path-less handle stays `None` exactly as before.
        assert!(xref_options_for(&target(""), 0).is_none());
    }
}
mod open_configured_drawing;
mod poll_solid_boolean;
mod solid_boolean_error_text;
#[cfg(target_arch = "wasm32")]
pub(crate) use solid_boolean_error_text::xref_options_for;
pub use solid_boolean_error_text::PathOpenOutcome;
pub(crate) use solid_boolean_error_text::{
    mesh_job_error_text, point_cloud_attach_error_text, solid_boolean_error_text,
};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use solid_boolean_error_text::{xref_options_for, XREF_TOTAL_BYTES_BUDGET};
