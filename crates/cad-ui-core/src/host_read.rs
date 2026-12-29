//! **Request-carrying host reads**: one tagged envelope, one seam (ADR-0042 D11).
//!
//! Two families of reads reach the shared command layer:
//!
//! * **owner-tick projections** ([`crate::session::ControlReads`]) — no
//!   arguments, mirrored ahead of time (`cad_settings`, `cad_layers`,
//!   `cad_fonts`, the plugin-API snapshot). A `dom-canvas` carrier answers from
//!   its live session, a desktop carrier from the last tick's mirror.
//! * **request-carrying reads** ([`HostReads`]) — the caller supplies the
//!   question (a filter, a page window, …), so no mirror can precompute it and
//!   the host has to run it on the thread that owns the `!Send` session.
//!
//! Before this module the second family had its own trait trio per request kind
//! (a per-kind host trait, reads trait and seam newtype), which forced **one seam
//! file per carrier per kind**. Now there is exactly one seam shape:
//!
//! ```text
//! wire row ─► HostReads::host_read(&HostReadRequest)
//!                       │  desktop: HostReadSeam ─► HostReadHost (marshals to the session thread)
//!                       │  wasm:    CadSession::host_read (same thread, direct)
//!                       ▼
//!              HostReadAnswer (tagged by the same `kind`)
//! ```
//!
//! # Adding a request kind
//!
//! Today [`HostReadRequest`] has variants such as `bimQuery`, `paramList`,
//! `mechanicalTree`, `actionRecorder` and `layerStates`. Each `kind` is spelled
//! once, in its module's constant (`BIM_QUERY_KIND`, `PARAM_LIST_KIND`,
//! `LAYER_STATES_KIND`); the serialized tag and the decoder read that constant,
//! and a test pins them together.
//!
//! **A new kind must not add a per-carrier file.** Add a variant here plus the
//! matching [`HostReadAnswer`] variant, give it its own honest
//! [`no_seam_refusal`] word, and route it in
//! [`crate::session::host_read`]. The four carrier seam files keep one
//! `HostReadFn` closure each and never learn the new kind: the marshalling and
//! the refusal live here, the session method lives in
//! [`crate::session::CadSession::host_read`].
//!
//! # Refusals
//!
//! * No seam installed → the kind's own marker ([`BIM_UNSUPPORTED`] for a BIM
//!   query): "this carrier has no lane", never an empty answer that would read
//!   as "this document has no data".
//! * A `kind` this build does not know → [`HOST_READ_UNKNOWN_KIND`]. The
//!   decoder names it instead of coercing the request into the one kind it does
//!   know.

use std::sync::Arc;

use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::action_recorder::{ActionRecorderSnapshot, ACTION_RECORDER_UNSUPPORTED};
use crate::bim::{BimFilterWire, BimQueryResponse, BIM_DEFAULT_LIMIT, BIM_UNSUPPORTED};
use crate::capture::{
    CaptureResponse, CAPTURE_KIND, CAPTURE_UNSUPPORTED, FULL_CAPTURE_KIND, FULL_CAPTURE_UNSUPPORTED,
};
use crate::design_center::{
    DesignCenterContentResponse, DesignCenterFolderResponse, DESIGN_CENTER_CONTENT_KIND,
    DESIGN_CENTER_CONTENT_UNSUPPORTED, DESIGN_CENTER_FOLDER_KIND, DESIGN_CENTER_FOLDER_UNSUPPORTED,
};
use crate::display::{DisplayResponse, DISPLAY_KIND, DISPLAY_UNSUPPORTED};
use crate::dsd::{DsdResponse, DSD_KIND, DSD_UNSUPPORTED};
use crate::layer_state::{LayerStatesResponse, LAYER_STATES_KIND, LAYER_STATES_UNSUPPORTED};
use crate::match_photo::{MatchPhotoResponse, MATCH_PHOTO_KIND, MATCH_PHOTO_UNSUPPORTED};
use crate::material::{MaterialsResponse, MATERIALS_KIND, MATERIALS_UNSUPPORTED};
use crate::mechanical::{
    MechanicalTreeResponse, MECHANICAL_TREE_KIND, MECHANICAL_TREE_UNSUPPORTED,
};
use crate::outliner::{OutlinerResponse, OUTLINER_KIND, OUTLINER_UNSUPPORTED};
use crate::overlays::{OverlaysResponse, OVERLAYS_KIND, OVERLAYS_UNSUPPORTED};
use crate::page_setups::{PageSetupsResponse, PAGE_SETUPS_KIND, PAGE_SETUPS_UNSUPPORTED};
use crate::param::{ParamListResponse, PARAM_LIST_KIND, PARAM_LIST_UNSUPPORTED};
use crate::plot_style::{
    PlotStyleTableResponse, PLOT_STYLE_TABLE_KIND, PLOT_STYLE_TABLE_UNSUPPORTED,
};
use crate::purge::{PurgeCandidatesResponse, PURGE_CANDIDATES_KIND, PURGE_CANDIDATES_UNSUPPORTED};
use crate::scene::{ScenesResponse, SCENES_KIND, SCENES_UNSUPPORTED};
use crate::sheet_set::{SheetSetResponse, SHEET_SET_KIND, SHEET_SET_UNSUPPORTED};
use crate::texture::{TexturesResponse, TEXTURES_KIND, TEXTURES_UNSUPPORTED};
include!("bim_query.rs");
include!("host_read_seam.rs");

#[cfg(test)]
mod tests;
