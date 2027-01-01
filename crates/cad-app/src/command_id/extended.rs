#![doc = include_str!("extended.md")]
// file-size-exempt: single enum definition cannot be split across files
mod action_recorder;
mod refusal_names;
mod selectors;
mod selectors_all;

pub use action_recorder::ActionRecorderCommandId;
pub use refusal_names::RefusalId;

/// One extended command (payload-free or host-built).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtendedCommandId {
    /// `QTEXT`: toggle quick text (shaped text draws as its extent rectangle).
    QText,
    /// `FILL`: toggle the session solid-fill display mode (outline-only when off).
    Fill,
    /// `TFRAMES`: toggle the session frame-display flag.
    TFrames,
    /// `EDGES`: toggle a shaded body's edge overlay (session-only style).
    Edges,
    /// `EDGECOLOR`: set/reset the session body edge-overlay colour.
    EdgeColor,
    /// `REGENAUTO`: toggle the session automatic-regeneration flag.
    RegenAuto,
    /// `ISODRAFT`: toggle the session isometric-plane drafting flag.
    IsoDraft,
    /// `BCOUNT`: read-only block-instance count over model space.
    BlockCount,
    /// `COUNT`: read-only count of the selection or all model-space entities.
    CountObjects,
    /// `EDITTIME`: read-only clock/document report.
    EditTime,
    /// `JULIAN`: read-only Julian day number for the current UTC instant.
    JulianDate,
    /// `XLIST`: read-only block-definition list.
    XList,

    // -- Wave 2: session tokens (app_extended_session2) ----------------------
    /// `DRAGMODE`: toggle the session drag-preview flag (default ON).
    DragMode,
    /// `APERTURE`: read-only report of the session aperture token.
    Aperture,
    /// `ISOPLANE`: cycle the session isometric-plane token LEFT→TOP→RIGHT.
    IsoPlane,
    /// `HIGHLIGHTNEW`: toggle the session "highlight new features" flag.
    HighlightNew,
    /// `TRAYSETTINGS`: toggle the session status-tray flag (projected as `cad_status.traySettings`; the status-bar tray and its settings surface consume it).
    TraySettings,
    /// `TEXTSCR`: set the session `text_screen` flag ON (projected as `cad_status.textScreen`; the chrome's text-screen surface opens).
    TextScreen,
    /// `GRAPHSCR`: set the session `text_screen` flag OFF (the text-screen surface closes).
    GraphScreen,
    /// `FINDINCLUDE`: toggle the session `find_include` token.
    FindInclude,
    /// `FINDMATCH`: toggle the session `find_match_case` token read by `-FIND`/`FIND`.
    FindMatch,
    /// `REVCLOUDPROPERTIES`: read-only report of the session revision-cloud arc length token.
    RevCloudProperties,

    // -- Wave 2: read-only reports (app_extended_reports2) -------------------
    /// `SYSVARMONITOR`: add/remove/list the session watch set.
    SysVarMonitor,
    /// `SYSVDLG`: report/read/edit the modelled system-variable closed set (`SAVE`/`RESTORE` are session-file forms; contract: [`crate::app_extended_sysvar_dialog`]).
    SysVarDialog,
    /// `VTOPTIONS`: view-transition settings are not tracked.
    ViewTransitionOptions,
    /// `ALIASEDIT`: read-only list of the build's canonical alias table (runtime editing is the session `ALIASEDIT ADD|REMOVE|LIST` command line, persisted through the host's root `commandAliases` preference).
    AliasEdit,
    /// `WHOHAS`: single-document build report.
    WhoHas,
    /// `ACADINFO`: product/version/build + document revision/entity counts.
    AcadInfo,
    /// `PTYPE`: read-only `$PDMODE`/`$PDSIZE` report.
    PointType,
    /// `SCALELISTEDIT`: annotation-scale table report or one Work-only `ADD`/`RENAME`/`DELETE` write ([`crate::app_extended_scale_list`]).
    ScaleListEdit,

    // -- Wave 2: graduated writes + named refusals (app_extended_refusals) ---
    /// `HYPERLINKOPTIONS`: no hyperlink storage model.
    HyperlinkOptions,
    /// `INPUTSEARCHOPTIONS`: input-search settings are not modeled.
    InputSearchOptions,
    /// `-INPUTSEARCHOPTIONS`: the command-line spelling of the same refusal.
    DashInputSearchOptions,
    /// `SIGVALIDATE`: no digital-signature model.
    SigValidate,
    /// `BASE [<x> <y> [<z>]]`: report or write `$INSBASE` (Work-only write; bare form is the report).
    BasePoint,
    /// `LIMITS <min_x> <min_y> <max_x> <max_y>`: report or write `$LIMMIN`/`$LIMMAX` (Work-only).
    DrawingLimits,
    /// `VIEWPLOTDETAILS`: no plot-details model.
    ViewPlotDetails,
    /// `VPLAYER`: per-viewport layer visibility (`FREEZE`/`THAW`/`RESET`/
    /// `REMOVEOVERRIDES`).
    VPlayer,
    /// `MVIEW`: append one paper viewport to the active layout from a `Points`
    /// payload — two corners for the axis-aligned rectangle, three or more for a
    /// simple polygon (Work-only write; both shapes are drawn).
    MView,
    /// `PSBSCALE`: no viewport scale write API.
    PsbScale,
    /// `PSTSCALE`: no viewport scale write API.
    PstScale,
    /// `MVSETUP`: no viewport-group model.
    MvSetup,

    // -- Wave 3: reports / session (app_extended_reports3) -------------------
    /// `MSPACE`: switch to model space through the existing `MODEL` path.
    Mspace,
    /// `PSPACE`: switch to the first paper layout through the existing `SPACE`
    /// path; a drawing with no paper layout is a named no-op.
    Pspace,
    /// `STYLE`: read-only list of the drawing's text styles.
    TextStyle,
    /// `-STYLE`: the same text-style list under its own diagnostic codes.
    DashStyle,
    /// `MLEADERSTYLE`: read-only list of the drawing's multileader styles.
    MLeaderStyleList,
    /// `BLOCK?`: read-only list of block definitions and their member counts.
    BlockList,
    /// `DIMREASSOC`: restores the measured value to overridden dimension text
    /// (clears the stored text override on the selected dimensions; Work-only).
    DimReassoc,
    /// `DIMREASSOCIATE`: attach a bounded association record to one selected
    /// dimension and re-anchor it to one selected CIRCLE/ARC source (R58; a
    /// drawing write, no longer the non-associative no-op report).
    DimReassociate,

    // -- Wave 3: named refusals (app_extended_refusals3) ---------------------
    /// `DIMJOGGED`: a real jogged large-radius dimension from one selected
    /// CIRCLE/ARC plus typed jog parameters, or the explicit point form
    /// (`app_drawing::dimension::arc_jog`); the bare selector keeps a named
    /// refusal because the interactive centre/jog prompts are not implemented.
    DimJogged,
    /// `DIMINSPECT`: the dimension domain stores no inspection data.
    DimInspect,
    /// `-DIMINSPECT`: the command-line spelling of the same refusal.
    DashDimInspect,
    /// `ANNORESET`: no annotative-object model.
    AnnoReset,
    /// `ANNOUPDATE`: no annotative-object model.
    AnnoUpdate,
    /// `OBJECTSCALE`: no annotative-object model.
    ObjectScale,
    /// `-OBJECTSCALE`: the command-line spelling of the same refusal.
    DashObjectScale,
    /// `QLATTACH`: no QLEADER annotation-attachment model.
    QlAttach,
    /// `QLATTACHSET`: no QLEADER annotation-attachment model.
    QlAttachSet,
    /// `QLDETACHSET`: no QLEADER annotation-attachment model.
    QlDetachSet,
    /// `ARRAYCLOSE`: no associative-array edit state.
    ArrayClose,
    /// `ARRAYEDIT`: no associative-array edit state.
    ArrayEdit,
    /// `BEDIT`: no block editor.
    BlockEditor,
    /// `-BEDIT`: the command-line spelling of the same refusal.
    DashBlockEditor,
    /// `BCLOSE`: no block editor.
    BlockEditorClose,
    /// `BCYCLEORDER`: no dynamic-block grip model.
    BCycleOrder,
    /// `BGRIPSET`: no dynamic-block parameter model.
    BGripSet,
    /// `BESETTINGS`: no block editor.
    BEditorSettings,
    /// `BTESTBLOCK`: no block editor.
    BTestBlock,
    /// `LAYERPALETTE`: no separate layer palette (use `LAYER`).
    LayerPalette,
    /// `CONSTRAINTBAR`: no constraint model.
    ConstraintBar,
    /// `CONSTRAINTSETTINGS`: no constraint model.
    ConstraintSettings,

    // -- Wave 4: real selection-based 2D edits (app_extended_edit4) ----------
    /// `CENTERMARK`: crossing LINEs at the centre of each selected CIRCLE/ARC.
    CenterMark,
    /// `CENTERLINE`: one midway LINE between two parallel selected LINEs.
    CenterLine,
    /// `NCOPY`: copy block-instance member geometry into model space.
    NCopy,
    /// `COPYTOLAYER`: copy the selection onto the first selected entity's layer.
    CopyToLayer,
    /// `-COPYTOLAYER`: the command-line spelling of the same copy.
    DashCopyToLayer,
    /// `CDORDER`: rewrite the selection's draw order by colour index.
    CDOrder,
    /// `FLATTEN`: set the supported selected geometry's z (and an upright
    /// INSERT's insertion z) to 0; 3D/derived-display kinds are refused by name.
    Flatten,
    /// `XPLODE`: EXPLODE INSERTs and report that their attribute values are not
    /// converted (`BURST` is the converting command).
    XPlode,
    /// `BTRIM`: trim the selection against the first selected INSERT's members.
    BTrim,
    /// `BEXTEND`: extend the selection to the first selected INSERT's members.
    BExtend,
    /// `CHANGE`: apply a typed property list (layer/colour/linetype/lineweight/
    /// transparency) to the selection; the interactive change-point prompt is
    /// not implemented.
    Change,
    /// `CHPROP`: the same typed property write under its own selector.
    ChProp,

    // -- Wave 4: named refusals (app_extended_refusals4) --------------------
    /// `BSCALE`: needs a factor plus insertion reference.
    BScale,
    /// `MINSERT`: insert an existing block as a rectangular array of independent
    /// INSERT references (`app_drawing::minsert`).
    MInsert,
    /// `BLOCKREPLACE`: needs two block definitions.
    BlockReplace,
    /// `BREPLACE`: needs two block definitions.
    BReplace,
    /// `-BREPLACE`: the command-line spelling of the same refusal.
    DashBReplace,
    /// `SPLINEDIT`: bounded typed NURBS edits of one selected model-space
    /// SPLINE (`app_splinedit`): `MOVE`, `ADD`, `DELETE`, `CLOSE`, `OPEN`,
    /// `REVERSE`, `WEIGHT` and the exact `ELEVATE [<new_degree>]`; `FIT` keeps
    /// a named `splinedit.unsupported` refusal; the bare selector refuses
    /// `splinedit.argument`.
    SplineEdit,
    /// `MLEDIT`: the two-LINE subset of multiline editing
    /// (`app_drawing::mledit`).
    MlEdit,
    /// `-MLEDIT`: the command-line spelling of the same edit.
    DashMlEdit,
    /// `BURST`: explode one block level and convert every attribute value
    /// (constant values included) to a `TEXT` entity.
    Burst,
    /// `CLIP`: no image/xref clipping model.
    Clip,
    /// `CLIPIT`: no image/xref clipping model.
    ClipIt,
    /// `REGION`: no Region geometry model.
    Region,
    /// `ADDSELECTED`: create a new entity of the single selected entity's type
    /// and general properties at the typed point (`app_drawing::addselected`).
    AddSelected,
    /// `WBLOCK`: typed `WBLOCK <block-name> <path.dxf|path.dwg>` writes one
    /// block definition to a standalone file (`app_wblock`); the bare selector
    /// keeps the published `wblock.unsupported` refusal.
    WBlock,
    /// `-WBLOCK`: the command-line spelling of the same typed write.
    DashWBlock,
    /// `BSAVE`: no block editor.
    BSave,
    /// `BSAVEAS`: no block editor.
    BSaveAs,
    /// `CHSPACE`: no model/paper-space entity move.
    ChSpace,

    // -- Wave 5: session token / reports (app_extended_attrs5) --------------
    /// `ATTDISP`: set/toggle the session attribute-display mode (default Normal).
    AttDisp,
    /// `BATTMAN`: block attribute manager report (definitions, values,
    /// reference counts); the typed `EDIT`/`REMOVE` forms patch one definition.
    BattMan,
    /// `BATTORDER`: report the stored attribute order, or (typed) rewrite it.
    BattOrder,
    /// `XREF`: read-only report of the drawing's external references.
    XRef,
    /// `-XREF`: the same report under its own diagnostic codes.
    DashXRef,
    /// `EXTERNALREFERENCES`: the same report; this build has no palette.
    ExternalReferences,
    /// `EXTERNALREFERENCESCLOSE`: named no-op (there is no palette to close).
    ExternalReferencesClose,

    // -- Wave 5: attribute commands + named refusals -------------------------
    /// `ATTDEF`: add one attribute definition member to an existing block.
    AttDef,
    /// `-ATTDEF`: the command-line spelling of the same definition command.
    DashAttDef,
    /// `ATTEDIT`: edit one value on exactly one selected block reference.
    AttEdit,
    /// `-ATTEDIT`: edit one value on every reference of the block.
    DashAttEdit,
    /// `ATTIPEDIT`: in-place value edit on one selected reference.
    AttIpEdit,
    /// `ATTIN`: typed file import; a bare direct-caller form keeps the Wave-5 refusal.
    AttIn,
    /// `ATTOUT`: file export lane (typed `ATTOUT <path.csv>`; bare fallback
    /// keeps `attout.unsupported`).
    AttOut,
    /// `ATTEXT`: typed classic extraction (`ATTEXT <path> [CDF|SDF|DXF]
    /// [TEMPLATE <path>]`); bare fallback keeps `attext.needs_path`.
    AttExt,
    /// `-ATTEXT`: the command-line extraction spelling kept as a named refusal
    /// (`-attext.unsupported`).
    DashAttExt,
    /// `EATTEDIT`: enhanced value edit (multiple tags, optional text placement).
    EAttEdit,
    /// `EATTEXT`: typed extraction spelling (`EATTEXT <path> [CDF|SDF|DXF]
    /// [TEMPLATE <path>]`); bare fallback keeps `eatttext.needs_path`.
    EAttExt,
    /// `-EATTEXT`: typed command-line extraction spelling; bare fallback keeps
    /// `-eatttext.needs_path`.
    DashEAttExt,
    /// `ATTREDEF`: define/redefine one attribute and propagate it to references.
    AttRedef,
    /// `ATTSYNC`: propagate the block's definitions to every reference.
    AttSync,
    /// `GATTE`: global value edit on every reference of a block.
    Gatte,
    /// `XDATA`: entity XDATA is not retained.
    XData,
    /// `XBIND`: no xref bind/insert model.
    XBind,
    /// `-XBIND`: the command-line spelling of the same refusal.
    DashXBind,
    /// `XATTACH`: external drawings are not attached as xrefs.
    XAttach,
    /// `ATTACH`: no external-reference/underlay attachment API.
    Attach,
    /// `-ATTACH`: the command-line spelling of the same refusal.
    DashAttach,
    /// `XOPEN`: no xref editing session.
    XOpen,
    /// `CLASSICXREF`: read-only xref report plus the chrome-local classic panel.
    ClassicXRef,

    // -- Wave 6: session tokens / reports (app_extended_file6) --------------
    /// `DWGLOG`: toggle the session drawing-log token (default OFF).
    DwgLog,
    /// `LOGFILEON`: set the session drawing-log token ON.
    LogFileOn,
    /// `LOGFILEOFF`: set the session drawing-log token OFF.
    LogFileOff,
    /// `DWGPROPS`: document summary report and the `document.json` metadata write.
    ///
    /// The bare form reports identity plus every stored summary field/custom
    /// property; `CommandPayload::DwgProps` writes one field in one header
    /// revision. Contract: [`crate::app_extended_file6`].
    DwgProps,
    /// `DWFFORMAT`: report that DWF is not an export format here.
    DwfFormat,
    /// `EXPORTPDF`: bare read-only report; `EXPORTPDF <path.pdf>` exports all
    /// non-empty paper layouts to one multi-page PDF.
    ExportPdf,

    // -- Wave 6: named refusals (app_extended_refusals6) --------------------
    /// `SAVEALL`: this build has one document; use SAVE.
    SaveAll,
    /// `QNEW`: this build has one document; use NEW.
    QNew,
    /// `REVERT`: no reopen-to-source path.
    Revert,
    /// `CLOSEALL`: this build has one document; use CLOSE.
    CloseAll,
    /// `CLOSEALLOTHER`: only one document exists.
    CloseAllOther,
    /// `QQUIT`: application exit is host-owned.
    QQuit,
    /// `QUIT`: application exit is host-owned.
    Quit,
    /// `PROPULATE`: no property-propagation model.
    Propulate,
    /// `PLOTTERMANAGER`: no plotter configuration model.
    PlotterManager,
    /// `STYLESMANAGER`: no CTB/STB plot-style model.
    StylesManager,
    /// `EXPORTSETTINGS`: no export-settings model.
    ExportSettings,
    /// `PREVIEW`: no plot-preview window.
    Preview,
    /// `EXPORTLAYOUT`: use PLOT (one layout, SVG/PDF).
    ExportLayout,
    /// `PLOTSTAMP`: no plot-stamp model.
    PlotStamp,
    /// `-PLOTSTAMP`: the command-line spelling of the same refusal.
    DashPlotStamp,
    /// `-PLOT`: use PLOT; this build has one vector plot path.
    DashPlot,
    /// `-EXPORT`: use PLOT/EXPORT; this build has one vector export path.
    DashExport,
    /// `ETRANSMIT`: no eTransmit/zip packaging model.
    ETransmit,
    /// `-ETRANSMIT`: the command-line spelling of the same refusal.
    DashETransmit,
    /// `ARCHIVE`: no sheet-set archive packaging model.
    Archive,
    /// `-ARCHIVE`: the command-line spelling of the same refusal.
    DashArchive,
    /// `PUBLISH`: the bare host form is a read-only report; the typed
    /// `PUBLISH PDF ...` / `PUBLISH DSD ...` forms are session argument
    /// commands that write one multi-page PDF through the host file channel.
    Publish,
    /// `-PUBLISH`: the command-line spelling keeps its Wave 6 refusal.
    DashPublish,
    /// `AUTOPUBLISH`: no automatic publish model.
    AutoPublish,

    // -- Wave 7: read-only dynamic-block visibility reports (dyn7) ----------
    /// `BVSTATE`: read-only active visibility state of each selected INSERT.
    BvState,
    /// `-BVSTATE`: the same report under its own diagnostic codes.
    DashBvState,

    // -- Wave 7: named refusals (app_extended_refusals7) --------------------
    /// `BACTION`: no dynamic-block action model.
    BAction,
    /// `BACTIONBAR`: no dynamic-block action model.
    BActionBar,
    /// `BACTIONSET`: no dynamic-block action model.
    BActionSet,
    /// `BACTIONTOOL`: no dynamic-block action model.
    BActionTool,
    /// `BASSOCIATE`: no dynamic-block action model.
    BAssociate,
    /// `BAUTHORPALETTE`: no block editor.
    BAuthorPalette,
    /// `BAUTHORPALETTECLOSE`: no block editor.
    BAuthorPaletteClose,
    /// `BCONSTRUCTION`: no dynamic-block construction geometry.
    BConstruction,
    /// `BCPARAMETER`: no dynamic-block parameter model.
    BCParameter,
    /// `-BCPARAMETER`: the command-line spelling of the same refusal.
    DashBCParameter,
    /// `BPARAMETER`: no dynamic-block parameter model.
    BParameter,
    /// `BLOOKUPTABLE`: no dynamic-block lookup table.
    BLookupTable,
    /// `BTABLE`: no dynamic-block lookup table.
    BTable,
    /// `BVHIDE`: no per-visibility-state entity hide API.
    BvHide,
    /// `BVSHOW`: no per-visibility-state entity show API.
    BvShow,
    /// `RESETBLOCK`: no dynamic-block parameter reset API.
    ResetBlock,
    /// `AUTOCONSTRAIN`: no geometric-constraint model.
    AutoConstrain,
    /// `DELCONSTRAINT`: delete the relations of the current selection.
    DelConstraint,
    /// `DIMCONSTRAINT <length>`: one driving length dimension.
    DimConstraint,
    /// `GEOMCONSTRAINT`: no geometric-constraint model.
    GeomConstraint,
    /// `DCALIGNED`: no dimensional-constraint model.
    DcAligned,
    /// `DCANGULAR`: no dimensional-constraint model.
    DcAngular,
    /// `DCCONVERT`: no dimensional-constraint model.
    DcConvert,
    /// `DCDIAMETER`: no dimensional-constraint model.
    DcDiameter,
    /// `DCDISPLAY`: no dimensional-constraint model.
    DcDisplay,
    /// `DCFORM`: no dimensional-constraint model.
    DcForm,
    /// `DCHORIZONTAL`: no dimensional-constraint model.
    DcHorizontal,
    /// `DCLINEAR`: no dimensional-constraint model.
    DcLinear,

    // Wave 8: two session tokens and eight named refusals (all Viewer-legal).
    /// `FSMODE ON|OFF`: the session `FS` chain mode (`FS` reads the token; this
    /// is the only setter). Session state only — no drawing write, revision bump,
    /// history entry or undo step. Contract: [`crate::command_id::fs`].
    FsMode,
    Elev,
    UcsIcon,
    Ucs,
    UcsMan,
    Tablet,
    TaskBar,
    Reinit,
    SysWindows,
    Menu,
    Ribbon,

    // Wave 9: 2D draw/modify routes, real edits, and named refusals.
    /// `ARRAY`: route a typed array payload to the existing ARRAYRECT/ARRAYPOLAR planner; no legacy dialog.
    Array,
    /// `-ARRAY`: the command-line spelling of the same array router.
    DashArray,
    /// `ARRAYCLASSIC`: the legacy dialog is NOT IMPLEMENTED; routes to the ARRAY planner when a typed payload is supplied.
    ArrayClassic,
    /// `ARCTEXT`: text-along-arc is NOT IMPLEMENTED (no combined arc+text payload model).
    ArcText,
    /// `BLEND`: one cubic SPLINE bridging two open LINE/POLYLINE/ARC ends; tangents from the source curves.
    Blend,
    /// `BREAKLINE`: one open polyline with a break symbol between two picked points.
    BreakLine,
    /// `MLEADERALIGN`: align/space the selected MULTILEADERs' text
    /// (`app_drawing::mleader_edit`).
    MLeaderAlign,
    /// `MLEADEREDIT`: add/remove a leader line, replace the MTEXT annotation
    /// text, and set/clear one line's own path type (`LEADER_LINE 170`) and
    /// arrowhead size (`40`) behind the `93` override word
    /// (`app_drawing::mleader_edit`, `app_drawing::mleader_line_override`).
    MLeaderEdit,
    /// `MLEADERCOLLECT`: collect the selected MULTILEADERs into one
    /// (`app_drawing::mleader_edit`).
    MLeaderCollect,
    /// `TOLERANCE`: one feature-control frame as separate border/divider/TEXT
    /// rows (`app_drawing::tolerance`); no single `AcDbFcf` object is stored.
    Tolerance,
    /// `DIM`: read-only router report listing the implemented DIM* creation commands; no dimension is created.
    DimRouter,
    /// `DIMARC`: a real arc-length dimension from one selected ARC entity, or
    /// the typed `DIMARC <cx> <cy> <radius> <start_angle_deg> <end_angle_deg>`
    /// form (`app_drawing::dimension::arc_jog`); the bare selector requires the
    /// selection and the interactive prompts are not implemented.
    DimArc,
    /// `CAL`: expression evaluation is NOT IMPLEMENTED; reports the missing evaluator and writes nothing.
    Calc,
    /// `-BLOCK`: the command-line spelling of `BLOCK`; re-dispatches to the existing block-definition path.
    DashBlock,
    /// `-BOUNDARY`: the command-line spelling of `BOUNDARY`; re-dispatches to the existing boundary path.
    DashBoundary,
    /// `-INSERT`: the command-line spelling of `INSERT`; re-dispatches to the existing block-insert path.
    DashInsert,
    /// `-HATCH`: the command-line spelling of `HATCH`; re-dispatches to the existing hatch path.
    DashHatch,
    /// `-HATCHEDIT`: the command-line spelling of `HATCHEDIT`; re-dispatches to the existing hatch-edit path.
    DashHatchEdit,
    /// `EXOFFSET`: the Express offset name; re-dispatches to the existing OFFSET planner.
    ExOffset,
    /// `DIMEX`: dimension-style export to an external file is NOT IMPLEMENTED (no file format model).
    DimExport,
    /// `DIMIM`: dimension-style import from an external file is NOT IMPLEMENTED (no file format model).
    DimImport,
    /// `SPACETRANS`: real model/paper distance conversion for the active viewport.
    SpaceTrans,
    /// `TXTEXP`: exploding text into polylines is NOT IMPLEMENTED (no font-outline-to-geometry path).
    TextExplode,
    /// `UPDATEFIELD`: manually update selected TEXT/MTEXT field hosts (supported AcVar Date/Document-summary subset) in one transaction; automatic update is not modeled.
    UpdateField,
    /// `UNITS`: read-only report of the session display-format token; the full UNITS dialog is NOT IMPLEMENTED.
    Units,

    // Wave 10: layer/view/session reports and named refusals.
    /// `-UNITS`: the command-line spelling of the read-only UNITS report.
    DashUnits,
    /// `-LAYER`: read-only layer-table report (name/on/off/frozen/locked/current); mutations are NOT IMPLEMENTED.
    DashLayer,
    /// `LAYERSTATESAVE`: with a `LayerState::Save` payload it routes to the existing layer-state store; otherwise it reports the missing dialog.
    LayerStateSave,
    /// `NEWVIEW`: with a `View::Save` payload it routes to the existing named-view store; otherwise it reports the missing window-name prompt.
    NewView,
    /// `-SCALELISTEDIT`: the command-line spelling of [`Self::ScaleListEdit`].
    ///
    /// One handler: the bare form (and `?`) is the report and a `ScaleList`
    /// payload is the write.
    DashScaleListEdit,
    /// `LWEIGHT`: read-only report of the session lineweight-display token; the LWEIGHT dialog is NOT IMPLEMENTED.
    LineWeight,
    /// `-LWEIGHT`: the command-line spelling of the same lineweight-display report.
    DashLineWeight,
    /// `COLOR`: read-only report of the session current-colour token; the colour dialog is NOT IMPLEMENTED.
    Color,
    /// `-COLOR`: the command-line spelling of the same current-colour report.
    DashColor,
    /// `HELP`: the help system is host-owned and NOT IMPLEMENTED in this build.
    Help,
    /// `CLASSICINSERT`: the classic insert dialog is NOT IMPLEMENTED; use INSERT.
    ClassicInsert,
    /// `CLASSICGROUP`: the classic group dialog is NOT IMPLEMENTED; use GROUP.
    ClassicGroup,
    /// `FILETAB`: file-tab chrome is host-owned; this build has no file-tab model.
    FileTab,
    /// `FILETABCLOSE`: file-tab chrome is host-owned; this build has no file-tab model.
    FileTabClose,
    /// `HIDEPALETTES`: palette chrome is host-owned; no global palette-visibility model.
    HidePalettes,
    /// `SHOWPALETTES`: palette chrome is host-owned; no global palette-visibility model.
    ShowPalettes,
    /// `RIBBONCLOSE`: ribbon chrome is host-owned; use RIBBON or the host affordance.
    RibbonClose,
    /// `GOTOSTART`: switching to the start tab is host-owned and NOT IMPLEMENTED by the router.
    GoToStart,
    /// `COPYHIST`: the session stores no command-history text; the UI command log owns it, so nothing is copied.
    CopyHist,
    /// `TRANSPARENCY`: image transparency is NOT IMPLEMENTED (no image-transparency model).
    Transparency,

    // Wave 11: 3D/mesh/surface commands. 3D is lower priority; the names that
    // are not real aliases or bounded writes are stable named refusals
    // (Viewer-legal).
    /// `3DALIGN`: three source/destination point pairs define a rigid proper 3D
    /// alignment (rotation + translation, no scaling/reflection) applied in
    /// place in one transaction (Work-only).
    ThreeDAlign,
    /// `3DARRAY`: 3D array: 3D arrays are not modeled; use the 2D ARRAY/ARRAYRECT/ARRAYPOLAR paths.
    ThreeDArray,
    /// `3DCLIP`: 3D clip: no 3D clipping-plane model.
    ThreeDClip,
    /// `3DCORBIT`: continuous 3D orbit: no orbit controller is implemented.
    ThreeDCorbit,
    /// `3DDISTANCE`: interactive 3D distance: no 3D distance navigation is implemented.
    ThreeDDistance,
    /// `3DDWF`: DWF export: DWF/DWFx export is not implemented; use PLOT for SVG/PDF.
    ThreeDDwf,
    /// `3DEDITBAR`: 3D edit bar: no NURBS/spline edit bar.
    ThreeDEditBar,
    /// `3DFACE`: 3D face: no 3DFACE entity model.
    ThreeDFace,
    /// `3DFLY`: 3D fly: no fly navigation is implemented.
    ThreeDFly,
    /// `3DFORBIT`: free 3D orbit: no orbit controller is implemented.
    ThreeDForbit,
    /// `3DMESH`: 3D mesh: no free-form mesh creation model.
    ThreeDMesh,
    /// `3DMOVE`: 3D move: no 3D move gizmo.
    ThreeDMove,
    /// `3DORBIT`: **alias of `ORBIT`**: dispatches to the same typed
    /// `{yaw, pitch}` camera handler (no second orbit engine). The bare form is
    /// the same payload refusal `ORBIT` gives; there is still no interactive
    /// mouse orbit controller.
    ThreeDOrbit,
    /// `3DORBITCTR`: 3D orbit center: no orbit-center model.
    ThreeDOrbitCtr,
    /// `-3DOSNAP`: 3D object snap: no 3D object-snap model.
    Dash3DOsnap,
    /// `3DOSNAP`: 3D object snap: no 3D object-snap model.
    ThreeDObjectSnap,
    /// `3DPAN`: **alias of `PAN`**: dispatches to the same world-space camera
    /// delta handler (a 2D plan pan is its z-0 special case, so the handler
    /// already works in 3D). No second navigation engine.
    ThreeDPan,
    /// `3DPOLY`: 3D polyline: no 3D polyline entity model.
    ThreeDPoly,
    /// `3DPRINT`: 3D print: no 3D print model.
    ThreeDPrint,
    /// `3DPRINTSERVICE`: 3D print service: no STL export or print service.
    ThreeDPrintService,
    /// `3DROTATE`: 3D rotate: no 3D rotate gizmo.
    ThreeDRotate,
    /// `3DSCALE`: 3D scale: no 3D scale gizmo.
    ThreeDScale,
    /// `3DSWIVEL`: 3D swivel: no swivel navigation is implemented.
    ThreeDSwivel,
    /// `3DWALK`: 3D walk: no walk navigation is implemented.
    ThreeDWalk,
    /// `3DZOOM`: 3D zoom: no perspective 3D zoom navigation.
    ThreeDZoom,

    // Wave 12: file/import/export/extension commands. Every name is a stable
    // named refusal (Viewer-legal).
    /// `3DSIN`: 3DS import is not implemented.
    ThreeDsIn,
    /// `ACISIN`: ACIS (SAT) import is not implemented.
    AcisIn,
    /// `ACISOUT`: ACIS (SAT) export is not implemented.
    AcisOut,
    /// `BMPOUT`: raster BMP export is not implemented; use PLOT for vector SVG/PDF.
    BmpOut,
    /// `JPGOUT`: raster JPEG export is not implemented; use PLOT for vector SVG/PDF.
    JpgOut,
    /// `PNGOUT`: raster PNG export is not implemented; use PLOT for vector SVG/PDF.
    PngOut,
    /// `TIFOUT`: raster TIFF export is not implemented; use PLOT for vector SVG/PDF.
    TifOut,
    /// `WMFIN`: Windows metafile import is not implemented.
    WmfIn,
    /// `WMFOUT`: Windows metafile export is not implemented.
    WmfOut,
    /// `IGESIMPORT`: IGES import is not implemented.
    IgesImport,
    /// `IGESEXPORT`: IGES export is not implemented.
    IgesExport,
    /// `STLOUT`: STL export is not implemented.
    StlOut,
    /// `IMPORT`: the generic IMPORT picker is not implemented.
    ImportFile,
    /// `EXPORTTOAUTOCAD`: exporting to another AutoCAD version is not implemented.
    ExportToAutoCad,
    /// `DWGCONVERT`: batch DWG conversion is not implemented.
    DwgConvert,
    /// `PLT2DWG`: HPGL (PLT) import is not implemented.
    Plt2Dwg,
    /// `DXBIN`: DXB import is not implemented.
    DxbIn,
    /// `APPLOAD`: no plug-in/application loader model.
    AppLoad,
    /// `ARX`: no ObjectARX loader model.
    Arx,
    /// `NETLOAD`: no .NET application loader model.
    NetLoad,
    /// `VBAIDE`: no VBA IDE model.
    VbaIde,
    /// `VBALOAD`: no VBA loader model.
    VbaLoad,
    /// `VBARUN`: no VBA runtime.
    VbaRun,
    /// `VBAUNLOAD`: no VBA runtime.
    VbaUnload,
    /// `SCRIPT`: no script-file runner.
    Script,

    // Wave 13: 2D/annotation/table/page-setup surfaces.
    /// `PAGESETUP`: bare reports stored plot settings; `Layout(PageSetup)` writes
    /// an authored page setup; `PageSetupApply|PageSetupModify|PageSetupSave|
    /// PageSetupRename|PageSetupDelete` run the named-library forms (Work-only).
    PageSetup,
    /// `-PAGESETUP`: the command-line spelling of the same report/write.
    DashPageSetup,
    /// `PSETUPIN`: with a typed `Layout(PageSetupIn)` payload, copy a stored page
    /// setup between layouts of this drawing (Work-only); there is no
    /// cross-drawing transfer in this build.
    PageSetupIn,
    /// `-PSETUPIN`: the command-line spelling of the same page-setup copy.
    DashPageSetupIn,
    /// `PLOTSTYLE`: named plot styles are NOT IMPLEMENTED (no CTB/STB table).
    PlotStyleList,
    /// `-PLOTSTYLE`: the command-line spelling of the unsupported plot-style list.
    DashPlotStyleList,
    /// `CONVERTPSTYLES`: plot-style conversion is NOT IMPLEMENTED (no CTB/STB model).
    ConvertPlotStyles,
    /// `CONVERTCTB`: CTB conversion is NOT IMPLEMENTED (no CTB/STB model).
    ConvertCtb,
    /// `CONVERTPOLY`: read-only report that this build stores one LWPOLYLINE representation; no legacy polyline conversion is performed.
    ConvertPoly,
    /// `CONVERT`: generic object conversion is NOT IMPLEMENTED.
    ConvertGeneric,
    /// `TABLE`: writes one empty table grid (Work-only).
    TableCreate,
    /// `-TABLE`: the command-line spelling of the same table creation (Work-only).
    DashTable,
    /// `TABLEDIT`: rewrites one selected table's cell text or its merge spans
    /// (Work-only).
    TableEdit,
    /// `TABLEEXPORT`: writes one table's grid to CSV via the host file channel
    /// (typed `TABLEEXPORT <path.csv>`); the drawing is not written.
    TableExport,
    /// `BOMEXPORT <path.csv>`: writes the active sheet BOM rows to a CSV file
    /// through the host file channel; the file is written, the drawing is not.
    BomExport,
    /// `DESIGNTABLEEXPORT <path.csv>`: write the parameter × configuration design table as CSV (no document write).
    DesignTableExport,
    /// `DESIGNTABLEIMPORT <path.csv>`: import a design-table CSV into configurations/overrides (Work-only).
    DesignTableImport,
    /// `WELDCUTLISTEXPORT <path.csv>`: writes the derived weldment cut-list rows (as the paper `WELDCUTLIST`) as CSV; Work-only.
    WeldCutListExport,
    /// `MATLISTEXPORT <path.csv>`: writes the material-list rows (as the paper `MATLIST`) as CSV; Work-only.
    MatListExport,
    /// `SHEETLISTEXPORT <path.csv>`: writes the sheet-list rows (as the paper `SHEETLIST`) as CSV; Work-only.
    SheetListExport,
    /// `REVISIONTABLEEXPORT <path.csv>`: writes the revision rows (as the paper `REVISIONTABLE`) as CSV; Work-only.
    RevisionTableExport,
    /// `BIMEXPORT <path.csv>`: writes every BIM component row of the open document as CSV.
    BimExport,
    /// `LOADFAMILY <path.rfa>`: read one Revit family's `PartAtom` metadata and
    /// merge every named type into the document's BIM definition table (Work-only).
    LoadFamily,
    /// `LOADFAMILYTYPE <path.rfa> <type-name>`: the same import for one exactly
    /// named family type (Work-only).
    LoadFamilyType,
    /// `LOADFAMILYGEOM <path.rfa|rvt>`: import one Revit family/model file's
    /// real geometry into the open document as a local block definition plus
    /// one model-space INSERT (Work-only).
    LoadFamilyGeom,
    /// `LINKIFC <path.ifc>`: link one IFC model from host-read bytes into the
    /// open document (Work-only).
    LinkIfc,
    /// `LINKIFCMODEL <path.ifc>`: the same IFC link for the model-only form
    /// (Work-only).
    LinkIfcModel,
    /// `LINKREVIT <path.rvt|rte>`: link one Revit model from host-read bytes
    /// into the open document (Work-only).
    LinkRevit,
    /// `LINKREVITMODEL <path.rvt|rte>`: the same Revit link for the
    /// model-only form (Work-only).
    LinkRevitModel,
    /// `DATAEXTRACTION <path.csv>`: writes the top-level `INSERT` wide table
    /// (fixed columns plus one per attribute tag) as CSV; the drawing is not written.
    DataExtraction,
    /// `TABLESTYLE`: reports or rewrites the selected table's style snapshot and
    /// re-resolves the cells that inherit it (Work-only).
    TableStyleList,
    /// `TINSERT`: inserting a block in a table cell is NOT IMPLEMENTED (no block-in-cell model).
    TableInsert,
    /// `MATCHCELL`: copies one selected table cell's style onto other cells
    /// (Work-only).
    MatchCell,
    /// `FIELD`: fields are imported as static text only; no field model, evaluation or update is implemented.
    Field,
    /// `RTEXT`: remote text is NOT IMPLEMENTED (no RTEXT model).
    RText,
    /// `RTEDIT`: remote text is NOT IMPLEMENTED (no RTEXT model).
    RTextEdit,
    /// `SPELL`: no spell-check dictionary or model is implemented.
    Spell,
    /// `SUPERHATCH`: image/block-based super-hatching is NOT IMPLEMENTED.
    SuperHatch,
    /// `ALIGNSPACE`: viewport alignment is NOT IMPLEMENTED (no viewport alignment API).
    AlignSpace,
    /// `VPSYNC`: viewport synchronization is NOT IMPLEMENTED (no viewport group model).
    VpSync,
    /// `LAYTRANS`: layer translation standards are NOT IMPLEMENTED.
    LayTrans,

    // Wave 14: the seven primitive families create exact bodies (ADR-0036
    // phase C1, Work-only); the rest are stable named refusals (Viewer-legal).
    /// `BOX`: creates one exact `Body3d` from two opposite 3D corners, or from
    /// AutoCAD's `Center`/`Cube`/`Length` constructions (payload
    /// [`crate::CommandPayload::Solid`]; plan points take their base z from the
    /// session `ELEV`) (Work-only).
    Box,
    /// `CONE`: creates one exact `Body3d` from a base centre, radius and top
    /// point, or from a plan base circle (`Diameter`/`2P`/radius) plus the
    /// `Top radius` frustum field and a height (Work-only).
    Cone,
    /// `CYLINDER`: creates one exact `Body3d` from base centre, radius and top,
    /// or from a plan base circle (`Diameter`/`2P`/radius) plus a height
    /// (Work-only).
    Cylinder,
    /// `SPHERE`: creates one exact `Body3d` from centre and radius point, a plan
    /// centre plus `Diameter`, or `2P` (two 3D diameter endpoints) (Work-only).
    Sphere,
    /// `TORUS`: creates one exact `Body3d` from centre, major and minor point,
    /// or from a plan ring (`Diameter`/`2P`/radius) plus a tube radius,
    /// tube `Diameter` or tube `2Point` (Work-only).
    Torus,
    /// `WEDGE`: creates one exact `Body3d` from two base corners and a height
    /// point, or from the same `Center`/`Cube`/`Length` set as `BOX` (Work-only).
    Wedge,
    /// `PYRAMID`: an exact `Body3d` from two base corners and an apex, or from the
    /// typed n-gon base (`PYRAMID [INSCRIBED|CIRCUMSCRIBED] <sides> …`), reusing
    /// the `POLYGON` ring; `Edge` and base-from-polygon prompts stay interactive.
    Pyramid,
    /// `POLYSOLID`: 3D solid primitives are not implemented.
    PolySolid,
    /// `EXTRUDE`: one closed planar profile into a new exact solid (Work-only).
    Extrude,
    /// `FOLLOWME`: sweep a closed profile along an open path (Work-only).
    FollowMe,
    /// `RECTANGROTATED`: SketchUp's three-click rotated rectangle (Work-only).
    RectangRotated,
    /// `PIE`: a centre plus a sampled arc as one closed polyline (Work-only).
    Pie,
    /// `PAINT`: one material on the selection (Work-only, one table write).
    Paint,
    /// `MATERIALS`: the read-only material report (the command-level browser).
    Materials,
    /// `MATBROWSEROPEN`: the client opens the chrome-local Materials Browser;
    /// over IPC this answers the same read-only document-material report as
    /// `MATERIALS` (never a write).
    Matbrowseropen,
    /// `MATEDITOROPEN`: the client opens the chrome-local Materials Editor;
    /// over IPC this answers the same read-only document-material report as
    /// `MATERIALS` (never a write).
    Mateditoropen,
    /// `REVOLVE`: one selected closed profile revolved into a new exact solid.
    Revolve,
    /// `SWEEP`: 3D sweep is not implemented.
    Sweep,
    /// `LOFT`: 3D loft is not implemented.
    Loft,
    /// `INTERSECT`: keeps the common volume of >=2 selected solid bodies
    /// (Work-only, real background job; ADR-0036 phase C2).
    Intersect,
    /// `UNION`: combines >=2 selected solid bodies into one (Work-only,
    /// background job).
    Union,
    /// `SUBTRACT`: removes every later selected body from the first (Work-only,
    /// background job).
    Subtract,
    /// `SLICE`: no 3D slicing model.
    Slice,
    /// `THICKEN`: no surface-to-solid model.
    Thicken,
    /// `PRESSPULL`: no press/pull model.
    PressPull,
    /// `IMPRINT`: no 3D imprint model.
    Imprint,
    /// `OFFSETEDGE`: no 3D face/edge offset model.
    OffsetEdge,
    /// `CHAMFEREDGE`: cuts one edge of the selected exact solid body with the
    /// P2.0 planar chamfer (Work-only; ADR-0036).
    ChamferEdge,
    /// `SHELL`: hollows one axis-aligned exact box (open top; exact booleans).
    Shell,
    /// `EXTRUDECUT [<depth> | SYMMETRIC <total>]`: extrudes the selected closed
    /// planar profile through or blind into the selected exact solid and
    /// subtracts the exact cutter (Work-only).
    ExtrudeCut,
    /// `HOLE <x> <y> <diameter> <depth|THROUGH>`: cuts one simple vertical
    /// cylinder into the selected exact solid body from its top bound (Work-only).
    Hole,
    /// `FILLETEDGE`: rounds one edge of the selected exact solid (Work-only; ADR-0036).
    FilletEdge,
    /// `EDGE`: no 3D face-edge visibility model.
    Edge,
    /// `XEDGES`: extracts the stored display edges of the selected bodies as
    /// real `AcDbLine` rows (Work-only; one transaction / one undo step).
    /// `EDGE` above remains the unrelated (unimplemented) visibility model.
    Xedges,
    /// `MIRROR3D X|Y|Z`: reflect the selection across the world plane
    /// `x`/`y`/`z = 0`, keeping the source (copy semantics, MIRRTEXT on).
    Mirror3D,
    /// `ROTATE3D X|Y|Z <deg>`: rotate the selection in place about the world
    /// axis through a base point (origin for the typed line).
    Rotate3D,

    // Wave 15: stable named refusals (Viewer-legal).
    /// `SURFBLEND`: surface blending is not implemented.
    SurfBlend,
    /// `SURFEXTEND`: surface extension is not implemented.
    SurfExtend,
    /// `SURFEXTRACTCURVE`: surface curve extraction is not implemented.
    SurfExtractCurve,
    /// `SURFFILLET`: surface filleting is not implemented.
    SurfFillet,
    /// `SURFNETWORK`: surface network creation is not implemented.
    SurfNetwork,
    /// `SURFOFFSET`: surface offset is not implemented.
    SurfOffset,
    /// `SURFPATCH`: surface patching is not implemented.
    SurfPatch,
    /// `SURFSCULPT`: surface sculpting is not implemented.
    SurfSculpt,
    /// `SURFTRIM`: surface trimming is not implemented.
    SurfTrim,
    /// `SURFUNTRIM`: surface untrimming is not implemented.
    SurfUntrim,
    /// `MESH`: free-form mesh creation is not implemented.
    MeshCreate,
    /// `MESHCAP`: mesh capping is not implemented.
    MeshCap,
    /// `MESHCOLLAPSE`: mesh collapse is not implemented.
    MeshCollapse,
    /// `MESHCREASE`: mesh creasing is not implemented.
    MeshCrease,
    /// `MESHEXTRUDE`: mesh extrusion is not implemented.
    MeshExtrude,
    /// `MESHMERGE`: mesh merge is not implemented.
    MeshMerge,
    /// `MESHOPTIONS`: no mesh tessellation options model.
    MeshOptions,
    /// `MESHPRIMITIVEOPTIONS`: no mesh primitive options model.
    MeshPrimitiveOptions,
    /// `MESHREFINE`: mesh refinement is not implemented.
    MeshRefine,
    /// `MESHREPAIR` (ADR-0061 P-MESH-1b): orientation-repair the one selected
    /// closed mesh (Work-only; background job).
    MeshRepair,
    /// `MESHREBUILD` (ADR-0061 P-MESH-1b): rebuild the one selected closed mesh
    /// from its winding numbers (Work-only; background job).
    MeshRebuild,
    /// `MESHSMOOTH`: mesh smoothing conversion is not implemented.
    MeshSmooth,
    /// `MESHSMOOTHLESS`: no mesh smoothness level model.
    MeshSmoothLess,
    /// `MESHSMOOTHMORE`: no mesh smoothness level model.
    MeshSmoothMore,
    /// `MESHSPIN`: mesh edge spin is not implemented.
    MeshSpin,
    /// `MESHSPLIT`: mesh face split is not implemented.
    MeshSplit,
    /// `MESHUNCREASE`: mesh uncreasing is not implemented.
    MeshUncrease,

    // Wave 16: image report/write (see app_extended_w16_reports /
    // app_drawing::image_edit) plus its named refusals (Viewer-legal).
    /// `IMAGE`: read-only report of every stored raster image (writes nothing).
    Image,
    /// `-IMAGE`: the same read-only raster-image report with dash codes.
    DashImage,
    /// `IMAGEATTACH`: writes one raster image entity (Work-only).
    ImageAttach,
    /// `IMAGECLIP`: writes the selected image's pixel-space clip (Work-only).
    ImageClip,
    /// `IMAGEADJUST`: writes the selected image's brightness/contrast/fade/
    /// monochrome display transfer (Work-only).
    ImageAdjust,
    /// `-IMAGEADJUST`: the same display-transfer write with dash codes
    /// (Work-only).
    DashImageAdjust,
    /// `IMAGEQUALITY`: no image display-quality model.
    ImageQuality,
    /// `IMAGEAPP`: no external image-editor association model.
    ImageApp,
    /// `IMAGEASYNCWAIT`: no asynchronous image loading model.
    ImageAsyncWait,
    /// `IMAGEEDIT`: no external image-editor model.
    ImageEdit,
    /// `CLASSICIMAGE`: no image manager; use IMAGE.
    ClassicImage,
    /// `PDFATTACH`: PDF underlays are not implemented.
    PdfAttach,
    /// `-PDFATTACH`: PDF underlays are not implemented.
    DashPdfAttach,
    /// `PDFCLIP`: no PDF underlay clip model.
    PdfClip,
    /// `PDFLAYERS`: no PDF underlay layer model.
    PdfLayers,
    /// `PDFADJUST`: no PDF underlay adjustment model.
    PdfAdjust,
    /// `PDFIMPORT`: PDF geometry import is not implemented.
    PdfImport,
    /// `-PDFIMPORT`: PDF geometry import is not implemented.
    DashPdfImport,
    /// `PDFSHXTEXT`: PDF SHX text conversion is not implemented.
    PdfShxText,
    /// `-PDFSHXTEXT`: PDF SHX text conversion is not implemented.
    DashPdfShxText,
    /// `DGNATTACH`: DGN underlays are not implemented.
    DgnAttach,
    /// `-DGNATTACH`: DGN underlays are not implemented.
    DashDgnAttach,
    /// `DGNCLIP`: no DGN underlay clip model.
    DgnClip,
    /// `DGNLAYERS`: no DGN underlay layer model.
    DgnLayers,
    /// `DGNADJUST`: no DGN underlay adjustment model.
    DgnAdjust,

    /// `SHP2BLK` (Work-only): selected SHAPE rows → per-glyph block definitions
    /// of their outline polylines plus one INSERT per source, sources deleted in
    /// one transaction. Contract: `crate::app_drawing::shape`.
    Shp2Blk,

    /// `XCLIP` (Work-only): store or toggle a display-only clip boundary on the one selected INSERT.
    Xclip,
    /// `POINTCLOUDATTACH` (Work-only): host-read point-cloud bytes decoded on a worker, embedded as a resource, and attached as one `AcDbPointCloud`.
    PointCloudAttach,
    /// `-POINTCLOUDATTACH`: the command-line spelling of `POINTCLOUDATTACH`.
    DashPointCloudAttach,

    // ADR-0056 (2026-11-24): the action recorder's seven command-line names
    // live in the semantic submodule `ActionRecorderCommandId`.
    /// The action-recorder command-line selectors.
    ActionRecorder(ActionRecorderCommandId),
    /// `ADCINSERT <path> <kind> <name>` (Work-only): copy one ordinary block
    /// definition and its dependencies from a user-named drawing into the
    /// current drawing in one transaction. Contract: `crate::design_center_insert`.
    AdcInsert,
    // Waves 17-24: 197 named refusals (action macros, palettes, hyperlinks, LISP,
    // lights/materials/constraints, data extraction, DWF/DGN, markup, GIS, compare,
    // sheet sets); selectors/reasons live in `refusal_names.rs`, all Viewer-legal.
    /// `EXPLODEASSEMBLY`: move selected INSERT components radially (Work-only).
    ExplodeAssembly,
    /// `Refusal(name)`: one Wave 17-24 feature with no model in this build.
    Refusal(RefusalId),
    /// `INTERFERE` (Work-only): pairwise exact interference report of the selected
    /// 2..=8 closed bodies, optionally creating one exact intersection solid per
    /// overlapping pair (`ToolParameter::InterfereCreate`). Contract:
    /// `crate::app_interference::interfere`.
    Interfere,
    /// `CONVTOMESH` (Work-only): convert the selected whole model-space 3D
    /// bodies into `AcDbSubDMesh` rows, replacing the source body rows in one
    /// transaction / one undo step. The mesh is never written back as an exact
    /// B-Rep. Contract: `crate::app_convtomesh`.
    ConvertToMesh,
}

impl ExtendedCommandId {}
