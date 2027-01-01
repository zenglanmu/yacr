//! Core shell, draw, edit, layer and view selectors.
//!
//! Split out of `commands.rs` for the code-size gate. The rows are copied in
//! their original order; `command_table::TABLE` concatenates the parts into
//! [`super::super::COMMAND_TABLE`] without changing any selector or id.

use cad_app::{CommandId, ExtendedCommandId};

use super::Row;

#[rustfmt::skip]
pub(super) const ROWS: &[Row] = &[
    ("OPEN", CommandId::OpenDrawing),
    ("NEW", CommandId::NewDrawing),
    ("CLOSE", CommandId::CloseDrawing),
    ("PLOT", CommandId::PlotDrawing),
    ("CAPTURE", CommandId::CaptureFrame),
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
    // `DIST` is the official **distance measurement** selector and the name the
    // measurement engine is bound to now: the same tool `MEASURE` used to start,
    // so no measurement capability moved — only the name did. The typed
    // `DIST GUIDE` form stays an argument of this same selector.
    ("DIST", CommandId::Measure),
    // `MEASURE` is the official **drawing** command: POINT marks at a fixed
    // arc-length interval along one curve (`CommandId::MeasurePoints`). The bare
    // name is the named `measure.needs_interval` refusal because the length is a
    // typed argument (`MEASURE <distance>`).
    ("MEASURE", CommandId::MeasurePoints),
    // `AREA OBJECT` is our **selection-based** exact area of one closed object (AutoCAD's `AREA` → `Object` pick prompt, read from the selection instead). The bare `AREA` selector stays the interactive point measurement below, so the two are distinct names, not aliases.
    ("AREA OBJECT", CommandId::AreaObject),
    // MASSPROP (AutoCAD 2026): read-only mass properties of the **current selection** (our declared divergence from AutoCAD's `Select objects` prompt), limited to closed planar CIRCLE / full ELLIPSE / closed POLYLINE on one common plane. Payload `None`; Viewer-legal.
    ("MASSPROP", CommandId::MassProp),
    ("SECTIONPROPS", CommandId::SectionProps),
    ("INTERFERENCECHECK", CommandId::InterferenceCheck),
    ("DRAFTCHECK", CommandId::DraftCheck),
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
    // `PLAN` (AutoCAD 2026) is the orthographic view of the XY plane. A bare `PLAN` keeps the current-UCS plan; the typed `PLAN CURRENT|UCS|WORLD` forms ride the same `CommandId::PlanView` with a parsed `PlanCommand` payload.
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
    // Tangent-tangent-radius: two entity picks then a typed radius. Only the
    // two-LINE pair is implemented; other pairs are refused by name at commit.
    ("CIRCLE TTR", CommandId::CreateCircleTtr),
    ("ARC", CommandId::CreateArc),
    ("ARC2POINT", CommandId::CreateArc2Point),
    ("PLINE", CommandId::CreatePolyline),
    // WIPEOUT is its own open-ended polygon capture: first point, then every further boundary point, Enter finishes. It stores one closed `SemanticGeometry::Mask` (`AcDbWipeout`, `inverted: false`); AutoCAD's `Frames`/`Polyline`/`Erase Polyline` surface is NOT IMPLEMENTED, so no argument form is admitted here.
    ("WIPEOUT", CommandId::Wipeout),
    ("RECTANG", CommandId::CreateRectangle),
    ("ELLIPSE", CommandId::CreateEllipse),
    ("POLYGON", CommandId::CreatePolygon),
    // POLYGON CIRCUMSCRIBED is AutoCAD's `POLYGON` -> `Circumscribed about circle` (`C`) construction as a canonical **multi-word** selector of its own -- not an alias: the second pick is a point on the **tangent** circle and the ring is `n` tangent edges (`R = r / cos(pi/n)`, first edge midpoint on the picked direction), where `POLYGON` is the inscribed ring through the picked point. Both read the session `POLYSIDES` count; neither has an argument form.
    (
        "POLYGON CIRCUMSCRIBED",
        CommandId::CreatePolygonCircumscribed,
    ),
    ("POINT", CommandId::CreatePoint),
    ("SPLINE", CommandId::CreateSpline),
    // INSERT places a reference to an **existing** named block at one picked insertion point; the bare selector starts the point-then-name capture (the name arrives through the same terminal text channel TEXT uses). `BLOCK` below writes the definition; `WBLOCK`/`-WBLOCK` have a typed block-definition export form (`WBLOCK <block-name> <path.dxf|path.dwg>`).
    ("INSERT", CommandId::InsertBlock),
    ("INSERTCOMPONENT", CommandId::InsertComponent),
    ("REPLACECOMPONENT", CommandId::ReplaceComponent),
    ("MATE", CommandId::Mate),
    ("DATUMPLANE", CommandId::DatumPlane),
    ("DATUMAXIS", CommandId::DatumAxis),
    ("WALL", CommandId::Wall),
    ("LEVEL", CommandId::Level),
    ("LEVELEDIT", CommandId::LevelEdit),
    ("GRIDLINE", CommandId::GridLine),
    ("ROOM", CommandId::Room),
    ("ELEVATION", CommandId::Elevation),
    ("DOOR", CommandId::Door),
    ("WINDOW", CommandId::Window),
    ("OPENING", CommandId::Opening),
    ("FLOOR", CommandId::Floor),
    ("ROOF", CommandId::Roof),
    ("BEAM", CommandId::Beam),
    ("BRACE", CommandId::Brace),
    ("COLUMN", CommandId::Column),
    // The BIM expansion selectors (2026-12-16): slabs/circulation/foundations,
    // straight MEP runs and the two region kinds (`BIMAREA`/`BIMSPACE` avoid
    // colliding with the `AREA` measurement and the `SPACE` switch-space).
    ("CEILING", CommandId::Ceiling),
    ("STAIR", CommandId::Stair),
    ("RAMP", CommandId::Ramp),
    ("FOOTING", CommandId::Footing),
    ("DUCT", CommandId::Duct),
    ("CABLETRAY", CommandId::CableTray),
    ("PIPE", CommandId::Pipe),
    ("CONDUIT", CommandId::Conduit),
    ("BIMAREA", CommandId::BimArea),
    ("BIMSPACE", CommandId::BimSpace),
    // The round-1 BIM element selectors: railing/truss, foundations, rebar,
    // equipment, fittings, tag and symbol.
    ("RAILING", CommandId::Railing),
    ("TRUSS", CommandId::Truss),
    ("WALLFOUNDATION", CommandId::WallFoundation),
    ("PILEFOUNDATION", CommandId::PileFoundation),
    ("REBAR", CommandId::Rebar),
    ("REBARSET", CommandId::RebarSet),
    ("MECHANICALEQUIPMENT", CommandId::MechanicalEquipment),
    ("PLUMBINGFIXTURE", CommandId::PlumbingFixture),
    ("ELECTRICALEQUIPMENT", CommandId::ElectricalEquipment),
    ("LIGHTINGFIXTURE", CommandId::LightingFixture),
    ("DUCTFITTING", CommandId::DuctFitting),
    ("PIPEFITTING", CommandId::PipeFitting),
    ("TAG", CommandId::Tag),
    ("SYMBOL", CommandId::Symbol),
    // The round-2 BIM elements: callout/duplicate view, toposurface/building
    // pad, zones, mass, material tag and color-fill legend.
    ("CALLOUT", CommandId::Callout),
    ("DUPLICATEVIEW", CommandId::DuplicateView),
    ("TOPOSURFACE", CommandId::Toposurface),
    ("BUILDINGPAD", CommandId::BuildingPad),
    ("BIMZONE", CommandId::BimZone),
    ("HVACZONE", CommandId::HvacZone),
    ("MASSINSITU", CommandId::Mass),
    ("MATERIALTAG", CommandId::MaterialTag),
    ("MATERIALTAKEOFF", CommandId::MaterialTakeoff),
    ("COLORFILLLEGEND", CommandId::ColorFillLegend),
    ("DELMATE", CommandId::DelMate),
    ("MATEFLIP", CommandId::MateFlip),
    ("MAKEDRAWING", CommandId::MakeDrawing),
    ("MAKE2D", CommandId::Make2D),
    ("NEWSHEET", CommandId::NewSheet),
    ("SHEETFORMAT", CommandId::SheetFormat),
    ("DRAWTITLE", CommandId::DrawTitle),
    ("DRAWDIM", CommandId::DrawDim),
    ("DRAWMODELITEMS", CommandId::DrawModelItems),
    ("DRAWSMARTDIM", CommandId::DrawSmartDim),
    ("DRAWBOM", CommandId::DrawBom),
    ("WELDCUTLIST", CommandId::WeldCutList),
    ("SHEETLIST", CommandId::SheetList),
    ("MATLIST", CommandId::MatList),
    ("BIMTABLE", CommandId::BimTable),
    ("REVISION", CommandId::Revision),
    ("REVISIONTABLE", CommandId::RevisionTable),
    ("FEATUREEDIT", CommandId::FeatureEdit),
    ("FEATURESUPPRESS", CommandId::FeatureSuppress),
    ("FEATUREUNSUPPRESS", CommandId::FeatureUnsuppress),
    ("FEATUREDELETE", CommandId::FeatureDelete),
    ("FEATUREREORDER", CommandId::FeatureReorder),
    ("DRAWVIEW", CommandId::DrawView),
    ("SECTIONVIEW", CommandId::SectionView),
    ("DETAILVIEW", CommandId::DetailView),
    ("VIEWDETAIL", CommandId::ViewDetail),
    ("VIEWSECTION", CommandId::ViewSection),
    ("VIEWBASE", CommandId::ViewBase),
    ("VIEWPROJ", CommandId::ViewProjection),
    ("VIEWUPDATE", CommandId::ViewUpdate),
    ("DRAWNOTE", CommandId::DrawNote),
    ("BALLOON", CommandId::Balloon),
    ("BALLOONSTACK", CommandId::BalloonStack),
    ("DATUMFEATURE", CommandId::DatumFeature),
    ("GEOMTOL", CommandId::GeomTol),
    ("SURFACEFINISH", CommandId::SurfaceFinish),
    ("HOLECALLOUT", CommandId::HoleCallout),
    ("BOMSET", CommandId::BomSet),
    ("BOMDELETE", CommandId::BomDelete),
    // BOMCLEAR removes the active sheet's whole BOM table and its paper rows;
    // BOMRENUMBER renumbers its items sequentially. Both are bare selectors.
    ("BOMCLEAR", CommandId::BomClear),
    ("BOMRENUMBER", CommandId::BomRenumber),
    // BOMINSERT appends one row, BOMCOPY duplicates one, BOMMOVEUP/BOMMOVEDOWN
    // reorder one and BOMSORT orders the whole table; every one rebuilds the
    // paper rows through the same `rebuild_table` transaction.
    ("BOMINSERT", CommandId::BomInsert),
    ("BOMCOPY", CommandId::BomCopy),
    ("BOMMOVEUP", CommandId::BomMoveUp),
    ("BOMMOVEDOWN", CommandId::BomMoveDown),
    ("BOMSORT", CommandId::BomSort),
    ("BOMTEMPLATE", CommandId::BomTemplate),
    ("BOMCOLUMN", CommandId::BomColumn),
    ("ROLLBACK", CommandId::Rollback),
    ("ROLLFORWARD", CommandId::RollForward),
    ("BOMROLLUP", CommandId::BomRollup),
    ("STRUCTURALMEMBER", CommandId::StructuralMember),
    ("ENDCAP", CommandId::EndCap),
    ("GUSSET", CommandId::Gusset),
    ("WELDBEAD", CommandId::WeldBead),
    ("WELDPROFILE", CommandId::WeldProfile),
    ("BOMDERIVED", CommandId::BomDerived),
    ("ENDTRIM", CommandId::EndTrim),
    ("WELDSYMBOL", CommandId::WeldSymbol),
    ("BOMTEMPLATESAVE", CommandId::BomTemplateSave),
    ("BOMTEMPLATEAPPLY", CommandId::BomTemplateApply),
    ("BOMTEMPLATEDELETE", CommandId::BomTemplateDelete),
    // BLOCK defines a named block from the current selection at one picked base point; the bare selector starts the selection-then-point-then-name capture. Work-only.
    ("BLOCK", CommandId::DefineBlock),
    // MAKEUNIQUE clones the selected reference's block definition and retargets
    // only that instance. The current selection is the whole input; Work-only.
    ("MAKEUNIQUE", CommandId::MakeUnique),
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
    ("MOVEARRAY", CommandId::MoveArray),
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
    ("SCALEAXES", CommandId::ScaleAxes),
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
    (
        "CANNOSCALE",
        CommandId::SetAnnotationScale,
    ),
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
    ("SLOT", CommandId::Slot),
    ("SKETCHFILLET", CommandId::SketchFillet),
    ("SKETCHCHAMFER", CommandId::SketchChamfer),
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
    ("VIEWSOURCE", CommandId::ViewSource),
    ("VIEWRANGE", CommandId::ViewRange),
    ("VIEWBACK", CommandId::ViewBack),
    ("VIEWFORWARD", CommandId::ViewForward),
    ("VPOINT", CommandId::VPoint),
    // The 2026-11-07 extras batch. `REGEN3`, `-PAN` and `-LINETYPE` are aliases below (same CommandId/path), never a second implementation.
    ("SKETCH", CommandId::Sketch),
    ("TRACE", CommandId::Trace),
    ("MOCORO", CommandId::Mocoro),
    ("MSTRETCH", CommandId::MStretch),
    ("VIEWRES", CommandId::ViewRes),
    // DETAIL is the session view detail level. `DETAIL <COARSE|MEDIUM|FINE>`
    // stores it (session state only: no database write, revision, history
    // entry or undo step). The bare selector is refused (the typed argument is
    // its only form). This build approximates detail level by curve
    // chord-segment density.
    ("DETAIL", CommandId::DetailLevel),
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
    // The mechanical Assembly component pattern (`COMPONENTPATTERN LINEAR
    // <count> <dx> <dy> <dz>` / `COMPONENTPATTERN CIRCULAR <count> <angle_deg>
    // <cx> <cy> <cz>`). Work-only; the current selection is the input.
    ("COMPONENTPATTERN", CommandId::ComponentPattern),
    // The mechanical Assembly mirror components (`MIRRORCOMPONENT <X|Y|Z>
    // [<offset>]`). Work-only; the current selection is the input.
    ("MIRRORCOMPONENT", CommandId::MirrorComponent),
    // Round 62: FLATSHOT is a real payload-free Work-only command that flattens
    // the selected 3D bodies/meshes into a 2D block using the live view direction.
    ("FLATSHOT", CommandId::FlatShot),
];
