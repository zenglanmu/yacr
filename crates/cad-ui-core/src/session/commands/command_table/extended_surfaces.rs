//! Extended session, report and refusal selectors.
//!
//! Split out of `commands.rs` for the code-size gate. The rows are copied in
//! their original order; `command_table::TABLE` concatenates the parts into
//! [`super::super::COMMAND_TABLE`] without changing any selector or id.

use cad_app::{CommandId, ExtendedCommandId};

use super::Row;

#[rustfmt::skip]
pub(super) const ROWS: &[Row] = &[
    // Wave 5 (2026-11-09): attribute and external-reference surfaces. ATTDISP is
    // a session token; BATTMAN/BATTORDER/XREF/-XREF/EXTERNALREFERENCES(/CLOSE)
    // are read-only reports in the router, while the React chrome intercepts
    // XREF/EXTERNALREFERENCES(/CLOSE) as chrome-local selectors that open/close
    // the one References panel on the same `cad_status.references` rows; the
    // rest are stable named refusals. All Viewer-legal.
    ("ATTDISP", CommandId::Extended(ExtendedCommandId::AttDisp)),
    // `ADCINSERT <path> <kind> <name> [REDEFINE]`: build extension that copies
    // one block definition and its dependencies from a user-named drawing into
    // the current drawing, or redefines an existing block in place when the
    // trailing `REDEFINE` is present (Work-only; `BLOCK` is the only modelled
    // kind).
    ("ADCINSERT", CommandId::Extended(ExtendedCommandId::AdcInsert)),
    ("BATTMAN", CommandId::Extended(ExtendedCommandId::BattMan)),
    (
        "BATTORDER",
        CommandId::Extended(ExtendedCommandId::BattOrder),
    ),
    ("XREF", CommandId::Extended(ExtendedCommandId::XRef)),
    ("-XREF", CommandId::Extended(ExtendedCommandId::DashXRef)),
    (
        "EXTERNALREFERENCES",
        CommandId::Extended(ExtendedCommandId::ExternalReferences),
    ),
    (
        "EXTERNALREFERENCESCLOSE",
        CommandId::Extended(ExtendedCommandId::ExternalReferencesClose),
    ),
    ("ATTDEF", CommandId::Extended(ExtendedCommandId::AttDef)),
    (
        "-ATTDEF",
        CommandId::Extended(ExtendedCommandId::DashAttDef),
    ),
    ("ATTEDIT", CommandId::Extended(ExtendedCommandId::AttEdit)),
    (
        "-ATTEDIT",
        CommandId::Extended(ExtendedCommandId::DashAttEdit),
    ),
    (
        "ATTIPEDIT",
        CommandId::Extended(ExtendedCommandId::AttIpEdit),
    ),
    ("ATTIN", CommandId::Extended(ExtendedCommandId::AttIn)),
    ("ATTOUT", CommandId::Extended(ExtendedCommandId::AttOut)),
    // POINTCLOUDATTACH / -POINTCLOUDATTACH: attach one point-cloud file as a
    // content-addressed resource plus one AcDbPointCloud entity (Work-only).
    ("POINTCLOUDATTACH", CommandId::Extended(ExtendedCommandId::PointCloudAttach)),
    ("-POINTCLOUDATTACH", CommandId::Extended(ExtendedCommandId::DashPointCloudAttach)),
    ("ATTEXT", CommandId::Extended(ExtendedCommandId::AttExt)),
    (
        "-ATTEXT",
        CommandId::Extended(ExtendedCommandId::DashAttExt),
    ),
    ("EATTEDIT", CommandId::Extended(ExtendedCommandId::EAttEdit)),
    ("EATTEXT", CommandId::Extended(ExtendedCommandId::EAttExt)),
    (
        "-EATTEXT",
        CommandId::Extended(ExtendedCommandId::DashEAttExt),
    ),
    ("ATTREDEF", CommandId::Extended(ExtendedCommandId::AttRedef)),
    ("ATTSYNC", CommandId::Extended(ExtendedCommandId::AttSync)),
    ("GATTE", CommandId::Extended(ExtendedCommandId::Gatte)),
    ("XDATA", CommandId::Extended(ExtendedCommandId::XData)),
    ("XBIND", CommandId::Extended(ExtendedCommandId::XBind)),
    ("-XBIND", CommandId::Extended(ExtendedCommandId::DashXBind)),
    ("XATTACH", CommandId::Extended(ExtendedCommandId::XAttach)),
    ("ATTACH", CommandId::Extended(ExtendedCommandId::Attach)),
    (
        "-ATTACH",
        CommandId::Extended(ExtendedCommandId::DashAttach),
    ),
    ("XOPEN", CommandId::Extended(ExtendedCommandId::XOpen)),
    (
        "CLASSICXREF",
        CommandId::Extended(ExtendedCommandId::ClassicXRef),
    ),
    // Wave 6 (2026-11-09): file / plot / export surfaces. DWGLOG/LOGFILEON/
    // LOGFILEOFF are one session token (no log file is written); DWGPROPS is a
    // read-only document report; DWFFORMAT/EXPORTPDF are read-only capability
    // reports; the rest are stable named refusals. All Viewer-legal.
    ("DWGLOG", CommandId::Extended(ExtendedCommandId::DwgLog)),
    (
        "LOGFILEON",
        CommandId::Extended(ExtendedCommandId::LogFileOn),
    ),
    (
        "LOGFILEOFF",
        CommandId::Extended(ExtendedCommandId::LogFileOff),
    ),
    ("DWGPROPS", CommandId::Extended(ExtendedCommandId::DwgProps)),
    (
        "DWFFORMAT",
        CommandId::Extended(ExtendedCommandId::DwfFormat),
    ),
    (
        "EXPORTPDF",
        CommandId::Extended(ExtendedCommandId::ExportPdf),
    ),
    ("SAVEALL", CommandId::Extended(ExtendedCommandId::SaveAll)),
    ("QNEW", CommandId::Extended(ExtendedCommandId::QNew)),
    ("REVERT", CommandId::Extended(ExtendedCommandId::Revert)),
    ("CLOSEALL", CommandId::Extended(ExtendedCommandId::CloseAll)),
    (
        "CLOSEALLOTHER",
        CommandId::Extended(ExtendedCommandId::CloseAllOther),
    ),
    ("QQUIT", CommandId::Extended(ExtendedCommandId::QQuit)),
    ("QUIT", CommandId::Extended(ExtendedCommandId::Quit)),
    (
        "PROPULATE",
        CommandId::Extended(ExtendedCommandId::Propulate),
    ),
    (
        "PLOTTERMANAGER",
        CommandId::Extended(ExtendedCommandId::PlotterManager),
    ),
    (
        "STYLESMANAGER",
        CommandId::Extended(ExtendedCommandId::StylesManager),
    ),
    (
        "EXPORTSETTINGS",
        CommandId::Extended(ExtendedCommandId::ExportSettings),
    ),
    ("PREVIEW", CommandId::Extended(ExtendedCommandId::Preview)),
    (
        "EXPORTLAYOUT",
        CommandId::Extended(ExtendedCommandId::ExportLayout),
    ),
    (
        "PLOTSTAMP",
        CommandId::Extended(ExtendedCommandId::PlotStamp),
    ),
    (
        "-PLOTSTAMP",
        CommandId::Extended(ExtendedCommandId::DashPlotStamp),
    ),
    ("-PLOT", CommandId::Extended(ExtendedCommandId::DashPlot)),
    (
        "-EXPORT",
        CommandId::Extended(ExtendedCommandId::DashExport),
    ),
    (
        "ETRANSMIT",
        CommandId::Extended(ExtendedCommandId::ETransmit),
    ),
    (
        "-ETRANSMIT",
        CommandId::Extended(ExtendedCommandId::DashETransmit),
    ),
    ("ARCHIVE", CommandId::Extended(ExtendedCommandId::Archive)),
    (
        "-ARCHIVE",
        CommandId::Extended(ExtendedCommandId::DashArchive),
    ),
    ("PUBLISH", CommandId::Extended(ExtendedCommandId::Publish)),
    (
        "-PUBLISH",
        CommandId::Extended(ExtendedCommandId::DashPublish),
    ),
    (
        "AUTOPUBLISH",
        CommandId::Extended(ExtendedCommandId::AutoPublish),
    ),
    // Wave 7 (2026-11-09): dynamic-block and constraint surfaces. BVSTATE and
    // -BVSTATE are read-only reports of each selected INSERT's active
    // dynamic-block visibility state; the rest are stable named refusals. All
    // Viewer-legal.
    ("BVSTATE", CommandId::Extended(ExtendedCommandId::BvState)),
    (
        "-BVSTATE",
        CommandId::Extended(ExtendedCommandId::DashBvState),
    ),
    ("BACTION", CommandId::Extended(ExtendedCommandId::BAction)),
    (
        "BACTIONBAR",
        CommandId::Extended(ExtendedCommandId::BActionBar),
    ),
    (
        "BACTIONSET",
        CommandId::Extended(ExtendedCommandId::BActionSet),
    ),
    (
        "BACTIONTOOL",
        CommandId::Extended(ExtendedCommandId::BActionTool),
    ),
    (
        "BASSOCIATE",
        CommandId::Extended(ExtendedCommandId::BAssociate),
    ),
    (
        "BAUTHORPALETTE",
        CommandId::Extended(ExtendedCommandId::BAuthorPalette),
    ),
    (
        "BAUTHORPALETTECLOSE",
        CommandId::Extended(ExtendedCommandId::BAuthorPaletteClose),
    ),
    (
        "BCONSTRUCTION",
        CommandId::Extended(ExtendedCommandId::BConstruction),
    ),
    (
        "BCPARAMETER",
        CommandId::Extended(ExtendedCommandId::BCParameter),
    ),
    (
        "-BCPARAMETER",
        CommandId::Extended(ExtendedCommandId::DashBCParameter),
    ),
    (
        "BPARAMETER",
        CommandId::Extended(ExtendedCommandId::BParameter),
    ),
    (
        "BLOOKUPTABLE",
        CommandId::Extended(ExtendedCommandId::BLookupTable),
    ),
    ("BTABLE", CommandId::Extended(ExtendedCommandId::BTable)),
    ("BVHIDE", CommandId::Extended(ExtendedCommandId::BvHide)),
    ("BVSHOW", CommandId::Extended(ExtendedCommandId::BvShow)),
    (
        "RESETBLOCK",
        CommandId::Extended(ExtendedCommandId::ResetBlock),
    ),
    (
        "AUTOCONSTRAIN",
        CommandId::Extended(ExtendedCommandId::AutoConstrain),
    ),
    (
        "DELCONSTRAINT",
        CommandId::Extended(ExtendedCommandId::DelConstraint),
    ),
    (
        "DIMCONSTRAINT",
        CommandId::Extended(ExtendedCommandId::DimConstraint),
    ),
    (
        "GEOMCONSTRAINT",
        CommandId::Extended(ExtendedCommandId::GeomConstraint),
    ),
    (
        "DCALIGNED",
        CommandId::Extended(ExtendedCommandId::DcAligned),
    ),
    (
        "DCANGULAR",
        CommandId::Extended(ExtendedCommandId::DcAngular),
    ),
    (
        "DCCONVERT",
        CommandId::Extended(ExtendedCommandId::DcConvert),
    ),
    (
        "DCDIAMETER",
        CommandId::Extended(ExtendedCommandId::DcDiameter),
    ),
    (
        "DCDISPLAY",
        CommandId::Extended(ExtendedCommandId::DcDisplay),
    ),
    ("DCFORM", CommandId::Extended(ExtendedCommandId::DcForm)),
    (
        "DCHORIZONTAL",
        CommandId::Extended(ExtendedCommandId::DcHorizontal),
    ),
    ("DCLINEAR", CommandId::Extended(ExtendedCommandId::DcLinear)),
    // Wave 8 (2026-11-09): session tokens and stable named refusals. `ELEV` is
    // the session elevation new objects are created at (report + `ELEV <height>`),
    // `FSMODE ON|OFF` is the `FS` chain mode (report + setter), `UCSICON` controls
    // the UCS icon and `UCS`/`UCSMAN` drive the session work plane and named table;
    // the rest refuse the absent tablet/menu models and host-owned chrome. All
    // Viewer-legal — none writes the drawing.
    ("ELEV", CommandId::Extended(ExtendedCommandId::Elev)),
    ("FSMODE", CommandId::Extended(ExtendedCommandId::FsMode)),
    ("UCSICON", CommandId::Extended(ExtendedCommandId::UcsIcon)),
    ("UCS", CommandId::Extended(ExtendedCommandId::Ucs)),
    ("UCSMAN", CommandId::Extended(ExtendedCommandId::UcsMan)),
    ("TABLET", CommandId::Extended(ExtendedCommandId::Tablet)),
    ("TASKBAR", CommandId::Extended(ExtendedCommandId::TaskBar)),
    ("REINIT", CommandId::Extended(ExtendedCommandId::Reinit)),
    (
        "SYSWINDOWS",
        CommandId::Extended(ExtendedCommandId::SysWindows),
    ),
    ("MENU", CommandId::Extended(ExtendedCommandId::Menu)),
    ("RIBBON", CommandId::Extended(ExtendedCommandId::Ribbon)),
    // Wave 9 (2026-11-09): 2D draw/modify routes, real edits and named
    // refusals. All are `CommandId::Extended`.
    ("ARRAY", CommandId::Extended(ExtendedCommandId::Array)),
    ("-ARRAY", CommandId::Extended(ExtendedCommandId::DashArray)),
    (
        "ARRAYCLASSIC",
        CommandId::Extended(ExtendedCommandId::ArrayClassic),
    ),
    ("ARCTEXT", CommandId::Extended(ExtendedCommandId::ArcText)),
    ("BLEND", CommandId::Extended(ExtendedCommandId::Blend)),
    (
        "BREAKLINE",
        CommandId::Extended(ExtendedCommandId::BreakLine),
    ),
    (
        "MLEADERALIGN",
        CommandId::Extended(ExtendedCommandId::MLeaderAlign),
    ),
    (
        "MLEADEREDIT",
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
    ),
    (
        "MLEADERCOLLECT",
        CommandId::Extended(ExtendedCommandId::MLeaderCollect),
    ),
    (
        "TOLERANCE",
        CommandId::Extended(ExtendedCommandId::Tolerance),
    ),
    ("DIM", CommandId::Extended(ExtendedCommandId::DimRouter)),
    ("DIMARC", CommandId::Extended(ExtendedCommandId::DimArc)),
    ("CAL", CommandId::Extended(ExtendedCommandId::Calc)),
    ("-BLOCK", CommandId::Extended(ExtendedCommandId::DashBlock)),
    (
        "-BOUNDARY",
        CommandId::Extended(ExtendedCommandId::DashBoundary),
    ),
    (
        "-INSERT",
        CommandId::Extended(ExtendedCommandId::DashInsert),
    ),
    ("-HATCH", CommandId::Extended(ExtendedCommandId::DashHatch)),
    (
        "-HATCHEDIT",
        CommandId::Extended(ExtendedCommandId::DashHatchEdit),
    ),
    ("EXOFFSET", CommandId::Extended(ExtendedCommandId::ExOffset)),
    ("DIMEX", CommandId::Extended(ExtendedCommandId::DimExport)),
    ("DIMIM", CommandId::Extended(ExtendedCommandId::DimImport)),
    (
        "SPACETRANS",
        CommandId::Extended(ExtendedCommandId::SpaceTrans),
    ),
    (
        "TXTEXP",
        CommandId::Extended(ExtendedCommandId::TextExplode),
    ),
    (
        "UPDATEFIELD",
        CommandId::Extended(ExtendedCommandId::UpdateField),
    ),
    ("UNITS", CommandId::Extended(ExtendedCommandId::Units)),
    // Wave 10 (2026-11-09): layer/view/session reports and named refusals.
    ("-UNITS", CommandId::Extended(ExtendedCommandId::DashUnits)),
    ("-LAYER", CommandId::Extended(ExtendedCommandId::DashLayer)),
    (
        "LAYERSTATESAVE",
        CommandId::Extended(ExtendedCommandId::LayerStateSave),
    ),
    ("NEWVIEW", CommandId::Extended(ExtendedCommandId::NewView)),
    (
        "-SCALELISTEDIT",
        CommandId::Extended(ExtendedCommandId::DashScaleListEdit),
    ),
    (
        "LWEIGHT",
        CommandId::Extended(ExtendedCommandId::LineWeight),
    ),
    (
        "-LWEIGHT",
        CommandId::Extended(ExtendedCommandId::DashLineWeight),
    ),
    ("COLOR", CommandId::Extended(ExtendedCommandId::Color)),
    ("-COLOR", CommandId::Extended(ExtendedCommandId::DashColor)),
    ("HELP", CommandId::Extended(ExtendedCommandId::Help)),
    (
        "CLASSICINSERT",
        CommandId::Extended(ExtendedCommandId::ClassicInsert),
    ),
    (
        "CLASSICGROUP",
        CommandId::Extended(ExtendedCommandId::ClassicGroup),
    ),
    ("FILETAB", CommandId::Extended(ExtendedCommandId::FileTab)),
    (
        "FILETABCLOSE",
        CommandId::Extended(ExtendedCommandId::FileTabClose),
    ),
    (
        "HIDEPALETTES",
        CommandId::Extended(ExtendedCommandId::HidePalettes),
    ),
    (
        "SHOWPALETTES",
        CommandId::Extended(ExtendedCommandId::ShowPalettes),
    ),
    (
        "RIBBONCLOSE",
        CommandId::Extended(ExtendedCommandId::RibbonClose),
    ),
    (
        "GOTOSTART",
        CommandId::Extended(ExtendedCommandId::GoToStart),
    ),
    ("COPYHIST", CommandId::Extended(ExtendedCommandId::CopyHist)),
    (
        "TRANSPARENCY",
        CommandId::Extended(ExtendedCommandId::Transparency),
    ),
    // Wave 11 (2026-11-09): 3D commands are lower priority; every name is a
    // stable named refusal.
    (
        "3DALIGN",
        CommandId::Extended(ExtendedCommandId::ThreeDAlign),
    ),
    (
        "3DARRAY",
        CommandId::Extended(ExtendedCommandId::ThreeDArray),
    ),
    ("3DCLIP", CommandId::Extended(ExtendedCommandId::ThreeDClip)),
    (
        "3DCORBIT",
        CommandId::Extended(ExtendedCommandId::ThreeDCorbit),
    ),
    (
        "3DDISTANCE",
        CommandId::Extended(ExtendedCommandId::ThreeDDistance),
    ),
    ("3DDWF", CommandId::Extended(ExtendedCommandId::ThreeDDwf)),
    (
        "3DEDITBAR",
        CommandId::Extended(ExtendedCommandId::ThreeDEditBar),
    ),
    ("3DFACE", CommandId::Extended(ExtendedCommandId::ThreeDFace)),
    ("3DFLY", CommandId::Extended(ExtendedCommandId::ThreeDFly)),
    (
        "3DFORBIT",
        CommandId::Extended(ExtendedCommandId::ThreeDForbit),
    ),
    ("3DMESH", CommandId::Extended(ExtendedCommandId::ThreeDMesh)),
    ("3DMOVE", CommandId::Extended(ExtendedCommandId::ThreeDMove)),
    (
        "3DORBIT",
        CommandId::Extended(ExtendedCommandId::ThreeDOrbit),
    ),
    (
        "3DORBITCTR",
        CommandId::Extended(ExtendedCommandId::ThreeDOrbitCtr),
    ),
    (
        "-3DOSNAP",
        CommandId::Extended(ExtendedCommandId::Dash3DOsnap),
    ),
    (
        "3DOSNAP",
        CommandId::Extended(ExtendedCommandId::ThreeDObjectSnap),
    ),
    ("3DPAN", CommandId::Extended(ExtendedCommandId::ThreeDPan)),
    ("3DPOLY", CommandId::Extended(ExtendedCommandId::ThreeDPoly)),
    (
        "3DPRINT",
        CommandId::Extended(ExtendedCommandId::ThreeDPrint),
    ),
    (
        "3DPRINTSERVICE",
        CommandId::Extended(ExtendedCommandId::ThreeDPrintService),
    ),
    (
        "3DROTATE",
        CommandId::Extended(ExtendedCommandId::ThreeDRotate),
    ),
    (
        "3DSCALE",
        CommandId::Extended(ExtendedCommandId::ThreeDScale),
    ),
    (
        "3DSWIVEL",
        CommandId::Extended(ExtendedCommandId::ThreeDSwivel),
    ),
    ("3DWALK", CommandId::Extended(ExtendedCommandId::ThreeDWalk)),
    ("3DZOOM", CommandId::Extended(ExtendedCommandId::ThreeDZoom)),
];
