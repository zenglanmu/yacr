//! Canonical command vocabulary and name normalization.
use super::annot_arguments::{
    GROUPEDIT_SELECTOR, GROUP_SELECTOR, HATCHSETORIGIN_SELECTOR, LEADER_SELECTOR, QLEADER_SELECTOR,
    TEXTFIT_SELECTOR, UNGROUP_SELECTOR,
};
pub use super::dim_arguments::{
    DIMEDIT_SELECTOR, DIMJOGLINE_SELECTOR, DIMOVERRIDE_SELECTOR, DIMSPACE_SELECTOR,
    DIMSTYLE_SELECTOR, DIMTEDIT_SELECTOR, QDIM_SELECTOR,
};
use super::text_batch::{
    JUSTIFYTEXT_SELECTOR, TCIRCLE_SELECTOR, TCOUNT_SELECTOR, TEXTALIGN_SELECTOR, TSCALE_SELECTOR,
};
use super::text_commands::{TCASE_SELECTOR, TORIENT_SELECTOR};
use cad_app::{CommandId, ExtendedCommandId, MeasurementToolKind};
/// The canonical command vocabulary: every [`CommandId`] variant with the stable
/// uppercase selector a frontend uses to name it.
///
/// This is the single mapping table; it is deliberately exhaustive over the
/// `cad-app` command set so a host never has to special-case a command. A
/// selector whose variant needs a payload still dispatches through the same
/// funnel and is refused explicitly by the application/host layer.
// The rows are kept **one selector per line** on purpose: the documentation gate
// (`scripts/check-command-docs.py`) parses this table line by line, and rustfmt
// would otherwise split a long row (`POLYGON CIRCUMSCRIBED`) across three lines
// and hide it from the gate. Formatting is therefore frozen for this table.
#[rustfmt::skip]
pub const COMMAND_TABLE: &[(&str, CommandId)] = &[
    ("OPEN", CommandId::OpenDrawing),
    ("NEW", CommandId::NewDrawing),
    ("CLOSE", CommandId::CloseDrawing),
    ("PLOT", CommandId::PlotDrawing),
    ("SAVE", CommandId::SaveDrawingAs),
    ("EXPORT", CommandId::Export),
    ("CANCEL", CommandId::CancelLoading),
    ("PAN", CommandId::Pan),
    ("ZOOM", CommandId::Zoom),
    ("FIT", CommandId::FitDrawing),
    ("RESETVIEW", CommandId::ResetView),
    ("TOGGLELAYER", CommandId::ToggleLayer),
    ("SETLAYERS", CommandId::SetLayerVisibilities),
    ("RESTORELAYERS", CommandId::RestoreLayers),
    // LAYERP is the **previous layer state** (AutoCAD's one-step layer stack), a real command of its own — never an alias of the restore. It pops the newest session layer-override snapshot; an empty history is a named `layers.previous.empty` no-op, not an error.
    ("LAYERP", CommandId::LayerPrevious),
    // LAYISO hides every layer the selection is not on (plus the current layer), as session visibility overrides only — no payload, no database write. The restore half is the existing `RESTORELAYERS` path: `LAYUNISO`/`LAYON` are aliases of it below, so there is exactly one "clear the overrides" path and one "previous state" path (`LAYERP`).
    ("LAYISO", CommandId::IsolateLayers),
    ("LAYOFF", CommandId::LayOff),
    ("SPACE", CommandId::SwitchSpace),
    ("MODEL", CommandId::ModelSpace),
    ("SELECT", CommandId::Select),
    ("SELECTALL", CommandId::SelectAll),
    // SELECTSIMILAR (AutoCAD 2026) is the type-based sibling of SELECTALL: it takes no payload and no argument, requires a non-empty current selection, and does not edit the drawing.
    ("SELECTSIMILAR", CommandId::SelectSimilar),
    ("SELECTINBOX", CommandId::SelectInBox),
    // The 2026-11-07 selection/filter batch. QSELECT/FILTER/GETSEL take a typed `PROPERTY VALUE` argument (the grammar lives in `commands::filters`), SSX and SELECTCOUNT take none, and the find pair is `-FIND <needle>` (report) vs `FIND <needle> [=> replacement]` (report or replace). All names are canonical selectors; none is an alias of another.
    ("QSELECT", CommandId::QSelect),
    ("FILTER", CommandId::FilterSelect),
    ("GETSEL", CommandId::GetSelection),
    ("SSX", CommandId::SelectMatchingProperties),
    ("SELECTCOUNT", CommandId::SelectCount),
    ("-FIND", CommandId::FindReport),
    ("FIND", CommandId::FindReplace),
    ("HIDEOBJECTS", CommandId::HideObjects),
    ("ISOLATEOBJECTS", CommandId::IsolateObjects),
    ("UNISOLATEOBJECTS", CommandId::UnisolateObjects),
    ("SHOWOBJECTS", CommandId::ShowObjects),
    ("MEASURE", CommandId::Measure),
    // `AREA OBJECT` is our **selection-based** exact area of one closed object (AutoCAD's `AREA` → `Object` pick prompt, read from the selection instead). The bare `AREA` selector stays the interactive point measurement below, so the two are distinct names, not aliases.
    ("AREA OBJECT", CommandId::AreaObject),
    // MASSPROP (AutoCAD 2026): read-only mass properties of the **current selection** (our declared divergence from AutoCAD's `Select objects` prompt), limited to closed planar CIRCLE / full ELLIPSE / closed POLYLINE on one common plane. Payload `None`; Viewer-legal.
    ("MASSPROP", CommandId::MassProp),
    // MEASUREGEOM (AutoCAD 2026): the inquiry **router**. The bare name is the named `measuregeom.needs_option` refusal; the typed `MEASUREGEOM <option>` line routes to the existing measurement tools (or the read-only RADIUS report). It is not a second measurement engine.
    ("MEASUREGEOM", CommandId::MeasureGeom),
    ("CONFIRM", CommandId::ConfirmMeasurement),
    ("CANCELMEASURE", CommandId::CancelMeasurement),
    ("UNDO", CommandId::Undo),
    ("REDO", CommandId::Redo),
    ("RESOURCES", CommandId::Resources),
    ("DIAGNOSTICS", CommandId::Diagnostics),
    // AUDIT (AutoCAD 2026) is the **detect-only** drawing audit: it reports every stored entity that fails `cad_db::validate_entity` and repairs nothing (AutoCAD's "corrects some errors" half is NOT IMPLEMENTED). Read-only, so Viewer mode admits it.
    ("AUDIT", CommandId::AuditDrawing),
    // The Wave 27 read-only AutoCAD 2026 reports: each reads the open document (or names the boundary where there is nothing to read) and writes nothing, so Viewer mode admits all four. RECOVER scans every stored entity like AUDIT and names the disk-level DWG salvage it does not implement; RECOVERALL is the same scan for this build's single open document.
    ("RECOVER", CommandId::RecoverDrawing),
    ("RECOVERALL", CommandId::RecoverAllDrawings),
    // PURGEAECDATA has nothing to purge (no AEC objects are modelled) and SHOWURLS has nothing to list (no hyperlink data is retained); both report that boundary rather than an empty success.
    ("PURGEAECDATA", CommandId::PurgeAecData),
    ("SHOWURLS", CommandId::ShowUrls),
    ("SWITCHBACKEND", CommandId::SwitchBackend),
    ("SWITCH2D3D", CommandId::Switch2d3d),
    ("STANDARDVIEW", CommandId::StandardView),
    ("SETVIEW", CommandId::SetView),
    // `PLAN` (AutoCAD 2026) is the payload-free "orthographic view of the XY plane" selector: v1 is the top/plan 2D view only, the same observation as `STANDARDVIEW` → `Top`. This build has no UCS model, so PLAN's UCS/World/ Current orientation options are NOT IMPLEMENTED and take no argument.
    ("PLAN", CommandId::PlanView),
    ("ORBIT", CommandId::Orbit),
    ("PROJECTION", CommandId::SwitchProjection),
    ("MODE", CommandId::SetMode),
    ("LINE", CommandId::CreateLine),
    // XLINE/RAY are the construction-line pair: two free points (base, through), stored as one finite segment clipped to the model bounds because `cad-db` has no infinite-line geometry. The bare selectors start their capture.
    ("XLINE", CommandId::CreateXLine),
    ("RAY", CommandId::CreateRay),
    ("CIRCLE", CommandId::CreateCircle),
    // The three CIRCLE construction options are canonical **multi-word** selectors, not aliases of `CIRCLE`: each names a different construction (two diameter endpoints, three points on the circle, a centre plus a diameter point), so they start their own capture and build one Circle through the same create funnel. The bare `C` abbreviation stays the centre+radius `CIRCLE`.
    ("CIRCLE 2P", CommandId::CreateCircle2P),
    ("CIRCLE 3P", CommandId::CreateCircle3P),
    ("CIRCLE D", CommandId::CreateCircleDiameter),
    ("ARC", CommandId::CreateArc),
    ("PLINE", CommandId::CreatePolyline),
    // WIPEOUT is its own open-ended polygon capture: first point, then every further boundary point, Enter finishes. It stores one closed `SemanticGeometry::Mask` (`AcDbWipeout`, `inverted: false`); AutoCAD's `Frames`/`Polyline`/`Erase Polyline` surface is NOT IMPLEMENTED, so no argument form is admitted here.
    ("WIPEOUT", CommandId::Wipeout),
    ("RECTANG", CommandId::CreateRectangle),
    ("ELLIPSE", CommandId::CreateEllipse),
    ("POLYGON", CommandId::CreatePolygon),
    // POLYGON CIRCUMSCRIBED is AutoCAD's `POLYGON` -> `Circumscribed about circle` (`C`) construction as a canonical **multi-word** selector of its own -- not an alias: the second pick is a point on the **tangent** circle and the ring is `n` tangent edges (`R = r / cos(pi/n)`, first edge midpoint on the picked direction), where `POLYGON` is the inscribed ring through the picked point. Both read the session `POLYSIDES` count; neither has an argument form.
    ("POLYGON CIRCUMSCRIBED", CommandId::CreatePolygonCircumscribed),
    ("POINT", CommandId::CreatePoint),
    ("SPLINE", CommandId::CreateSpline),
    // INSERT places a reference to an **existing** named block at one picked insertion point; the bare selector starts the point-then-name capture (the name arrives through the same terminal text channel TEXT uses). `BLOCK` below writes the definition (`WBLOCK` is still not implemented).
    ("INSERT", CommandId::InsertBlock),
    ("INSERTCOMPONENT", CommandId::InsertComponent), ("MATE", CommandId::Mate), ("DELMATE", CommandId::DelMate), ("MAKEDRAWING", CommandId::MakeDrawing), ("NEWSHEET", CommandId::NewSheet), ("DRAWTITLE", CommandId::DrawTitle), ("DRAWDIM", CommandId::DrawDim), ("DRAWBOM", CommandId::DrawBom), ("FEATUREEDIT", CommandId::FeatureEdit), ("FEATURESUPPRESS", CommandId::FeatureSuppress), ("FEATUREUNSUPPRESS", CommandId::FeatureUnsuppress), ("DRAWVIEW", CommandId::DrawView), ("SECTIONVIEW", CommandId::SectionView), ("DETAILVIEW", CommandId::DetailView), ("DRAWNOTE", CommandId::DrawNote), ("BOMSET", CommandId::BomSet), ("BOMDELETE", CommandId::BomDelete), ("BOMTEMPLATE", CommandId::BomTemplate), ("BOMCOLUMN", CommandId::BomColumn), ("ROLLBACK", CommandId::Rollback), ("ROLLFORWARD", CommandId::RollForward), ("BOMROLLUP", CommandId::BomRollup), ("STRUCTURALMEMBER", CommandId::StructuralMember), ("ENDCAP", CommandId::EndCap), ("GUSSET", CommandId::Gusset), ("WELDBEAD", CommandId::WeldBead), ("WELDPROFILE", CommandId::WeldProfile), ("BOMDERIVED", CommandId::BomDerived), ("ENDTRIM", CommandId::EndTrim), ("WELDSYMBOL", CommandId::WeldSymbol), ("BOMTEMPLATESAVE", CommandId::BomTemplateSave), ("BOMTEMPLATEAPPLY", CommandId::BomTemplateApply), ("BOMTEMPLATEDELETE", CommandId::BomTemplateDelete),
    // BLOCK defines a named block from the current selection at one picked base point; the bare selector starts the selection-then-point-then-name capture. Work-only.
    ("BLOCK", CommandId::DefineBlock),
    ("TEXT", CommandId::CreateText),
    // MTEXT: the multiline create command **and** a real two-corner interactive tool; the payload path stays for CLI/host IPC.
    ("MTEXT", CommandId::CreateMText),
    // SHAPE is one glyph of a compiled SHX shape font: `SHAPE <name-or-code> <x> <y> [size] [rotation_deg]`. The code form draws; the name form stores the name and keeps the existing honest partial (this build's SHX parser keeps shape codes only). Work-only.
    ("SHAPE", CommandId::CreateShape),
    ("MLEADER", CommandId::MLeader),
    ("TEXTEDIT", CommandId::TextEdit),
    ("DIMLINEAR", CommandId::DimLinear),
    ("DIMALIGNED", CommandId::DimAligned),
    ("DIMRADIUS", CommandId::DimRadius),
    ("DIMDIAMETER", CommandId::DimDiameter),
    ("DIMCENTER", CommandId::DimCenter),
    ("DIMANGULAR", CommandId::DimAngular),
    ("DIMORDINATE", CommandId::DimOrdinate),
    ("DIMBASELINE", CommandId::DimBaseline),
    ("DIMCONTINUE", CommandId::DimContinue),
    ("DIMROTATED", CommandId::DimRotated),
    ("DIMSPACE", CommandId::DimSpace),
    // The 2026-11-07 dimension-editing batch. `-DIMSTYLE` is an alias.
    ("DIMSTYLE", CommandId::DimStyle),
    ("DIMTEDIT", CommandId::DimTextEdit),
    ("DIMEDIT", CommandId::DimEdit),
    ("DIMOVERRIDE", CommandId::DimOverride),
    ("DIMREGEN", CommandId::DimRegen),
    ("DIMDISASSOCIATE", CommandId::DimDisassociate),
    ("QDIM", CommandId::QDim),
    ("DIMJOGLINE", CommandId::DimJogLine),
    ("DIMBREAK", CommandId::DimBreak),
    // The 2026-11-07 annotation/group batch. `-GROUP` is an alias of GROUP.
    ("GROUP", CommandId::Group),
    ("UNGROUP", CommandId::Ungroup),
    ("GROUPEDIT", CommandId::GroupEdit),
    ("QLEADER", CommandId::QLeader),
    ("LEADER", CommandId::Leader),
    ("TEXTFIT", CommandId::TextFit),
    ("HATCHSETBOUNDARY", CommandId::HatchSetBoundary),
    ("HATCHSETORIGIN", CommandId::HatchSetOrigin),
    ("XDLIST", CommandId::XdList),
    ("HATCH", CommandId::Hatch),
    // HATCHPOINT: internal-point selector; discovers the smallest visible closed boundary containing the pick. Not an alias of HATCH (input differs).
    ("HATCHPOINT", CommandId::HatchPoint),
    // BOUNDARY: the same discovery, emitting one closed polyline per loop. `-BOUNDARY` options are NOT IMPLEMENTED; BO/BPOLY are not admitted.
    ("BOUNDARY", CommandId::Boundary),
    ("HATCHGENERATEBOUNDARY", CommandId::HatchGenerateBoundary),
    ("HATCHTOBACK", CommandId::HatchToBack),
    // GRADIENT fills the **current selection** through the HATCH path (forced gradient, +Z plane). Not an alias of HATCH; no preview/.pat handling.
    ("GRADIENT", CommandId::Gradient),
    // HATCHEDIT edits one selected model-space hatch with a typed option (`ANGLE|SCALE|SOLID|GRADIENT`); the bare name is a named refusal.
    ("HATCHEDIT", CommandId::HatchEdit),
    ("MOVE", CommandId::MoveEntities),
    ("TRIM", CommandId::TrimEntity),
    ("EXTEND", CommandId::ExtendEntity),
    // BREAK starts its interactive capture; the bare selector fabricates no payload.
    ("BREAK", CommandId::Break),
    // DIVIDE/LENGTHEN act on one preselected curve (no capture point).
    ("DIVIDE", CommandId::Divide),
    ("LENGTHEN", CommandId::Lengthen),
    // SCALETEXT acts on the preselected text with a session typed factor.
    ("SCALETEXT", CommandId::ScaleText),
    // TORIENT/TCASE/TXT2MTXT act on the selection; the first two take an argument.
    ("TORIENT", CommandId::Torient),
    ("TCASE", CommandId::TCase),
    ("TXT2MTXT", CommandId::Txt2MText),
    // TEXTTOFRONT reads the current selection and raises the selected text/leader/dimension draw order above every non-eligible model-space row.
    ("TEXTTOFRONT", CommandId::TextToFront),
    // 2026-11-07 2D text batch: `TJUST`/`MTEDIT`/`-MTEXT` are aliases.
    ("JUSTIFYTEXT", CommandId::JustifyText),
    ("TSCALE", CommandId::TextScale),
    ("TEXTALIGN", CommandId::TextAlignEdges),
    ("TCOUNT", CommandId::TextCount),
    ("TCIRCLE", CommandId::TextCircle),
    // TEXTMASK/TEXTUNMASK carry no argument: the selection is the input.
    ("TEXTMASK", CommandId::TextMask),
    ("TEXTUNMASK", CommandId::TextUnmask),
    ("CHAMFER", CommandId::ChamferLines),
    ("FILLET", CommandId::FilletLines),
    // The **Polyline mode** of the two corner commands. AutoCAD reaches it through the `Polyline` sub-option of the object prompt; the fixed-step capture cannot express "pick the first object *or* the Polyline option", so each mode is a selection-based selector of its own with `CommandPayload::None` (the one selected polyline is the whole input). They are **not** aliases of `CHAMFER`/`FILLET`: those keep their two-pick capture, and an alias would silently route a polyline edit into it.
    ("CHAMFER POLYLINE", CommandId::ChamferPolyline),
    ("FILLET POLYLINE", CommandId::FilletPolyline),
    // REVCLOUD (AutoCAD 2026) is the selection-based **Object mode** v1: the one selected closed straight-segment polyline is the whole input, every edge becomes one outward arc bulge. It is a canonical selector of its own, not an alias: there is no interactive rectangular/polygonal draw mode in this build, so the name must not route into a draw capture.
    ("REVCLOUD", CommandId::RevisionCloud),
    // REVERSE / OOPS / OVERKILL are selection-based; BREAKATPOINT is a pick tool.
    ("REVERSE", CommandId::Reverse),
    // PEDIT (AutoCAD 2026) is the **declared v1 subset** CLOSE/OPEN/REVERSE. The option is typed as the command's argument (`PEDIT CLOSE`), because this build has no in-command option prompt; the one selected model-space LWPOLYLINE is the whole input. A bare `PEDIT` normalizes and is refused by the application with `pedit.needs_option` (listing the implemented options), never defaulted to an option.
    ("PEDIT", CommandId::Pedit),
    ("BREAKATPOINT", CommandId::BreakAtPoint),
    ("OOPS", CommandId::Oops),
    ("OVERKILL", CommandId::Overkill),
    ("ARRAYRECT", CommandId::ArrayRectangular),
    ("ARRAYPOLAR", CommandId::ArrayPolar),
    ("ARRAYPATH", CommandId::ArrayPath),
    ("ALIGN", CommandId::AlignEntities),
    ("STRETCH", CommandId::StretchEntities),
    ("ERASE", CommandId::EraseEntities),
    // JOIN merges the **selection** into one entity (collinear LINEs / concentric ARCs in this build); the bare selector is its whole input, so no payload and no IPC. The application refuses a shorter selection by name at apply time.
    ("JOIN", CommandId::Join),
    ("EXPLODE", CommandId::ExplodeEntities),
    ("COPY", CommandId::CopyEntities),
    ("ROTATE", CommandId::RotateEntities),
    ("SCALE", CommandId::ScaleEntities),
    ("MIRROR", CommandId::MirrorEntities),
    ("FLIP", CommandId::Flip),
    ("GUIDE", CommandId::Guide),
    ("MATERIAL", CommandId::Material),
    ("COPYCLIP", CommandId::CopyToClipboard),
    ("CUTCLIP", CommandId::CutToClipboard),
    // `PASTECLIP` is the **insertion-point** paste: it starts the one-point `PasteClip` capture (the clipboard is the input, so a selection is not required) and translates every clipboard entry by `insertion − base`. `PASTEORIG` is the other half of the AutoCAD pair: it takes no point and inserts at the original coordinates, ignoring the base.
    ("PASTECLIP", CommandId::PasteFromClipboard),
    ("PASTEORIG", CommandId::PasteOriginalCoordinates),
    // `PASTEBLOCK` turns the clipboard into a new auto-named block definition and inserts one reference at a picked point. It is **not** an alias of `PASTECLIP`: the paste shape (a block plus one reference) differs, so it starts the one-point `PasteBlock` capture instead.
    ("PASTEBLOCK", CommandId::PasteBlock),
    // `COPYBASE`/`CUTBASE` are the base-point captures (`COPYCLIP`/`CUTCLIP` record no base). Both start the same one-point capture over the current selection: `COPYBASE` only captures (read-only, Viewer-legal), `CUTBASE` captures **and** deletes in one undo step (work-only). The second kind (`CutBase`) exists only because the typed `BeginDraw` request carries the kind and no `CommandId`; the session records the command so the host maps the payload by it, never by guessing.
    ("COPYBASE", CommandId::CopyToClipboardBase),
    ("CUTBASE", CommandId::CutToClipboardBase),
    ("OFFSET", CommandId::OffsetEntity),
    ("SETACTIVELAYER", CommandId::SetActiveLayer),
    // Layer **table** writes (create/rename/delete). Each needs a payload — the new name (create), `{ layer, name }` (rename) or `{ layer }` (delete) — so the bare selector normalizes and is then refused explicitly by the application layer; the panel/IPC path supplies the typed payload. The layer selector inside the payload is a **name**, resolved against the drawing's own table (exact match first, then a unique case-insensitive one).
    ("CREATELAYER", CommandId::CreateLayer),
    ("RENAMELAYER", CommandId::RenameLayer),
    ("DELETELAYER", CommandId::DeleteLayer),
    // The layer **attribute** write (`off`/`frozen`/`locked`/`plottable`/`color`/ `linetype`/`lineweight`/`transparency`) is also payload-requiring: `{ layer, key, value }`. The bare selector normalizes and is refused explicitly by the application layer; the panel/IPC path (`cad_set_layer_property`) supplies the typed payload.
    ("SETLAYERPROPERTY", CommandId::SetLayerProperty),
    ("LAYCUR", CommandId::LayCur),
    ("LAYMCUR", CommandId::LayMCur),
    ("LAYFRZ", CommandId::LayFrz),
    ("LAYTHW", CommandId::LayThw),
    ("LAYLCK", CommandId::LayLck),
    ("LAYULK", CommandId::LayUlk),
    ("SETBYLAYER", CommandId::SetByLayer),
    // The 2026-11-07 layer batch. `LAYMCH`/`LAYMRG`/`LAYDEL` are selection-based (`CommandPayload::None`); the `-` spellings are aliases, not second commands. `LAYERSTATE`, `LTSCALE` and `LAYWALK` take a typed argument; `LAYERPMODE` reports on a bare name and takes ON/OFF as its argument.
    ("LAYMCH", CommandId::LayMCh),
    ("LAYMRG", CommandId::LayMrg),
    ("LAYDEL", CommandId::LayDel),
    ("LAYERSTATE", CommandId::LayerState),
    ("LAYERPMODE", CommandId::LayerPmode),
    ("LTSCALE", CommandId::SetLinetypeScale),
    ("LAYWALK", CommandId::LayWalk),
    // A payload-requiring edit: the selector normalizes, and the application refuses a bare invocation explicitly (the panel/IPC path supplies the `EntityProperty { key, value }` payload).
    ("SETENTITYPROPERTY", CommandId::SetEntityProperty),
    // PARAM is the structural parameter edit (ADR-0043 D9). It needs a `Param(ParamOp)` payload from the properties/IPC path; the bare typed selector normalizes and is then refused explicitly by the application layer (`param.invalid_payload`), never turned into a guessed create.
    ("PARAM", CommandId::Param),
    // -PARAMETERS is the command-line Parameter Manager (read-only list on the bare
    // name, `NEW|SET|RENAME|DELETE` write forms through the same selector). The
    // panel word `PARAMETERS` is chrome-local and is deliberately absent here.
    ("-PARAMETERS", CommandId::ParamList),
    // MATCHPROP is the **selection-based** property painter: the bare selector is the whole input (`CommandPayload::None`), because the current selection's first entity is the source and the rest are destinations. No IPC of its own.
    ("MATCHPROP", CommandId::MatchProp),
    // GRIPSTRETCH is the **payload path of a pointer gesture**: `GripStretch { id, to }` carries the resolved handle id plus the world point the drag resolved to. That payload comes from the host's own pointer routing on the release of an armed grip drag (`cad_host`), never from this table: this layer only maps the selector, and the typed command line carries no handle, so the bare selector normalizes and is then refused explicitly by the application layer — it must never be routed to `BeginDraw` or turned into a fabricated drag.
    ("GRIPSTRETCH", CommandId::GripStretch),
    ("HOVERPREVIEW", CommandId::ToggleHoverPreview),
    // The display grid switch (F7). Grid **snap** is the separate `SNAP` selector below; the two are independent session switches and never alias each other.
    ("GRID", CommandId::ToggleGrid),
    // Grid snap (F9): quantise a captured point to the session `SNAPUNIT` spacing. Independent of object snap (`OSNAP`) and of the display grid (`GRID`); no alias maps onto any of the three.
    ("SNAP", CommandId::ToggleSnapGrid),
    ("OSNAP", CommandId::ToggleSnap),
    // The typed spacing sysvar: `SNAPUNIT <value>`. The bare name carries no value, so the application refuses it explicitly (no fabricated default).
    ("SNAPUNIT", CommandId::SetSnapSpacing),
    // The typed POINT display sysvars write one drawing-header value each; the bare names are refused (no fabricated default, no SETVAR indirection).
    ("PDMODE", CommandId::SetPointDisplayMode),
    ("PDSIZE", CommandId::SetPointDisplaySize),
    // The orthographic drafting constraint (F8). Session/display state only; applied after object snap and grid snap so it still decides the final axis.
    ("ORTHO", CommandId::ToggleOrtho),
    ("LIST", CommandId::List),
    ("STATUS", CommandId::Status),
    ("FS", CommandId::Fs),
    // The 2026-11-07 utility/named-object batch (`-PURGE`/`-RENAME` aliases).
    ("PURGE", CommandId::Purge),
    ("RENAME", CommandId::Rename),
    ("SETVAR", CommandId::SetVar),
    ("TIME", CommandId::Time),
    ("DBLIST", CommandId::DbList),
    ("TREESTAT", CommandId::TreeStat),
    ("MREDO", CommandId::MRedo),
    ("MULTIPLE", CommandId::Multiple),
    // The 2026-11-07 draw/modify batch (`-OVERKILL` aliases the same path).
    ("DONUT", CommandId::Donut),
    ("SOLID", CommandId::Solid),
    ("HELIX", CommandId::Helix),
    ("MLINE", CommandId::Mline),
    ("MLSTYLE", CommandId::MlStyle),
    ("TREX", CommandId::Trex),
    ("EXTRIM", CommandId::Extrim),
    ("MPEDIT", CommandId::Mpedit),
    ("DRAWORDER", CommandId::DrawOrder),
    // The 2026-11-07 view batch: session view state only (Viewer-legal).
    ("REDRAW", CommandId::Redraw),
    ("REDRAWALL", CommandId::RedrawAll),
    ("REGEN", CommandId::Regen),
    ("REGENALL", CommandId::RegenAll),
    ("VIEW", CommandId::View),
    ("VIEWGO", CommandId::ViewGo),
    ("VIEWBACK", CommandId::ViewBack),
    ("VIEWFORWARD", CommandId::ViewForward),
    ("VPOINT", CommandId::VPoint),
    // The 2026-11-07 extras batch. `REGEN3`, `-PAN` and `-LINETYPE` are aliases below (same CommandId/path), never a second implementation.
    ("SKETCH", CommandId::Sketch),
    ("TRACE", CommandId::Trace),
    ("MOCORO", CommandId::Mocoro),
    ("MSTRETCH", CommandId::MStretch),
    ("VIEWRES", CommandId::ViewRes),
    ("VSCURRENT", CommandId::VisualStyle),
    // IBL is the session PBR environment-lighting switch. The bare selector
    // toggles; `IBL ON|OFF` (and `1`/`0`) sets it explicitly. Session state only:
    // no database write, revision, history entry or undo step.
    ("IBL", CommandId::Ibl),
    // WIPEOUTFRAME is the system-variable spelling of the `WIPEOUT Frames` option:
    // the same session token (`WipeoutFrames`), one setter. `0` hides the frames,
    // `1` displays and plots them, `2` displays without plotting; any other value
    // is the named `wipeoutframe.out_of_range` refusal. The bare selector reports
    // the current value. Set exactly like the panel does (session state, no write).
    ("WIPEOUTFRAME", CommandId::WipeoutFrame),
    // CVPORT is the system variable that names the current viewport of the active
    // paper layout. The bare selector reports it; `CVPORT <n>` sets it (`n` is a
    // one-based viewport position in `1..=<viewport count>`, refused by name
    // outside that range and never clamped). Session state only: no database
    // write, revision, history entry or undo step. `LAYVPI`, `VPSCALE` and
    // `VPCLIP` target the viewport it names.
    ("CVPORT", CommandId::Cvport),
    ("LINETYPE", CommandId::Linetype),
    // The 2026-11-07 layout batch; every write form is a named refusal.
    ("LAYOUT", CommandId::Layout),
    ("LAYOUTMERGE", CommandId::LayoutMerge),
    ("LAYOUTWIZARD", CommandId::LayoutWizard),
    ("VPORTS", CommandId::Vports),
    ("VPMAX", CommandId::VpMax),
    ("VPMIN", CommandId::VpMin),
    ("VPCLIP", CommandId::VpClip),
    ("VPSCALE", CommandId::VpScale),
    ("LAYVPI", CommandId::LayVpi),
    // The sustained extended-command batch: payload-free session toggles and
    // read-only reports. All ten ride the single `CommandId::Extended` wrapper.
    ("QTEXT", CommandId::Extended(ExtendedCommandId::QText)),
    ("FILL", CommandId::Extended(ExtendedCommandId::Fill)),
    ("TFRAMES", CommandId::Extended(ExtendedCommandId::TFrames)),
    ("EDGES", CommandId::Extended(ExtendedCommandId::Edges)),
    ("EDGECOLOR", CommandId::Extended(ExtendedCommandId::EdgeColor)),
    ("REGENAUTO", CommandId::Extended(ExtendedCommandId::RegenAuto)),
    ("ISODRAFT", CommandId::Extended(ExtendedCommandId::IsoDraft)),
    ("BCOUNT", CommandId::Extended(ExtendedCommandId::BlockCount)),
    ("COUNT", CommandId::Extended(ExtendedCommandId::CountObjects)),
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
    ("HIGHLIGHTNEW", CommandId::Extended(ExtendedCommandId::HighlightNew)),
    ("TRAYSETTINGS", CommandId::Extended(ExtendedCommandId::TraySettings)),
    ("TEXTSCR", CommandId::Extended(ExtendedCommandId::TextScreen)),
    ("GRAPHSCR", CommandId::Extended(ExtendedCommandId::GraphScreen)),
    ("FINDINCLUDE", CommandId::Extended(ExtendedCommandId::FindInclude)),
    ("FINDMATCH", CommandId::Extended(ExtendedCommandId::FindMatch)),
    (
        "REVCLOUDPROPERTIES",
        CommandId::Extended(ExtendedCommandId::RevCloudProperties),
    ),
    ("SYSVARMONITOR", CommandId::Extended(ExtendedCommandId::SysVarMonitor)),
    ("SYSVDLG", CommandId::Extended(ExtendedCommandId::SysVarDialog)),
    (
        "VTOPTIONS",
        CommandId::Extended(ExtendedCommandId::ViewTransitionOptions),
    ),
    ("ALIASEDIT", CommandId::Extended(ExtendedCommandId::AliasEdit)),
    ("WHOHAS", CommandId::Extended(ExtendedCommandId::WhoHas)),
    ("ACADINFO", CommandId::Extended(ExtendedCommandId::AcadInfo)),
    ("PTYPE", CommandId::Extended(ExtendedCommandId::PointType)),
    ("SCALELISTEDIT", CommandId::Extended(ExtendedCommandId::ScaleListEdit)),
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
    ("SIGVALIDATE", CommandId::Extended(ExtendedCommandId::SigValidate)),
    ("BASE", CommandId::Extended(ExtendedCommandId::BasePoint)),
    ("LIMITS", CommandId::Extended(ExtendedCommandId::DrawingLimits)),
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
    ("MLEADERSTYLE", CommandId::Extended(ExtendedCommandId::MLeaderStyleList)),
    ("BLOCK?", CommandId::Extended(ExtendedCommandId::BlockList)),
    ("DIMREASSOC", CommandId::Extended(ExtendedCommandId::DimReassoc)),
    ("DIMREASSOCIATE", CommandId::Extended(ExtendedCommandId::DimReassociate)),
    ("DIMJOGGED", CommandId::Extended(ExtendedCommandId::DimJogged)),
    ("DIMINSPECT", CommandId::Extended(ExtendedCommandId::DimInspect)),
    ("-DIMINSPECT", CommandId::Extended(ExtendedCommandId::DashDimInspect)),
    ("ANNORESET", CommandId::Extended(ExtendedCommandId::AnnoReset)),
    ("ANNOUPDATE", CommandId::Extended(ExtendedCommandId::AnnoUpdate)),
    ("OBJECTSCALE", CommandId::Extended(ExtendedCommandId::ObjectScale)),
    ("-OBJECTSCALE", CommandId::Extended(ExtendedCommandId::DashObjectScale)),
    ("QLATTACH", CommandId::Extended(ExtendedCommandId::QlAttach)),
    ("QLATTACHSET", CommandId::Extended(ExtendedCommandId::QlAttachSet)),
    ("QLDETACHSET", CommandId::Extended(ExtendedCommandId::QlDetachSet)),
    ("ARRAYCLOSE", CommandId::Extended(ExtendedCommandId::ArrayClose)),
    ("ARRAYEDIT", CommandId::Extended(ExtendedCommandId::ArrayEdit)),
    ("BEDIT", CommandId::Extended(ExtendedCommandId::BlockEditor)),
    ("-BEDIT", CommandId::Extended(ExtendedCommandId::DashBlockEditor)),
    ("BCLOSE", CommandId::Extended(ExtendedCommandId::BlockEditorClose)),
    ("BCYCLEORDER", CommandId::Extended(ExtendedCommandId::BCycleOrder)),
    ("BGRIPSET", CommandId::Extended(ExtendedCommandId::BGripSet)),
    ("BESETTINGS", CommandId::Extended(ExtendedCommandId::BEditorSettings)),
    ("BTESTBLOCK", CommandId::Extended(ExtendedCommandId::BTestBlock)),
    ("LAYERPALETTE", CommandId::Extended(ExtendedCommandId::LayerPalette)),
    ("CONSTRAINTBAR", CommandId::Extended(ExtendedCommandId::ConstraintBar)),
    ("CONSTRAINTSETTINGS", CommandId::Extended(ExtendedCommandId::ConstraintSettings)),
    // Wave 4 (2026-11-09): the first extended batch with real entity writes.
    // Twelve selection-based 2D edits (CENTERMARK, CENTERLINE, NCOPY,
    // COPYTOLAYER, -COPYTOLAYER, CDORDER, FLATTEN, XPLODE, BTRIM, BEXTEND,
    // CHANGE, CHPROP) are Work-only and reuse the existing planners; the last
    // eighteen are stable named refusals and stay Viewer-legal.
    ("CENTERMARK", CommandId::Extended(ExtendedCommandId::CenterMark)),
    ("CENTERLINE", CommandId::Extended(ExtendedCommandId::CenterLine)),
    ("NCOPY", CommandId::Extended(ExtendedCommandId::NCopy)),
    ("COPYTOLAYER", CommandId::Extended(ExtendedCommandId::CopyToLayer)),
    ("-COPYTOLAYER", CommandId::Extended(ExtendedCommandId::DashCopyToLayer)),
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
    ("BLOCKREPLACE", CommandId::Extended(ExtendedCommandId::BlockReplace)),
    ("BREPLACE", CommandId::Extended(ExtendedCommandId::BReplace)),
    ("-BREPLACE", CommandId::Extended(ExtendedCommandId::DashBReplace)),
    ("SPLINEDIT", CommandId::Extended(ExtendedCommandId::SplineEdit)),
    ("MLEDIT", CommandId::Extended(ExtendedCommandId::MlEdit)),
    ("-MLEDIT", CommandId::Extended(ExtendedCommandId::DashMlEdit)),
    ("BURST", CommandId::Extended(ExtendedCommandId::Burst)),
    ("CLIP", CommandId::Extended(ExtendedCommandId::Clip)),
    ("CLIPIT", CommandId::Extended(ExtendedCommandId::ClipIt)),
    ("REGION", CommandId::Extended(ExtendedCommandId::Region)),
    ("ADDSELECTED", CommandId::Extended(ExtendedCommandId::AddSelected)),
    ("WBLOCK", CommandId::Extended(ExtendedCommandId::WBlock)),
    ("-WBLOCK", CommandId::Extended(ExtendedCommandId::DashWBlock)),
    ("BSAVE", CommandId::Extended(ExtendedCommandId::BSave)),
    ("BSAVEAS", CommandId::Extended(ExtendedCommandId::BSaveAs)),
    ("CHSPACE", CommandId::Extended(ExtendedCommandId::ChSpace)),
    // Wave 5 (2026-11-09): attribute and external-reference surfaces. ATTDISP is
    // a session token; BATTMAN/BATTORDER/XREF/-XREF/EXTERNALREFERENCES(/CLOSE)
    // are read-only reports; the rest are stable named refusals. All Viewer-legal.
    ("ATTDISP", CommandId::Extended(ExtendedCommandId::AttDisp)),
    ("BATTMAN", CommandId::Extended(ExtendedCommandId::BattMan)),
    ("BATTORDER", CommandId::Extended(ExtendedCommandId::BattOrder)),
    ("XREF", CommandId::Extended(ExtendedCommandId::XRef)),
    ("-XREF", CommandId::Extended(ExtendedCommandId::DashXRef)),
    ("EXTERNALREFERENCES", CommandId::Extended(ExtendedCommandId::ExternalReferences)),
    ("EXTERNALREFERENCESCLOSE", CommandId::Extended(ExtendedCommandId::ExternalReferencesClose)),
    ("ATTDEF", CommandId::Extended(ExtendedCommandId::AttDef)),
    ("-ATTDEF", CommandId::Extended(ExtendedCommandId::DashAttDef)),
    ("ATTEDIT", CommandId::Extended(ExtendedCommandId::AttEdit)),
    ("-ATTEDIT", CommandId::Extended(ExtendedCommandId::DashAttEdit)),
    ("ATTIPEDIT", CommandId::Extended(ExtendedCommandId::AttIpEdit)),
    ("ATTIN", CommandId::Extended(ExtendedCommandId::AttIn)),
    ("ATTOUT", CommandId::Extended(ExtendedCommandId::AttOut)),
    ("ATTEXT", CommandId::Extended(ExtendedCommandId::AttExt)),
    ("-ATTEXT", CommandId::Extended(ExtendedCommandId::DashAttExt)),
    ("EATTEDIT", CommandId::Extended(ExtendedCommandId::EAttEdit)),
    ("EATTEXT", CommandId::Extended(ExtendedCommandId::EAttExt)),
    ("-EATTEXT", CommandId::Extended(ExtendedCommandId::DashEAttExt)),
    ("ATTREDEF", CommandId::Extended(ExtendedCommandId::AttRedef)),
    ("ATTSYNC", CommandId::Extended(ExtendedCommandId::AttSync)),
    ("GATTE", CommandId::Extended(ExtendedCommandId::Gatte)),
    ("XDATA", CommandId::Extended(ExtendedCommandId::XData)),
    ("XBIND", CommandId::Extended(ExtendedCommandId::XBind)),
    ("-XBIND", CommandId::Extended(ExtendedCommandId::DashXBind)),
    ("XATTACH", CommandId::Extended(ExtendedCommandId::XAttach)),
    ("ATTACH", CommandId::Extended(ExtendedCommandId::Attach)),
    ("-ATTACH", CommandId::Extended(ExtendedCommandId::DashAttach)),
    ("XOPEN", CommandId::Extended(ExtendedCommandId::XOpen)),
    ("CLASSICXREF", CommandId::Extended(ExtendedCommandId::ClassicXRef)),
    // Wave 6 (2026-11-09): file / plot / export surfaces. DWGLOG/LOGFILEON/
    // LOGFILEOFF are one session token (no log file is written); DWGPROPS is a
    // read-only document report; DWFFORMAT/EXPORTPDF are read-only capability
    // reports; the rest are stable named refusals. All Viewer-legal.
    ("DWGLOG", CommandId::Extended(ExtendedCommandId::DwgLog)),
    ("LOGFILEON", CommandId::Extended(ExtendedCommandId::LogFileOn)),
    ("LOGFILEOFF", CommandId::Extended(ExtendedCommandId::LogFileOff)),
    ("DWGPROPS", CommandId::Extended(ExtendedCommandId::DwgProps)),
    ("DWFFORMAT", CommandId::Extended(ExtendedCommandId::DwfFormat)),
    ("EXPORTPDF", CommandId::Extended(ExtendedCommandId::ExportPdf)),
    ("SAVEALL", CommandId::Extended(ExtendedCommandId::SaveAll)),
    ("QNEW", CommandId::Extended(ExtendedCommandId::QNew)),
    ("REVERT", CommandId::Extended(ExtendedCommandId::Revert)),
    ("CLOSEALL", CommandId::Extended(ExtendedCommandId::CloseAll)),
    ("CLOSEALLOTHER", CommandId::Extended(ExtendedCommandId::CloseAllOther)),
    ("QQUIT", CommandId::Extended(ExtendedCommandId::QQuit)),
    ("QUIT", CommandId::Extended(ExtendedCommandId::Quit)),
    ("PROPULATE", CommandId::Extended(ExtendedCommandId::Propulate)),
    ("PLOTTERMANAGER", CommandId::Extended(ExtendedCommandId::PlotterManager)),
    ("STYLESMANAGER", CommandId::Extended(ExtendedCommandId::StylesManager)),
    ("EXPORTSETTINGS", CommandId::Extended(ExtendedCommandId::ExportSettings)),
    ("PREVIEW", CommandId::Extended(ExtendedCommandId::Preview)),
    ("EXPORTLAYOUT", CommandId::Extended(ExtendedCommandId::ExportLayout)),
    ("PLOTSTAMP", CommandId::Extended(ExtendedCommandId::PlotStamp)),
    ("-PLOTSTAMP", CommandId::Extended(ExtendedCommandId::DashPlotStamp)),
    ("-PLOT", CommandId::Extended(ExtendedCommandId::DashPlot)),
    ("-EXPORT", CommandId::Extended(ExtendedCommandId::DashExport)),
    ("ETRANSMIT", CommandId::Extended(ExtendedCommandId::ETransmit)),
    ("-ETRANSMIT", CommandId::Extended(ExtendedCommandId::DashETransmit)),
    ("ARCHIVE", CommandId::Extended(ExtendedCommandId::Archive)),
    ("-ARCHIVE", CommandId::Extended(ExtendedCommandId::DashArchive)),
    ("PUBLISH", CommandId::Extended(ExtendedCommandId::Publish)),
    ("-PUBLISH", CommandId::Extended(ExtendedCommandId::DashPublish)),
    ("AUTOPUBLISH", CommandId::Extended(ExtendedCommandId::AutoPublish)),
    // Wave 7 (2026-11-09): dynamic-block and constraint surfaces. BVSTATE and
    // -BVSTATE are read-only reports of each selected INSERT's active
    // dynamic-block visibility state; the rest are stable named refusals. All
    // Viewer-legal.
    ("BVSTATE", CommandId::Extended(ExtendedCommandId::BvState)),
    ("-BVSTATE", CommandId::Extended(ExtendedCommandId::DashBvState)),
    ("BACTION", CommandId::Extended(ExtendedCommandId::BAction)),
    ("BACTIONBAR", CommandId::Extended(ExtendedCommandId::BActionBar)),
    ("BACTIONSET", CommandId::Extended(ExtendedCommandId::BActionSet)),
    ("BACTIONTOOL", CommandId::Extended(ExtendedCommandId::BActionTool)),
    ("BASSOCIATE", CommandId::Extended(ExtendedCommandId::BAssociate)),
    ("BAUTHORPALETTE", CommandId::Extended(ExtendedCommandId::BAuthorPalette)),
    (
        "BAUTHORPALETTECLOSE",
        CommandId::Extended(ExtendedCommandId::BAuthorPaletteClose),
    ),
    ("BCONSTRUCTION", CommandId::Extended(ExtendedCommandId::BConstruction)),
    ("BCPARAMETER", CommandId::Extended(ExtendedCommandId::BCParameter)),
    ("-BCPARAMETER", CommandId::Extended(ExtendedCommandId::DashBCParameter)),
    ("BPARAMETER", CommandId::Extended(ExtendedCommandId::BParameter)),
    ("BLOOKUPTABLE", CommandId::Extended(ExtendedCommandId::BLookupTable)),
    ("BTABLE", CommandId::Extended(ExtendedCommandId::BTable)),
    ("BVHIDE", CommandId::Extended(ExtendedCommandId::BvHide)),
    ("BVSHOW", CommandId::Extended(ExtendedCommandId::BvShow)),
    ("RESETBLOCK", CommandId::Extended(ExtendedCommandId::ResetBlock)),
    ("AUTOCONSTRAIN", CommandId::Extended(ExtendedCommandId::AutoConstrain)),
    ("DELCONSTRAINT", CommandId::Extended(ExtendedCommandId::DelConstraint)),
    ("DIMCONSTRAINT", CommandId::Extended(ExtendedCommandId::DimConstraint)),
    ("GEOMCONSTRAINT", CommandId::Extended(ExtendedCommandId::GeomConstraint)),
    ("DCALIGNED", CommandId::Extended(ExtendedCommandId::DcAligned)),
    ("DCANGULAR", CommandId::Extended(ExtendedCommandId::DcAngular)),
    ("DCCONVERT", CommandId::Extended(ExtendedCommandId::DcConvert)),
    ("DCDIAMETER", CommandId::Extended(ExtendedCommandId::DcDiameter)),
    ("DCDISPLAY", CommandId::Extended(ExtendedCommandId::DcDisplay)),
    ("DCFORM", CommandId::Extended(ExtendedCommandId::DcForm)),
    ("DCHORIZONTAL", CommandId::Extended(ExtendedCommandId::DcHorizontal)),
    ("DCLINEAR", CommandId::Extended(ExtendedCommandId::DcLinear)),
    // Wave 8 (2026-11-09): session tokens and stable named refusals. `ELEV` is
    // the session elevation new objects are created at (report + `ELEV <height>`),
    // `FSMODE ON|OFF` is the `FS` chain mode (report + setter) and UCSICON flips a
    // session flag; the rest refuse the absent UCS/tablet/menu models and
    // host-owned chrome. All Viewer-legal — none writes the drawing.
    ("ELEV", CommandId::Extended(ExtendedCommandId::Elev)),
    ("FSMODE", CommandId::Extended(ExtendedCommandId::FsMode)),
    ("UCSICON", CommandId::Extended(ExtendedCommandId::UcsIcon)),
    ("UCS", CommandId::Extended(ExtendedCommandId::Ucs)),
    ("UCSMAN", CommandId::Extended(ExtendedCommandId::UcsMan)),
    ("TABLET", CommandId::Extended(ExtendedCommandId::Tablet)),
    ("TASKBAR", CommandId::Extended(ExtendedCommandId::TaskBar)),
    ("REINIT", CommandId::Extended(ExtendedCommandId::Reinit)),
    ("SYSWINDOWS", CommandId::Extended(ExtendedCommandId::SysWindows)),
    ("MENU", CommandId::Extended(ExtendedCommandId::Menu)),
    ("RIBBON", CommandId::Extended(ExtendedCommandId::Ribbon)),
    // Wave 9 (2026-11-09): 2D draw/modify routes, real edits and named
    // refusals. All are `CommandId::Extended`.
    ("ARRAY", CommandId::Extended(ExtendedCommandId::Array)),
    ("-ARRAY", CommandId::Extended(ExtendedCommandId::DashArray)),
    ("ARRAYCLASSIC", CommandId::Extended(ExtendedCommandId::ArrayClassic)),
    ("ARCTEXT", CommandId::Extended(ExtendedCommandId::ArcText)),
    ("BLEND", CommandId::Extended(ExtendedCommandId::Blend)),
    ("BREAKLINE", CommandId::Extended(ExtendedCommandId::BreakLine)),
    ("MLEADERALIGN", CommandId::Extended(ExtendedCommandId::MLeaderAlign)),
    ("MLEADEREDIT", CommandId::Extended(ExtendedCommandId::MLeaderEdit)),
    ("MLEADERCOLLECT", CommandId::Extended(ExtendedCommandId::MLeaderCollect)),
    ("TOLERANCE", CommandId::Extended(ExtendedCommandId::Tolerance)),
    ("DIM", CommandId::Extended(ExtendedCommandId::DimRouter)),
    ("DIMARC", CommandId::Extended(ExtendedCommandId::DimArc)),
    ("CAL", CommandId::Extended(ExtendedCommandId::Calc)),
    ("-BLOCK", CommandId::Extended(ExtendedCommandId::DashBlock)),
    ("-BOUNDARY", CommandId::Extended(ExtendedCommandId::DashBoundary)),
    ("-INSERT", CommandId::Extended(ExtendedCommandId::DashInsert)),
    ("-HATCH", CommandId::Extended(ExtendedCommandId::DashHatch)),
    ("-HATCHEDIT", CommandId::Extended(ExtendedCommandId::DashHatchEdit)),
    ("EXOFFSET", CommandId::Extended(ExtendedCommandId::ExOffset)),
    ("DIMEX", CommandId::Extended(ExtendedCommandId::DimExport)),
    ("DIMIM", CommandId::Extended(ExtendedCommandId::DimImport)),
    ("SPACETRANS", CommandId::Extended(ExtendedCommandId::SpaceTrans)),
    ("TXTEXP", CommandId::Extended(ExtendedCommandId::TextExplode)),
    ("UPDATEFIELD", CommandId::Extended(ExtendedCommandId::UpdateField)),
    ("UNITS", CommandId::Extended(ExtendedCommandId::Units)),
    // Wave 10 (2026-11-09): layer/view/session reports and named refusals.
    ("-UNITS", CommandId::Extended(ExtendedCommandId::DashUnits)),
    ("-LAYER", CommandId::Extended(ExtendedCommandId::DashLayer)),
    ("LAYERSTATESAVE", CommandId::Extended(ExtendedCommandId::LayerStateSave)),
    ("NEWVIEW", CommandId::Extended(ExtendedCommandId::NewView)),
    ("-SCALELISTEDIT", CommandId::Extended(ExtendedCommandId::DashScaleListEdit)),
    ("LWEIGHT", CommandId::Extended(ExtendedCommandId::LineWeight)),
    ("-LWEIGHT", CommandId::Extended(ExtendedCommandId::DashLineWeight)),
    ("COLOR", CommandId::Extended(ExtendedCommandId::Color)),
    ("-COLOR", CommandId::Extended(ExtendedCommandId::DashColor)),
    ("HELP", CommandId::Extended(ExtendedCommandId::Help)),
    ("CLASSICINSERT", CommandId::Extended(ExtendedCommandId::ClassicInsert)),
    ("CLASSICGROUP", CommandId::Extended(ExtendedCommandId::ClassicGroup)),
    ("FILETAB", CommandId::Extended(ExtendedCommandId::FileTab)),
    ("FILETABCLOSE", CommandId::Extended(ExtendedCommandId::FileTabClose)),
    ("HIDEPALETTES", CommandId::Extended(ExtendedCommandId::HidePalettes)),
    ("SHOWPALETTES", CommandId::Extended(ExtendedCommandId::ShowPalettes)),
    ("RIBBONCLOSE", CommandId::Extended(ExtendedCommandId::RibbonClose)),
    ("GOTOSTART", CommandId::Extended(ExtendedCommandId::GoToStart)),
    ("COPYHIST", CommandId::Extended(ExtendedCommandId::CopyHist)),
    ("TRANSPARENCY", CommandId::Extended(ExtendedCommandId::Transparency)),
    // Wave 11 (2026-11-09): 3D commands are lower priority; every name is a
    // stable named refusal.
    ("3DALIGN", CommandId::Extended(ExtendedCommandId::ThreeDAlign)),
    ("3DARRAY", CommandId::Extended(ExtendedCommandId::ThreeDArray)),
    ("3DCLIP", CommandId::Extended(ExtendedCommandId::ThreeDClip)),
    ("3DCORBIT", CommandId::Extended(ExtendedCommandId::ThreeDCorbit)),
    ("3DDISTANCE", CommandId::Extended(ExtendedCommandId::ThreeDDistance)),
    ("3DDWF", CommandId::Extended(ExtendedCommandId::ThreeDDwf)),
    ("3DEDITBAR", CommandId::Extended(ExtendedCommandId::ThreeDEditBar)),
    ("3DFACE", CommandId::Extended(ExtendedCommandId::ThreeDFace)),
    ("3DFLY", CommandId::Extended(ExtendedCommandId::ThreeDFly)),
    ("3DFORBIT", CommandId::Extended(ExtendedCommandId::ThreeDForbit)),
    ("3DMESH", CommandId::Extended(ExtendedCommandId::ThreeDMesh)),
    ("3DMOVE", CommandId::Extended(ExtendedCommandId::ThreeDMove)),
    ("3DORBIT", CommandId::Extended(ExtendedCommandId::ThreeDOrbit)),
    ("3DORBITCTR", CommandId::Extended(ExtendedCommandId::ThreeDOrbitCtr)),
    ("-3DOSNAP", CommandId::Extended(ExtendedCommandId::Dash3DOsnap)),
    ("3DOSNAP", CommandId::Extended(ExtendedCommandId::ThreeDObjectSnap)),
    ("3DPAN", CommandId::Extended(ExtendedCommandId::ThreeDPan)),
    ("3DPOLY", CommandId::Extended(ExtendedCommandId::ThreeDPoly)),
    ("3DPRINT", CommandId::Extended(ExtendedCommandId::ThreeDPrint)),
    ("3DPRINTSERVICE", CommandId::Extended(ExtendedCommandId::ThreeDPrintService)),
    ("3DROTATE", CommandId::Extended(ExtendedCommandId::ThreeDRotate)),
    ("3DSCALE", CommandId::Extended(ExtendedCommandId::ThreeDScale)),
    ("3DSWIVEL", CommandId::Extended(ExtendedCommandId::ThreeDSwivel)),
    ("3DWALK", CommandId::Extended(ExtendedCommandId::ThreeDWalk)),
    ("3DZOOM", CommandId::Extended(ExtendedCommandId::ThreeDZoom)),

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
    ("IGESIMPORT", CommandId::Extended(ExtendedCommandId::IgesImport)),
    ("IGESEXPORT", CommandId::Extended(ExtendedCommandId::IgesExport)),
    ("STLOUT", CommandId::Extended(ExtendedCommandId::StlOut)),
    ("IMPORT", CommandId::Extended(ExtendedCommandId::ImportFile)),
    ("EXPORTTOAUTOCAD", CommandId::Extended(ExtendedCommandId::ExportToAutoCad)),
    ("DWGCONVERT", CommandId::Extended(ExtendedCommandId::DwgConvert)),
    ("PLT2DWG", CommandId::Extended(ExtendedCommandId::Plt2Dwg)),
    ("DXBIN", CommandId::Extended(ExtendedCommandId::DxbIn)),
    ("APPLOAD", CommandId::Extended(ExtendedCommandId::AppLoad)),
    ("ARX", CommandId::Extended(ExtendedCommandId::Arx)),
    ("NETLOAD", CommandId::Extended(ExtendedCommandId::NetLoad)),
    ("VBAIDE", CommandId::Extended(ExtendedCommandId::VbaIde)),
    ("VBALOAD", CommandId::Extended(ExtendedCommandId::VbaLoad)),
    ("VBARUN", CommandId::Extended(ExtendedCommandId::VbaRun)),
    ("VBAUNLOAD", CommandId::Extended(ExtendedCommandId::VbaUnload)),
    ("SCRIPT", CommandId::Extended(ExtendedCommandId::Script)),

    // Wave 13 (2026-11-09): 2D/annotation/table/page-setup surfaces.
    ("PAGESETUP", CommandId::Extended(ExtendedCommandId::PageSetup)), ("-PAGESETUP", CommandId::Extended(ExtendedCommandId::DashPageSetup)),
    ("PSETUPIN", CommandId::Extended(ExtendedCommandId::PageSetupIn)), ("-PSETUPIN", CommandId::Extended(ExtendedCommandId::DashPageSetupIn)),
    ("PLOTSTYLE", CommandId::Extended(ExtendedCommandId::PlotStyleList)), ("-PLOTSTYLE", CommandId::Extended(ExtendedCommandId::DashPlotStyleList)),
    ("CONVERTPSTYLES", CommandId::Extended(ExtendedCommandId::ConvertPlotStyles)), ("CONVERTCTB", CommandId::Extended(ExtendedCommandId::ConvertCtb)),
    ("CONVERTPOLY", CommandId::Extended(ExtendedCommandId::ConvertPoly)), ("CONVERT", CommandId::Extended(ExtendedCommandId::ConvertGeneric)),
    ("TABLE", CommandId::Extended(ExtendedCommandId::TableCreate)), ("-TABLE", CommandId::Extended(ExtendedCommandId::DashTable)),
    ("TABLEDIT", CommandId::Extended(ExtendedCommandId::TableEdit)), ("TABLEEXPORT", CommandId::Extended(ExtendedCommandId::TableExport)),
    // ADR-0056: the action recorder's seven real command-line names (the
    // session owns their state/file/playback; the application entries refuse
    // only the text-less IPC forms).
    ("ACTRECORD", CommandId::Extended(ExtendedCommandId::ActRecord)),
    ("ACTSTOP", CommandId::Extended(ExtendedCommandId::ActStop)),
    ("-ACTSTOP", CommandId::Extended(ExtendedCommandId::DashActStop)),
    ("ACTUSERINPUT", CommandId::Extended(ExtendedCommandId::ActUserInput)),
    ("ACTUSERMESSAGE", CommandId::Extended(ExtendedCommandId::ActUserMessage)),
    ("-ACTUSERMESSAGE", CommandId::Extended(ExtendedCommandId::DashActUserMessage)),
    ("ACTMANAGER", CommandId::Extended(ExtendedCommandId::ActManager)),
    ("TABLESTYLE", CommandId::Extended(ExtendedCommandId::TableStyleList)), ("TINSERT", CommandId::Extended(ExtendedCommandId::TableInsert)),
    ("MATCHCELL", CommandId::Extended(ExtendedCommandId::MatchCell)), ("FIELD", CommandId::Extended(ExtendedCommandId::Field)),
    ("RTEXT", CommandId::Extended(ExtendedCommandId::RText)), ("RTEDIT", CommandId::Extended(ExtendedCommandId::RTextEdit)),
    ("SPELL", CommandId::Extended(ExtendedCommandId::Spell)), ("SUPERHATCH", CommandId::Extended(ExtendedCommandId::SuperHatch)),
    ("ALIGNSPACE", CommandId::Extended(ExtendedCommandId::AlignSpace)), ("VPSYNC", CommandId::Extended(ExtendedCommandId::VpSync)),
    ("LAYTRANS", CommandId::Extended(ExtendedCommandId::LayTrans)),

    // Wave 14 (2026-11-09): the seven primitive families create an exact body
    // (ADR-0036 phase C1); the rest are stable named refusals.
    ("BOX", CommandId::Extended(ExtendedCommandId::Box)), ("CONE", CommandId::Extended(ExtendedCommandId::Cone)),
    ("CYLINDER", CommandId::Extended(ExtendedCommandId::Cylinder)), ("SPHERE", CommandId::Extended(ExtendedCommandId::Sphere)),
    ("TORUS", CommandId::Extended(ExtendedCommandId::Torus)), ("WEDGE", CommandId::Extended(ExtendedCommandId::Wedge)),
    ("PYRAMID", CommandId::Extended(ExtendedCommandId::Pyramid)), ("POLYSOLID", CommandId::Extended(ExtendedCommandId::PolySolid)),
    ("EXTRUDE", CommandId::Extended(ExtendedCommandId::Extrude)), ("FOLLOWME", CommandId::Extended(ExtendedCommandId::FollowMe)), ("RECTANGROTATED", CommandId::Extended(ExtendedCommandId::RectangRotated)), ("PIE", CommandId::Extended(ExtendedCommandId::Pie)), ("PAINT", CommandId::Extended(ExtendedCommandId::Paint)), ("MATERIALS", CommandId::Extended(ExtendedCommandId::Materials)), ("SCENE", CommandId::Scene), ("SOFTENEDGES", CommandId::SoftenEdges), ("SHADOWS", CommandId::Shadows), ("FOG", CommandId::Fog), ("SECTIONPLANE", CommandId::SectionPlane), ("TEXT3D", CommandId::Text3d), ("OUTERSHELL", CommandId::OuterShell), ("TRIMSOLID", CommandId::TrimSolid), ("SPLITSOLID", CommandId::SplitSolid), ("CAMERA", CommandId::PositionCamera), ("WALK", CommandId::Walk), ("LOOKAROUND", CommandId::LookAround), ("MATCHPHOTO", CommandId::MatchPhoto), ("OVERLAYS", CommandId::Overlays), ("REVOLVE", CommandId::Extended(ExtendedCommandId::Revolve)),
    ("SWEEP", CommandId::Extended(ExtendedCommandId::Sweep)), ("LOFT", CommandId::Extended(ExtendedCommandId::Loft)),
    ("INTERSECT", CommandId::Extended(ExtendedCommandId::Intersect)), ("UNION", CommandId::Extended(ExtendedCommandId::Union)),
    ("SUBTRACT", CommandId::Extended(ExtendedCommandId::Subtract)), ("SLICE", CommandId::Extended(ExtendedCommandId::Slice)),
    ("THICKEN", CommandId::Extended(ExtendedCommandId::Thicken)), ("PRESSPULL", CommandId::Extended(ExtendedCommandId::PressPull)),
    ("IMPRINT", CommandId::Extended(ExtendedCommandId::Imprint)), ("OFFSETEDGE", CommandId::Extended(ExtendedCommandId::OffsetEdge)),
    ("CHAMFEREDGE", CommandId::Extended(ExtendedCommandId::ChamferEdge)), ("SHELLBOX", CommandId::Extended(ExtendedCommandId::Shell)), ("EXTRUDECUT", CommandId::Extended(ExtendedCommandId::ExtrudeCut)), ("FILLETEDGE", CommandId::Extended(ExtendedCommandId::FilletEdge)),
    ("EDGE", CommandId::Extended(ExtendedCommandId::Edge)), ("XEDGES", CommandId::Extended(ExtendedCommandId::Xedges)),
    ("MIRROR3D", CommandId::Extended(ExtendedCommandId::Mirror3D)),
    ("ROTATE3D", CommandId::Extended(ExtendedCommandId::Rotate3D)),

    // Wave 15 (2026-11-09): stable named refusals.
    ("SURFBLEND", CommandId::Extended(ExtendedCommandId::SurfBlend)), ("SURFEXTEND", CommandId::Extended(ExtendedCommandId::SurfExtend)),
    ("SURFEXTRACTCURVE", CommandId::Extended(ExtendedCommandId::SurfExtractCurve)), ("SURFFILLET", CommandId::Extended(ExtendedCommandId::SurfFillet)),
    ("SURFNETWORK", CommandId::Extended(ExtendedCommandId::SurfNetwork)), ("SURFOFFSET", CommandId::Extended(ExtendedCommandId::SurfOffset)),
    ("SURFPATCH", CommandId::Extended(ExtendedCommandId::SurfPatch)), ("SURFSCULPT", CommandId::Extended(ExtendedCommandId::SurfSculpt)),
    ("SURFTRIM", CommandId::Extended(ExtendedCommandId::SurfTrim)), ("SURFUNTRIM", CommandId::Extended(ExtendedCommandId::SurfUntrim)),
    ("MESH", CommandId::Extended(ExtendedCommandId::MeshCreate)), ("MESHCAP", CommandId::Extended(ExtendedCommandId::MeshCap)),
    ("MESHCOLLAPSE", CommandId::Extended(ExtendedCommandId::MeshCollapse)), ("MESHCREASE", CommandId::Extended(ExtendedCommandId::MeshCrease)),
    ("MESHEXTRUDE", CommandId::Extended(ExtendedCommandId::MeshExtrude)), ("MESHMERGE", CommandId::Extended(ExtendedCommandId::MeshMerge)),
    ("MESHOPTIONS", CommandId::Extended(ExtendedCommandId::MeshOptions)), ("MESHPRIMITIVEOPTIONS", CommandId::Extended(ExtendedCommandId::MeshPrimitiveOptions)),
    ("MESHREFINE", CommandId::Extended(ExtendedCommandId::MeshRefine)), ("MESHSMOOTH", CommandId::Extended(ExtendedCommandId::MeshSmooth)),
    // ADR-0061 P-MESH-1b: mesh repair of the one selected closed mesh. Two canonical
    // selectors (orientation / winding rebuild) rather than a typed argument, so a
    // typo can never silently pick the destructive rebuild.
    ("MESHREPAIR", CommandId::Extended(ExtendedCommandId::MeshRepair)), ("MESHREBUILD", CommandId::Extended(ExtendedCommandId::MeshRebuild)),
    ("MESHSMOOTHLESS", CommandId::Extended(ExtendedCommandId::MeshSmoothLess)), ("MESHSMOOTHMORE", CommandId::Extended(ExtendedCommandId::MeshSmoothMore)),
    ("MESHSPIN", CommandId::Extended(ExtendedCommandId::MeshSpin)), ("MESHSPLIT", CommandId::Extended(ExtendedCommandId::MeshSplit)),
    ("MESHUNCREASE", CommandId::Extended(ExtendedCommandId::MeshUncrease)),

    // Wave 16 (2026-11-09): stable named refusals.
    ("IMAGE", CommandId::Extended(ExtendedCommandId::Image)), ("-IMAGE", CommandId::Extended(ExtendedCommandId::DashImage)),
    ("IMAGEATTACH", CommandId::Extended(ExtendedCommandId::ImageAttach)), ("IMAGECLIP", CommandId::Extended(ExtendedCommandId::ImageClip)),
    ("IMAGEADJUST", CommandId::Extended(ExtendedCommandId::ImageAdjust)), ("-IMAGEADJUST", CommandId::Extended(ExtendedCommandId::DashImageAdjust)),
    ("IMAGEQUALITY", CommandId::Extended(ExtendedCommandId::ImageQuality)), ("IMAGEAPP", CommandId::Extended(ExtendedCommandId::ImageApp)),
    ("IMAGEASYNCWAIT", CommandId::Extended(ExtendedCommandId::ImageAsyncWait)), ("IMAGEEDIT", CommandId::Extended(ExtendedCommandId::ImageEdit)),
    ("CLASSICIMAGE", CommandId::Extended(ExtendedCommandId::ClassicImage)), ("PDFATTACH", CommandId::Extended(ExtendedCommandId::PdfAttach)),
    ("-PDFATTACH", CommandId::Extended(ExtendedCommandId::DashPdfAttach)), ("PDFCLIP", CommandId::Extended(ExtendedCommandId::PdfClip)),
    ("PDFLAYERS", CommandId::Extended(ExtendedCommandId::PdfLayers)), ("PDFADJUST", CommandId::Extended(ExtendedCommandId::PdfAdjust)),
    ("PDFIMPORT", CommandId::Extended(ExtendedCommandId::PdfImport)), ("-PDFIMPORT", CommandId::Extended(ExtendedCommandId::DashPdfImport)),
    ("PDFSHXTEXT", CommandId::Extended(ExtendedCommandId::PdfShxText)), ("-PDFSHXTEXT", CommandId::Extended(ExtendedCommandId::DashPdfShxText)),
    ("DGNATTACH", CommandId::Extended(ExtendedCommandId::DgnAttach)), ("-DGNATTACH", CommandId::Extended(ExtendedCommandId::DashDgnAttach)),
    ("DGNCLIP", CommandId::Extended(ExtendedCommandId::DgnClip)), ("DGNLAYERS", CommandId::Extended(ExtendedCommandId::DgnLayers)),
    ("DGNADJUST", CommandId::Extended(ExtendedCommandId::DgnAdjust)),

];

/// Interaction-only selectors (no [`CommandId`]) dispatching a typed request.
///
/// The four measurement selectors name the four real
/// [`MeasurementToolKind`] algorithms, so a measurement button starts *its own*
/// kind instead of collapsing onto `MEASURE`/Distance. `DIST` and `AREA` are the
/// real AutoCAD names with exactly this meaning (`AREA` is the interactive point
/// area; its `Object` sub-prompt is the separate `AREA OBJECT` selector); the
/// `MEASUREPOLYLINE`/`MEASUREANGLE` project selectors exist because AutoCAD's
/// `PLINE` now names the polyline draw command and `ANGLE` is not a command, so
/// neither shadows a real one. `MEASURE` is the default Distance selector.
///
/// These names live in this table (never a hand-written UI list):
/// [`admissible_names`] folds them into the single vocabulary a frontend enables
/// from, so a new measurement selector is admitted without a second list.
pub const MEASUREMENT_SELECTORS: &[(&str, MeasurementToolKind)] = &[
    ("DIST", MeasurementToolKind::Distance),
    ("MEASUREPOLYLINE", MeasurementToolKind::PolylineLength),
    ("MEASUREANGLE", MeasurementToolKind::Angle),
    // SketchUp's Protractor: the same angle algorithm, captured vertex-first.
    ("PROTRACTOR", MeasurementToolKind::Protractor),
    ("AREA", MeasurementToolKind::Area),
    // ID is AutoCAD's own point-coordinate command (`Specify point`). It is an
    // interaction-only selector like the four above: the one pick is resolved by
    // the host (object snap included) and the answer is a point report, not a
    // measurement, so it carries no `CommandId` and never enters the measurement
    // engine.
    ("ID", MeasurementToolKind::Id),
];

/// The zoom-in step factor for the `ZOOMIN` selector.
///
/// A zoom button supplies no cursor, so the session applies this fixed factor
/// about the **viewport centre** (see `CadSession::command`): a real zoom about
/// the viewport centre, never a fabricated no-op.
pub const ZOOM_IN_FACTOR: f64 = 1.25;

/// The zoom-out step factor for the `ZOOMOUT` selector (the reciprocal of
/// [`ZOOM_IN_FACTOR`], so the two steps are exact opposites).
pub const ZOOM_OUT_FACTOR: f64 = 1.0 / ZOOM_IN_FACTOR;

/// Fixed zoom-step selectors: canonical uppercase name -> factor about the
/// viewport centre. Distinct from the payload-bearing `ZOOM` selector, which
/// still requires a caller-supplied factor.
pub const ZOOM_STEP_SELECTORS: &[(&str, f64)] =
    &[("ZOOMIN", ZOOM_IN_FACTOR), ("ZOOMOUT", ZOOM_OUT_FACTOR)];

mod argument_table;
pub use argument_table::ARGUMENT_SELECTORS;

/// The canonical `EXPORT` selector, shared by the bare command and its typed
/// `EXPORT <TOKEN>` argument form (ADR-0052).
///
/// `EXPORT` keeps the host-owned all-format picker; the typed form only fixes the
/// writer (and the picker's suggested extension) for one interaction, so it is an
/// argument of this selector, never a second command id.
pub const EXPORT_SELECTOR: &str = "EXPORT";

// The typed `EXPORT <TOKEN>` grammar and its host hand-off (ADR-0052), split out
// for the code-size gate. `pub(crate)` so the session tests can pin the grammar
// directly; nothing outside `cad-ui-core` reaches it (the dispatch arm in
// `point_style.rs` and the selector table use [`EXPORT_SELECTOR`] only).
pub(crate) mod export_argument;

// The alias table lives in `cad-app`: the `ALIASEDIT` read-only report runs
// there and cannot depend on this UI crate. Re-exported here so
// `commands::COMMAND_ALIASES`, `alias_pairs()` and every existing import path
// are unchanged, and there is still exactly one copy of the rows.
pub use cad_app::command_aliases::COMMAND_ALIASES;

// The Wave 17-24 named-refusal rows (sibling table for the code gate).
mod refusal_table;
pub use refusal_table::REFUSAL_TABLE;

// Command-name resolution, selector constants and the admitted set.
mod helpers;
pub use helpers::*;

// The typed-argument grammars and their stable refusals (split out for the
// code-size gate). Re-exported so every `commands::parse_*` path is unchanged.
mod arguments;
pub use arguments::*;
mod paint_grammar;
pub use paint_grammar::*;
mod scene_grammar;
pub use scene_grammar::*;
mod block_grammar;
mod camera_grammar;
mod display_grammar;
mod dist_grammar;
mod edge_color_grammar;
mod flip_grammar;
mod guide_grammar;
mod material_grammar;
mod protractor_grammar;
mod section_grammar;
mod soften_grammar;
mod text3d_grammar;
mod walk_grammar;
pub use block_grammar::*;
pub use camera_grammar::*;
pub use display_grammar::*;
pub use dist_grammar::*;
pub use edge_color_grammar::*;
pub use flip_grammar::*;
pub use guide_grammar::*;
pub use material_grammar::*;
pub use protractor_grammar::*;
pub use section_grammar::*;
pub use soften_grammar::*;
pub use text3d_grammar::*;
pub use walk_grammar::*;
// The typed `PYRAMID` regular n-gon base line (the one typed 3D primitive).
mod solid_arguments;
pub use solid_arguments::*;

// `DWGPROPS`'s typed summary-metadata line (the bare selector is the report).
mod document_meta;
pub use document_meta::*;

// `ACADINFO <file.json>`: the versioned information-file write (the bare
// selector stays the report).
mod acadinfo_file;
pub use acadinfo_file::*;

// The typed `UNITS`/`-UNITS` drawing-unit form (the bare selectors are reports).
mod document_units;
pub use document_units::*;

// The typed `NEWVIEW` window/current grammar, split out for the code-size gate.
mod newview;
pub use newview::*;

// ADR-0055 M3: the typed block-attribute command lines.
mod attribute;
pub(crate) use arguments::{parse_positive_decimal, parse_signed_decimal};
pub use attribute::*;
// `LAYFRZ VP [...]`'s grammar, split out of `arguments.rs` for the code-size gate.
mod layfrz;
pub use layfrz::*;
mod header;
pub use header::*;

// The selection/filter batch grammars (2026-11-07): `QSELECT`/`FILTER`/`GETSEL`
// and `-FIND`/`FIND`. Re-exported so `commands::parse_*` paths resolve.
mod filters;
pub use filters::*;

// The 2026-11-07 draw/modify batch grammars (`DONUT` … `DRAWORDER`).
mod draw2;
pub use draw2::*;
// The 2026-11-12 SHAPE/MINSERT/ADDSELECTED grammars.
mod shape_block;
pub use shape_block::*;
// The raster-image grammars (`IMAGEATTACH`, `IMAGECLIP`).
mod image;
pub use image::*;

mod xclip;
pub use xclip::*;

// The generic clip grammar (`CLIP`); `CLIPIT` takes no argument because its
// whole input is the current selection.
mod clip;
pub use clip::*;

mod table;
pub use table::*;

// The 2026-11-07 layout/viewport grammars (`LAYOUT` … `LAYVPI`).
mod layout;
pub use layout::*;
// The 2026-11-07 extras grammars (`-PAN`, `TRACE` … `LINETYPE`).
mod extras;
pub use extras::*;

// The 2026-11 P3 option grammars (`OVERKILL`, `REVCLOUD`, `WIPEOUT`,
// `TEXTMASK`, `TXT2MTXT`).
mod payload_options;
pub use payload_options::*;

// The paper-space/session/point-style grammars (`VPLAYER`, `MVSETUP`,
// `APERTURE`, `PTYPE`, `REVCLOUDPROPERTIES`).
mod paper_arguments;
pub use paper_arguments::*;
// The named style-table grammars (`STYLE`, `-STYLE`, `MLEADERSTYLE`).
mod style;
pub use style::*;
// Interactive modify grammars (JOIN/OFFSET/MIRROR/CHAMFER/FILLET/PEDIT).
mod modify;
pub use modify::*;
// The 2026-11-12 MULTILEADER/MLEDIT/TOLERANCE grammars.
mod mleader;
pub use mleader::*;
// The `-PARAMETERS` command-line Parameter Manager grammar (ADR-0043 D9/D14).
mod param_arguments;
pub use param_arguments::*;
// The selector -> tool routing table (split out for the code-size gate).
mod routing;
pub(super) use routing::interaction_request_for;
