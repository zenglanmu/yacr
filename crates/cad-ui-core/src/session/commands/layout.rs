//! Typed argument grammars of the 2026-11-07 layout / viewport batch.
//!
//! These are **argument forms of canonical selectors**, never a second IPC:
//! [`LAYOUT_SELECTOR`] … [`LAYVPI_SELECTOR`] are admitted by
//! [`super::ARGUMENT_SELECTORS`], parsed here, and dispatched by the session as
//! the matching [`cad_app::CommandId`] with a [`cad_app::LayoutPayload`].
//!
//! The grammar is deliberately narrow and documented:
//!
//! * `LAYOUT LIST|NEW <name>|RENAME <old> <new>|DELETE <name>|SET <name>|
//!   COPY <source> <new-name>`; `LAYOUT TEMPLATE` is a named refusal
//!   (`layout.template_not_implemented`, no cross-drawing template model);
//! * `LAYOUTMERGE <source> <target>`;
//! * `LAYOUTWIZARD <name> [<paper> <width> <height>] [ARRANGE <arrangement>]
//!   [PLOTDEVICE|PLOTSTYLE|TITLEBLOCK <name>]`;
//! * `PAGESETUP|-PAGESETUP <layout> <paper> <width> <height> [<num>:<den>]
//!   [0|90|180|270] [AREA <kind>]`, plus the named-library forms of the same
//!   selector:
//!   `APPLY <name> <layout>`, `MODIFY <name> <paper> <width> <height>
//!   [<num>:<den>] [0|90|180|270]`, `SAVE <name> <layout>`, `RENAME <old> <new>`
//!   and `DELETE <name>` (reserved unquoted first words; quote a layout named
//!   like one of them);
//! * `PSETUPIN|-PSETUPIN <source-layout> <target-layout>`;
//! * `MVIEW <minx> <miny> <maxx> <maxy>`, `MVIEW POLY <x> <y> ...`,
//!   `MVIEW LOCK|UNLOCK [<index>]`, `MVIEW HIDEPLOT ON|OFF [<index>]` (the
//!   remaining `MVIEW` options are named refusals);
//! * `VPORTS <rows> <cols>|SINGLE|2 VERTICAL|HORIZONTAL|3 VERTICAL|HORIZONTAL|
//!   4 [EQUAL]` (`-VPORTS` normalizes here); named configurations and the
//!   asymmetric Standard arrangements are named refusals;
//! * `VPCLIP RECT <minx> <miny> <maxx> <maxy>`, `VPCLIP POLY <x> <y> ...`,
//!   `VPCLIP OBJECT` (one selected closed straight paper-space polyline) and
//!   `VPCLIP DELETE` (named refusal);
//! * `VPSCALE <scale-name-or-ratio>`;
//! * `LAYVPI <layer>[,<layer>...]`.
//!
//! A single-name form takes the whole remainder (spaces allowed). The two-name
//! forms split at the first whitespace, so their **left-hand** name cannot
//! contain a space; that is a grammar boundary, not a guessed name.
//! `LAYOUTWIZARD`'s name is the first token because the optional paper triple
//! follows it; `PAGESETUP` takes its layout and paper as names (one token, or a
//! double-quoted name when it contains spaces — a printed paper name is a real
//! stored value). `PSETUPIN` is a single-token form for the same reason as
//! `LAYOUTWIZARD`. `-PAGESETUP`/`-PSETUPIN` are distinct extended selectors, not
//! aliases, and share their canonical sibling's grammar.

#![allow(unused_imports, unused_macros)]
use cad_app::{
    LayoutPayload, PaperSetup, StandardViewportConfiguration, UnavailableWizardStep,
    WizardArrangement,
};
use cad_db::{PlotRotation, PlotType};
use cad_domain::Point3;

mod layout_selector;
mod parse_vpsync_argument;
pub(crate) use layout_selector::{
    is_layoutwizard_key, parse_pagesetup_rotation, parse_pagesetup_scale, LAYOUTWIZARD_GRAMMAR,
    LAYOUTWIZARD_OPTIONS,
};
pub use layout_selector::{
    parse_alignspace_argument, parse_layout_argument, parse_layoutmerge_argument,
    parse_layoutwizard_argument, parse_pagesetup_argument, parse_psetupin_argument,
    ALIGNSPACE_SELECTOR, DASH_PAGESETUP_SELECTOR, DASH_PSETUPIN_SELECTOR, LAYOUTMERGE_SELECTOR,
    LAYOUTWIZARD_SELECTOR, LAYOUT_SELECTOR, LAYVPI_SELECTOR, MVIEW_SELECTOR, PAGESETUP_SELECTOR,
    PSETUPIN_SELECTOR, VPCLIP_SELECTOR, VPORTS_SELECTOR, VPSCALE_SELECTOR, VPSYNC_SELECTOR,
};
pub(crate) use parse_vpsync_argument::{
    invalid, is_asymmetric_viewport_configuration, is_named_viewport_configuration,
    named_configuration_refusal, normalize_vports_words, split_word,
    standard_viewport_configuration, VPORTS_USAGE,
};
pub use parse_vpsync_argument::{
    parse_layvpi_argument, parse_mview_argument, parse_mview_command, parse_vpclip_argument,
    parse_vports_argument, parse_vpscale_argument, parse_vpsync_argument, MViewCommandArgument,
};
