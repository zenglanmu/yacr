//! The extended command selector and `ALL` tables (split out for the size gate).
use super::ExtendedCommandId;
impl ExtendedCommandId {
    /// The stable uppercase selector (the `COMMAND_TABLE` name).
    pub fn selector(self) -> &'static str {
        match self {
            Self::QText => "QTEXT",
            Self::Fill => "FILL",
            Self::TFrames => "TFRAMES",
            Self::Edges => "EDGES",
            Self::EdgeColor => "EDGECOLOR",
            Self::RegenAuto => "REGENAUTO",
            Self::IsoDraft => "ISODRAFT",
            Self::BlockCount => "BCOUNT",
            Self::CountObjects => "COUNT",
            Self::EditTime => "EDITTIME",
            Self::JulianDate => "JULIAN",
            Self::XList => "XLIST",
            Self::DragMode => "DRAGMODE",
            Self::Aperture => "APERTURE",
            Self::IsoPlane => "ISOPLANE",
            Self::HighlightNew => "HIGHLIGHTNEW",
            Self::TraySettings => "TRAYSETTINGS",
            Self::TextScreen => "TEXTSCR",
            Self::GraphScreen => "GRAPHSCR",
            Self::FindInclude => "FINDINCLUDE",
            Self::FindMatch => "FINDMATCH",
            Self::RevCloudProperties => "REVCLOUDPROPERTIES",
            Self::SysVarMonitor => "SYSVARMONITOR",
            Self::SysVarDialog => "SYSVDLG",
            Self::ViewTransitionOptions => "VTOPTIONS",
            Self::AliasEdit => "ALIASEDIT",
            Self::WhoHas => "WHOHAS",
            Self::AcadInfo => "ACADINFO",
            Self::PointType => "PTYPE",
            Self::ScaleListEdit => "SCALELISTEDIT",
            Self::HyperlinkOptions => "HYPERLINKOPTIONS",
            Self::InputSearchOptions => "INPUTSEARCHOPTIONS",
            Self::DashInputSearchOptions => "-INPUTSEARCHOPTIONS",
            Self::SigValidate => "SIGVALIDATE",
            Self::BasePoint => "BASE",
            Self::DrawingLimits => "LIMITS",
            Self::ViewPlotDetails => "VIEWPLOTDETAILS",
            Self::VPlayer => "VPLAYER",
            Self::MView => "MVIEW",
            Self::PsbScale => "PSBSCALE",
            Self::PstScale => "PSTSCALE",
            Self::MvSetup => "MVSETUP",
            Self::Mspace => "MSPACE",
            Self::Pspace => "PSPACE",
            Self::TextStyle => "STYLE",
            Self::DashStyle => "-STYLE",
            Self::MLeaderStyleList => "MLEADERSTYLE",
            Self::BlockList => "BLOCK?",
            Self::DimReassoc => "DIMREASSOC",
            Self::DimReassociate => "DIMREASSOCIATE",
            Self::DimJogged => "DIMJOGGED",
            Self::DimInspect => "DIMINSPECT",
            Self::DashDimInspect => "-DIMINSPECT",
            Self::AnnoReset => "ANNORESET",
            Self::AnnoUpdate => "ANNOUPDATE",
            Self::ObjectScale => "OBJECTSCALE",
            Self::DashObjectScale => "-OBJECTSCALE",
            Self::QlAttach => "QLATTACH",
            Self::QlAttachSet => "QLATTACHSET",
            Self::QlDetachSet => "QLDETACHSET",
            Self::ArrayClose => "ARRAYCLOSE",
            Self::ArrayEdit => "ARRAYEDIT",
            Self::BlockEditor => "BEDIT",
            Self::DashBlockEditor => "-BEDIT",
            Self::BlockEditorClose => "BCLOSE",
            Self::BCycleOrder => "BCYCLEORDER",
            Self::BGripSet => "BGRIPSET",
            Self::BEditorSettings => "BESETTINGS",
            Self::BTestBlock => "BTESTBLOCK",
            Self::LayerPalette => "LAYERPALETTE",
            Self::ConstraintBar => "CONSTRAINTBAR",
            Self::ConstraintSettings => "CONSTRAINTSETTINGS",
            Self::CenterMark => "CENTERMARK",
            Self::CenterLine => "CENTERLINE",
            Self::NCopy => "NCOPY",
            Self::CopyToLayer => "COPYTOLAYER",
            Self::DashCopyToLayer => "-COPYTOLAYER",
            Self::CDOrder => "CDORDER",
            Self::Flatten => "FLATTEN",
            Self::XPlode => "XPLODE",
            Self::BTrim => "BTRIM",
            Self::BExtend => "BEXTEND",
            Self::Change => "CHANGE",
            Self::ChProp => "CHPROP",
            Self::BScale => "BSCALE",
            Self::MInsert => "MINSERT",
            Self::BlockReplace => "BLOCKREPLACE",
            Self::BReplace => "BREPLACE",
            Self::DashBReplace => "-BREPLACE",
            Self::SplineEdit => "SPLINEDIT",
            Self::MlEdit => "MLEDIT",
            Self::DashMlEdit => "-MLEDIT",
            Self::Burst => "BURST",
            Self::Clip => "CLIP",
            Self::ClipIt => "CLIPIT",
            Self::Region => "REGION",
            Self::AddSelected => "ADDSELECTED",
            Self::WBlock => "WBLOCK",
            Self::DashWBlock => "-WBLOCK",
            Self::BSave => "BSAVE",
            Self::BSaveAs => "BSAVEAS",
            Self::ChSpace => "CHSPACE",
            Self::AttDisp => "ATTDISP",
            Self::BattMan => "BATTMAN",
            Self::BattOrder => "BATTORDER",
            Self::XRef => "XREF",
            Self::DashXRef => "-XREF",
            Self::ExternalReferences => "EXTERNALREFERENCES",
            Self::ExternalReferencesClose => "EXTERNALREFERENCESCLOSE",
            Self::AttDef => "ATTDEF",
            Self::DashAttDef => "-ATTDEF",
            Self::AttEdit => "ATTEDIT",
            Self::DashAttEdit => "-ATTEDIT",
            Self::AttIpEdit => "ATTIPEDIT",
            Self::AttIn => "ATTIN",
            Self::AttOut => "ATTOUT",
            Self::AttExt => "ATTEXT",
            Self::DashAttExt => "-ATTEXT",
            Self::EAttEdit => "EATTEDIT",
            Self::EAttExt => "EATTEXT",
            Self::DashEAttExt => "-EATTEXT",
            Self::AttRedef => "ATTREDEF",
            Self::AttSync => "ATTSYNC",
            Self::Gatte => "GATTE",
            Self::XData => "XDATA",
            Self::XBind => "XBIND",
            Self::DashXBind => "-XBIND",
            Self::XAttach => "XATTACH",
            Self::Attach => "ATTACH",
            Self::DashAttach => "-ATTACH",
            Self::XOpen => "XOPEN",
            Self::ClassicXRef => "CLASSICXREF",
            Self::DwgLog => "DWGLOG",
            Self::LogFileOn => "LOGFILEON",
            Self::LogFileOff => "LOGFILEOFF",
            Self::DwgProps => "DWGPROPS",
            Self::DwfFormat => "DWFFORMAT",
            Self::ExportPdf => "EXPORTPDF",
            Self::SaveAll => "SAVEALL",
            Self::QNew => "QNEW",
            Self::Revert => "REVERT",
            Self::CloseAll => "CLOSEALL",
            Self::CloseAllOther => "CLOSEALLOTHER",
            Self::QQuit => "QQUIT",
            Self::Quit => "QUIT",
            Self::Propulate => "PROPULATE",
            Self::PlotterManager => "PLOTTERMANAGER",
            Self::StylesManager => "STYLESMANAGER",
            Self::ExportSettings => "EXPORTSETTINGS",
            Self::Preview => "PREVIEW",
            Self::ExportLayout => "EXPORTLAYOUT",
            Self::PlotStamp => "PLOTSTAMP",
            Self::DashPlotStamp => "-PLOTSTAMP",
            Self::DashPlot => "-PLOT",
            Self::DashExport => "-EXPORT",
            Self::ETransmit => "ETRANSMIT",
            Self::DashETransmit => "-ETRANSMIT",
            Self::Archive => "ARCHIVE",
            Self::DashArchive => "-ARCHIVE",
            Self::Publish => "PUBLISH",
            Self::DashPublish => "-PUBLISH",
            Self::AutoPublish => "AUTOPUBLISH",
            Self::BvState => "BVSTATE",
            Self::DashBvState => "-BVSTATE",
            Self::BAction => "BACTION",
            Self::BActionBar => "BACTIONBAR",
            Self::BActionSet => "BACTIONSET",
            Self::BActionTool => "BACTIONTOOL",
            Self::BAssociate => "BASSOCIATE",
            Self::BAuthorPalette => "BAUTHORPALETTE",
            Self::BAuthorPaletteClose => "BAUTHORPALETTECLOSE",
            Self::BConstruction => "BCONSTRUCTION",
            Self::BCParameter => "BCPARAMETER",
            Self::DashBCParameter => "-BCPARAMETER",
            Self::BParameter => "BPARAMETER",
            Self::BLookupTable => "BLOOKUPTABLE",
            Self::BTable => "BTABLE",
            Self::BvHide => "BVHIDE",
            Self::BvShow => "BVSHOW",
            Self::ResetBlock => "RESETBLOCK",
            Self::AutoConstrain => "AUTOCONSTRAIN",
            Self::DelConstraint => "DELCONSTRAINT",
            Self::DimConstraint => "DIMCONSTRAINT",
            Self::GeomConstraint => "GEOMCONSTRAINT",
            Self::DcAligned => "DCALIGNED",
            Self::DcAngular => "DCANGULAR",
            Self::DcConvert => "DCCONVERT",
            Self::DcDiameter => "DCDIAMETER",
            Self::DcDisplay => "DCDISPLAY",
            Self::DcForm => "DCFORM",
            Self::DcHorizontal => "DCHORIZONTAL",
            Self::DcLinear => "DCLINEAR",
            Self::FsMode => "FSMODE",
            Self::Elev => "ELEV",
            Self::UcsIcon => "UCSICON",
            Self::Ucs => "UCS",
            Self::UcsMan => "UCSMAN",
            Self::Tablet => "TABLET",
            Self::TaskBar => "TASKBAR",
            Self::Reinit => "REINIT",
            Self::SysWindows => "SYSWINDOWS",
            Self::Menu => "MENU",
            Self::Ribbon => "RIBBON",
            Self::Array => "ARRAY",
            Self::DashArray => "-ARRAY",
            Self::ArrayClassic => "ARRAYCLASSIC",
            Self::ArcText => "ARCTEXT",
            Self::Blend => "BLEND",
            Self::BreakLine => "BREAKLINE",
            Self::MLeaderAlign => "MLEADERALIGN",
            Self::MLeaderEdit => "MLEADEREDIT",
            Self::MLeaderCollect => "MLEADERCOLLECT",
            Self::Tolerance => "TOLERANCE",
            Self::DimRouter => "DIM",
            Self::DimArc => "DIMARC",
            Self::Calc => "CAL",
            Self::DashBlock => "-BLOCK",
            Self::DashBoundary => "-BOUNDARY",
            Self::DashInsert => "-INSERT",
            Self::DashHatch => "-HATCH",
            Self::DashHatchEdit => "-HATCHEDIT",
            Self::ExOffset => "EXOFFSET",
            Self::DimExport => "DIMEX",
            Self::DimImport => "DIMIM",
            Self::SpaceTrans => "SPACETRANS",
            Self::TextExplode => "TXTEXP",
            Self::UpdateField => "UPDATEFIELD",
            Self::Units => "UNITS",
            Self::DashUnits => "-UNITS",
            Self::DashLayer => "-LAYER",
            Self::LayerStateSave => "LAYERSTATESAVE",
            Self::NewView => "NEWVIEW",
            Self::DashScaleListEdit => "-SCALELISTEDIT",
            Self::LineWeight => "LWEIGHT",
            Self::DashLineWeight => "-LWEIGHT",
            Self::Color => "COLOR",
            Self::DashColor => "-COLOR",
            Self::Help => "HELP",
            Self::ClassicInsert => "CLASSICINSERT",
            Self::ClassicGroup => "CLASSICGROUP",
            Self::FileTab => "FILETAB",
            Self::FileTabClose => "FILETABCLOSE",
            Self::HidePalettes => "HIDEPALETTES",
            Self::ShowPalettes => "SHOWPALETTES",
            Self::RibbonClose => "RIBBONCLOSE",
            Self::GoToStart => "GOTOSTART",
            Self::CopyHist => "COPYHIST",
            Self::Transparency => "TRANSPARENCY",
            Self::ThreeDAlign => "3DALIGN",
            Self::ThreeDArray => "3DARRAY",
            Self::ThreeDClip => "3DCLIP",
            Self::ThreeDCorbit => "3DCORBIT",
            Self::ThreeDDistance => "3DDISTANCE",
            Self::ThreeDDwf => "3DDWF",
            Self::ThreeDEditBar => "3DEDITBAR",
            Self::ThreeDFace => "3DFACE",
            Self::ThreeDFly => "3DFLY",
            Self::ThreeDForbit => "3DFORBIT",
            Self::ThreeDMesh => "3DMESH",
            Self::ThreeDMove => "3DMOVE",
            Self::ThreeDOrbit => "3DORBIT",
            Self::ThreeDOrbitCtr => "3DORBITCTR",
            Self::Dash3DOsnap => "-3DOSNAP",
            Self::ThreeDObjectSnap => "3DOSNAP",
            Self::ThreeDPan => "3DPAN",
            Self::ThreeDPoly => "3DPOLY",
            Self::ThreeDPrint => "3DPRINT",
            Self::ThreeDPrintService => "3DPRINTSERVICE",
            Self::ThreeDRotate => "3DROTATE",
            Self::ThreeDScale => "3DSCALE",
            Self::ThreeDSwivel => "3DSWIVEL",
            Self::ThreeDWalk => "3DWALK",
            Self::ThreeDZoom => "3DZOOM",
            Self::ThreeDsIn => "3DSIN",
            Self::AcisIn => "ACISIN",
            Self::AcisOut => "ACISOUT",
            Self::BmpOut => "BMPOUT",
            Self::JpgOut => "JPGOUT",
            Self::PngOut => "PNGOUT",
            Self::TifOut => "TIFOUT",
            Self::WmfIn => "WMFIN",
            Self::WmfOut => "WMFOUT",
            Self::IgesImport => "IGESIMPORT",
            Self::IgesExport => "IGESEXPORT",
            Self::StlOut => "STLOUT",
            Self::ImportFile => "IMPORT",
            Self::ExportToAutoCad => "EXPORTTOAUTOCAD",
            Self::DwgConvert => "DWGCONVERT",
            Self::Plt2Dwg => "PLT2DWG",
            Self::DxbIn => "DXBIN",
            Self::AppLoad => "APPLOAD",
            Self::Arx => "ARX",
            Self::NetLoad => "NETLOAD",
            Self::VbaIde => "VBAIDE",
            Self::VbaLoad => "VBALOAD",
            Self::VbaRun => "VBARUN",
            Self::VbaUnload => "VBAUNLOAD",
            Self::Script => "SCRIPT",
            Self::PageSetup => "PAGESETUP",
            Self::DashPageSetup => "-PAGESETUP",
            Self::PageSetupIn => "PSETUPIN",
            Self::DashPageSetupIn => "-PSETUPIN",
            Self::PlotStyleList => "PLOTSTYLE",
            Self::DashPlotStyleList => "-PLOTSTYLE",
            Self::ConvertPlotStyles => "CONVERTPSTYLES",
            Self::ConvertCtb => "CONVERTCTB",
            Self::ConvertPoly => "CONVERTPOLY",
            Self::ConvertGeneric => "CONVERT",
            Self::TableCreate => "TABLE",
            Self::DashTable => "-TABLE",
            Self::TableEdit => "TABLEDIT",
            Self::TableExport => "TABLEEXPORT",
            Self::TableStyleList => "TABLESTYLE",
            Self::TableInsert => "TINSERT",
            Self::MatchCell => "MATCHCELL",
            Self::Field => "FIELD",
            Self::RText => "RTEXT",
            Self::RTextEdit => "RTEDIT",
            Self::Spell => "SPELL",
            Self::SuperHatch => "SUPERHATCH",
            Self::AlignSpace => "ALIGNSPACE",
            Self::VpSync => "VPSYNC",
            Self::LayTrans => "LAYTRANS",
            Self::Box => "BOX",
            Self::Cone => "CONE",
            Self::Cylinder => "CYLINDER",
            Self::Sphere => "SPHERE",
            Self::Torus => "TORUS",
            Self::Wedge => "WEDGE",
            Self::Pyramid => "PYRAMID",
            Self::PolySolid => "POLYSOLID",
            Self::Extrude => "EXTRUDE",
            Self::FollowMe => "FOLLOWME",
            Self::RectangRotated => "RECTANGROTATED",
            Self::Pie => "PIE",
            Self::Paint => "PAINT",
            Self::Materials => "MATERIALS",
            Self::Revolve => "REVOLVE",
            Self::Sweep => "SWEEP",
            Self::Loft => "LOFT",
            Self::Intersect => "INTERSECT",
            Self::Union => "UNION",
            Self::Subtract => "SUBTRACT",
            Self::Slice => "SLICE",
            Self::Thicken => "THICKEN",
            Self::PressPull => "PRESSPULL",
            Self::Imprint => "IMPRINT",
            Self::OffsetEdge => "OFFSETEDGE",
            Self::ChamferEdge => "CHAMFEREDGE",
            Self::Shell => "SHELLBOX",
            Self::ExtrudeCut => "EXTRUDECUT",
            Self::FilletEdge => "FILLETEDGE",
            Self::Edge => "EDGE",
            Self::Xedges => "XEDGES",
            Self::Mirror3D => "MIRROR3D",
            Self::Rotate3D => "ROTATE3D",
            Self::SurfBlend => "SURFBLEND",
            Self::SurfExtend => "SURFEXTEND",
            Self::SurfExtractCurve => "SURFEXTRACTCURVE",
            Self::SurfFillet => "SURFFILLET",
            Self::SurfNetwork => "SURFNETWORK",
            Self::SurfOffset => "SURFOFFSET",
            Self::SurfPatch => "SURFPATCH",
            Self::SurfSculpt => "SURFSCULPT",
            Self::SurfTrim => "SURFTRIM",
            Self::SurfUntrim => "SURFUNTRIM",
            Self::MeshCreate => "MESH",
            Self::MeshCap => "MESHCAP",
            Self::MeshCollapse => "MESHCOLLAPSE",
            Self::MeshCrease => "MESHCREASE",
            Self::MeshExtrude => "MESHEXTRUDE",
            Self::MeshMerge => "MESHMERGE",
            Self::MeshOptions => "MESHOPTIONS",
            Self::MeshPrimitiveOptions => "MESHPRIMITIVEOPTIONS",
            Self::MeshRefine => "MESHREFINE",
            Self::MeshRepair => "MESHREPAIR",
            Self::MeshRebuild => "MESHREBUILD",
            Self::MeshSmooth => "MESHSMOOTH",
            Self::MeshSmoothLess => "MESHSMOOTHLESS",
            Self::MeshSmoothMore => "MESHSMOOTHMORE",
            Self::MeshSpin => "MESHSPIN",
            Self::MeshSplit => "MESHSPLIT",
            Self::MeshUncrease => "MESHUNCREASE",
            Self::Image => "IMAGE",
            Self::DashImage => "-IMAGE",
            Self::ImageAttach => "IMAGEATTACH",
            Self::ImageClip => "IMAGECLIP",
            Self::ImageAdjust => "IMAGEADJUST",
            Self::DashImageAdjust => "-IMAGEADJUST",
            Self::ImageQuality => "IMAGEQUALITY",
            Self::ImageApp => "IMAGEAPP",
            Self::ImageAsyncWait => "IMAGEASYNCWAIT",
            Self::ImageEdit => "IMAGEEDIT",
            Self::ClassicImage => "CLASSICIMAGE",
            Self::PdfAttach => "PDFATTACH",
            Self::DashPdfAttach => "-PDFATTACH",
            Self::PdfClip => "PDFCLIP",
            Self::PdfLayers => "PDFLAYERS",
            Self::PdfAdjust => "PDFADJUST",
            Self::PdfImport => "PDFIMPORT",
            Self::DashPdfImport => "-PDFIMPORT",
            Self::PdfShxText => "PDFSHXTEXT",
            Self::DashPdfShxText => "-PDFSHXTEXT",
            Self::DgnAttach => "DGNATTACH",
            Self::DashDgnAttach => "-DGNATTACH",
            Self::DgnClip => "DGNCLIP",
            Self::DgnLayers => "DGNLAYERS",
            Self::DgnAdjust => "DGNADJUST",
            Self::Shp2Blk => "SHP2BLK",
            Self::Xclip => "XCLIP",
            Self::ActRecord => "ACTRECORD",
            Self::ActStop => "ACTSTOP",
            Self::DashActStop => "-ACTSTOP",
            Self::ActUserInput => "ACTUSERINPUT",
            Self::ActUserMessage => "ACTUSERMESSAGE",
            Self::DashActUserMessage => "-ACTUSERMESSAGE",
            Self::ActManager => "ACTMANAGER",
            Self::Refusal(name) => name.selector(),
        }
    }
}
impl ExtendedCommandId {
    /// Whether the command needs Work mode.
    pub fn requires_work_mode(self) -> bool {
        matches!(
            self,
            Self::CenterMark
                | Self::CenterLine
                | Self::NCopy
                | Self::CopyToLayer
                | Self::DashCopyToLayer
                | Self::CDOrder
                | Self::Flatten
                | Self::XPlode
                | Self::BTrim
                | Self::BExtend
                | Self::Change
                | Self::ChProp
                | Self::Array
                | Self::DashArray
                | Self::ArrayClassic
                | Self::Blend
                | Self::BreakLine
                // Wave 9's MULTILEADER edits and the TOLERANCE frame write rows;
                // `MLEDIT`/`-MLEDIT` edit the two-LINE subset of a multiline.
                | Self::MLeaderAlign
                | Self::MLeaderEdit
                | Self::MLeaderCollect
                | Self::Tolerance
                | Self::MlEdit
                | Self::DashMlEdit
                | Self::DashBlock
                | Self::DashBoundary
                | Self::DashInsert
                | Self::DashHatch
                | Self::DashHatchEdit
                | Self::ExOffset
                | Self::LayerStateSave
                | Self::MView
                | Self::PageSetup
                | Self::DashPageSetup
                | Self::PageSetupIn
                | Self::DashPageSetupIn
                // Wave 16 raster-image authoring writes one entity row (attach)
                // or rewrites one selected image's clip or display transfer.
                | Self::ImageAttach
                | Self::ImageClip
                | Self::ImageAdjust
                | Self::DashImageAdjust
                // TABLE / -TABLE insert one table row; TABLEDIT rewrites one
                // selected table's cell text (or its merge spans); MATCHCELL
                // copies a cell style and TABLESTYLE rewrites the table's style
                // snapshot and re-resolves the inheriting cells.
                | Self::TableCreate
                | Self::DashTable
                | Self::TableEdit
                | Self::MatchCell
                | Self::TableStyleList
                // Wave 26 annotation writes: TXTEXP inserts outline polylines and
                // deletes the text sources; ARCTEXT inserts per-character TEXT rows
                // and consumes the selected text entities.
                | Self::TextExplode
                | Self::ArcText
                // Wave 26 paper-space writes: per-viewport layer overrides, viewport
                // grids, paper-relative block/text scaling.
                | Self::MvSetup
                | Self::PsbScale
                | Self::PstScale
                // Wave 28: CHSPACE rewrites the selected entities' geometry and
                // space in one transaction, so it is a drawing write.
                | Self::ChSpace
                // Wave 26 viewport alignment writes one layout patch each.
                | Self::AlignSpace
                | Self::VpSync
                // Wave 27: SHP2BLK defines blocks and rewrites entity rows,
                // MINSERT inserts block references, ADDSELECTED inserts one
                // entity. Every one is an entity/block-table write.
                | Self::Shp2Blk
                | Self::MInsert
                | Self::AddSelected
                // XCLIP writes one INSERT display attribute (the clip
                // boundary) through the display-transaction path; CLIP/CLIPIT
                // write the same image/block clip models from a boundary.
                | Self::Xclip
                | Self::Clip
                | Self::ClipIt
                // Wave 31: `BASE` and `LIMITS` are the two graduated
                // vector-header writes (`$INSBASE`, `$LIMMIN`/`$LIMMAX`). Both
                // are document mutations, so both are Work-only; their bare
                // forms are the read-only reports (`cad_db::drawing::header_geometry`).
                | Self::BasePoint
                | Self::DrawingLimits
                // ADR-0036 phase C1: the seven primitive families create one
                // exact `Body3d` row (one transaction / one undo step), so they
                // are drawing writes and no longer Viewer-legal refusals.
                | Self::Box
                | Self::Wedge
                | Self::Pyramid
                | Self::Cylinder
                | Self::Sphere
                | Self::Cone
                | Self::Torus
                // ADR-0036 phase C2: the three booleans replace selected bodies
                // with one combined body (one transaction / one undo step), so
                // they are drawing writes too.
                | Self::Union
                | Self::Subtract
                | Self::Intersect
                // ADR-0061 P-MESH-1b: MESHREPAIR/MESHREBUILD rewrite the one
                // selected mesh (one transaction / one undo step).
                | Self::MeshRepair
                | Self::MeshRebuild
                // ADR-0061 P-MESH-2/3: refine/smooth/cap rewrite mesh rows.
                | Self::MeshRefine
                | Self::MeshSmooth
                | Self::MeshCap
                // ADR-0036: CHAMFEREDGE and PRESSPULL rewrite one exact body in
                // place (one transaction / one undo step), so they are drawing
                // writes too.
                | Self::ChamferEdge
                | Self::Shell
                | Self::GeomConstraint
                | Self::ExtrudeCut
                | Self::PressPull
                // EXTRUDE inserts one new exact body from the selected profile.
                | Self::Extrude
                // FOLLOWME/RECTANGROTATED/PIE insert drawing rows.
                | Self::FollowMe
                | Self::RectangRotated | Self::Pie
                // PAINT writes the table; MATERIALS is read-only.
                | Self::Paint
                // XEDGES inserts one LINE per stored display-edge segment (one
                // transaction / one undo step), so it is a drawing write.
                | Self::Xedges
                // ADR-0055 M3: the block-attribute command family writes block
                // definition members and/or INSERT value rows. BURST explodes
                // and converts values to text. ATTDISP (a display setting) and
                // BATTMAN (a report) are deliberately absent.
                | Self::AttDef
                | Self::DashAttDef
                | Self::AttEdit
                | Self::DashAttEdit
                | Self::AttIpEdit
                | Self::EAttEdit
                | Self::Gatte
                | Self::AttRedef
                | Self::AttSync
                | Self::BattOrder
                | Self::Burst
                // DIMREASSOC restores the measured value by clearing a dimension
                // text override (one transaction / one undo step), so it is a
                // drawing write. DIMREASSOCIATE stays a payload-free report.
                | Self::DimReassoc
        )
    }
}
