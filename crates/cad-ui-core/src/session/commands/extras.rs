//! Typed-argument grammars of the 2026-11-07 extras batch.
//!
//! These are **argument forms of canonical selectors**, never new IPC:
//! [`PAN_SELECTOR`] (`-PAN`), [`TRACE_SELECTOR`], [`MOCORO_SELECTOR`],
//! [`MSTRETCH_SELECTOR`], [`VIEWRES_SELECTOR`], [`DETAIL_SELECTOR`], [`VSCURRENT_SELECTOR`],
//! [`IBL_SELECTOR`], [`WIPEOUTFRAME_SELECTOR`], [`CVPORT_SELECTOR`],
//! [`ELEV_SELECTOR`], [`FSMODE_SELECTOR`], [`COLOR_SELECTOR`] (`-COLOR` is the
//! same token) and [`LINETYPE_SELECTOR`] are admitted by
//! [`super::ARGUMENT_SELECTORS`], parsed here, and dispatched by the session as
//! the matching [`cad_app::CommandId`] with a payload.
//!
//! `SKETCH` has **no** command-line grammar in this build: its complete input (a
//! sampled point sequence) is carried by a host/IPC payload, not by one selector
//! argument. `MSTRETCH`'s typed form (base, delta, then one or more logical
//! windows) is [`parse_mstretch_argument`].
//!
//! Grammar:
//!
//! * `-PAN <dx> <dy>` or `-PAN <x1> <y1> <x2> <y2>` → one `Points([delta])`
//!   payload for the existing `PAN` camera path;
//! * `TRACE <x1> <y1> <x2> <y2> <width>` (five finite numbers, width > 0);
//! * `MOCORO MOVE|COPY <dx> <dy>` / `MOCORO ROTATE <bx> <by> <degrees>` /
//!   `MOCORO SCALE <bx> <by> <factor>`;
//! * `MSTRETCH <base_x> <base_y> <delta_x> <delta_y> <x1> <y1> <x2> <y2> […]`;
//! * `VIEWRES <integer 1..=1000>`;
//! * `DETAIL <COARSE|MEDIUM|FINE>` (the session detail level; this build
//!   approximates it as a curve chord-segment-density multiplier);
//! * `VSCURRENT <WIREFRAME|2DWIREFRAME|2D|SHADED|SHADEDWITHEDGES>` (the command
//!   layer names the unsupported styles);
//! * `IBL ON|OFF` (also `1`/`0`; the session PBR environment-lighting switch —
//!   the bare selector toggles);
//! * `WIPEOUTFRAME <0|1|2>` (the system-variable spelling of `WIPEOUT Frames`;
//!   the bare selector reports the current value);
//! * `CVPORT <n>` (the session current-viewport marker of the active paper
//!   layout, one-based; the bare selector reports it);
//! * `ELEV <height>` (the session elevation new objects are created at; the bare
//!   selector reports the token);
//! * `FSMODE ON|OFF` (the session `FS` chain mode; the bare selector reports it);
//! * `COLOR <aci 0..=256>` / `COLOR BYLAYER|BYBLOCK` (the session current-colour
//!   token every created entity inherits; the bare selector reports it);
//! * `LINETYPE LIST` / `LINETYPE SET <name>` (the name takes the whole
//!   remainder, spaces allowed) / `LINETYPE CREATE <name> <dash>,<gap>,…
//!   [DESCRIPTION <text>]` / `LINETYPE DELETE <name>`. `CREATE`/`DELETE` are the
//!   table writes; `-LINETYPE` is the alias of the same selector and therefore
//!   the same grammar and the same handler.

#![allow(unused_imports, unused_macros)]
use cad_app::{CommandPayload, DetailLevel, LinetypeCommand, MocoroCommand};
use cad_domain::Point3;

use super::arguments::parse_signed_decimal;

mod pan_selector;
mod parse_fsmode_argument;
pub(crate) use pan_selector::{
    color_out_of_domain_reason, parse_linetype_create, BY_BLOCK_ACI, BY_LAYER_ACI,
};
pub use pan_selector::{
    parse_color_argument, parse_cvport_argument, parse_detail_level_argument, parse_elev_argument,
    parse_ibl_argument, parse_linetype_argument, parse_mocoro_argument, parse_pan_argument,
    parse_trace_argument, parse_viewres_argument, parse_vscurrent_argument,
    parse_wipeoutframe_argument, COLOR_SELECTOR, CVPORT_SELECTOR, DASH_COLOR_SELECTOR,
    DETAIL_SELECTOR, ELEV_SELECTOR, FSMODE_SELECTOR, IBL_SELECTOR, LINETYPE_SELECTOR,
    MOCORO_SELECTOR, MSTRETCH_SELECTOR, PAN_SELECTOR, TRACE_SELECTOR, VIEWRES_SELECTOR,
    VSCURRENT_SELECTOR, WIPEOUTFRAME_SELECTOR,
};
pub(crate) use parse_fsmode_argument::{decimal, invalid, point, tokens};
pub use parse_fsmode_argument::{parse_fsmode_argument, parse_mstretch_argument};
