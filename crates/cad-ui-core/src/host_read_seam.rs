
impl<'a> HostReadSeam<'a> {
    /// The installed host, when the carrier installed one.
    pub fn host(self) -> Option<&'a Arc<dyn HostReadHost>> {
        self.0
    }

    /// Run one request; no seam answers the kind's own refusal.
    pub fn read(self, request: &HostReadRequest) -> Result<HostReadAnswer, String> {
        match self.host() {
            Some(host) => host.read(request),
            None => Err(no_seam_refusal(request)),
        }
    }
}

/// The honest refusal of a carrier with no seam for this request's kind.
///
/// One arm per kind: a new kind must decide its own word here rather than
/// borrowing BIM's, so "no lane" is never reported under the wrong name.
pub fn no_seam_refusal(request: &HostReadRequest) -> String {
    match request {
        HostReadRequest::BimQuery { .. } => BIM_UNSUPPORTED.to_string(),
        HostReadRequest::ParamList => PARAM_LIST_UNSUPPORTED.to_string(),
        HostReadRequest::MechanicalTree => MECHANICAL_TREE_UNSUPPORTED.to_string(),
        HostReadRequest::ActionRecorder => ACTION_RECORDER_UNSUPPORTED.to_string(),
        HostReadRequest::Scenes => SCENES_UNSUPPORTED.to_string(),
        HostReadRequest::Display => DISPLAY_UNSUPPORTED.to_string(),
        HostReadRequest::Outliner => OUTLINER_UNSUPPORTED.to_string(),
        HostReadRequest::MatchPhoto => MATCH_PHOTO_UNSUPPORTED.to_string(),
        HostReadRequest::Overlays => OVERLAYS_UNSUPPORTED.to_string(),
        HostReadRequest::Materials => MATERIALS_UNSUPPORTED.to_string(),
        HostReadRequest::Textures => TEXTURES_UNSUPPORTED.to_string(),
        HostReadRequest::Capture => CAPTURE_UNSUPPORTED.to_string(),
        HostReadRequest::FullCapture => FULL_CAPTURE_UNSUPPORTED.to_string(),
        HostReadRequest::LayerStates => LAYER_STATES_UNSUPPORTED.to_string(),
        HostReadRequest::PageSetups => PAGE_SETUPS_UNSUPPORTED.to_string(),
        HostReadRequest::PurgeCandidates => PURGE_CANDIDATES_UNSUPPORTED.to_string(),
        HostReadRequest::PlotStyleTable { .. } => PLOT_STYLE_TABLE_UNSUPPORTED.to_string(),
        HostReadRequest::Dsd { .. } => DSD_UNSUPPORTED.to_string(),
        HostReadRequest::SheetSet { .. } => SHEET_SET_UNSUPPORTED.to_string(),
        HostReadRequest::DesignCenterFolder { .. } => DESIGN_CENTER_FOLDER_UNSUPPORTED.to_string(),
        HostReadRequest::DesignCenterContent { .. } => {
            DESIGN_CENTER_CONTENT_UNSUPPORTED.to_string()
        }
        HostReadRequest::XrefAttachInfo { .. } => XREF_ATTACH_INFO_UNSUPPORTED.to_string(),
    }
}

/// The read seam every request-carrying wire row goes through on **both**
/// transports.
///
/// A wasm carrier implements it over the session it already holds; a desktop
/// carrier forwards to its [`HostReadSeam`]. The default is the honest
/// per-kind refusal, so a target with no lane needs no impl.
pub trait HostReads {
    /// Run one request-carrying read.
    fn host_read(&self, request: &HostReadRequest) -> Result<HostReadAnswer, String> {
        Err(no_seam_refusal(request))
    }
}
