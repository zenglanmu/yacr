//! The typed `PDMODE <n>` / `PDSIZE <n>` lines: the drawing POINT display style
//! sysvars.
//!
//! Both are **document writes**, unlike the session-scoped `SNAPUNIT`: the value
//! goes into the open drawing's header (`$PDMODE` / `$PDSIZE`) through the
//! ordinary command funnel, so it bumps the document revision (which is what
//! refreshes the cached marker style) and records **no** undo entry (`cad-history`
//! has no header patch kind). The command layer owns the validation; this module
//! only parses the typed argument with the one grammar in
//! [`super::parse_pdmode_argument`] / [`super::parse_pdsize_argument`] and
//! dispatches the corresponding payload.
//!
//! `PDMODE` is an **integer** field: a fractional `PDMODE 3.5` is refused with a
//! stable reason rather than rounded, because `$PDMODE` is a bit field and
//! rounding would draw a marker nobody asked for.
//!
//! Kept in its own module only to keep `session/mod.rs` within the file-size
//! budget; the argument-selector dispatch
//! ([`CadSession::argument_command`]) lives here for the same reason.

#![allow(unused_imports, unused_macros)]
use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

use super::annot_arguments::{
    CENTERLINE_SELECTOR, CENTERMARK_SELECTOR, GROUPEDIT_SELECTOR, GROUP_SELECTOR,
    HATCHSETORIGIN_SELECTOR, LEADER_SELECTOR, QLEADER_SELECTOR, TEXTFIT_SELECTOR, UNGROUP_SELECTOR,
};
use super::commands::{
    parse_color_argument, parse_cvport_argument, parse_detail_level_argument, parse_elev_argument,
    parse_fsmode_argument, parse_ibl_argument, parse_linetype_argument, parse_mocoro_argument,
    parse_mstretch_argument, parse_pan_argument, parse_trace_argument, parse_viewres_argument,
    parse_vscurrent_argument, parse_wipeoutframe_argument, ARRAYPATH_SELECTOR, AUDIT_SELECTOR,
    CHAMFER_SELECTOR, COLOR_SELECTOR, CVPORT_SELECTOR, DASH_COLOR_SELECTOR,
    DASH_IMAGEADJUST_SELECTOR, DASH_TABLE_SELECTOR, DETAIL_SELECTOR, DONUT_SELECTOR,
    DRAWORDER_SELECTOR, ELEV_SELECTOR, EXPLODE_SELECTOR,
    FILLET_SELECTOR, FILTER_SELECTOR, FIND_REPORT_SELECTOR, FIND_SELECTOR, FSMODE_SELECTOR,
    GETSEL_SELECTOR, HELIX_SELECTOR, IBL_SELECTOR, IMAGEADJUST_SELECTOR, IMAGEATTACH_SELECTOR,
    IMAGECLIP_SELECTOR, JOIN_SELECTOR, JULIAN_SELECTOR, LINETYPE_SELECTOR, MATCHCELL_SELECTOR,
    MIRROR_SELECTOR, MLINE_SELECTOR, MLSTYLE_SELECTOR, MOCORO_SELECTOR, MPEDIT_SELECTOR,
    MREDO_SELECTOR, MSTRETCH_SELECTOR, MULTIPLE_SELECTOR, OFFSET_SELECTOR, OVERKILL_SELECTOR,
    PAN_SELECTOR, PURGE_SELECTOR, QSELECT_SELECTOR, RENAME_SELECTOR, REVCLOUD_SELECTOR,
    SETVAR_SELECTOR, SOLID_SELECTOR, SSX_SELECTOR, SYSVARMONITOR_SELECTOR, TABLEDIT_SELECTOR,
    TABLEEXPORT_SELECTOR, TABLESTYLE_SELECTOR, TABLE_SELECTOR, TEXTMASK_SELECTOR, TRACE_SELECTOR,
    TREX_SELECTOR, TXT2MTXT_SELECTOR, VIEWRES_SELECTOR, VSCURRENT_SELECTOR, WIPEOUTFRAME_SELECTOR,
    WIPEOUT_SELECTOR,
};
use super::diagnostics::cad_error_text;
use super::dim_arguments::{
    DIMEDIT_SELECTOR, DIMJOGLINE_SELECTOR, DIMOVERRIDE_SELECTOR, DIMSPACE_SELECTOR,
    DIMSTYLE_SELECTOR, DIMTEDIT_SELECTOR, QDIM_SELECTOR,
};
use super::{
    CadSession, ALIASEDIT_SELECTOR, ARGUMENT_SELECTOR, HATCHEDIT_SELECTOR, JUSTIFYTEXT_SELECTOR,
    PDMODE_SELECTOR, PDSIZE_SELECTOR, PEDIT_SELECTOR, REDEFINE_SELECTOR, SNAPUNIT_SELECTOR,
    SPACE_SELECTOR, TCASE_SELECTOR, TCIRCLE_SELECTOR, TCOUNT_SELECTOR, TEXTALIGN_SELECTOR,
    TORIENT_SELECTOR, TSCALE_SELECTOR, UNDEFINE_SELECTOR,
};

mod argument_command;
mod point_style_argument;
pub(crate) use point_style_argument::invalid_extras_argument_reason;
