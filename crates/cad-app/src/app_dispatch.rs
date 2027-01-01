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
            // DIMARC (arc-length) and DIMJOGGED (jogged large-radius) are real
            // dimension creators (selection or typed payload, one transaction /
            // one undo step); both refuse by name on bad input.
            ExtendedCommandId::DimArc => self.dim_arc(session, command)?,
            ExtendedCommandId::DimJogged => self.dim_jogged(session, command)?,
            // Wave 3 named refusals: a stable `Unsupported` reason per name.
            ExtendedCommandId::DimInspect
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
            // Typed `WBLOCK`/`-WBLOCK <block-name> <path.dxf|path.dwg>`: build a
            // temporary block-only database and export it through the connector
            // registry (read-only on the drawing). The bare selector keeps the
            // Wave 4 `wblock.unsupported` refusal inside the same handler.
            ExtendedCommandId::WBlock | ExtendedCommandId::DashWBlock => {
                self.wblock_command(session, command, ext)?
            }
            // Typed `SPLINEDIT <option>`: one selected model-space SPLINE, one
            // transaction / one undo step per real edit. The bare selector
            // keeps the named `splinedit.argument` refusal.
            ExtendedCommandId::SplineEdit => self.spline_edit_command(session, command, ext)?,
            // `BSAVE` / `BSAVEAS` (Round 63): real block-editor saves over the
            // active `BEDIT` session. `BSAVE` writes the working set back into
            // the definition and keeps the editor open (one transaction / one
            // undo step, session baseline rebuilt); `BSAVEAS <new-name>` writes
            // it as a new named block definition and switches the session. Both
            // are Work-only block-table writes; refusals name `bsave.*` /
            // `bsaveas.*` and write nothing.
            ExtendedCommandId::BSave | ExtendedCommandId::BSaveAs => {
                self.block_save_command(session, command, ext)?
            }
            // Wave 4 named refusals: a stable `Unsupported` reason per name.
            ExtendedCommandId::BScale
            | ExtendedCommandId::BlockReplace
            | ExtendedCommandId::BReplace
            | ExtendedCommandId::DashBReplace
            | ExtendedCommandId::Region => self.extended_refusal4(command, ext)?,
            // ADR-0055 M3: the block-attribute command family. Every write is one
            // transaction / one undo step; `ATTDISP` stays with the Wave 5
            // session-token handler because it is a display setting. The typed
            // `ATTIN <path.csv>` lane (an `AttributeCommand::Import` payload)
            // imports one file atomically; a bare `ATTIN` keeps the Wave-5
            // `attin.unsupported` fallback. `ATTOUT` and the `ATTEXT` /
            // `-EATTEXT` / `EATTEXT` extraction lanes are session-owned typed
            // paths (no drawing write); their bare direct-caller forms answer the
            // stable `attout.unsupported` / `attext.needs_path` /
            // `eatttext.needs_path` / `-eatttext.needs_path` fallbacks below.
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
            | ExtendedCommandId::AttIn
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
            ExtendedCommandId::AttOut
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
            // reports read the document and name the absent export models, and
            // bare PUBLISH points at the typed PDF/DSD session forms (its typed
            // forms are handled by `cad-ui-core`'s argument command and the
            // host's named-file channel). All are Viewer-legal.
            ExtendedCommandId::DwgLog
            | ExtendedCommandId::LogFileOn
            | ExtendedCommandId::LogFileOff
            | ExtendedCommandId::DwgProps
            | ExtendedCommandId::DwfFormat
            | ExtendedCommandId::ExportPdf
            | ExtendedCommandId::Publish => self.extended_file6(session, command, ext)?,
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
            // the `FS` chain mode and UCSICON controls the live UCS icon. All are
            // session-only and never write the drawing.
            ExtendedCommandId::Elev | ExtendedCommandId::FsMode => {
                self.extended_session8(session, command, ext)?
            }
            ExtendedCommandId::UcsIcon => self.ucsicon_command(session, command)?,
            // Real UCS commands (session/view state only).
            ExtendedCommandId::Ucs => self.ucs_command(session, command, false)?,
            ExtendedCommandId::UcsMan => self.ucs_command(session, command, true)?,
            // Wave 8 named refusals: a stable `Unsupported` reason per name.
            ExtendedCommandId::Tablet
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
            ExtendedCommandId::ThreeDArray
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
            ExtendedCommandId::ActionRecorder(kind) => {
                self.extended_action_recorder_refusal(command, kind)?
            }
            // `ADCINSERT <path> <kind> <name>`: copy one source block and its
            // dependencies into the current drawing (one transaction / undo).
            ExtendedCommandId::AdcInsert => self.design_center_insert(session, command)?,
            // `DESIGNTABLEIMPORT <path.csv>`: apply the parsed table to the
            // configuration/override table in one atomic write.
            ExtendedCommandId::DesignTableImport => self.design_table_import(session, command)?,
            // `LOADFAMILY`/`LOADFAMILYTYPE`: parse one `.rfa`/`.rft` family's
            // `PartAtom` and merge its named type rows into the document's BIM
            // definition table (one revision / one undo step).
            ExtendedCommandId::LoadFamily | ExtendedCommandId::LoadFamilyType => {
                self.load_family(session, command)?
            }
            // `LOADFAMILYGEOM <path.rfa|rvt>`: import one family/model file's
            // real geometry as a local block definition plus one model-space
            // INSERT (one revision / one undo step).
            ExtendedCommandId::LoadFamilyGeom => {
                let CommandPayload::LoadFamilyGeom(payload) = &command.payload else {
                    return Err(CadError::InvalidInput(
                        "loadfamilygeom.payload: LOADFAMILYGEOM needs a LoadFamilyGeom payload"
                            .into(),
                    ));
                };
                self.load_family_geom(session, command, payload)?
            }
            // `LINKIFC`/`LINKIFCMODEL` and `LINKREVIT`/`LINKREVITMODEL`: link
            // one external model from the host-read bytes (one revision / one
            // undo step; the link modules own the document write).
            ExtendedCommandId::LinkIfc | ExtendedCommandId::LinkIfcModel => {
                let CommandPayload::LinkIfc(payload) = &command.payload else {
                    return Err(CadError::InvalidInput(
                        "linkifc.payload: LINKIFC/LINKIFCMODEL need a LinkIfc payload".into(),
                    ));
                };
                self.link_ifc(session, command, payload)?
            }
            ExtendedCommandId::LinkRevit | ExtendedCommandId::LinkRevitModel => {
                let CommandPayload::LinkRevit(payload) = &command.payload else {
                    return Err(CadError::InvalidInput(
                        "linkrevit.payload: LINKREVIT/LINKREVITMODEL need a LinkRevit payload"
                            .into(),
                    ));
                };
                self.link_revit(session, command, payload)?
            }
            ExtendedCommandId::PlotStyleList
            | ExtendedCommandId::DashPlotStyleList
            | ExtendedCommandId::ConvertPlotStyles
            | ExtendedCommandId::ConvertCtb
            | ExtendedCommandId::ConvertGeneric
            | ExtendedCommandId::TableExport
            | ExtendedCommandId::BimExport
            | ExtendedCommandId::DataExtraction
            | ExtendedCommandId::TableInsert
            | ExtendedCommandId::RText
            | ExtendedCommandId::RTextEdit
            | ExtendedCommandId::Spell
            | ExtendedCommandId::SuperHatch
            | ExtendedCommandId::AlignSpace
            | ExtendedCommandId::VpSync
            | ExtendedCommandId::LayTrans => self.extended_w13_refusals(session, command, ext)?,
            // `WELDCUTLISTEXPORT <path.csv>` is a typed command-line export
            // handled by the session (`cad_ui_core::session::weldcutlist_export`);
            // a text-less IPC invocation carries no destination path, so it
            // refuses by name instead of fabricating one.
            ExtendedCommandId::WeldCutListExport => {
                crate::app_utility::require_none_payload(command, ext.selector())?;
                return Err(CadError::Unsupported(
                    "weldcutlistexport.needs_path: WELDCUTLISTEXPORT is a typed command-line \
export (`WELDCUTLISTEXPORT <path.csv>`); an IPC invocation carries no destination path, so \
nothing was written"
                        .to_string(),
                ));
            }
            // `MATLISTEXPORT`/`SHEETLISTEXPORT` are the same typed command-line
            // CSV exports (session-owned); an IPC call carries no path.
            ExtendedCommandId::MatListExport => {
                crate::app_utility::require_none_payload(command, ext.selector())?;
                return Err(CadError::Unsupported(
                    "matlistexport.needs_path: MATLISTEXPORT is a typed command-line export \
(`MATLISTEXPORT <path.csv>`); an IPC invocation carries no destination path, so nothing \
was written"
                        .to_string(),
                ));
            }
            ExtendedCommandId::SheetListExport => {
                crate::app_utility::require_none_payload(command, ext.selector())?;
                return Err(CadError::Unsupported(
                    "sheetlistexport.needs_path: SHEETLISTEXPORT is a typed command-line export \
(`SHEETLISTEXPORT <path.csv>`); an IPC invocation carries no destination path, so nothing \
was written"
                        .to_string(),
                ));
            }
            ExtendedCommandId::RevisionTableExport => {
                crate::app_utility::require_none_payload(command, ext.selector())?;
                return Err(CadError::Unsupported(
                    "revisiontableexport.needs_path: REVISIONTABLEEXPORT is a typed command-line \
export (`REVISIONTABLEEXPORT <path.csv>`); an IPC invocation carries no destination path, so \
nothing was written"
                        .to_string(),
                ));
            }
            // `FIELD`: a real write of one MTEXT host plus its supported AcVar
            // field row (one transaction / one undo step).
            ExtendedCommandId::Field => self.create_field(session, command)?,
            // `POINTCLOUDATTACH` / `-POINTCLOUDATTACH`: validate the host-read
            // bytes and start one background decode; the host poll embeds the
            // resource and creates the entity (one transaction / one undo).
            ExtendedCommandId::PointCloudAttach | ExtendedCommandId::DashPointCloudAttach => {
                self.point_cloud_attach_command(session, command)?
            }
            // Waves 14-24 (solid primitives, mesh, image/PDF/DGN and the
            // data-driven named refusals) are mapped in `app_dispatch_late`.
            other => self.dispatch_extended_late(session, command, other)?,
        };
        Ok(Some(outcome))
    }
}
