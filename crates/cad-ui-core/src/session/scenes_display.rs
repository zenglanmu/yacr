impl CadSession {
    /// The open document's persisted scenes, in save order.
    ///
    /// Host content only: no document is an empty list (the panel's empty state),
    /// never an error; the host read seam's own refusal is what a carrier with no
    /// lane reports.
    pub fn scenes(&self) -> ScenesResponse {
        ScenesResponse::from_host(self.core.scenes())
    }

    /// The open document's Shadows/Fog record.
    ///
    /// Host content only: no document answers the default record (the panels'
    /// "nothing customised" state), never an error; a carrier with no lane still
    /// reports its own refusal at the wire layer.
    pub fn display(&self) -> DisplayResponse {
        DisplayResponse::from_host(self.core.display())
    }

    /// The open document's Outliner tree.
    ///
    /// Host content only: no document answers an empty tree (the panel's empty
    /// state), never an error; a carrier with no lane still reports its own
    /// refusal at the wire layer.
    pub fn outliner(&self) -> OutlinerResponse {
        OutlinerResponse::from_host(self.core.outliner_tree())
    }

    /// The Match Photo panel's capability statement (not modeled).
    pub fn match_photo(&self) -> MatchPhotoResponse {
        MatchPhotoResponse::from_host(self.core.match_photo())
    }

    /// The renderer-owned overlay channels this build draws.
    pub fn overlays(&self) -> OverlaysResponse {
        OverlaysResponse::from_host(self.core.overlays())
    }

    /// The open document's material rows.
    ///
    /// Host content only: no document answers an empty list (the panel's empty
    /// state), never an error; a carrier with no lane still reports its own
    /// refusal at the wire layer.
    pub fn materials(&self) -> MaterialsResponse {
        MaterialsResponse::from_host(self.core.materials())
    }

    /// The open document's base-colour texture library.
    ///
    /// Host content only: no document answers an empty list, never an error; a
    /// carrier with no lane reports its own named refusal at the wire layer.
    pub fn textures(&self) -> TexturesResponse {
        TexturesResponse::from_host(self.core.textures())
    }

    /// The session's saved named layer states and the store cap.
    ///
    /// Session content only: the store exists even with no drawing open, so no
    /// document answers an empty list with the real cap (32), never an error; a
    /// carrier with no lane still reports its own named refusal at the wire
    /// layer.
    pub fn layer_states(&self) -> LayerStatesResponse {
        LayerStatesResponse::from_host(self.core.layer_states())
    }

    /// The drawing's named page-setup library and the store cap.
    ///
    /// Document content only: the store exists even with no drawing open, so no
    /// document answers an empty list with the real cap (32), never an error; a
    /// carrier with no lane still reports its own named refusal at the wire
    /// layer.
    pub fn page_setups(&self) -> PageSetupsResponse {
        PageSetupsResponse::from_host(self.core.page_setups())
    }

    /// The open drawing's purge candidates in the eight real categories.
    ///
    /// Host content only: no document answers an empty list with `revision: 0`
    /// (the dialog's no-document state), never an error; a carrier with no lane
    /// still reports its own named refusal at the wire layer.
    pub fn purge_candidates(&self) -> PurgeCandidatesResponse {
        PurgeCandidatesResponse::from_host(self.core.purge_candidates())
    }

    /// Inspect one user-named `.ctb`/`.stb` plot style table, read-only.
    ///
    /// The session owns the path check and the stable refusal codes but stays
    /// filesystem-free: [`cad_host::HostResources::read_named_file`] supplies
    /// the bytes (a browser carrier answers `Unavailable`, reported as
    /// [`PLOT_STYLE_TABLE_UNSUPPORTED`]), and `cad_app::plot_style` parses them
    /// with acadrust's `plot_style` codec. Nothing is written to the drawing,
    /// its revision/history is untouched, and the answer states `readOnly:
    /// true`, `applied: false`.
    pub fn plot_style_table(&self, path: &str) -> Result<PlotStyleTableResponse, String> {
        let trimmed = path.trim();
        if trimmed.is_empty() {
            return Err("plotstyle.invalid_path: no plot style table path was given".into());
        }
        let has_plot_style_extension = {
            let name = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed);
            let lower = name.to_ascii_lowercase();
            lower.ends_with(".ctb") || lower.ends_with(".stb")
        };
        if !has_plot_style_extension {
            return Err(format!(
                "plotstyle.unsupported_format: `{trimmed}` is not a .ctb or .stb file path"
            ));
        }
        let bytes = match self.core.resources.read_named_file(Path::new(trimmed)) {
            Ok(bytes) => bytes,
            Err(NamedFileError::Unavailable) => {
                return Err(format!(
                    "{PLOT_STYLE_TABLE_UNSUPPORTED} (this host has no filesystem for a \
                     user-named file; no plot style table was read)"
                ))
            }
            Err(NamedFileError::Missing(reason)) => {
                return Err(format!("plotstyle.not_found: {trimmed}: {reason}"))
            }
            Err(NamedFileError::Unreadable(reason)) => {
                return Err(format!("plotstyle.unreadable: {trimmed}: {reason}"))
            }
        };
        let inspection = cad_app::plot_style::inspect_plot_style_table(trimmed, &bytes)?;
        Ok(PlotStyleTableResponse::from_inspection(trimmed, inspection))
    }

    /// Inspect one user-named `.dsd` Publish sheet-list file, read-only.
    ///
    /// The session owns the path check and the stable refusal codes but stays
    /// filesystem-free: [`cad_host::HostResources::read_named_file`] supplies
    /// the bytes (a browser carrier answers `Unavailable`, reported as
    /// [`DSD_UNSUPPORTED`]), and `cad_app::dsd::parse_dsd` parses them. Nothing
    /// is written to the drawing, its revision/history is untouched, and the
    /// answer states `readOnly: true`, `applied: false`. A `PWD=` value in the
    /// file is reduced to `hasPwd` and never returned.
    pub fn dsd(&self, path: &str) -> Result<DsdResponse, String> {
        let trimmed = path.trim();
        if trimmed.is_empty() {
            return Err("publish.dsd.path: no sheet list path was given".into());
        }
        if trimmed.chars().any(char::is_control) {
            return Err(
                "publish.dsd.path: the sheet list path contains a control character".into(),
            );
        }
        let name = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed);
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".bp3") {
            return Err(
                "publish.bp3.unsupported: BP3 batch plot files are not modeled; load a .dsd \
                 sheet list instead"
                    .into(),
            );
        }
        if !lower.ends_with(".dsd") {
            return Err(format!(
                "publish.dsd.path: `{trimmed}` is not a .dsd sheet-list path"
            ));
        }
        let bytes = match self.core.resources.read_named_file(Path::new(trimmed)) {
            Ok(bytes) => bytes,
            Err(NamedFileError::Unavailable) => {
                return Err(format!(
                    "{DSD_UNSUPPORTED} (this host has no filesystem for a user-named file; no \
                     sheet list was read)"
                ))
            }
            Err(NamedFileError::Missing(reason)) => {
                return Err(format!("publish.dsd.not_found: {trimmed}: {reason}"))
            }
            Err(NamedFileError::Unreadable(reason)) => {
                return Err(format!("publish.dsd.unreadable: {trimmed}: {reason}"))
            }
        };
        let document = cad_app::dsd::parse_dsd(&bytes)?;
        Ok(DsdResponse::from_document(trimmed, document))
    }

    /// Inspect one user-named `.dst` sheet set, read-only.
    ///
    /// The session owns the path checks and the stable refusal codes but stays
    /// filesystem-free: [`cad_host::HostResources::read_named_file`] supplies the
    /// bytes (a carrier with no filesystem answers `Unavailable`, reported as
    /// [`SHEET_SET_UNSUPPORTED`]), and `cad_app::sheet_set` parses them with
    /// acadrust's `sheet_set` codec. Nothing is written to the drawing or the
    /// DST, no referenced drawing or template is opened, nothing is published,
    /// the drawing's revision/history is untouched and the answer carries
    /// `readOnly: true`.
    pub fn sheet_set(&self, path: &str) -> Result<SheetSetResponse, String> {
        let trimmed = path.trim();
        if trimmed.is_empty() {
            return Err("sheetset.invalid_path: no sheet set path was given".into());
        }
        if trimmed.chars().any(char::is_control) {
            return Err(
                "sheetset.invalid_path: the sheet set path contains a control character".into(),
            );
        }
        let is_dst = {
            let name = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed);
            name.to_ascii_lowercase().ends_with(".dst")
        };
        if !is_dst {
            return Err(format!(
                "sheetset.unsupported_format: `{trimmed}` is not a .dst sheet set file path"
            ));
        }
        let bytes = match self.core.resources.read_named_file(Path::new(trimmed)) {
            Ok(bytes) => bytes,
            Err(NamedFileError::Unavailable) => {
                return Err(format!(
                    "{SHEET_SET_UNSUPPORTED} (this host has no filesystem for a user-named \
                     file; no sheet set was read)"
                ))
            }
            Err(NamedFileError::Missing(reason)) => {
                return Err(format!("sheetset.not_found: {trimmed}: {reason}"))
            }
            Err(NamedFileError::Unreadable(reason)) => {
                return Err(format!("sheetset.unreadable: {trimmed}: {reason}"))
            }
        };
        if bytes.len() > SHEET_SET_MAX_BYTES {
            return Err(format!(
                "sheetset.too_large: {trimmed} is {} bytes; the limit is \
                 {SHEET_SET_MAX_BYTES} bytes",
                bytes.len()
            ));
        }
        let inspection = cad_app::sheet_set::inspect_sheet_set(trimmed, &bytes)?;
        Ok(SheetSetResponse::from_inspection(trimmed, inspection))
    }

    /// List one user-named local folder for the DesignCenter Folders view,
    /// read-only and bounded.
    ///
    /// The session owns the path checks and the stable refusal codes but stays
    /// filesystem-free: `cad_host::HostResources::list_directory` supplies the
    /// entries (a browser carrier answers `Unavailable`, reported as
    /// [`DESIGN_CENTER_FOLDER_UNSUPPORTED`]). Nothing is written to the drawing,
    /// no file content is read and no drawing content index is built; the
    /// answer carries only entry names, folder flags and sizes the host could
    /// report. URL and UNC paths are refused by name before any filesystem
    /// access, matching the reference behavior.
    pub fn design_center_folder(&self, path: &str) -> Result<DesignCenterFolderResponse, String> {
        let trimmed = path.trim();
        if trimmed.is_empty() {
            return Err("designcenter.invalid_path: no folder path was given".into());
        }
        if trimmed.chars().any(char::is_control) {
            return Err(
                "designcenter.invalid_path: the folder path contains a control character".into(),
            );
        }
        if trimmed.contains("://") {
            return Err(format!(
                "designcenter.unsupported_path: `{trimmed}` is a URL; only local folders are \
                 browsed"
            ));
        }
        if trimmed.starts_with("\\\\") || trimmed.starts_with("//") {
            return Err(format!(
                "designcenter.unsupported_path: `{trimmed}` is a network path; UNC paths are not \
                 supported"
            ));
        }
        match self
            .core
            .resources
            .list_directory(Path::new(trimmed), cad_platform::DIRECTORY_MAX_ENTRIES)
        {
            Ok(listing) => Ok(DesignCenterFolderResponse::from_listing(listing)),
            Err(DirectoryError::Unavailable) => Err(format!(
                "{DESIGN_CENTER_FOLDER_UNSUPPORTED} (this host has no filesystem for a \
                 user-named folder; no folder was read)"
            )),
            Err(DirectoryError::Missing(reason)) => {
                Err(format!("designcenter.path_missing: {trimmed}: {reason}"))
            }
            Err(DirectoryError::NotDirectory(reason)) => {
                Err(format!("designcenter.not_directory: {trimmed}: {reason}"))
            }
            Err(DirectoryError::PermissionDenied(reason)) => Err(format!(
                "designcenter.permission_denied: {trimmed}: {reason}"
            )),
            Err(DirectoryError::Unreadable(reason)) => {
                Err(format!("designcenter.unreadable: {trimmed}: {reason}"))
            }
        }
    }

    /// Inspect one user-named `.dxf`/`.dwg` file's definition index, read-only.
    ///
    /// The session owns the path checks and the stable refusal codes but stays
    /// filesystem-free: `cad_host::HostResources::read_named_drawing_file`
    /// supplies the bounded bytes (a carrier with no filesystem answers
    /// `Unavailable`, reported as [`DESIGN_CENTER_CONTENT_UNSUPPORTED`]), and
    /// `cad_app::design_center::inspect_design_center_content` parses them into
    /// a temporary `ImportedDrawing` and projects its real definition tables
    /// (blocks, layers, linetypes, text styles, dimension styles).
    ///
    /// Nothing is inserted, redefined, opened as a second document or written
    /// to the current drawing; its revision/history/selection are untouched.
    /// URL and UNC paths are refused before any filesystem access. Over the
    /// file bound answers `designcenter.too_large`, over the row cap cuts the
    /// lists and sets `truncated` while keeping the real totals in `counts`.
    pub fn design_center_content(&self, path: &str) -> Result<DesignCenterContentResponse, String> {
        let trimmed = path.trim();
        if trimmed.is_empty() {
            return Err("designcenter.invalid_path: no drawing path was given".into());
        }
        if trimmed.chars().any(char::is_control) {
            return Err(
                "designcenter.invalid_path: the drawing path contains a control character".into(),
            );
        }
        if trimmed.contains("://") {
            return Err(format!(
                "designcenter.unsupported_path: `{trimmed}` is a URL; only local drawing files \
                 are inspected"
            ));
        }
        if trimmed.starts_with("\\\\") || trimmed.starts_with("//") {
            return Err(format!(
                "designcenter.unsupported_path: `{trimmed}` is a network path; UNC paths are not \
                 supported"
            ));
        }
        let is_drawing_name = {
            let name = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed);
            let lower = name.to_ascii_lowercase();
            lower.ends_with(".dxf") || lower.ends_with(".dwg")
        };
        if !is_drawing_name {
            return Err(format!(
                "designcenter.unsupported_format: `{trimmed}` is not a .dxf or .dwg drawing path"
            ));
        }
        let bytes = match self
            .core
            .resources
            .read_named_drawing_file(Path::new(trimmed), DESIGN_CENTER_CONTENT_MAX_BYTES)
        {
            Ok(bytes) => bytes,
            Err(HostDrawingFileError::Unavailable) => {
                return Err(format!(
                    "{DESIGN_CENTER_CONTENT_UNSUPPORTED} (this host has no filesystem for a \
                     user-named drawing file; no drawing content was read)"
                ))
            }
            Err(HostDrawingFileError::Missing(reason)) => {
                return Err(format!("designcenter.path_missing: {trimmed}: {reason}"))
            }
            Err(HostDrawingFileError::Unreadable(reason)) => {
                return Err(format!("designcenter.unreadable: {trimmed}: {reason}"))
            }
            Err(HostDrawingFileError::TooLarge { size, limit }) => {
                return Err(format!(
                    "designcenter.too_large: {trimmed} is {size} bytes; the limit is {limit} \
                     bytes"
                ))
            }
        };
        if bytes.len() as u64 > DESIGN_CENTER_CONTENT_MAX_BYTES {
            return Err(format!(
                "designcenter.too_large: {trimmed} is {} bytes; the limit is \
                 {DESIGN_CENTER_CONTENT_MAX_BYTES} bytes",
                bytes.len()
            ));
        }
        let inspection = cad_app::design_center::inspect_design_center_content(
            trimmed,
            &bytes,
            DESIGN_CENTER_CONTENT_MAX_ROWS,
        )?;
        Ok(DesignCenterContentResponse::from_inspection(
            trimmed, inspection,
        ))
    }

    /// Inspect one user-named `.dxf`/`.dwg` source for the XREF Attach dialog,
    /// read-only.
    ///
    /// The session owns the input checks and stable `xref.attach_info_*` codes
    /// but stays filesystem-free: the host's external-reference policy
    /// (`HostResources::xref_options`, the same policy and file source `-XREF
    /// ATTACH` uses) provides the path roots and bytes, and the connector
    /// resolves the path under `check_xref_path`, reads only that source file
    /// within the bounded runtime xref limit and projects its `$INSUNITS`.
    ///
    /// `path_type == "none"` never reads or resolves the source (matching the
    /// attach command, which stores a No-path row unloaded): the answer carries
    /// `unknown` units, no factor and `null` resolved/saved paths. A carrier
    /// with no external-reference file source answers
    /// [`XREF_ATTACH_INFO_UNSUPPORTED`], never an empty success. Nothing is
    /// inserted, redefined or written to the open drawing; its revision and
    /// history are untouched.
    pub fn xref_attach_info(
        &self,
        path: &str,
        path_type: &str,
    ) -> Result<XrefAttachInfoResponse, String> {
        let trimmed = path.trim();
        let parsed_path_type = match path_type {
            "full" => XrefPathType::Full,
            "relative" => XrefPathType::Relative,
            "none" => XrefPathType::None,
            other => {
                return Err(format!(
                    "xref.attach_info_invalid_path_type: `{other}` is not full, relative or \
                     none"
                ))
            }
        };
        if trimmed.is_empty() {
            return Err(
                "xref.attach_info_invalid_path: no referenced drawing path was given".into(),
            );
        }
        if trimmed.chars().any(char::is_control) {
            return Err(
                "xref.attach_info_invalid_path: the referenced drawing path contains a control \
                 character"
                    .into(),
            );
        }
        let host_unit = self.current_document_unit();
        let host_token = attach_unit_token(&host_unit).to_string();
        if parsed_path_type == XrefPathType::None {
            return Ok(XrefAttachInfoResponse {
                read_only: true,
                path: trimmed.to_string(),
                path_type: attach_path_type_token(&parsed_path_type).to_string(),
                resolved_path: None,
                found_in: None,
                saved_path: None,
                format: None,
                source_unit: XREF_ATTACH_UNIT_UNKNOWN.to_string(),
                host_unit: host_token,
                factor: None,
                factor_known: false,
                preview: None,
            });
        }
        let options = self.core.resources.xref_options(&self.core);
        let host_path = self.core.opened_source_path();
        let info = match cad_app::xref_attach_info::inspect_xref_attach_source(
            parsed_path_type,
            trimmed,
            options.as_ref(),
            host_path.as_deref(),
        ) {
            Ok(info) => info,
            Err(error) => return Err(xref_attach_info_refusal(trimmed, error)),
        };
        let source_unit = info.units.source.clone();
        let factor = cad_app::xref_attach_info::xref_unit_factor(source_unit.clone(), host_unit);
        Ok(XrefAttachInfoResponse {
            read_only: true,
            path: trimmed.to_string(),
            path_type: attach_path_type_token(&parsed_path_type).to_string(),
            resolved_path: Some(info.resolved_path),
            found_in: info.found_in,
            saved_path: Some(info.saved_path),
            format: Some(info.format),
            source_unit: attach_unit_token(&source_unit).to_string(),
            host_unit: host_token,
            factor_known: factor.is_some(),
            factor,
            preview: info.preview.map(attach_preview_from_source),
        })
    }

    /// The open document's source unit, or the unknown drawing-unit context
    /// when no document is open. Never guesses a named unit.
    fn current_document_unit(&self) -> Unit {
        let controller = self.core.controller.borrow();
        controller
            .application
            .workspace
            .documents
            .get(&controller.document_id)
            .map(|document| document.units.source.clone())
            .unwrap_or(Unit::DrawingUnits)
    }
}
