//! File, import/export, 3D and annotation selectors.
//!
//! Split out of `commands.rs` for the code-size gate. The rows are copied in
//! their original order; `command_table::TABLE` concatenates the parts into
//! [`super::super::COMMAND_TABLE`] without changing any selector or id.

use cad_app::{CommandId, ExtendedCommandId};

use super::Row;

#[rustfmt::skip]
pub(super) const ROWS: &[Row] = &[
    // Wave 12 (2026-11-09): file/import/export/extension named refusals.
    ("3DSIN", CommandId::Extended(ExtendedCommandId::ThreeDsIn)),
    ("ACISIN", CommandId::Extended(ExtendedCommandId::AcisIn)),
    ("ACISOUT", CommandId::Extended(ExtendedCommandId::AcisOut)),
    ("BMPOUT", CommandId::Extended(ExtendedCommandId::BmpOut)),
    ("JPGOUT", CommandId::Extended(ExtendedCommandId::JpgOut)),
    ("PNGOUT", CommandId::Extended(ExtendedCommandId::PngOut)),
    ("TIFOUT", CommandId::Extended(ExtendedCommandId::TifOut)),
    ("WMFIN", CommandId::Extended(ExtendedCommandId::WmfIn)),
    ("WMFOUT", CommandId::Extended(ExtendedCommandId::WmfOut)),
    (
        "IGESIMPORT",
        CommandId::Extended(ExtendedCommandId::IgesImport),
    ),
    (
        "IGESEXPORT",
        CommandId::Extended(ExtendedCommandId::IgesExport),
    ),
    ("STLOUT", CommandId::Extended(ExtendedCommandId::StlOut)),
    ("IMPORT", CommandId::Extended(ExtendedCommandId::ImportFile)),
    (
        "EXPORTTOAUTOCAD",
        CommandId::Extended(ExtendedCommandId::ExportToAutoCad),
    ),
    (
        "DWGCONVERT",
        CommandId::Extended(ExtendedCommandId::DwgConvert),
    ),
    ("PLT2DWG", CommandId::Extended(ExtendedCommandId::Plt2Dwg)),
    ("DXBIN", CommandId::Extended(ExtendedCommandId::DxbIn)),
    ("APPLOAD", CommandId::Extended(ExtendedCommandId::AppLoad)),
    ("ARX", CommandId::Extended(ExtendedCommandId::Arx)),
    ("NETLOAD", CommandId::Extended(ExtendedCommandId::NetLoad)),
    ("VBAIDE", CommandId::Extended(ExtendedCommandId::VbaIde)),
    ("VBALOAD", CommandId::Extended(ExtendedCommandId::VbaLoad)),
    ("VBARUN", CommandId::Extended(ExtendedCommandId::VbaRun)),
    (
        "VBAUNLOAD",
        CommandId::Extended(ExtendedCommandId::VbaUnload),
    ),
    ("SCRIPT", CommandId::Extended(ExtendedCommandId::Script)),
    // Wave 13 (2026-11-09): 2D/annotation/table/page-setup surfaces.
    (
        "PAGESETUP",
        CommandId::Extended(ExtendedCommandId::PageSetup),
    ),
    (
        "-PAGESETUP",
        CommandId::Extended(ExtendedCommandId::DashPageSetup),
    ),
    (
        "PSETUPIN",
        CommandId::Extended(ExtendedCommandId::PageSetupIn),
    ),
    (
        "-PSETUPIN",
        CommandId::Extended(ExtendedCommandId::DashPageSetupIn),
    ),
    (
        "PLOTSTYLE",
        CommandId::Extended(ExtendedCommandId::PlotStyleList),
    ),
    (
        "-PLOTSTYLE",
        CommandId::Extended(ExtendedCommandId::DashPlotStyleList),
    ),
    (
        "CONVERTPSTYLES",
        CommandId::Extended(ExtendedCommandId::ConvertPlotStyles),
    ),
    (
        "CONVERTCTB",
        CommandId::Extended(ExtendedCommandId::ConvertCtb),
    ),
    (
        "CONVERTPOLY",
        CommandId::Extended(ExtendedCommandId::ConvertPoly),
    ),
    (
        "CONVERT",
        CommandId::Extended(ExtendedCommandId::ConvertGeneric),
    ),
    ("TABLE", CommandId::Extended(ExtendedCommandId::TableCreate)),
    ("-TABLE", CommandId::Extended(ExtendedCommandId::DashTable)),
    (
        "TABLEDIT",
        CommandId::Extended(ExtendedCommandId::TableEdit),
    ),
    (
        "TABLEEXPORT",
        CommandId::Extended(ExtendedCommandId::TableExport),
    ),
    (
        "BOMEXPORT",
        CommandId::Extended(ExtendedCommandId::BomExport),
    ),
    (
        "DESIGNTABLEEXPORT",
        CommandId::Extended(ExtendedCommandId::DesignTableExport),
    ),
    (
        "DESIGNTABLEIMPORT",
        CommandId::Extended(ExtendedCommandId::DesignTableImport),
    ),
    (
        "LOADFAMILY",
        CommandId::Extended(ExtendedCommandId::LoadFamily),
    ),
    (
        "LOADFAMILYTYPE",
        CommandId::Extended(ExtendedCommandId::LoadFamilyType),
    ),
    (
        "LOADFAMILYGEOM",
        CommandId::Extended(ExtendedCommandId::LoadFamilyGeom),
    ),
    (
        "LINKIFC",
        CommandId::Extended(ExtendedCommandId::LinkIfc),
    ),
    (
        "LINKIFCMODEL",
        CommandId::Extended(ExtendedCommandId::LinkIfcModel),
    ),
    (
        "LINKREVIT",
        CommandId::Extended(ExtendedCommandId::LinkRevit),
    ),
    (
        "LINKREVITMODEL",
        CommandId::Extended(ExtendedCommandId::LinkRevitModel),
    ),
    (
        "WELDCUTLISTEXPORT",
        CommandId::Extended(ExtendedCommandId::WeldCutListExport),
    ),
    (
        "MATLISTEXPORT",
        CommandId::Extended(ExtendedCommandId::MatListExport),
    ),
    (
        "SHEETLISTEXPORT",
        CommandId::Extended(ExtendedCommandId::SheetListExport),
    ),
    (
        "REVISIONTABLEEXPORT",
        CommandId::Extended(ExtendedCommandId::RevisionTableExport),
    ),
    (
        "BIMEXPORT",
        CommandId::Extended(ExtendedCommandId::BimExport),
    ),
    (
        "DATAEXTRACTION",
        CommandId::Extended(ExtendedCommandId::DataExtraction),
    ),
    // ADR-0056: the action recorder's seven real command-line names (the
    // session owns their state/file/playback; the application entries refuse
    // only the text-less IPC forms).
    (
        "ACTRECORD",
        CommandId::Extended(ExtendedCommandId::ActionRecorder(
            cad_app::ActionRecorderCommandId::ActRecord,
        )),
    ),
    (
        "ACTSTOP",
        CommandId::Extended(ExtendedCommandId::ActionRecorder(
            cad_app::ActionRecorderCommandId::ActStop,
        )),
    ),
    (
        "-ACTSTOP",
        CommandId::Extended(ExtendedCommandId::ActionRecorder(
            cad_app::ActionRecorderCommandId::DashActStop,
        )),
    ),
    (
        "ACTUSERINPUT",
        CommandId::Extended(ExtendedCommandId::ActionRecorder(
            cad_app::ActionRecorderCommandId::ActUserInput,
        )),
    ),
    (
        "ACTUSERMESSAGE",
        CommandId::Extended(ExtendedCommandId::ActionRecorder(
            cad_app::ActionRecorderCommandId::ActUserMessage,
        )),
    ),
    (
        "-ACTUSERMESSAGE",
        CommandId::Extended(ExtendedCommandId::ActionRecorder(
            cad_app::ActionRecorderCommandId::DashActUserMessage,
        )),
    ),
    (
        "ACTMANAGER",
        CommandId::Extended(ExtendedCommandId::ActionRecorder(
            cad_app::ActionRecorderCommandId::ActManager,
        )),
    ),
    (
        "TABLESTYLE",
        CommandId::Extended(ExtendedCommandId::TableStyleList),
    ),
    (
        "TINSERT",
        CommandId::Extended(ExtendedCommandId::TableInsert),
    ),
    (
        "MATCHCELL",
        CommandId::Extended(ExtendedCommandId::MatchCell),
    ),
    ("FIELD", CommandId::Extended(ExtendedCommandId::Field)),
    ("RTEXT", CommandId::Extended(ExtendedCommandId::RText)),
    ("RTEDIT", CommandId::Extended(ExtendedCommandId::RTextEdit)),
    ("SPELL", CommandId::Extended(ExtendedCommandId::Spell)),
    (
        "SUPERHATCH",
        CommandId::Extended(ExtendedCommandId::SuperHatch),
    ),
    (
        "ALIGNSPACE",
        CommandId::Extended(ExtendedCommandId::AlignSpace),
    ),
    ("VPSYNC", CommandId::Extended(ExtendedCommandId::VpSync)),
    ("LAYTRANS", CommandId::Extended(ExtendedCommandId::LayTrans)),
    // Wave 14 (2026-11-09): the seven primitive families create an exact body
    // (ADR-0036 phase C1); the rest are stable named refusals.
    ("BOX", CommandId::Extended(ExtendedCommandId::Box)),
    ("CONE", CommandId::Extended(ExtendedCommandId::Cone)),
    ("CYLINDER", CommandId::Extended(ExtendedCommandId::Cylinder)),
    ("SPHERE", CommandId::Extended(ExtendedCommandId::Sphere)),
    ("TORUS", CommandId::Extended(ExtendedCommandId::Torus)),
    ("WEDGE", CommandId::Extended(ExtendedCommandId::Wedge)),
    ("PYRAMID", CommandId::Extended(ExtendedCommandId::Pyramid)),
    (
        "POLYSOLID",
        CommandId::Extended(ExtendedCommandId::PolySolid),
    ),
    ("EXTRUDE", CommandId::Extended(ExtendedCommandId::Extrude)),
    ("FOLLOWME", CommandId::Extended(ExtendedCommandId::FollowMe)),
    (
        "RECTANGROTATED",
        CommandId::Extended(ExtendedCommandId::RectangRotated),
    ),
    ("PIE", CommandId::Extended(ExtendedCommandId::Pie)),
    ("PAINT", CommandId::Extended(ExtendedCommandId::Paint)),
    (
        "MATERIALS",
        CommandId::Extended(ExtendedCommandId::Materials),
    ),
    (
        "MATBROWSEROPEN",
        CommandId::Extended(ExtendedCommandId::Matbrowseropen),
    ),
    (
        "MATEDITOROPEN",
        CommandId::Extended(ExtendedCommandId::Mateditoropen),
    ),
    ("SCENE", CommandId::Scene),
    ("SOFTENEDGES", CommandId::SoftenEdges),
    ("CONSTRUCTION", CommandId::Construction),
    ("SHADOWS", CommandId::Shadows),
    ("FOG", CommandId::Fog),
    ("SECTIONPLANE", CommandId::SectionPlane),
    ("GEOGRAPHICLOCATION", CommandId::GeographicLocation),
    ("TEXT3D", CommandId::Text3d),
    ("OUTERSHELL", CommandId::OuterShell),
    ("TRIMSOLID", CommandId::TrimSolid),
    ("SPLITSOLID", CommandId::SplitSolid),
    ("CAMERA", CommandId::PositionCamera),
    ("WALK", CommandId::Walk),
    ("LOOKAROUND", CommandId::LookAround),
    ("MATCHPHOTO", CommandId::MatchPhoto),
    ("OVERLAYS", CommandId::Overlays),
    ("REVOLVE", CommandId::Extended(ExtendedCommandId::Revolve)),
    ("SWEEP", CommandId::Extended(ExtendedCommandId::Sweep)),
    ("LOFT", CommandId::Extended(ExtendedCommandId::Loft)),
    (
        "INTERSECT",
        CommandId::Extended(ExtendedCommandId::Intersect),
    ),
    ("UNION", CommandId::Extended(ExtendedCommandId::Union)),
    ("SUBTRACT", CommandId::Extended(ExtendedCommandId::Subtract)),
    ("SLICE", CommandId::Extended(ExtendedCommandId::Slice)),
    ("INTERFERE", CommandId::Extended(ExtendedCommandId::Interfere)),
    ("THICKEN", CommandId::Extended(ExtendedCommandId::Thicken)),
    // CONVTOMESH (Round 62): selected whole model-space 3D bodies become
    // AcDbSubDMesh rows (source rows replaced; one transaction / one undo).
    ("CONVTOMESH", CommandId::Extended(ExtendedCommandId::ConvertToMesh)),
    (
        "PRESSPULL",
        CommandId::Extended(ExtendedCommandId::PressPull),
    ),
    ("IMPRINT", CommandId::Extended(ExtendedCommandId::Imprint)),
    (
        "OFFSETEDGE",
        CommandId::Extended(ExtendedCommandId::OffsetEdge),
    ),
    (
        "CHAMFEREDGE",
        CommandId::Extended(ExtendedCommandId::ChamferEdge),
    ),
    ("SHELLBOX", CommandId::Extended(ExtendedCommandId::Shell)),
    (
        "EXTRUDECUT",
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
    ),
    ("HOLE", CommandId::Extended(ExtendedCommandId::Hole)),
    (
        "FILLETEDGE",
        CommandId::Extended(ExtendedCommandId::FilletEdge),
    ),
    ("EDGE", CommandId::Extended(ExtendedCommandId::Edge)),
    ("XEDGES", CommandId::Extended(ExtendedCommandId::Xedges)),
    ("EXPLODEASSEMBLY", CommandId::Extended(ExtendedCommandId::ExplodeAssembly)),
    ("MIRROR3D", CommandId::Extended(ExtendedCommandId::Mirror3D)),
    ("ROTATE3D", CommandId::Extended(ExtendedCommandId::Rotate3D)),
    // Wave 15 (2026-11-09): stable named refusals.
    (
        "SURFBLEND",
        CommandId::Extended(ExtendedCommandId::SurfBlend),
    ),
    (
        "SURFEXTEND",
        CommandId::Extended(ExtendedCommandId::SurfExtend),
    ),
    (
        "SURFEXTRACTCURVE",
        CommandId::Extended(ExtendedCommandId::SurfExtractCurve),
    ),
    (
        "SURFFILLET",
        CommandId::Extended(ExtendedCommandId::SurfFillet),
    ),
    (
        "SURFNETWORK",
        CommandId::Extended(ExtendedCommandId::SurfNetwork),
    ),
    (
        "SURFOFFSET",
        CommandId::Extended(ExtendedCommandId::SurfOffset),
    ),
    (
        "SURFPATCH",
        CommandId::Extended(ExtendedCommandId::SurfPatch),
    ),
    (
        "SURFSCULPT",
        CommandId::Extended(ExtendedCommandId::SurfSculpt),
    ),
    ("SURFTRIM", CommandId::Extended(ExtendedCommandId::SurfTrim)),
    (
        "SURFUNTRIM",
        CommandId::Extended(ExtendedCommandId::SurfUntrim),
    ),
    ("MESH", CommandId::Extended(ExtendedCommandId::MeshCreate)),
    ("MESHCAP", CommandId::Extended(ExtendedCommandId::MeshCap)),
    (
        "MESHCOLLAPSE",
        CommandId::Extended(ExtendedCommandId::MeshCollapse),
    ),
    (
        "MESHCREASE",
        CommandId::Extended(ExtendedCommandId::MeshCrease),
    ),
    (
        "MESHEXTRUDE",
        CommandId::Extended(ExtendedCommandId::MeshExtrude),
    ),
    (
        "MESHMERGE",
        CommandId::Extended(ExtendedCommandId::MeshMerge),
    ),
    (
        "MESHOPTIONS",
        CommandId::Extended(ExtendedCommandId::MeshOptions),
    ),
    (
        "MESHPRIMITIVEOPTIONS",
        CommandId::Extended(ExtendedCommandId::MeshPrimitiveOptions),
    ),
    (
        "MESHREFINE",
        CommandId::Extended(ExtendedCommandId::MeshRefine),
    ),
    (
        "MESHSMOOTH",
        CommandId::Extended(ExtendedCommandId::MeshSmooth),
    ),
    // ADR-0061 P-MESH-1b: mesh repair of the one selected closed mesh. Two canonical
    // selectors (orientation / winding rebuild) rather than a typed argument, so a
    // typo can never silently pick the destructive rebuild.
    (
        "MESHREPAIR",
        CommandId::Extended(ExtendedCommandId::MeshRepair),
    ),
    (
        "MESHREBUILD",
        CommandId::Extended(ExtendedCommandId::MeshRebuild),
    ),
    (
        "MESHSMOOTHLESS",
        CommandId::Extended(ExtendedCommandId::MeshSmoothLess),
    ),
    (
        "MESHSMOOTHMORE",
        CommandId::Extended(ExtendedCommandId::MeshSmoothMore),
    ),
    ("MESHSPIN", CommandId::Extended(ExtendedCommandId::MeshSpin)),
    (
        "MESHSPLIT",
        CommandId::Extended(ExtendedCommandId::MeshSplit),
    ),
    (
        "MESHUNCREASE",
        CommandId::Extended(ExtendedCommandId::MeshUncrease),
    ),
    // Wave 16 (2026-11-09): stable named refusals.
    ("IMAGE", CommandId::Extended(ExtendedCommandId::Image)),
    ("-IMAGE", CommandId::Extended(ExtendedCommandId::DashImage)),
    (
        "IMAGEATTACH",
        CommandId::Extended(ExtendedCommandId::ImageAttach),
    ),
    (
        "IMAGECLIP",
        CommandId::Extended(ExtendedCommandId::ImageClip),
    ),
    (
        "IMAGEADJUST",
        CommandId::Extended(ExtendedCommandId::ImageAdjust),
    ),
    (
        "-IMAGEADJUST",
        CommandId::Extended(ExtendedCommandId::DashImageAdjust),
    ),
    (
        "IMAGEQUALITY",
        CommandId::Extended(ExtendedCommandId::ImageQuality),
    ),
    ("IMAGEAPP", CommandId::Extended(ExtendedCommandId::ImageApp)),
    (
        "IMAGEASYNCWAIT",
        CommandId::Extended(ExtendedCommandId::ImageAsyncWait),
    ),
    (
        "IMAGEEDIT",
        CommandId::Extended(ExtendedCommandId::ImageEdit),
    ),
    (
        "CLASSICIMAGE",
        CommandId::Extended(ExtendedCommandId::ClassicImage),
    ),
    (
        "PDFATTACH",
        CommandId::Extended(ExtendedCommandId::PdfAttach),
    ),
    (
        "-PDFATTACH",
        CommandId::Extended(ExtendedCommandId::DashPdfAttach),
    ),
    ("PDFCLIP", CommandId::Extended(ExtendedCommandId::PdfClip)),
    (
        "PDFLAYERS",
        CommandId::Extended(ExtendedCommandId::PdfLayers),
    ),
    (
        "PDFADJUST",
        CommandId::Extended(ExtendedCommandId::PdfAdjust),
    ),
    (
        "PDFIMPORT",
        CommandId::Extended(ExtendedCommandId::PdfImport),
    ),
    (
        "-PDFIMPORT",
        CommandId::Extended(ExtendedCommandId::DashPdfImport),
    ),
    (
        "PDFSHXTEXT",
        CommandId::Extended(ExtendedCommandId::PdfShxText),
    ),
    (
        "-PDFSHXTEXT",
        CommandId::Extended(ExtendedCommandId::DashPdfShxText),
    ),
    (
        "DGNATTACH",
        CommandId::Extended(ExtendedCommandId::DgnAttach),
    ),
    (
        "-DGNATTACH",
        CommandId::Extended(ExtendedCommandId::DashDgnAttach),
    ),
    ("DGNCLIP", CommandId::Extended(ExtendedCommandId::DgnClip)),
    (
        "DGNLAYERS",
        CommandId::Extended(ExtendedCommandId::DgnLayers),
    ),
    (
        "DGNADJUST",
        CommandId::Extended(ExtendedCommandId::DgnAdjust),
    ),
];
