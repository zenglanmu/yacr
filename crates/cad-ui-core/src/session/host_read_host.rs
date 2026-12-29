
impl CadSession {
    /// Serve one request-carrying read over the open document.
    ///
    /// No document is a successful empty answer for a BIM query (`total: 0` with
    /// an empty summary), never an error: the panel then shows its empty state.
    pub fn host_read(&self, request: &HostReadRequest) -> Result<HostReadAnswer, String> {
        match request {
            HostReadRequest::BimQuery {
                filter,
                offset,
                limit,
            } => Ok(HostReadAnswer::BimQuery(self.bim_query(
                &BimQueryRequest::new(filter.clone(), *offset, *limit),
            )?)),
            HostReadRequest::ParamList => Ok(HostReadAnswer::ParamList(self.param_list()?)),
            HostReadRequest::MechanicalTree => {
                Ok(HostReadAnswer::MechanicalTree(self.mechanical_tree()?))
            }
            HostReadRequest::ActionRecorder => {
                Ok(HostReadAnswer::ActionRecorder(self.action_recorder()?))
            }
            HostReadRequest::Scenes => Ok(HostReadAnswer::Scenes(self.scenes())),
            HostReadRequest::Display => Ok(HostReadAnswer::Display(self.display())),
            HostReadRequest::Outliner => Ok(HostReadAnswer::Outliner(self.outliner())),
            HostReadRequest::MatchPhoto => Ok(HostReadAnswer::MatchPhoto(self.match_photo())),
            HostReadRequest::Overlays => Ok(HostReadAnswer::Overlays(self.overlays())),
            HostReadRequest::Materials => Ok(HostReadAnswer::Materials(self.materials())),
            HostReadRequest::Textures => Ok(HostReadAnswer::Textures(self.textures())),
            HostReadRequest::Capture => Ok(HostReadAnswer::Capture(self.capture_frame()?)),
            // The session owns the CAD layer, not the carrier's WebView/UI. A
            // carrier that can snapshot its UI (Linux native-below) intercepts
            // this request before the session; every other carrier keeps this
            // stable refusal instead of returning a CAD-only image as "full".
            HostReadRequest::FullCapture => Err(FULL_CAPTURE_UNSUPPORTED.to_string()),
            HostReadRequest::LayerStates => Ok(HostReadAnswer::LayerStates(self.layer_states())),
            HostReadRequest::PageSetups => Ok(HostReadAnswer::PageSetups(self.page_setups())),
            HostReadRequest::PurgeCandidates => {
                Ok(HostReadAnswer::PurgeCandidates(self.purge_candidates()))
            }
            HostReadRequest::PlotStyleTable { path } => {
                Ok(HostReadAnswer::PlotStyleTable(self.plot_style_table(path)?))
            }
            HostReadRequest::Dsd { path } => Ok(HostReadAnswer::Dsd(self.dsd(path)?)),
            HostReadRequest::SheetSet { path } => {
                Ok(HostReadAnswer::SheetSet(self.sheet_set(path)?))
            }
            HostReadRequest::DesignCenterFolder { path } => Ok(HostReadAnswer::DesignCenterFolder(
                self.design_center_folder(path)?,
            )),
            HostReadRequest::DesignCenterContent { path } => Ok(
                HostReadAnswer::DesignCenterContent(self.design_center_content(path)?),
            ),
            HostReadRequest::XrefAttachInfo { path, path_type } => Ok(
                HostReadAnswer::XrefAttachInfo(self.xref_attach_info(path, path_type)?),
            ),
        }
    }
}
