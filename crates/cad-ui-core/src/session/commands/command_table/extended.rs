//! Extended session, report and refusal selectors.
//!
//! Split out of `commands.rs` for the code-size gate. The rows are copied in
//! their original order; `command_table::TABLE` concatenates the parts into
//! [`super::super::COMMAND_TABLE`] without changing any selector or id.

use cad_app::{CommandId, ExtendedCommandId};

use super::Row;

#[rustfmt::skip]
pub(super) const ROWS: &[Row] = &[
    // The sustained extended-command batch: payload-free session toggles and
    // read-only reports. All ten ride the single `CommandId::Extended` wrapper.
    ("QTEXT", CommandId::Extended(ExtendedCommandId::QText)),
    ("FILL", CommandId::Extended(ExtendedCommandId::Fill)),
    ("TFRAMES", CommandId::Extended(ExtendedCommandId::TFrames)),
    ("EDGES", CommandId::Extended(ExtendedCommandId::Edges)),
    (
        "EDGECOLOR",
        CommandId::Extended(ExtendedCommandId::EdgeColor),
    ),
    (
        "REGENAUTO",
        CommandId::Extended(ExtendedCommandId::RegenAuto),
    ),
    ("ISODRAFT", CommandId::Extended(ExtendedCommandId::IsoDraft)),
    ("BCOUNT", CommandId::Extended(ExtendedCommandId::BlockCount)),
    (
        "COUNT",
        CommandId::Extended(ExtendedCommandId::CountObjects),
    ),
    ("EDITTIME", CommandId::Extended(ExtendedCommandId::EditTime)),
    ("JULIAN", CommandId::Extended(ExtendedCommandId::JulianDate)),
    ("XLIST", CommandId::Extended(ExtendedCommandId::XList)),
    // Wave 2 (2026-11-09): thirty more payload-free names. The first ten are
    // session tokens (each reads or flips one `SessionState::drafting_extras`
    // token; no renderer consumer exists), the next eight are read-only reports,
    // and the last twelve are stable named refusals. All 40 extended names ride
    // the single `CommandId::Extended` wrapper and are Viewer-legal.
    ("DRAGMODE", CommandId::Extended(ExtendedCommandId::DragMode)),
    ("APERTURE", CommandId::Extended(ExtendedCommandId::Aperture)),
    ("ISOPLANE", CommandId::Extended(ExtendedCommandId::IsoPlane)),
    (
        "HIGHLIGHTNEW",
        CommandId::Extended(ExtendedCommandId::HighlightNew),
    ),
    (
        "TRAYSETTINGS",
        CommandId::Extended(ExtendedCommandId::TraySettings),
    ),
    (
        "TEXTSCR",
        CommandId::Extended(ExtendedCommandId::TextScreen),
    ),
    (
        "GRAPHSCR",
        CommandId::Extended(ExtendedCommandId::GraphScreen),
    ),
    (
        "FINDINCLUDE",
        CommandId::Extended(ExtendedCommandId::FindInclude),
    ),
    (
        "FINDMATCH",
        CommandId::Extended(ExtendedCommandId::FindMatch),
    ),
    (
        "REVCLOUDPROPERTIES",
        CommandId::Extended(ExtendedCommandId::RevCloudProperties),
    ),
    (
        "SYSVARMONITOR",
        CommandId::Extended(ExtendedCommandId::SysVarMonitor),
    ),
    (
        "SYSVDLG",
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
    ),
    (
        "VTOPTIONS",
        CommandId::Extended(ExtendedCommandId::ViewTransitionOptions),
    ),
    (
        "ALIASEDIT",
        CommandId::Extended(ExtendedCommandId::AliasEdit),
    ),
    ("WHOHAS", CommandId::Extended(ExtendedCommandId::WhoHas)),
    ("ACADINFO", CommandId::Extended(ExtendedCommandId::AcadInfo)),
    ("PTYPE", CommandId::Extended(ExtendedCommandId::PointType)),
    (
        "SCALELISTEDIT",
        CommandId::Extended(ExtendedCommandId::ScaleListEdit),
    ),
    (
        "HYPERLINKOPTIONS",
        CommandId::Extended(ExtendedCommandId::HyperlinkOptions),
    ),
    (
        "INPUTSEARCHOPTIONS",
        CommandId::Extended(ExtendedCommandId::InputSearchOptions),
    ),
    (
        "-INPUTSEARCHOPTIONS",
        CommandId::Extended(ExtendedCommandId::DashInputSearchOptions),
    ),
    (
        "SIGVALIDATE",
        CommandId::Extended(ExtendedCommandId::SigValidate),
    ),
    ("BASE", CommandId::Extended(ExtendedCommandId::BasePoint)),
    (
        "LIMITS",
        CommandId::Extended(ExtendedCommandId::DrawingLimits),
    ),
    (
        "VIEWPLOTDETAILS",
        CommandId::Extended(ExtendedCommandId::ViewPlotDetails),
    ),
    ("VPLAYER", CommandId::Extended(ExtendedCommandId::VPlayer)),
    ("MVIEW", CommandId::Extended(ExtendedCommandId::MView)),
    ("PSBSCALE", CommandId::Extended(ExtendedCommandId::PsbScale)),
    ("PSTSCALE", CommandId::Extended(ExtendedCommandId::PstScale)),
    ("MVSETUP", CommandId::Extended(ExtendedCommandId::MvSetup)),
    // Wave 3 (2026-11-09): thirty more payload-free names. The first eight are
    // reports/session commands (two space switches reusing the existing
    // MODEL/SPACE path, four read-only table reports, two non-associative
    // no-op reports); the last twenty-two are stable named refusals. All 70
    // extended names ride the single `CommandId::Extended` wrapper and are
    // Viewer-legal.
    ("MSPACE", CommandId::Extended(ExtendedCommandId::Mspace)),
    ("PSPACE", CommandId::Extended(ExtendedCommandId::Pspace)),
    ("STYLE", CommandId::Extended(ExtendedCommandId::TextStyle)),
    ("-STYLE", CommandId::Extended(ExtendedCommandId::DashStyle)),
    (
        "MLEADERSTYLE",
        CommandId::Extended(ExtendedCommandId::MLeaderStyleList),
    ),
    ("BLOCK?", CommandId::Extended(ExtendedCommandId::BlockList)),
    (
        "DIMREASSOC",
        CommandId::Extended(ExtendedCommandId::DimReassoc),
    ),
    (
        "DIMREASSOCIATE",
        CommandId::Extended(ExtendedCommandId::DimReassociate),
    ),
    (
        "DIMJOGGED",
        CommandId::Extended(ExtendedCommandId::DimJogged),
    ),
    (
        "DIMINSPECT",
        CommandId::Extended(ExtendedCommandId::DimInspect),
    ),
    (
        "-DIMINSPECT",
        CommandId::Extended(ExtendedCommandId::DashDimInspect),
    ),
    (
        "ANNORESET",
        CommandId::Extended(ExtendedCommandId::AnnoReset),
    ),
    (
        "ANNOUPDATE",
        CommandId::Extended(ExtendedCommandId::AnnoUpdate),
    ),
    (
        "OBJECTSCALE",
        CommandId::Extended(ExtendedCommandId::ObjectScale),
    ),
    (
        "-OBJECTSCALE",
        CommandId::Extended(ExtendedCommandId::DashObjectScale),
    ),
    ("QLATTACH", CommandId::Extended(ExtendedCommandId::QlAttach)),
    (
        "QLATTACHSET",
        CommandId::Extended(ExtendedCommandId::QlAttachSet),
    ),
    (
        "QLDETACHSET",
        CommandId::Extended(ExtendedCommandId::QlDetachSet),
    ),
    (
        "ARRAYCLOSE",
        CommandId::Extended(ExtendedCommandId::ArrayClose),
    ),
    (
        "ARRAYEDIT",
        CommandId::Extended(ExtendedCommandId::ArrayEdit),
    ),
    // The bounded block-definition editor (Round 62; these three used to be
    // stable named refusals and are now real Work-only commands): BEDIT/-BEDIT
    // open one named block definition and BCLOSE saves or discards the session.
    // `BCLOSE SAVE|DISCARD` is the typed argument form of the selector.
    ("BEDIT", CommandId::BlockEdit),
    ("-BEDIT", CommandId::DashBlockEdit),
    ("BCLOSE", CommandId::BlockEditorClose),
    (
        "BCYCLEORDER",
        CommandId::Extended(ExtendedCommandId::BCycleOrder),
    ),
    ("BGRIPSET", CommandId::Extended(ExtendedCommandId::BGripSet)),
    (
        "BESETTINGS",
        CommandId::Extended(ExtendedCommandId::BEditorSettings),
    ),
    (
        "BTESTBLOCK",
        CommandId::Extended(ExtendedCommandId::BTestBlock),
    ),
    (
        "LAYERPALETTE",
        CommandId::Extended(ExtendedCommandId::LayerPalette),
    ),
    (
        "CONSTRAINTBAR",
        CommandId::Extended(ExtendedCommandId::ConstraintBar),
    ),
    (
        "CONSTRAINTSETTINGS",
        CommandId::Extended(ExtendedCommandId::ConstraintSettings),
    ),
    // Wave 4 (2026-11-09): the first extended batch with real entity writes.
    // Twelve selection-based 2D edits (CENTERMARK, CENTERLINE, NCOPY,
    // COPYTOLAYER, -COPYTOLAYER, CDORDER, FLATTEN, XPLODE, BTRIM, BEXTEND,
    // CHANGE, CHPROP) are Work-only and reuse the existing planners; the last
    // eighteen are stable named refusals and stay Viewer-legal.
    (
        "CENTERMARK",
        CommandId::Extended(ExtendedCommandId::CenterMark),
    ),
    (
        "CENTERLINE",
        CommandId::Extended(ExtendedCommandId::CenterLine),
    ),
    ("NCOPY", CommandId::Extended(ExtendedCommandId::NCopy)),
    (
        "COPYTOLAYER",
        CommandId::Extended(ExtendedCommandId::CopyToLayer),
    ),
    (
        "-COPYTOLAYER",
        CommandId::Extended(ExtendedCommandId::DashCopyToLayer),
    ),
    ("CDORDER", CommandId::Extended(ExtendedCommandId::CDOrder)),
    ("FLATTEN", CommandId::Extended(ExtendedCommandId::Flatten)),
    ("XPLODE", CommandId::Extended(ExtendedCommandId::XPlode)),
    ("BTRIM", CommandId::Extended(ExtendedCommandId::BTrim)),
    ("BEXTEND", CommandId::Extended(ExtendedCommandId::BExtend)),
    ("CHANGE", CommandId::Extended(ExtendedCommandId::Change)),
    ("CHPROP", CommandId::Extended(ExtendedCommandId::ChProp)),
    ("BSCALE", CommandId::Extended(ExtendedCommandId::BScale)),
    // The bounded 2D in-place block-reference edit (2026-11-12; these four used
    // to be stable named refusals and are now real Work-only commands):
    // REFEDIT/-REFEDIT begin, REFSET edits the working set, REFCLOSE saves or
    // discards. `REFSET ADD|REMOVE` and `REFCLOSE SAVE|DISCARD` are typed
    // argument forms of the two selectors below.
    ("REFEDIT", CommandId::RefEdit),
    ("-REFEDIT", CommandId::DashRefEdit),
    ("REFSET", CommandId::RefSet),
    ("REFCLOSE", CommandId::RefClose),
    ("MINSERT", CommandId::Extended(ExtendedCommandId::MInsert)),
    // SHP2BLK converts the selected SHAPE rows into per-glyph block definitions of their outline polylines plus one INSERT at each original position, deleting the sources in one transaction (Work-only).
    ("SHP2BLK", CommandId::Extended(ExtendedCommandId::Shp2Blk)),
    // XCLIP stores or toggles a display-only rectangular clip boundary on the one selected INSERT; the boundary is block-local so it follows move/rotate/scale (Work-only, one undo step).
    ("XCLIP", CommandId::Extended(ExtendedCommandId::Xclip)),
    (
        "BLOCKREPLACE",
        CommandId::Extended(ExtendedCommandId::BlockReplace),
    ),
    ("BREPLACE", CommandId::Extended(ExtendedCommandId::BReplace)),
    (
        "-BREPLACE",
        CommandId::Extended(ExtendedCommandId::DashBReplace),
    ),
    // SPLINEDIT is a typed argument command over one selected model-space
    // SPLINE: bounded real NURBS edits (R58).
    (
        "SPLINEDIT",
        CommandId::Extended(ExtendedCommandId::SplineEdit),
    ),
    ("MLEDIT", CommandId::Extended(ExtendedCommandId::MlEdit)),
    (
        "-MLEDIT",
        CommandId::Extended(ExtendedCommandId::DashMlEdit),
    ),
    ("BURST", CommandId::Extended(ExtendedCommandId::Burst)),
    ("CLIP", CommandId::Extended(ExtendedCommandId::Clip)),
    ("CLIPIT", CommandId::Extended(ExtendedCommandId::ClipIt)),
    ("REGION", CommandId::Extended(ExtendedCommandId::Region)),
    (
        "ADDSELECTED",
        CommandId::Extended(ExtendedCommandId::AddSelected),
    ),
    ("WBLOCK", CommandId::Extended(ExtendedCommandId::WBlock)),
    (
        "-WBLOCK",
        CommandId::Extended(ExtendedCommandId::DashWBlock),
    ),
    ("BSAVE", CommandId::Extended(ExtendedCommandId::BSave)),
    ("BSAVEAS", CommandId::Extended(ExtendedCommandId::BSaveAs)),
    ("CHSPACE", CommandId::Extended(ExtendedCommandId::ChSpace)),
];
