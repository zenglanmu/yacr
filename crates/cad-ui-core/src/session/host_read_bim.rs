
impl<'a> QueueReads<'a> {
    /// Attach the host's host-read seam (a no-op when it installed none).
    pub fn with_host_read_host(mut self, host: Option<&'a Arc<dyn HostReadHost>>) -> Self {
        self.host_read = HostReadSeam(host);
        self
    }
}

impl HostReads for QueueReads<'_> {
    fn host_read(&self, request: &HostReadRequest) -> Result<HostReadAnswer, String> {
        self.host_read.read(request)
    }
}

/// `cad_bim_query`: one filtered, paged BIM query with its summary; a wrong-kind host answer is refused by the unknown-kind marker.
pub fn bim_query(
    reads: &dyn HostReads,
    filter: BimFilterWire,
    offset: usize,
    limit: usize,
) -> Result<BimQueryResponse, String> {
    match reads.host_read(&HostReadRequest::BimQuery {
        filter,
        offset,
        limit,
    })? {
        HostReadAnswer::BimQuery(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a BIM query"
        )),
    }
}

/// `cad_param_list`: the document-level parameter list under the active configuration (ADR-0043 P1).
pub fn param_list(reads: &dyn HostReads) -> Result<ParamListResponse, String> {
    match reads.host_read(&HostReadRequest::ParamList)? {
        HostReadAnswer::ParamList(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a parameter list"
        )),
    }
}

/// `cad_action_recorder`: the session's recorder state and visible macros
/// (ADR-0056).
///
/// One request-carrying read over the shared seam; the session's handler is
/// [`CadSession::action_recorder`]. A carrier without a file bridge answers its
/// own `unsupported-runtime: action-recorder` refusal, never an empty list.
pub fn action_recorder(reads: &dyn HostReads) -> Result<ActionRecorderSnapshot, String> {
    match reads.host_read(&HostReadRequest::ActionRecorder)? {
        HostReadAnswer::ActionRecorder(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to an action-recorder read"
        )),
    }
}

/// `cad_scenes`: the open document's persisted scenes; a wrong-kind host answer is refused by the unknown-kind marker.
pub fn scenes(reads: &dyn HostReads) -> Result<ScenesResponse, String> {
    match reads.host_read(&HostReadRequest::Scenes)? {
        HostReadAnswer::Scenes(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a scenes read"
        )),
    }
}

/// `cad_mechanical_tree`: the mechanical profile's bounded FeatureManager tree.
pub fn mechanical_tree(reads: &dyn HostReads) -> Result<MechanicalTreeResponse, String> {
    match reads.host_read(&HostReadRequest::MechanicalTree)? {
        HostReadAnswer::MechanicalTree(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a mechanical tree"
        )),
    }
}

/// `cad_display`: the open document's Shadows/Fog record.
///
/// One request-carrying read over the shared seam; the session's handler is
/// [`CadSession::display`]. A carrier without a lane answers its own
/// `unsupported-runtime: display` refusal, never a default record.
pub fn display(reads: &dyn HostReads) -> Result<DisplayResponse, String> {
    match reads.host_read(&HostReadRequest::Display)? {
        HostReadAnswer::Display(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a display read"
        )),
    }
}

/// `cad_outliner`: the open document's hierarchy.
///
/// One request-carrying read over the shared seam; the session's handler is
/// [`CadSession::outliner`]. A carrier without a lane answers its own
/// `unsupported-runtime: outliner` refusal, never an empty tree.
pub fn outliner(reads: &dyn HostReads) -> Result<OutlinerResponse, String> {
    match reads.host_read(&HostReadRequest::Outliner)? {
        HostReadAnswer::Outliner(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to an outliner read"
        )),
    }
}

/// `cad_match_photo`: the photo-matching capability (not modeled).
///
/// One request-carrying read over the shared seam; the session's handler is
/// [`CadSession::match_photo`]. A carrier without a lane answers its own
/// `unsupported-runtime: matchPhoto` refusal.
pub fn match_photo(reads: &dyn HostReads) -> Result<MatchPhotoResponse, String> {
    match reads.host_read(&HostReadRequest::MatchPhoto)? {
        HostReadAnswer::MatchPhoto(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a match-photo read"
        )),
    }
}

/// `cad_overlays`: the renderer-owned overlay channels.
///
/// One request-carrying read over the shared seam; the session's handler is
/// [`CadSession::overlays`]. A carrier without a lane answers its own
/// `unsupported-runtime: overlays` refusal.
pub fn overlays(reads: &dyn HostReads) -> Result<OverlaysResponse, String> {
    match reads.host_read(&HostReadRequest::Overlays)? {
        HostReadAnswer::Overlays(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to an overlays read"
        )),
    }
}

/// `cad_textures`: the open document's base-colour texture library.
///
/// One request-carrying read over the shared seam; the session's handler is
/// [`CadSession::textures`]. A carrier without a lane answers its own
/// `unsupported-runtime: textures` refusal, never an empty list.
pub fn textures(reads: &dyn HostReads) -> Result<TexturesResponse, String> {
    match reads.host_read(&HostReadRequest::Textures)? {
        HostReadAnswer::Textures(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a textures read"
        )),
    }
}

/// `cad_materials`: the open document's material rows.
///
/// One request-carrying read over the shared seam; the session's handler is
/// [`CadSession::materials`]. A carrier without a lane answers its own
/// `unsupported-runtime: materials` refusal, never an empty list.
pub fn materials(reads: &dyn HostReads) -> Result<MaterialsResponse, String> {
    match reads.host_read(&HostReadRequest::Materials)? {
        HostReadAnswer::Materials(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a materials read"
        )),
    }
}

/// `cad_capture`: the current CAD-layer frame as PNG bytes.
///
/// One request-carrying read over the shared seam; the session's handler is
/// [`CadSession::capture_frame`]. A carrier without a capture lane answers
/// [`crate::capture::CAPTURE_UNSUPPORTED`], never an empty image.
pub fn capture(reads: &dyn HostReads) -> Result<CaptureResponse, String> {
    match reads.host_read(&HostReadRequest::Capture)? {
        HostReadAnswer::Capture(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a capture read"
        )),
    }
}

/// `cad_layer_states`: the session's saved named layer states and the store cap.
pub fn layer_states(reads: &dyn HostReads) -> Result<LayerStatesResponse, String> {
    match reads.host_read(&HostReadRequest::LayerStates)? {
        HostReadAnswer::LayerStates(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a layer-states read"
        )),
    }
}

/// `cad_page_setups`: the drawing's named page-setup library and the store cap.
pub fn page_setups(reads: &dyn HostReads) -> Result<PageSetupsResponse, String> {
    match reads.host_read(&HostReadRequest::PageSetups)? {
        HostReadAnswer::PageSetups(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a page-setups read"
        )),
    }
}

/// `cad_capture_full`: the CAD layer plus the carrier's WebView/UI layer,
/// composited into one PNG.
///
/// A carrier without a UI-snapshot lane answers
/// [`crate::capture::FULL_CAPTURE_UNSUPPORTED`], never a CAD-only image labelled
/// as the full window.
pub fn capture_full(reads: &dyn HostReads) -> Result<CaptureResponse, String> {
    match reads.host_read(&HostReadRequest::FullCapture)? {
        HostReadAnswer::FullCapture(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a full-capture read"
        )),
    }
}

/// `cad_purge_candidates`: the open drawing's named objects in the eight categories `PURGE` can remove.
pub fn purge_candidates(reads: &dyn HostReads) -> Result<PurgeCandidatesResponse, String> {
    match reads.host_read(&HostReadRequest::PurgeCandidates)? {
        HostReadAnswer::PurgeCandidates(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a purge-candidates read"
        )),
    }
}

/// `cad_plot_style_table`: read-only inspection of one user-named `.ctb`/`.stb` plot style table file.
pub fn plot_style_table(
    reads: &dyn HostReads,
    path: &str,
) -> Result<PlotStyleTableResponse, String> {
    match reads.host_read(&HostReadRequest::PlotStyleTable {
        path: path.to_string(),
    })? {
        HostReadAnswer::PlotStyleTable(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a plot-style-table read"
        )),
    }
}

/// `cad_sheet_set`: read-only inspection of one user-named `.dst` sheet set.
pub fn sheet_set(reads: &dyn HostReads, path: &str) -> Result<SheetSetResponse, String> {
    match reads.host_read(&HostReadRequest::SheetSet {
        path: path.to_string(),
    })? {
        HostReadAnswer::SheetSet(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a sheet-set read"
        )),
    }
}

/// `cad_designcenter_folder`: read-only, bounded listing of one user-named local folder.
pub fn design_center_folder(
    reads: &dyn HostReads,
    path: &str,
) -> Result<DesignCenterFolderResponse, String> {
    match reads.host_read(&HostReadRequest::DesignCenterFolder {
        path: path.to_string(),
    })? {
        HostReadAnswer::DesignCenterFolder(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a design-center \
             folder read"
        )),
    }
}

/// `cad_designcenter_content`: read-only, bounded definition index of one
/// user-named `.dxf`/`.dwg` drawing file.
pub fn design_center_content(
    reads: &dyn HostReads,
    path: &str,
) -> Result<DesignCenterContentResponse, String> {
    match reads.host_read(&HostReadRequest::DesignCenterContent {
        path: path.to_string(),
    })? {
        HostReadAnswer::DesignCenterContent(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a design-center \
             content read"
        )),
    }
}

/// `cad_xref_attach_info`: read-only source-unit/path information for the XREF
/// Attach dialog.
pub fn xref_attach_info(
    reads: &dyn HostReads,
    path: &str,
    path_type: &str,
) -> Result<XrefAttachInfoResponse, String> {
    match reads.host_read(&HostReadRequest::XrefAttachInfo {
        path: path.to_string(),
        path_type: path_type.to_string(),
    })? {
        HostReadAnswer::XrefAttachInfo(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to an xref attach info \
             read"
        )),
    }
}

fn xref_attach_info_refusal(
    path: &str,
    error: cad_app::xref_attach_info::XrefAttachSourceError,
) -> String {
    use cad_app::xref_attach_info::XrefAttachSourceError as Error;
    match error {
        Error::UnsupportedRuntime => format!(
            "{XREF_ATTACH_INFO_UNSUPPORTED} (this host has no external-reference file source; no \
             referenced drawing was read)"
        ),
        Error::InvalidPath(reason) => format!("xref.attach_info_invalid_path: {path}: {reason}"),
        Error::UnsupportedPath(reason) => {
            format!("xref.attach_info_unsupported_path: {path}: {reason}")
        }
        Error::UnsupportedFormat(reason) => {
            format!("xref.attach_info_unsupported_format: {path}: {reason}")
        }
        Error::Missing(reason) => format!("xref.attach_info_missing: {path}: {reason}"),
        Error::Unreadable(reason) => format!("xref.attach_info_unreadable: {path}: {reason}"),
        Error::TooLarge { size, limit } => format!(
            "xref.attach_info_too_large: {path} is {size} bytes; the limit is {limit} bytes"
        ),
        Error::Cycle => format!(
            "xref.attach_info_cycle: {path}: the referenced drawing is the open drawing; a \
             drawing cannot reference itself"
        ),
        Error::InvalidDrawing(reason) => {
            format!("xref.attach_info_invalid_drawing: {path}: {reason}")
        }
    }
}

/// `cad_dsd`: read-only inspection of one user-named `.dsd` Publish sheet-list file.
pub fn dsd(reads: &dyn HostReads, path: &str) -> Result<DsdResponse, String> {
    match reads.host_read(&HostReadRequest::Dsd {
        path: path.to_string(),
    })? {
        HostReadAnswer::Dsd(response) => Ok(response),
        _ => Err(format!(
            "{HOST_READ_UNKNOWN_KIND}: the host answered a different kind to a dsd read"
        )),
    }
}
