#![allow(unused_imports, unused_macros)]
use super::*;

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
                // DIMARC/DIMJOGGED create one Dimension entity each.
                | Self::DimArc
                | Self::DimJogged
                // SPLINEDIT rewrites one selected SPLINE row (control frame,
                // weights, closed flag) in one transaction / one undo step.
                | Self::SplineEdit
                // BSAVE/BSAVEAS write the block-edit working set back into the
                // block definition (BSAVE) or into a new named definition
                // (BSAVEAS), one transaction / one undo step each (Round 63).
                | Self::BSave
                | Self::BSaveAs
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
                // DESIGNTABLEIMPORT rewrites the configuration table/overrides.
                | Self::DesignTableImport
                // LOADFAMILY/LOADFAMILYTYPE write the BIM definition table.
                | Self::LoadFamily
                | Self::LoadFamilyType
                // LOADFAMILYGEOM writes a local block, its member entities,
                // one model-space INSERT and any missing source layers.
                | Self::LoadFamilyGeom
                // LINKIFC/LINKIFCMODEL/LINKREVIT/LINKREVITMODEL write the
                // document's link table (Work-only, like LOADFAMILY).
                | Self::LinkIfc
                | Self::LinkIfcModel
                | Self::LinkRevit
                | Self::LinkRevitModel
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
                // POINTCLOUDATTACH embeds a document resource and inserts one
                // AcDbPointCloud entity (a drawing write).
                | Self::PointCloudAttach
                | Self::DashPointCloudAttach
                // `FIELD` creates one MTEXT host and its field row (one
                // transaction / one undo step), so it is a drawing write.
                | Self::Field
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
                | Self::Mirror3D
                | Self::Rotate3D
                // 3DALIGN rewrites the selected geometry in place (rotation +
                // translation), so it is a drawing write (Work-only).
                | Self::ThreeDAlign
                | Self::ChamferEdge
                | Self::FilletEdge
                | Self::Shell
                | Self::GeomConstraint
                | Self::ExtrudeCut
                | Self::Hole
                | Self::PressPull
                // EXTRUDE/REVOLVE insert one new exact body from the selected profile.
                | Self::Extrude
                | Self::Revolve
                // THICKEN replaces one planar sheet row with a closed solid;
                // SWEEP inserts one new exact body.
                | Self::Thicken
                | Self::Sweep
                | Self::Loft
                // INTERFERE can create one intersection solid per overlapping
                // pair; SLICE replaces one solid with its two halves. Both write
                // entity rows (one transaction / one undo step), so both are
                // Work-only. Their report-only / refusal paths still refuse before
                // any write, like every other Work-only command.
                | Self::Interfere
                | Self::Slice
                // FOLLOWME/RECTANGROTATED/PIE insert drawing rows.
                | Self::FollowMe
                | Self::RectangRotated | Self::Pie
                // PAINT writes the table; MATERIALS is read-only.
                | Self::Paint
                // XEDGES inserts one LINE per stored display-edge segment (one
                // transaction / one undo step), so it is a drawing write.
                | Self::Xedges
                // CONVTOMESH replaces selected body rows with mesh rows (one
                // transaction / one undo step), so it is a drawing write too.
                | Self::ConvertToMesh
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
                // drawing write. DIMREASSOCIATE attaches a bounded association
                // record and rebuilds the dimension from its selected source, so
                // it is a drawing write too (R58).
                | Self::DimReassoc
                | Self::DimReassociate
                // ADCINSERT copies a block definition and its dependencies into
                // the current drawing (one transaction / one undo step).
                | Self::AdcInsert
                // WELDCUTLISTEXPORT derives the document's weldment cut list and
                // writes it to a user-named file; the export contract is
                // Work-only, so Viewer/read-only refuse it before the write.
                | Self::WeldCutListExport
                // MATLISTEXPORT/SHEETLISTEXPORT/REVISIONTABLEEXPORT are the same
                // user-named-file CSV exports, so they are Work-only too.
                | Self::MatListExport
                | Self::SheetListExport
                | Self::RevisionTableExport
        )
    }
}
