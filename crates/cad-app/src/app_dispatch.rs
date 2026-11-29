//! Dispatch for the sustained extended-command wrapper.
//!
//! `crate::CommandId::Extended` is one enum arm; this module routes it to the
//! module that owns the authority: the pilot session toggles in `app_drafting`,
//! the pilot read-only reports in `app_reports_ext`, the Wave 2 handlers in
//! `app_extended_session2` (tokens), `app_extended_reports2` (reports) and
//! `app_extended_refusals` (named refusals), and the Wave 3 handlers in
//! `app_extended_reports3` (reports/session) and `app_extended_refusals3`
//! (named refusals), and the Wave 4 handlers in `app_extended_edit4` (real
//! edits) and `app_extended_refusals4` (named refusals). Wave 5 adds
//! `app_extended_attrs5` (ATTDISP token plus attribute/xref reports) and
//! `app_extended_refusals5` (named refusals); Wave 6 adds
//! `app_extended_file6` (drawing-log token plus file/plot/export reports) and
//! `app_extended_refusals6` (named refusals). Wave 7 adds `app_extended_dyn7`
//! (read-only dynamic-block visibility reports) and `app_extended_refusals7`
//! (named refusals). Wave 8 adds `app_extended_session8` (session tokens) and
//! `app_extended_refusals8` (named refusals). Keeping the routing here means
//! `application.rs` stays a one-line interception rather than growing a hundred
//! more arms.

use super::*;
use cad_kernel_adapter::{BooleanOp, MeshRepairMode, PrimitiveKind};

impl Application {
    /// Dispatch an [`ExtendedCommandId`], or `None` when the command is not one.
    ///
    /// The caller has already authorized the command and checked the stale
    /// document, so every handler can assume a live session.
    pub(crate) fn dispatch_extended(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<Option<CommandOutcome>> {
        let CommandId::Extended(ext) = command.id else {
            return Ok(None);
        };
        let outcome = match ext {
            ExtendedCommandId::QText
            | ExtendedCommandId::Fill
            | ExtendedCommandId::TFrames
            | ExtendedCommandId::Edges
            | ExtendedCommandId::RegenAuto
            | ExtendedCommandId::IsoDraft => self.drafting_toggle(session, command, ext)?,
            ExtendedCommandId::EdgeColor => self.edge_color_command(session, command)?,
            ExtendedCommandId::BlockCount
            | ExtendedCommandId::CountObjects
            | ExtendedCommandId::EditTime
            | ExtendedCommandId::JulianDate
            | ExtendedCommandId::XList => self.extended_report(session, command, ext)?,
            // Wave 2 session tokens: each flips or reports one session token.
            ExtendedCommandId::DragMode
            | ExtendedCommandId::Aperture
            | ExtendedCommandId::IsoPlane
            | ExtendedCommandId::HighlightNew
            | ExtendedCommandId::TraySettings
            | ExtendedCommandId::TextScreen
            | ExtendedCommandId::GraphScreen
            | ExtendedCommandId::FindInclude
            | ExtendedCommandId::FindMatch
            | ExtendedCommandId::RevCloudProperties => {
                self.extended_session2_toggle(session, command, ext)?
            }
            // SYSVARMONITOR owns a real session watch set (add/remove/list).
            ExtendedCommandId::SysVarMonitor => self.sysvar_monitor(session, command)?,
            // Wave 2 read-only reports: no transaction, no revision, no history.
            ExtendedCommandId::SysVarDialog
            | ExtendedCommandId::ViewTransitionOptions
            | ExtendedCommandId::AliasEdit
            | ExtendedCommandId::WhoHas
            | ExtendedCommandId::AcadInfo
            | ExtendedCommandId::PointType
            | ExtendedCommandId::ScaleListEdit => self.extended_report2(session, command, ext)?,
            // Wave 2 named refusals: a stable `Unsupported` reason per name.
            ExtendedCommandId::HyperlinkOptions
            | ExtendedCommandId::InputSearchOptions
            | ExtendedCommandId::DashInputSearchOptions
            | ExtendedCommandId::SigValidate
            | ExtendedCommandId::BasePoint
            | ExtendedCommandId::DrawingLimits
            | ExtendedCommandId::ViewPlotDetails => self.extended_refusal(command, ext)?,
            // The graduated Wave 2 paper-space writes (real per-viewport layer
            // visibility, a scaled viewport grid and the two paper-space scale
            // writes — `app_layout::paper_writes`) plus `CHSPACE`, which rewrites
            // the selected entities' geometry and space through the active
            // viewport's transform (`app_layout::chspace`).
            ExtendedCommandId::VPlayer
            | ExtendedCommandId::PsbScale
            | ExtendedCommandId::PstScale
            | ExtendedCommandId::MvSetup
            | ExtendedCommandId::ChSpace => self.extended_paper_write(session, command, ext)?,
            // Wave 3 reports/session: two space switches, the read-only reports,
            // and DIMREASSOC (a real Work-only dimension-text write).
            ExtendedCommandId::Mspace
            | ExtendedCommandId::Pspace
            | ExtendedCommandId::TextStyle
            | ExtendedCommandId::DashStyle
            | ExtendedCommandId::MLeaderStyleList
            | ExtendedCommandId::BlockList
            | ExtendedCommandId::DimReassoc
            | ExtendedCommandId::DimReassociate => self.extended_report3(session, command, ext)?,
            // Wave 3 named refusals: a stable `Unsupported` reason per name.
            ExtendedCommandId::DimJogged
            | ExtendedCommandId::DimInspect
            | ExtendedCommandId::DashDimInspect
            | ExtendedCommandId::AnnoReset
            | ExtendedCommandId::AnnoUpdate
            | ExtendedCommandId::ObjectScale
            | ExtendedCommandId::DashObjectScale
            | ExtendedCommandId::QlAttach
            | ExtendedCommandId::QlAttachSet
            | ExtendedCommandId::QlDetachSet
            | ExtendedCommandId::ArrayClose
            | ExtendedCommandId::ArrayEdit
            | ExtendedCommandId::BlockEditor
            | ExtendedCommandId::DashBlockEditor
            | ExtendedCommandId::BlockEditorClose
            | ExtendedCommandId::BCycleOrder
            | ExtendedCommandId::BGripSet
            | ExtendedCommandId::BEditorSettings
            | ExtendedCommandId::BTestBlock
            | ExtendedCommandId::LayerPalette
            | ExtendedCommandId::ConstraintBar
            | ExtendedCommandId::ConstraintSettings => self.extended_refusal3(command, ext)?,
            // Wave 4 real selection-based 2D edits: each writes entity rows and
            // is Work-only; one transaction / one undo step per command.
            ExtendedCommandId::CenterMark
            | ExtendedCommandId::CenterLine
            | ExtendedCommandId::NCopy
            | ExtendedCommandId::CopyToLayer
            | ExtendedCommandId::DashCopyToLayer
            | ExtendedCommandId::CDOrder
            | ExtendedCommandId::Flatten
            | ExtendedCommandId::XPlode
            | ExtendedCommandId::BTrim
            | ExtendedCommandId::BExtend
            | ExtendedCommandId::Change
            | ExtendedCommandId::ChProp => self.extended_edit4(session, command, ext)?,
            // Wave 27 real entity writes: SHP2BLK defines blocks + INSERTs and
            // deletes the shapes; MINSERT inserts block references; ADDSELECTED
            // inserts one entity of the selected type. All Work-only.
            ExtendedCommandId::Shp2Blk => self.shape_to_block(session, command)?,
            ExtendedCommandId::MInsert => self.minsert(session, command)?,
            ExtendedCommandId::AddSelected => self.add_selected(session, command)?,
            // CLIP/CLIPIT (2026-11-15): the generic boundary commands over the
            // existing IMAGECLIP/XCLIP clip models. Work-only, one transaction /
            // one undo step each; every refusal happens before the write.
            ExtendedCommandId::Clip | ExtendedCommandId::ClipIt => {
                self.clip_edit(session, command, ext)?
            }
            // Wave 4 named refusals: a stable `Unsupported` reason per name.
            ExtendedCommandId::BScale
            | ExtendedCommandId::BlockReplace
            | ExtendedCommandId::BReplace
            | ExtendedCommandId::DashBReplace
            | ExtendedCommandId::SplineEdit
            | ExtendedCommandId::Region
            | ExtendedCommandId::WBlock
            | ExtendedCommandId::DashWBlock
            | ExtendedCommandId::BSave
            | ExtendedCommandId::BSaveAs => self.extended_refusal4(command, ext)?,
            // ADR-0055 M3: the block-attribute command family. Every write is one
            // transaction / one undo step; `ATTDISP` stays with the Wave 5
            // session-token handler because it is a display setting.
            ExtendedCommandId::AttDef
            | ExtendedCommandId::DashAttDef
            | ExtendedCommandId::AttEdit
            | ExtendedCommandId::DashAttEdit
            | ExtendedCommandId::AttIpEdit
            | ExtendedCommandId::EAttEdit
            | ExtendedCommandId::Gatte
            | ExtendedCommandId::AttRedef
            | ExtendedCommandId::AttSync
            | ExtendedCommandId::BattMan
            | ExtendedCommandId::BattOrder
            | ExtendedCommandId::Burst => self.attribute_command(session, command, ext)?,
            // Wave 5 session token + attribute/xref reports: ATTDISP flips one
            // session flag; the rest read the block and xref tables this build
            // really stores. All are Viewer-legal.
            ExtendedCommandId::AttDisp
            | ExtendedCommandId::XRef
            | ExtendedCommandId::DashXRef
            | ExtendedCommandId::ExternalReferences
            | ExtendedCommandId::ExternalReferencesClose
            | ExtendedCommandId::ClassicXRef => self.extended_attrs5(session, command, ext)?,
            // Wave 5 named refusals: a stable `Unsupported` reason per name.
            ExtendedCommandId::AttIn
            | ExtendedCommandId::AttOut
            | ExtendedCommandId::AttExt
            | ExtendedCommandId::DashAttExt
            | ExtendedCommandId::EAttExt
            | ExtendedCommandId::DashEAttExt
            | ExtendedCommandId::XData
            | ExtendedCommandId::XBind
            | ExtendedCommandId::DashXBind
            | ExtendedCommandId::XAttach
            | ExtendedCommandId::Attach
            | ExtendedCommandId::DashAttach
            | ExtendedCommandId::XOpen => self.extended_refusal5(command, ext)?,
            // Wave 6 session tokens + file/plot/export reports: DWGLOG/LOGFILEON/
            // LOGFILEOFF flip one session flag (no log file is written); the
            // three reports read the document and name the absent export models.
            // All are Viewer-legal.
            ExtendedCommandId::DwgLog
            | ExtendedCommandId::LogFileOn
            | ExtendedCommandId::LogFileOff
            | ExtendedCommandId::DwgProps
            | ExtendedCommandId::DwfFormat
            | ExtendedCommandId::ExportPdf => self.extended_file6(session, command, ext)?,
            // Wave 6 named refusals: a stable `Unsupported` reason per name.
            ExtendedCommandId::SaveAll
            | ExtendedCommandId::QNew
            | ExtendedCommandId::Revert
            | ExtendedCommandId::CloseAll
            | ExtendedCommandId::CloseAllOther
            | ExtendedCommandId::QQuit
            | ExtendedCommandId::Quit
            | ExtendedCommandId::Propulate
            | ExtendedCommandId::PlotterManager
            | ExtendedCommandId::StylesManager
            | ExtendedCommandId::ExportSettings
            | ExtendedCommandId::Preview
            | ExtendedCommandId::ExportLayout
            | ExtendedCommandId::PlotStamp
            | ExtendedCommandId::DashPlotStamp
            | ExtendedCommandId::DashPlot
            | ExtendedCommandId::DashExport
            | ExtendedCommandId::ETransmit
            | ExtendedCommandId::DashETransmit
            | ExtendedCommandId::Archive
            | ExtendedCommandId::DashArchive
            | ExtendedCommandId::Publish
            | ExtendedCommandId::DashPublish
            | ExtendedCommandId::AutoPublish => self.extended_refusal6(command, ext)?,
            // Wave 7 read-only dynamic-block visibility reports: BVSTATE and
            // -BVSTATE read the active state of each selected INSERT through
            // the existing read accessor; they never set a state.
            ExtendedCommandId::BvState | ExtendedCommandId::DashBvState => {
                self.extended_dyn7(session, command, ext)?
            }
            // Wave 7 named refusals: a stable `Unsupported` reason per name.
            ExtendedCommandId::BAction
            | ExtendedCommandId::BActionBar
            | ExtendedCommandId::BActionSet
            | ExtendedCommandId::BActionTool
            | ExtendedCommandId::BAssociate
            | ExtendedCommandId::BAuthorPalette
            | ExtendedCommandId::BAuthorPaletteClose
            | ExtendedCommandId::BConstruction
            | ExtendedCommandId::BCParameter
            | ExtendedCommandId::DashBCParameter
            | ExtendedCommandId::BParameter
            | ExtendedCommandId::BLookupTable
            | ExtendedCommandId::BTable
            | ExtendedCommandId::BvHide
            | ExtendedCommandId::BvShow
            | ExtendedCommandId::ResetBlock
            | ExtendedCommandId::AutoConstrain
            | ExtendedCommandId::DcAligned
            | ExtendedCommandId::DcAngular
            | ExtendedCommandId::DcConvert
            | ExtendedCommandId::DcDiameter
            | ExtendedCommandId::DcDisplay
            | ExtendedCommandId::DcForm
            | ExtendedCommandId::DcHorizontal
            | ExtendedCommandId::DcLinear => self.extended_refusal7(command, ext)?,
            // Wave 8 session tokens: ELEV reports or sets one token, FSMODE sets
            // the `FS` chain mode and UCSICON flips one flag. All are session-only
            // and never write the drawing.
            ExtendedCommandId::Elev | ExtendedCommandId::FsMode | ExtendedCommandId::UcsIcon => {
                self.extended_session8(session, command, ext)?
            }
            // Wave 8 named refusals: a stable `Unsupported` reason per name.
            ExtendedCommandId::Ucs
            | ExtendedCommandId::UcsMan
            | ExtendedCommandId::Tablet
            | ExtendedCommandId::TaskBar
            | ExtendedCommandId::Reinit
            | ExtendedCommandId::SysWindows
            | ExtendedCommandId::Menu
            | ExtendedCommandId::Ribbon => self.extended_refusal8(command, ext)?,
            // Wave 9: 2D draw/modify, real edits, aliases and reports.
            ExtendedCommandId::Array
            | ExtendedCommandId::DashArray
            | ExtendedCommandId::ArrayClassic
            | ExtendedCommandId::ArcText
            | ExtendedCommandId::Blend
            | ExtendedCommandId::BreakLine
            | ExtendedCommandId::DimRouter
            | ExtendedCommandId::DimArc
            | ExtendedCommandId::Calc => self.extended_w9_draw(session, command, ext)?,
            // Wave 9's MULTILEADER edits and the TOLERANCE frame are real writes:
            // each rebuilds/inserts entities in one transaction / one undo step.
            ExtendedCommandId::MLeaderAlign => self.mleader_align(session, command)?,
            ExtendedCommandId::MLeaderEdit => self.mleader_edit(session, command)?,
            ExtendedCommandId::MLeaderCollect => self.mleader_collect(session, command)?,
            ExtendedCommandId::Tolerance => self.tolerance_frame(session, command)?,
            // `MLEDIT` / `-MLEDIT`: the two-LINE subset of multiline editing.
            ExtendedCommandId::MlEdit | ExtendedCommandId::DashMlEdit => {
                self.mledit(session, command)?
            }
            ExtendedCommandId::DashBlock
            | ExtendedCommandId::DashBoundary
            | ExtendedCommandId::DashInsert
            | ExtendedCommandId::DashHatch
            | ExtendedCommandId::DashHatchEdit
            | ExtendedCommandId::ExOffset => self.extended_w9_alias(session, command, ext)?,
            ExtendedCommandId::DimExport
            | ExtendedCommandId::DimImport
            | ExtendedCommandId::SpaceTrans
            | ExtendedCommandId::TextExplode
            | ExtendedCommandId::UpdateField
            | ExtendedCommandId::Units => self.extended_w9_reports(session, command, ext)?,
            // Wave 10: layer/view/session reports and named refusals.
            ExtendedCommandId::DashLayer
            | ExtendedCommandId::LayerStateSave
            | ExtendedCommandId::NewView
            | ExtendedCommandId::DashScaleListEdit
            | ExtendedCommandId::CopyHist => self.extended_w10_layer(session, command, ext)?,
            ExtendedCommandId::DashUnits
            | ExtendedCommandId::LineWeight
            | ExtendedCommandId::DashLineWeight
            | ExtendedCommandId::Color
            | ExtendedCommandId::DashColor => self.extended_w10_session(session, command, ext)?,
            ExtendedCommandId::Help
            | ExtendedCommandId::ClassicInsert
            | ExtendedCommandId::ClassicGroup
            | ExtendedCommandId::FileTab
            | ExtendedCommandId::FileTabClose
            | ExtendedCommandId::HidePalettes
            | ExtendedCommandId::ShowPalettes
            | ExtendedCommandId::RibbonClose
            | ExtendedCommandId::GoToStart
            | ExtendedCommandId::Transparency => {
                self.extended_w10_refusals(session, command, ext)?
            }
            // Wave 11: stable named refusals for 3D/mesh/surface commands.
            // 3DORBIT/3DPAN are no longer refusals: they are real selectors that
            // dispatch to the existing ORBIT/PAN camera handlers below (one
            // navigation engine, not a second one).
            ExtendedCommandId::ThreeDAlign
            | ExtendedCommandId::ThreeDArray
            | ExtendedCommandId::ThreeDClip
            | ExtendedCommandId::ThreeDCorbit
            | ExtendedCommandId::ThreeDDistance
            | ExtendedCommandId::ThreeDDwf
            | ExtendedCommandId::ThreeDEditBar
            | ExtendedCommandId::ThreeDFace
            | ExtendedCommandId::ThreeDFly
            | ExtendedCommandId::ThreeDForbit
            | ExtendedCommandId::ThreeDMesh
            | ExtendedCommandId::ThreeDMove
            | ExtendedCommandId::ThreeDOrbitCtr
            | ExtendedCommandId::Dash3DOsnap
            | ExtendedCommandId::ThreeDObjectSnap
            | ExtendedCommandId::ThreeDPoly
            | ExtendedCommandId::ThreeDPrint
            | ExtendedCommandId::ThreeDPrintService
            | ExtendedCommandId::ThreeDRotate
            | ExtendedCommandId::ThreeDScale
            | ExtendedCommandId::ThreeDSwivel
            | ExtendedCommandId::ThreeDWalk
            | ExtendedCommandId::ThreeDZoom => self.extended_w11_refusals(command, ext)?,
            // Wave 12: file/import/export/extension named refusals.
            ExtendedCommandId::ThreeDsIn
            | ExtendedCommandId::AcisIn
            | ExtendedCommandId::AcisOut
            | ExtendedCommandId::BmpOut
            | ExtendedCommandId::JpgOut
            | ExtendedCommandId::PngOut
            | ExtendedCommandId::TifOut
            | ExtendedCommandId::WmfIn
            | ExtendedCommandId::WmfOut
            | ExtendedCommandId::IgesImport
            | ExtendedCommandId::IgesExport
            | ExtendedCommandId::StlOut
            | ExtendedCommandId::ImportFile
            | ExtendedCommandId::ExportToAutoCad
            | ExtendedCommandId::DwgConvert
            | ExtendedCommandId::Plt2Dwg
            | ExtendedCommandId::DxbIn
            | ExtendedCommandId::AppLoad
            | ExtendedCommandId::Arx
            | ExtendedCommandId::NetLoad
            | ExtendedCommandId::VbaIde
            | ExtendedCommandId::VbaLoad
            | ExtendedCommandId::VbaRun
            | ExtendedCommandId::VbaUnload
            | ExtendedCommandId::Script => self.extended_w12_refusals(command, ext)?,
            // Wave 13: page-setup writes/reports, the MVIEW viewport write, and
            // read-only conversion reports.
            ExtendedCommandId::MView => self.mview(session, command)?,
            ExtendedCommandId::PageSetup
            | ExtendedCommandId::DashPageSetup
            | ExtendedCommandId::PageSetupIn
            | ExtendedCommandId::DashPageSetupIn
            | ExtendedCommandId::ConvertPoly => self.extended_w13_reports(session, command, ext)?,
            // TABLE / -TABLE create one real table; TABLEDIT edits one selected
            // table's cell text, its merge forms, and the matched cell/table
            // styles (one transaction / one undo step each).
            ExtendedCommandId::TableCreate
            | ExtendedCommandId::DashTable
            | ExtendedCommandId::TableEdit
            | ExtendedCommandId::MatchCell
            | ExtendedCommandId::TableStyleList => self.table_edit(session, command, ext)?,
            // ADR-0056: the action-recorder command line lives in the session
            // (`cad-ui-core`); a text-less IPC command has no name/path/message,
            // so it is refused here by name instead of fabricating a recording.
            ExtendedCommandId::ActRecord
            | ExtendedCommandId::ActStop
            | ExtendedCommandId::DashActStop
            | ExtendedCommandId::ActUserInput
            | ExtendedCommandId::ActUserMessage
            | ExtendedCommandId::DashActUserMessage
            | ExtendedCommandId::ActManager => {
                self.extended_action_recorder_refusal(command, ext)?
            }
            ExtendedCommandId::PlotStyleList
            | ExtendedCommandId::DashPlotStyleList
            | ExtendedCommandId::ConvertPlotStyles
            | ExtendedCommandId::ConvertCtb
            | ExtendedCommandId::ConvertGeneric
            | ExtendedCommandId::TableExport
            | ExtendedCommandId::TableInsert
            | ExtendedCommandId::Field
            | ExtendedCommandId::RText
            | ExtendedCommandId::RTextEdit
            | ExtendedCommandId::Spell
            | ExtendedCommandId::SuperHatch
            | ExtendedCommandId::AlignSpace
            | ExtendedCommandId::VpSync
            | ExtendedCommandId::LayTrans => self.extended_w13_refusals(session, command, ext)?,
            // Wave 14 / ADR-0036 phase C1: the seven primitive families create
            // one real exact `Body3d` (one transaction, one undo step) through
            // the carrier-injected `SolidModeler`; a carrier without one refuses
            // with `unsupported-runtime: solid-modeler`.
            ExtendedCommandId::Box => {
                self.create_solid_primitive(session, command, PrimitiveKind::Box)?
            }
            ExtendedCommandId::Cone => {
                self.create_solid_primitive(session, command, PrimitiveKind::Cone)?
            }
            ExtendedCommandId::Cylinder => {
                self.create_solid_primitive(session, command, PrimitiveKind::Cylinder)?
            }
            ExtendedCommandId::Sphere => {
                self.create_solid_primitive(session, command, PrimitiveKind::Sphere)?
            }
            ExtendedCommandId::Torus => {
                self.create_solid_primitive(session, command, PrimitiveKind::Torus)?
            }
            ExtendedCommandId::Wedge => {
                self.create_solid_primitive(session, command, PrimitiveKind::Wedge)?
            }
            ExtendedCommandId::Pyramid => {
                self.create_solid_primitive(session, command, PrimitiveKind::Pyramid)?
            }
            // ADR-0036 phase C2: the three booleans are real background jobs. The
            // command only validates/refuses and starts the worker; the host
            // commits the body when it polls a current, non-stale result.
            ExtendedCommandId::Union => self.boolean_solids(session, command, BooleanOp::Union)?,
            ExtendedCommandId::Subtract => {
                self.boolean_solids(session, command, BooleanOp::Subtract)?
            }
            ExtendedCommandId::Intersect => {
                self.boolean_solids(session, command, BooleanOp::Intersect)?
            }
            // ADR-0061 P-MESH-1b: mesh repair (orientation / winding rebuild) is
            // the same background slot as the mesh booleans.
            ExtendedCommandId::MeshRepair => {
                self.repair_mesh(session, command, MeshRepairMode::Orientation)?
            }
            ExtendedCommandId::MeshRebuild => {
                self.repair_mesh(session, command, MeshRepairMode::Rebuild)?
            }
            // ADR-0036 P2.0: CHAMFEREDGE cuts one edge of the selected exact
            // solid in place (one transaction / one undo step). The host builds
            // the body+seed payload from the one-pick capture.
            ExtendedCommandId::ChamferEdge => self.chamfer_solid_edge(session, command)?,
            // SHELL hollows one selected axis-aligned exact box in place. The
            // exact boolean path composes the kernel's box primitive with a
            // subtract; no mesh fill and no new kernel capability are claimed.
            ExtendedCommandId::Shell => self.shell_selected_box(session, command)?,
            ExtendedCommandId::GeomConstraint => self.apply_sketch_constraint(session, command)?,
            ExtendedCommandId::DimConstraint => self.apply_sketch_dimension(session, command)?,
            ExtendedCommandId::DelConstraint => self.delete_sketch_constraints(session, command)?,
            // EXTRUDECUT extrudes the selected closed profile through the selected
            // exact body and subtracts the cutter in place (one transaction).
            ExtendedCommandId::ExtrudeCut => self.extrude_cut_selected(session, command)?,
            // PRESSPULL moves one face of the selected exact solid in place
            // (same capture shape and in-place rewrite as CHAMFEREDGE; the
            // signed distance is the session typed channel).
            ExtendedCommandId::PressPull => self.press_pull_face(session, command)?,
            // EXTRUDE turns the selected closed planar profile into one new exact
            // solid (the "draw a shape, pull it up" command).
            ExtendedCommandId::Extrude => self.extrude_selected_profile(session, command)?,
            // FOLLOWME sweeps the selected profile along the selected path into
            // one closed mesh body (kernel-free, one transaction / one undo).
            ExtendedCommandId::FollowMe => self.follow_me(session, command)?,
            // SketchUp construction shapes: one closed polyline each, from the
            // three captured points (kernel-free).
            ExtendedCommandId::RectangRotated => self.rotated_rectangle(session, command)?,
            ExtendedCommandId::Pie => self.pie(session, command)?,
            // SketchUp Paint Bucket: one material assigned to the selection (one
            // table write / one undo step), plus the read-only materials report.
            ExtendedCommandId::Paint => self.paint_selection(session, command)?,
            ExtendedCommandId::Materials => self.list_materials(command)?,
            // `XEDGES` extracts the selected bodies' stored display edges as
            // LINE rows (one transaction / one undo step; the body stays).
            ExtendedCommandId::Xedges => self.extract_body_edges(session, command)?,
            // Wave 11 aliases: `3DORBIT`/`3DPAN` are the **same** camera handlers
            // as `ORBIT`/`PAN` (typed payloads, identical refusals); there is no
            // interactive 3D navigation controller in this build.
            ExtendedCommandId::ThreeDOrbit => self.orbit(session, command)?,
            ExtendedCommandId::ThreeDPan => self.pan(session, command)?,
            // Wave 14: stable named refusals.
            ExtendedCommandId::PolySolid
            | ExtendedCommandId::Revolve
            | ExtendedCommandId::Sweep
            | ExtendedCommandId::Loft
            | ExtendedCommandId::Slice
            | ExtendedCommandId::Thicken
            | ExtendedCommandId::Imprint
            | ExtendedCommandId::OffsetEdge
            | ExtendedCommandId::FilletEdge
            | ExtendedCommandId::Edge
            | ExtendedCommandId::Mirror3D
            | ExtendedCommandId::Rotate3D => self.extended_w14_refusals(command, ext)?,
            // P-MESH-2/3: real mesh edits through the kernel-free shared layer.
            ExtendedCommandId::MeshRefine => self.refine_meshes(session, command)?,
            ExtendedCommandId::MeshSmooth => self.smooth_meshes(session, command)?,
            ExtendedCommandId::MeshCap => self.cap_mesh(session, command)?,
            // Wave 15: stable named refusals.
            ExtendedCommandId::SurfBlend
            | ExtendedCommandId::SurfExtend
            | ExtendedCommandId::SurfExtractCurve
            | ExtendedCommandId::SurfFillet
            | ExtendedCommandId::SurfNetwork
            | ExtendedCommandId::SurfOffset
            | ExtendedCommandId::SurfPatch
            | ExtendedCommandId::SurfSculpt
            | ExtendedCommandId::SurfTrim
            | ExtendedCommandId::SurfUntrim
            | ExtendedCommandId::MeshCreate
            | ExtendedCommandId::MeshCollapse
            | ExtendedCommandId::MeshCrease
            | ExtendedCommandId::MeshExtrude
            | ExtendedCommandId::MeshMerge
            | ExtendedCommandId::MeshOptions
            | ExtendedCommandId::MeshPrimitiveOptions
            | ExtendedCommandId::MeshSmoothLess
            | ExtendedCommandId::MeshSmoothMore
            | ExtendedCommandId::MeshSpin
            | ExtendedCommandId::MeshSplit
            | ExtendedCommandId::MeshUncrease => self.extended_w15_refusals(command, ext)?,
            // Wave 16: the raster-image report and its three real authoring
            // commands; the remaining names are stable refusals.
            ExtendedCommandId::Image | ExtendedCommandId::DashImage => {
                self.extended_w16_reports(session, command, ext)?
            }
            ExtendedCommandId::ImageAttach
            | ExtendedCommandId::ImageClip
            | ExtendedCommandId::ImageAdjust
            | ExtendedCommandId::DashImageAdjust => self.image_edit(session, command, ext)?,
            ExtendedCommandId::ImageQuality
            | ExtendedCommandId::ImageApp
            | ExtendedCommandId::ImageAsyncWait
            | ExtendedCommandId::ImageEdit
            | ExtendedCommandId::ClassicImage
            | ExtendedCommandId::PdfAttach
            | ExtendedCommandId::DashPdfAttach
            | ExtendedCommandId::PdfClip
            | ExtendedCommandId::PdfLayers
            | ExtendedCommandId::PdfAdjust
            | ExtendedCommandId::PdfImport
            | ExtendedCommandId::DashPdfImport
            | ExtendedCommandId::PdfShxText
            | ExtendedCommandId::DashPdfShxText
            | ExtendedCommandId::DgnAttach
            | ExtendedCommandId::DashDgnAttach
            | ExtendedCommandId::DgnClip
            | ExtendedCommandId::DgnLayers
            | ExtendedCommandId::DgnAdjust => self.extended_w16_refusals(command, ext)?,
            // XCLIP stores a display-only block-reference clip boundary on one
            // selected INSERT (Work-only, one transaction / one undo step).
            ExtendedCommandId::Xclip => self.xclip_edit(session, command)?,
            // Waves 17-24: the data-driven named refusals (see `RefusalId`).
            ExtendedCommandId::Refusal(name) => self.extended_refusal_named(command, name)?,
        };
        Ok(Some(outcome))
    }
}
