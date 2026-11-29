#![allow(unused_imports, unused_macros)]
use super::*;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::{Projection, ProjectionKind, StandardView};

use cad_db::ExternalReferenceStatus;
use cad_resources::{XrefFileSource, XrefSourceError};

mod fit_command_reports_the_empty_diagnostic_only_wh;
mod host_xref_dxf;
pub(crate) use fit_command_reports_the_empty_diagnostic_only_wh::{
    application_refuses_close_drawing_as_host_owned, application_refuses_new_drawing_as_host_owned,
    close_document_removes_the_document_and_derived_state,
    fit_command_reports_the_empty_diagnostic_only_when_nothing_is_framed,
    new_blank_document_resets_the_viewport_camera_to_the_default,
    new_blank_document_supersedes_a_pending_open,
};
pub(crate) use host_xref_dxf::{
    begin_async_open_with_xref_carries_the_policy_to_the_worker,
    fit_on_a_blank_drawing_is_a_documented_no_op,
    fit_opened_document_enters_the_isometric_3d_view_for_a_3d_model,
    fit_opened_document_keeps_a_dwg_in_plan_even_with_3d_geometry,
    fit_opened_document_keeps_a_flat_drawing_in_plan, host_xref_bytes, install_extent,
    new_blank_document_has_layer_zero_and_no_extent, new_blank_document_identities_are_fresh,
    open_bytes_failure_keeps_the_current_document, open_bytes_with_xref_merges_the_referenced_file,
    open_bytes_without_xref_keeps_every_reference_unavailable,
    opening_new_content_resets_history_and_session_state,
    replacing_the_document_clears_the_in_process_clipboard, MemorySource, HOST_XREF_DXF,
    REFERENCED_LINE_DXF, XREF_DIR,
};
