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
    attach_path_type_token, attach_preview_from_source, attach_unit_token, XrefAttachInfoResponse,
    XREF_ATTACH_INFO_UNSUPPORTED, XREF_ATTACH_UNIT_UNKNOWN,
};

use super::wire::QueueReads;
use super::CadSession;
include!("host_read_host.rs");

impl CadSession {}
include!("scenes_display.rs");
include!("capture_frame.rs");
include!("host_read_bim.rs");
