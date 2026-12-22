//! The shared session half of request-carrying host reads (ADR-0042 D11).
//!
//! [`CadSession::host_read`] is the one place a host — native or wasm — turns a
//! [`HostReadRequest`] into a [`HostReadAnswer`] on the thread that owns the
//! `!Send` document. Today the kinds are a BIM query (backend rules in
//! `cad_query::bim`), the document-level parameter list (ADR-0043 P1), the
//! mechanical FeatureManager tree, the action-recorder state, the session's
//! saved named layer states and the other tray reads; this module only routes,
//! never filters or counts.
//!
//! Desktop carriers do not call the session directly: the registry row goes
//! through [`HostReads`], which [`super::wire::QueueReads`] forwards to the host's
//! [`HostReadSeam`] (the closure that marshals onto this thread). A carrier with
//! no seam keeps the kind's own named refusal from
//! [`crate::host_read::no_seam_refusal`].
//!
//! # Adding a kind
//!
//! Add the match arm here (the session method) and the wire row that builds the
//! request; **no per-carrier file changes**. `cad_bim_query` is such a row: its
//! name, arguments and reply shape are unchanged, and
//! [`bim_query`] is the adapter from its three decoded fields.

use std::path::Path;
use std::sync::Arc;

use cad_db::XrefPathType;
use cad_domain::Unit;
use cad_host::HostDrawingFileError;
use cad_platform::{DirectoryError, NamedFileError};

use crate::action_recorder::ActionRecorderSnapshot;
use crate::bim::{BimFilterWire, BimQueryRequest, BimQueryResponse};
use crate::capture::{CaptureResponse, FULL_CAPTURE_UNSUPPORTED};
use crate::design_center::{
    DesignCenterContentResponse, DesignCenterFolderResponse, DESIGN_CENTER_CONTENT_MAX_BYTES,
    DESIGN_CENTER_CONTENT_MAX_ROWS, DESIGN_CENTER_CONTENT_UNSUPPORTED,
    DESIGN_CENTER_FOLDER_UNSUPPORTED,
};
use crate::display::DisplayResponse;
use crate::dsd::{DsdResponse, DSD_UNSUPPORTED};
use crate::host_read::{
    HostReadAnswer, HostReadHost, HostReadRequest, HostReadSeam, HostReads, HOST_READ_UNKNOWN_KIND,
};
use crate::layer_state::LayerStatesResponse;
use crate::match_photo::MatchPhotoResponse;
use crate::material::MaterialsResponse;
use crate::mechanical::MechanicalTreeResponse;
use crate::outliner::OutlinerResponse;
use crate::overlays::OverlaysResponse;
use crate::page_setups::PageSetupsResponse;
use crate::param::ParamListResponse;
use crate::plot_style::{PlotStyleTableResponse, PLOT_STYLE_TABLE_UNSUPPORTED};
use crate::purge::PurgeCandidatesResponse;
use crate::scene::ScenesResponse;
use crate::sheet_set::{SheetSetResponse, SHEET_SET_MAX_BYTES, SHEET_SET_UNSUPPORTED};
use crate::texture::TexturesResponse;
use crate::xref_attach_info::{
    attach_path_type_token, attach_preview_from_source, attach_unit_token,
    XrefAttachInfoResponse, XREF_ATTACH_INFO_UNSUPPORTED, XREF_ATTACH_UNIT_UNKNOWN,
};

use super::wire::QueueReads;
use super::CadSession;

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

    /// The current CAD-layer frame as lossless PNG bytes.
    ///
    /// One explicit readback on the owner thread: it publishes any prepared
    /// scene, renders the current view if dirty and reads the presented target
    /// back. A missing document/frame is the host's own explicit refusal, never
    /// an empty image.
    pub fn capture_frame(&self) -> Result<CaptureResponse, String> {
        let frame = self
            .core
            .capture_frame_png()
            .map_err(|error| crate::session::cad_error_text(&error))?;
        Ok(CaptureResponse::from_png(
            frame.width,
            frame.height,
            &frame.png,
        ))
    }
}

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
