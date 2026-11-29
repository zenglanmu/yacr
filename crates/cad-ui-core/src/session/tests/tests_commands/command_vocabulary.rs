//! Command vocabulary contracts: normalization and selector-table invariants.
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ExtendedCommandId, RefusalId};
macro_rules! command_selector_contract {
        ($($variant:ident => $selector:literal),+ $(,)?) => {
            const EXPECTED_COMMAND_COUNT: usize = [$(stringify!($variant)),+].len();
            const ALL_COMMAND_IDS: &[CommandId] = &[$(CommandId::$variant),+];
            const EXPECTED_LEN: usize =
                EXPECTED_COMMAND_COUNT + ExtendedCommandId::ALL.len() + RefusalId::ALL.len();
            fn canonical_selector(id: CommandId) -> &'static str {
                match id {
                    $(CommandId::$variant => $selector,)+
                    CommandId::Extended(ext) => ext.selector(),
                }
            }
        };
    }
command_selector_contract! {
    OpenDrawing => "OPEN",
    NewDrawing => "NEW",
    CloseDrawing => "CLOSE",
    PlotDrawing => "PLOT",
    SaveDrawingAs => "SAVE",
    Export => "EXPORT",
    CancelLoading => "CANCEL",
    Pan => "PAN",
    Zoom => "ZOOM",
    FitDrawing => "FIT",
    ResetView => "RESETVIEW",
    ToggleLayer => "TOGGLELAYER",
    SetLayerVisibilities => "SETLAYERS",
    RestoreLayers => "RESTORELAYERS",
    LayerPrevious => "LAYERP",
    IsolateLayers => "LAYISO",
    LayOff => "LAYOFF",
    SwitchSpace => "SPACE",
    ModelSpace => "MODEL",
    Select => "SELECT",
    SelectAll => "SELECTALL",
    SelectSimilar => "SELECTSIMILAR",
    SelectInBox => "SELECTINBOX",
    Measure => "MEASURE",
    AreaObject => "AREA OBJECT",
    MassProp => "MASSPROP",
    MeasureGeom => "MEASUREGEOM",
    ConfirmMeasurement => "CONFIRM",
    CancelMeasurement => "CANCELMEASURE",
    Undo => "UNDO",
    Redo => "REDO",
    Resources => "RESOURCES",
    Diagnostics => "DIAGNOSTICS",
    AuditDrawing => "AUDIT",
    RecoverDrawing => "RECOVER",
    RecoverAllDrawings => "RECOVERALL",
    PurgeAecData => "PURGEAECDATA",
    ShowUrls => "SHOWURLS",
    SwitchBackend => "SWITCHBACKEND",
    Switch2d3d => "SWITCH2D3D",
    StandardView => "STANDARDVIEW",
    SetView => "SETVIEW",
    PlanView => "PLAN",
    Orbit => "ORBIT",
    SwitchProjection => "PROJECTION",
    SetMode => "MODE",
    CreateLine => "LINE",
    CreateXLine => "XLINE",
    CreateRay => "RAY",
    CreateCircle => "CIRCLE",
    CreateCircle2P => "CIRCLE 2P",
    CreateCircle3P => "CIRCLE 3P",
    CreateCircleDiameter => "CIRCLE D",
    CreateArc => "ARC",
    CreatePolyline => "PLINE",
    Wipeout => "WIPEOUT",
    CreateRectangle => "RECTANG",
    CreateEllipse => "ELLIPSE",
    CreatePolygon => "POLYGON",
    CreatePolygonCircumscribed => "POLYGON CIRCUMSCRIBED",
    CreatePoint => "POINT",
    CreateSpline => "SPLINE",
    InsertBlock => "INSERT",
    InsertComponent => "INSERTCOMPONENT",
    Mate => "MATE",
    DelMate => "DELMATE",
    MakeDrawing => "MAKEDRAWING",
    DrawTitle => "DRAWTITLE",
    DrawDim => "DRAWDIM",
    DrawBom => "DRAWBOM",
    FeatureEdit => "FEATUREEDIT",
    FeatureSuppress => "FEATURESUPPRESS",
    FeatureUnsuppress => "FEATUREUNSUPPRESS",
    DrawView => "DRAWVIEW",
    SectionView => "SECTIONVIEW",
    DetailView => "DETAILVIEW",
    DrawNote => "DRAWNOTE",
    NewSheet => "NEWSHEET",
    BomColumn => "BOMCOLUMN",
    Rollback => "ROLLBACK",
    RollForward => "ROLLFORWARD",
    BomRollup => "BOMROLLUP",
    StructuralMember => "STRUCTURALMEMBER",
    EndCap => "ENDCAP",
    Gusset => "GUSSET",
    WeldBead => "WELDBEAD",
    WeldProfile => "WELDPROFILE",
    BomDerived => "BOMDERIVED",
    EndTrim => "ENDTRIM",
    WeldSymbol => "WELDSYMBOL",
    BomTemplateSave => "BOMTEMPLATESAVE", BomTemplateApply => "BOMTEMPLATEAPPLY",
    BomTemplateDelete => "BOMTEMPLATEDELETE",
    BomSet => "BOMSET",
    BomDelete => "BOMDELETE",
    BomTemplate => "BOMTEMPLATE",
    DefineBlock => "BLOCK",
    CreateText => "TEXT",
    CreateMText => "MTEXT",
    CreateShape => "SHAPE",
    MLeader => "MLEADER",
    TextEdit => "TEXTEDIT",
    DimLinear => "DIMLINEAR",
    DimAligned => "DIMALIGNED",
    DimRotated => "DIMROTATED",
    DimSpace => "DIMSPACE",
    DimRadius => "DIMRADIUS",
    DimDiameter => "DIMDIAMETER",
    DimCenter => "DIMCENTER",
    DimAngular => "DIMANGULAR",
    DimOrdinate => "DIMORDINATE",
    DimBaseline => "DIMBASELINE",
    DimContinue => "DIMCONTINUE",
    Hatch => "HATCH",
    HatchPoint => "HATCHPOINT",
    Boundary => "BOUNDARY",
    HatchGenerateBoundary => "HATCHGENERATEBOUNDARY",
    HatchToBack => "HATCHTOBACK",
    Gradient => "GRADIENT",
    HatchEdit => "HATCHEDIT",
    MoveEntities => "MOVE",
    TrimEntity => "TRIM",
    ExtendEntity => "EXTEND",
    Break => "BREAK",
    Divide => "DIVIDE",
    Lengthen => "LENGTHEN",
    ScaleText => "SCALETEXT",
    Torient => "TORIENT",
    TCase => "TCASE",
    Txt2MText => "TXT2MTXT",
    TextToFront => "TEXTTOFRONT",
    ChamferLines => "CHAMFER",
    FilletLines => "FILLET",
    ChamferPolyline => "CHAMFER POLYLINE",
    FilletPolyline => "FILLET POLYLINE",
    RevisionCloud => "REVCLOUD",
    Reverse => "REVERSE",
    Pedit => "PEDIT",
    Oops => "OOPS",
    Overkill => "OVERKILL",
    BreakAtPoint => "BREAKATPOINT",
    ArrayRectangular => "ARRAYRECT",
    ArrayPolar => "ARRAYPOLAR",
    ArrayPath => "ARRAYPATH",
    AlignEntities => "ALIGN",
    StretchEntities => "STRETCH",
    EraseEntities => "ERASE",
    Join => "JOIN",
    ExplodeEntities => "EXPLODE",
    CopyEntities => "COPY",
    RotateEntities => "ROTATE",
    ScaleEntities => "SCALE",
    MirrorEntities => "MIRROR",
    Flip => "FLIP",
    Guide => "GUIDE",
    Material => "MATERIAL",
    CopyToClipboard => "COPYCLIP",
    CutToClipboard => "CUTCLIP",
    PasteFromClipboard => "PASTECLIP",
    PasteBlock => "PASTEBLOCK",
    PasteOriginalCoordinates => "PASTEORIG",
    CopyToClipboardBase => "COPYBASE",
    CutToClipboardBase => "CUTBASE",
    OffsetEntity => "OFFSET",
    SetActiveLayer => "SETACTIVELAYER",
    CreateLayer => "CREATELAYER",
    RenameLayer => "RENAMELAYER",
    DeleteLayer => "DELETELAYER",
    SetLayerProperty => "SETLAYERPROPERTY",
    LayCur => "LAYCUR",
    LayMCur => "LAYMCUR",
    LayFrz => "LAYFRZ",
    LayThw => "LAYTHW",
    LayLck => "LAYLCK",
    LayUlk => "LAYULK",
    SetByLayer => "SETBYLAYER",
    LayMCh => "LAYMCH",
    LayMrg => "LAYMRG",
    LayDel => "LAYDEL",
    LayerState => "LAYERSTATE",
    LayerPmode => "LAYERPMODE",
    SetLinetypeScale => "LTSCALE",
    LayWalk => "LAYWALK",
    SetEntityProperty => "SETENTITYPROPERTY",
    Param => "PARAM",
    ParamList => "-PARAMETERS",
    MatchProp => "MATCHPROP",
    GripStretch => "GRIPSTRETCH",
    ToggleHoverPreview => "HOVERPREVIEW",
    ToggleGrid => "GRID",
    ToggleSnapGrid => "SNAP",
    ToggleSnap => "OSNAP",
    SetSnapSpacing => "SNAPUNIT",
    SetPointDisplayMode => "PDMODE",
    SetPointDisplaySize => "PDSIZE",
    ToggleOrtho => "ORTHO",
    List => "LIST",
    Status => "STATUS",
    Fs => "FS",
    JustifyText => "JUSTIFYTEXT",
    TextScale => "TSCALE",
    TextAlignEdges => "TEXTALIGN",
    TextCount => "TCOUNT",
    TextCircle => "TCIRCLE",
    TextMask => "TEXTMASK",
    TextUnmask => "TEXTUNMASK",
    QSelect => "QSELECT",
    FilterSelect => "FILTER",
    GetSelection => "GETSEL",
    SelectMatchingProperties => "SSX",
    SelectCount => "SELECTCOUNT",
    FindReport => "-FIND",
    FindReplace => "FIND",
    HideObjects => "HIDEOBJECTS",
    IsolateObjects => "ISOLATEOBJECTS",
    UnisolateObjects => "UNISOLATEOBJECTS",
    ShowObjects => "SHOWOBJECTS",
    Purge => "PURGE",
    Rename => "RENAME",
    SetVar => "SETVAR",
    Time => "TIME",
    DbList => "DBLIST",
    TreeStat => "TREESTAT",
    MRedo => "MREDO",
    Multiple => "MULTIPLE",
    Donut => "DONUT",
    Solid => "SOLID",
    Helix => "HELIX",
    Mline => "MLINE",
    MlStyle => "MLSTYLE",
    Trex => "TREX",
    Extrim => "EXTRIM",
    Mpedit => "MPEDIT",
    DrawOrder => "DRAWORDER",
    Redraw => "REDRAW",
    RedrawAll => "REDRAWALL",
    Regen => "REGEN",
    RegenAll => "REGENALL",
    View => "VIEW",
    Scene => "SCENE",
    SectionPlane => "SECTIONPLANE",
    SoftenEdges => "SOFTENEDGES",
    Shadows => "SHADOWS",
    Fog => "FOG",
    Text3d => "TEXT3D",
    OuterShell => "OUTERSHELL",
    TrimSolid => "TRIMSOLID",
    SplitSolid => "SPLITSOLID",
    PositionCamera => "CAMERA", Walk => "WALK", LookAround => "LOOKAROUND",
    MatchPhoto => "MATCHPHOTO", Overlays => "OVERLAYS",
    ViewGo => "VIEWGO",
    ViewBack => "VIEWBACK",
    ViewForward => "VIEWFORWARD",
    VPoint => "VPOINT",
    Layout => "LAYOUT", LayoutMerge => "LAYOUTMERGE", LayoutWizard => "LAYOUTWIZARD",
    Vports => "VPORTS", VpMax => "VPMAX", VpMin => "VPMIN", VpClip => "VPCLIP",
    VpScale => "VPSCALE", LayVpi => "LAYVPI", Cvport => "CVPORT",
    DimStyle => "DIMSTYLE", DimTextEdit => "DIMTEDIT",
    DimEdit => "DIMEDIT", DimOverride => "DIMOVERRIDE",
    DimRegen => "DIMREGEN", DimDisassociate => "DIMDISASSOCIATE",
    QDim => "QDIM", DimJogLine => "DIMJOGLINE", DimBreak => "DIMBREAK",
    Group => "GROUP", Ungroup => "UNGROUP", GroupEdit => "GROUPEDIT",
    QLeader => "QLEADER", Leader => "LEADER", TextFit => "TEXTFIT",
    HatchSetBoundary => "HATCHSETBOUNDARY", HatchSetOrigin => "HATCHSETORIGIN",
    XdList => "XDLIST",
    Sketch => "SKETCH", Trace => "TRACE", Mocoro => "MOCORO", MStretch => "MSTRETCH",
    ViewRes => "VIEWRES", VisualStyle => "VSCURRENT", Ibl => "IBL", WipeoutFrame => "WIPEOUTFRAME",
    Linetype => "LINETYPE",
    // The bounded 2D in-place block-reference edit (2026-11-12): REFEDIT and
    // -REFEDIT begin a session, REFSET edits its working set and REFCLOSE saves
    // or discards. All four are Work-only; the last two also have typed option
    // argument forms (`REFSET ADD|REMOVE`, `REFCLOSE SAVE|DISCARD`).
    RefEdit => "REFEDIT", DashRefEdit => "-REFEDIT", RefSet => "REFSET", RefClose => "REFCLOSE",
}
#[test]
fn command_normalization_covers_every_variant() {
    assert_eq!(normalize_command(" open "), Some(CommandId::OpenDrawing));
    assert_eq!(normalize_command("FIT"), Some(CommandId::FitDrawing));
    assert_eq!(normalize_command("fit\n"), Some(CommandId::FitDrawing));
    assert_eq!(normalize_command("line"), Some(CommandId::CreateLine));
    // EXPORT is a canonical command of its own since ADR-0041 D2 (it used to be
    // a PLOT alias); PLOT/PRINT keep the vector plot.
    assert_eq!(normalize_command("export"), Some(CommandId::Export));
    assert_eq!(normalize_command("PLOT"), Some(CommandId::PlotDrawing));
    assert_eq!(normalize_command("PRINT"), Some(CommandId::PlotDrawing));
    // Contract: `canonical_selector` is an exhaustive `match` over `CommandId` with no wildcard arm, so a new variant cannot be added
    // without a selector here. Each variant must then appear in
    // `COMMAND_TABLE` exactly once (no missing row, no duplicate mapping).
    assert_eq!(
        EXPECTED_COMMAND_COUNT, 298,
        "the cad_app CommandId set changed; update COMMAND_TABLE and this contract"
    );
    assert_eq!(ALL_COMMAND_IDS.len(), EXPECTED_COMMAND_COUNT);
    for id in ALL_COMMAND_IDS {
        let name = canonical_selector(*id);
        assert_eq!(normalize_command(name), Some(*id), "{name}");
        assert_eq!(canonical_command_name(name), Some(name), "{name}");
        assert_eq!(
            COMMAND_TABLE
                .iter()
                .filter(|(_, mapped)| *mapped == *id)
                .count(),
            1,
            "{name} ({id:?}) must appear exactly once in COMMAND_TABLE"
        );
    }
    assert_eq!(COMMAND_TABLE.len() + REFUSAL_TABLE.len(), EXPECTED_LEN);
    // Every canonical selector maps to its command and is stable.
    for (name, id) in COMMAND_TABLE {
        assert_eq!(normalize_command(name), Some(*id), "{name}");
        assert_eq!(canonical_command_name(name), Some(*name), "{name}");
    }
    for rejected in ["", "BOGUS", "open fit", "OPENX", "SNAPX"] {
        assert_eq!(normalize_command(rejected), None, "{rejected:?}");
        assert_eq!(canonical_command_name(rejected), None, "{rejected:?}");
    }
}
#[test]
fn unknown_command_is_refused_before_any_host_change() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let before = session.snapshot(None, None, 0);
    let error = session.command("BOGUS").unwrap_err();
    assert!(error.contains("BOGUS"), "{error}");
    assert_eq!(session.snapshot(None, None, 0), before);
}
#[test]
fn payload_requiring_command_is_refused_explicitly_not_silently() {
    // A mapped command whose variant needs a payload still goes through the
    // funnel; the application layer refuses it explicitly (never a silent
    // empty success). `LINE` now starts the interactive tool, so this contract
    // is asserted with a command that is still payload-requiring.
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session.command("STANDARDVIEW").unwrap_err();
    assert!(!error.is_empty(), "an explicit refusal, not empty success");
}
#[test]
fn mtext_selector_is_admitted_and_starts_the_two_corner_tool() {
    // MTEXT is a real selector **and** a real interactive tool (2026-10-26): the
    // bare selector starts the two-corner capture — first corner (insertion
    // point), opposite corner (wrap width), then the terminal text step — exactly
    // like TEXT's bare selector starts its one-point tool. The payload path
    // (`CommandPayload::MText`) stays available for CLI/host IPC.
    assert_eq!(normalize_command("MTEXT"), Some(CommandId::CreateMText));
    assert_eq!(normalize_command(" mtext "), Some(CommandId::CreateMText));
    assert_eq!(canonical_command_name("MTEXT"), Some("MTEXT"));
    assert!(admissible_names().contains(&"MTEXT"));
    assert!(
        CommandId::CreateMText.requires_work_mode(),
        "MTEXT writes the database, so Viewer must refuse it"
    );
    // No `MT` abbreviation is admitted.
    assert_eq!(normalize_command("MT"), None);
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let (document, before) = {
        let c = session.core.controller.borrow();
        (c.document_id, c.drawing().unwrap())
    };
    session.command("MTEXT").expect("MTEXT starts the tool");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("the bare MTEXT selector starts a tool");
    assert_eq!(tool.key, "draw.mtext");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready, "no corner captured yet");
    assert!(
        !tool.awaiting_text,
        "the text prompt opens only once both corners are captured"
    );
    // Starting a tool writes nothing and opens no undo entry.
    let after = session.core.controller.borrow().drawing().unwrap();
    assert_eq!(after.revision(), before.revision());
    assert_eq!(after.entity_count(), before.entity_count());
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_undo(&document));
    }
}
#[test]
fn object_snap_selector_toggles_the_projected_session_flag_only() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let (document, before) = {
        let c = session.core.controller.borrow();
        (c.document_id, c.drawing().unwrap())
    };
    assert!(
        session.snapshot(None, None, 0).snap_enabled,
        "object snapping defaults on and is projected"
    );
    // The canonical selector flips the session flag. `SNAP` is AutoCAD's grid
    // snap (F9), a different feature with its own selector, so it must NOT flip
    // the object-snap switch.
    assert_eq!(normalize_command("SNAP"), Some(CommandId::ToggleSnapGrid));
    session.command("OSNAP").expect("OSNAP is admitted");
    assert!(!session.snapshot(None, None, 0).snap_enabled);
    assert!(
        session.command("snap").is_ok(),
        "SNAP is admitted, but as the grid-snap selector"
    );
    assert!(
        !session.snapshot(None, None, 0).snap_enabled,
        "SNAP must not be accepted as an object-snap selector"
    );
    assert!(
        session.snapshot(None, None, 0).snap_grid_enabled,
        "SNAP flips its own grid-snap flag instead"
    );
    // Session state only: no database revision, no undo entry.
    let after = session.core.controller.borrow().drawing().unwrap();
    assert_eq!(after.revision(), before.revision());
    assert_eq!(after.entity_count(), before.entity_count());
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_undo(&document));
        assert!(!c.application.can_redo(&document));
    }
}
#[test]
fn grid_selector_toggles_the_projected_display_flag_only() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let (document, before) = {
        let c = session.core.controller.borrow();
        (c.document_id, c.drawing().unwrap())
    };
    assert!(
        !session.snapshot(None, None, 0).grid_enabled,
        "display grid defaults off"
    );
    // The canonical selector flips the session flag. `SNAP` is AutoCAD's grid
    // snap (F9), a different feature with its own selector, so it must NOT be
    // accepted as the display-grid selector.
    assert_eq!(normalize_command("SNAP"), Some(CommandId::ToggleSnapGrid));
    session.command("GRID").expect("GRID is admitted");
    assert!(session.snapshot(None, None, 0).grid_enabled);
    assert!(
        session.command("snap").is_ok(),
        "SNAP is admitted, but as the grid-snap selector"
    );
    assert!(
        session.snapshot(None, None, 0).grid_enabled,
        "SNAP must not be accepted as the display-grid selector"
    );
    assert!(
        session.snapshot(None, None, 0).snap_grid_enabled,
        "SNAP flips its own grid-snap flag instead"
    );
    // GRID and OSNAP are independent session switches.
    assert!(
        session.snapshot(None, None, 0).snap_enabled,
        "flipping the grid must not flip object snapping"
    );
    // Session state only: no database revision, no undo entry and no write to
    // the persisted `view.overlays.grid` preference (the second gate).
    let after = session.core.controller.borrow().drawing().unwrap();
    assert_eq!(after.revision(), before.revision());
    assert_eq!(after.entity_count(), before.entity_count());
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_undo(&document));
        assert!(!c.application.can_redo(&document));
    }
    assert!(
        !session.settings().grid,
        "GRID is session state; the persisted overlay preference is untouched"
    );
}
#[test]
fn ortho_selector_toggles_the_projected_drafting_flag_only() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let (document, before) = {
        let c = session.core.controller.borrow();
        (c.document_id, c.drawing().unwrap())
    };
    assert!(
        !session.snapshot(None, None, 0).ortho_enabled,
        "ORTHO defaults off (AutoCAD's initial state) and is projected"
    );
    // The effective config's interaction leaves are what a preference write would
    // change; the settings snapshot also projects live session state, so it can no
    // longer stand in for "nothing was persisted".
    let interaction_before = session.core.config_snapshot().effective.interaction;
    // The canonical selector flips the session flag. `SNAP` is AutoCAD's grid
    // snap (F9), a different feature with its own selector, so it must NOT be
    // accepted as the ORTHO selector either.
    assert_eq!(normalize_command("SNAP"), Some(CommandId::ToggleSnapGrid));
    session.command("ORTHO").expect("ORTHO is admitted");
    assert!(session.snapshot(None, None, 0).ortho_enabled);
    assert!(
        session.command("snap").is_ok(),
        "SNAP is admitted, but as the grid-snap selector"
    );
    assert!(
        session.snapshot(None, None, 0).ortho_enabled,
        "SNAP must not be accepted as the ORTHO selector"
    );
    assert!(
        session.snapshot(None, None, 0).snap_grid_enabled,
        "SNAP flips its own grid-snap flag instead"
    );
    // ORTHO is independent of the other drafting switches.
    let status = session.snapshot(None, None, 0);
    assert!(status.snap_enabled, "flipping ORTHO must not flip OSNAP");
    assert!(!status.grid_enabled, "ORTHO must not flip grid (off)");
    // Session state only: no database revision, no undo entry and no persisted
    // preference write (there is no ORTHO preference at all).
    let after = session.core.controller.borrow().drawing().unwrap();
    assert_eq!(after.revision(), before.revision());
    assert_eq!(after.entity_count(), before.entity_count());
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_undo(&document));
        assert!(!c.application.can_redo(&document));
    }
    assert_eq!(
        session.core.config_snapshot().effective.interaction,
        interaction_before,
        "ORTHO is session state; the selector writes no persisted preference"
    );
    // ...and it toggles back off with the same selector.
    session.command("ortho").expect("ORTHO is case-insensitive");
    assert!(!session.snapshot(None, None, 0).ortho_enabled);
}
#[test]
fn matchprop_is_admitted_with_its_autocad_alias() {
    // MATCHPROP is the selection-based property painter: the bare selector is
    // its whole input (`CommandPayload::None`), so it is admitted like any other
    // name-only command and advertised through `admissible_names()` — the list
    // the chrome reads instead of a hand-written mirror.
    assert_eq!(normalize_command("MATCHPROP"), Some(CommandId::MatchProp));
    assert_eq!(canonical_command_name("matchprop"), Some("MATCHPROP"));
    // AutoCAD's default abbreviation resolves onto the same `CommandId`.
    assert_eq!(normalize_command("MA"), Some(CommandId::MatchProp));
    assert_eq!(canonical_command_name(" ma "), Some("MATCHPROP"));
    assert!(admissible_names().contains(&"MATCHPROP"));
    assert!(admissible_names().contains(&"MA"));
    // It is neither a measurement selector nor a zoom step, so no earlier lookup
    // table can shadow it.
    assert_eq!(measurement_selector_kind("MATCHPROP"), None);
    assert_eq!(zoom_step_factor("MATCHPROP"), None);
    // Work-only like the other edits: Viewer refuses it at the command layer.
    assert!(CommandId::MatchProp.requires_work_mode());
}
#[test]
fn fillet_polyline_and_chamfer_polyline_are_selection_based_work_only_selectors() {
    // AutoCAD reaches the two **Polyline modes** through the `Polyline`
    // sub-option of the FILLET/CHAMFER object prompt. The fixed-step capture
    // cannot express "pick the first object *or* the Polyline option", so each
    // mode is its own multi-word, selection-based selector with
    // `CommandPayload::None` and no interactive tool.
    for (selector, id) in [
        ("FILLET POLYLINE", CommandId::FilletPolyline),
        ("CHAMFER POLYLINE", CommandId::ChamferPolyline),
    ] {
        assert_eq!(normalize_command(selector), Some(id), "{selector}");
        assert_eq!(
            normalize_command(&selector.to_ascii_lowercase()),
            Some(id),
            "{selector} is case-insensitive"
        );
        assert_eq!(canonical_command_name(selector), Some(selector));
        assert_eq!(command_name(id), Some(selector));
        assert!(admissible_names().contains(&selector), "{selector}");
        // Neither a measurement selector nor a zoom step can shadow it.
        assert_eq!(measurement_selector_kind(selector), None, "{selector}");
        assert_eq!(zoom_step_factor(selector), None, "{selector}");
        // A canonical selector, never an alias of the two-line command.
        assert!(
            !COMMAND_ALIASES.iter().any(|(alias, _)| *alias == selector),
            "{selector} must be canonical, not an alias"
        );
        // The multi-word name is not an argument form either: the vocabulary
        // must not split it into `FILLET`/`CHAMFER` + `POLYLINE`.
        assert_eq!(typed_command_argument(selector), None, "{selector}");
        // It writes the database, so Viewer must refuse it.
        assert!(id.requires_work_mode(), "{selector} must be Work-only");
    }
    // The two-line commands keep their own selectors: the polyline modes are
    // distinct names, never aliases that would reroute a two-line edit.
    assert_eq!(normalize_command("FILLET"), Some(CommandId::FilletLines));
    assert_eq!(normalize_command("CHAMFER"), Some(CommandId::ChamferLines));
    // The bare selector is a real, advertised name whose whole input is the
    // selection: an empty selection is an explicit refusal (never a silent
    // success) and no draw tool is started.
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session.command("FILLET POLYLINE").unwrap_err();
    assert!(
        error.contains("fillet.polyline_"),
        "the refusal names its code: {error}"
    );
    assert_eq!(session.snapshot(None, None, 0).tool, None);
}
#[test]
fn gripstretch_is_admitted_but_its_bare_form_is_refused_without_a_fabricated_drag() {
    // GRIPSTRETCH is the **payload path of a pointer gesture**: `GripStretch
    // { id, to }` carries the handle resolved at pick time and the world point the
    // drag resolved to. No gesture exists yet (no grip markers, no host arming,
    // no pointer routing), so nothing produces that payload — and the typed
    // command line cannot either: the bare selector carries no handle.
    assert_eq!(
        normalize_command("GRIPSTRETCH"),
        Some(CommandId::GripStretch)
    );
    assert_eq!(canonical_command_name(" gripstretch "), Some("GRIPSTRETCH"));
    assert!(admissible_names().contains(&"GRIPSTRETCH"));
    // Neither a measurement selector nor a zoom step can shadow it, and it is
    // Work-only because it writes the database and records history.
    assert_eq!(measurement_selector_kind("GRIPSTRETCH"), None);
    assert_eq!(zoom_step_factor("GRIPSTRETCH"), None);
    assert!(CommandId::GripStretch.requires_work_mode());
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let (document, before) = {
        let c = session.core.controller.borrow();
        (c.document_id, c.drawing().unwrap())
    };
    // The bare selector is a real, advertised name, and the application refuses it
    // **explicitly**: no drag is fabricated from a missing payload.
    let error = session.command("GRIPSTRETCH").unwrap_err();
    assert!(!error.is_empty(), "an explicit refusal, not empty success");
    assert!(error.contains("GRIPSTRETCH"), "{error}");
    // It must not start a draw tool either (a `BeginDraw` route would fabricate
    // the missing handle through a capture no gesture asked for).
    assert_eq!(
        session.snapshot(None, None, 0).tool,
        None,
        "GRIPSTRETCH must not start a draw tool"
    );
    let after = session.core.controller.borrow().drawing().unwrap();
    assert_eq!(after.revision(), before.revision());
    assert_eq!(after.entity_count(), before.entity_count());
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_undo(&document));
        assert!(!c.application.can_redo(&document));
    }
}
#[test]
fn chamfer_edge_routes_to_its_one_pick_tool_and_the_host_refuses_without_a_modeler() {
    // ADR-0036 P2.0: CHAMFEREDGE is a real one-pick tool now, routed through
    // `BeginDraw(ChamferEdge)`. This synthetic session has no solid modeler, so
    // the host's tool-start gate answers the stable capability refusal **before**
    // any capture is armed — the proof that the route reached the host instead of
    // the old named-refusal arm.
    assert_eq!(
        normalize_command("CHAMFEREDGE"),
        Some(CommandId::Extended(ExtendedCommandId::ChamferEdge))
    );
    assert!(admissible_names().contains(&"CHAMFEREDGE"));
    assert!(CommandId::Extended(ExtendedCommandId::ChamferEdge).requires_work_mode());
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session.command("CHAMFEREDGE").unwrap_err();
    assert!(
        error.contains("unsupported-runtime: solid-modeler"),
        "the router started the tool, whose start gate refused by name: {error}"
    );
    assert_eq!(
        session.snapshot(None, None, 0).tool,
        None,
        "a refused start arms no capture"
    );
}
#[test]
fn press_pull_routes_to_its_one_pick_tool_and_the_host_refuses_without_a_modeler() {
    // PRESSPULL graduated in 2026-11-25: it is the same one-pick shape as
    // CHAMFEREDGE, routed through `BeginDraw(PressPull)`. This synthetic session
    // has no solid modeler, so the host's tool-start gate answers the stable
    // capability refusal before any capture is armed.
    assert_eq!(
        normalize_command("PRESSPULL"),
        Some(CommandId::Extended(ExtendedCommandId::PressPull))
    );
    assert!(admissible_names().contains(&"PRESSPULL"));
    assert!(CommandId::Extended(ExtendedCommandId::PressPull).requires_work_mode());
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session.command("PRESSPULL").unwrap_err();
    assert!(
        error.contains("unsupported-runtime: solid-modeler"),
        "the router started the tool, whose start gate refused by name: {error}"
    );
    assert_eq!(
        session.snapshot(None, None, 0).tool,
        None,
        "a refused start arms no capture"
    );
}
#[test]
fn the_layer_table_selectors_and_the_newlayer_synonym_are_admitted() {
    // The three structural layer commands are canonical selectors with a real
    // `CommandId`, and all three are Work-only like every other database write.
    for (selector, id) in [
        ("CREATELAYER", CommandId::CreateLayer),
        ("RENAMELAYER", CommandId::RenameLayer),
        ("DELETELAYER", CommandId::DeleteLayer),
    ] {
        assert_eq!(normalize_command(selector), Some(id), "{selector}");
        assert_eq!(canonical_command_name(selector), Some(selector));
        assert!(admissible_names().contains(&selector), "{selector}");
        assert!(id.requires_work_mode(), "{id:?} must be Work-only");
    }
    // `NEWLAYER` is the project's word synonym for create (there is no AutoCAD
    // command of that name); it only normalizes onto the canonical selector.
    assert_eq!(normalize_command("NEWLAYER"), Some(CommandId::CreateLayer));
    assert_eq!(canonical_command_name(" newlayer "), Some("CREATELAYER"));
    // A bare structural selector carries no name, so the application layer
    // refuses it explicitly (the panel/IPC path supplies the payload).
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    assert!(session.command("CREATELAYER").is_err());
}

#[test]
fn layoff_is_admitted_and_layon_is_the_restore_alias() {
    // LAYOFF is LAYISO's sibling: a canonical selector with a real `CommandId`,
    // payload-free (the selection is the input) and **not** Work-only — it is a
    // session view operation, so a Viewer may turn layers off.
    assert_eq!(normalize_command("LAYOFF"), Some(CommandId::LayOff));
    assert_eq!(normalize_command(" layoff "), Some(CommandId::LayOff));
    assert_eq!(canonical_command_name("LAYOFF"), Some("LAYOFF"));
    assert!(admissible_names().contains(&"LAYOFF"));
    assert!(
        !CommandId::LayOff.requires_work_mode(),
        "LAYOFF is session view state, not a database edit"
    );
    // It is neither a measurement selector nor a zoom step, so no earlier lookup
    // table can shadow it.
    assert_eq!(measurement_selector_kind("LAYOFF"), None);
    assert_eq!(zoom_step_factor("LAYOFF"), None);
    // LAYON carries **no** `CommandId`: it is an alias of the one "clear every
    // override" path (`RESTORELAYERS`), exactly like LAYUNISO.
    assert_eq!(normalize_command("LAYON"), Some(CommandId::RestoreLayers));
    assert_eq!(canonical_command_name("LAYON"), Some("RESTORELAYERS"));
    assert!(admissible_names().contains(&"LAYON"));
    assert_eq!(command_name(CommandId::LayOff), Some("LAYOFF"));
}

#[test]
fn layerp_is_its_own_previous_state_command_not_a_restore_alias() {
    // `LAYERP` is AutoCAD's previous layer state. It used to be an alias of
    // `RESTORELAYERS` (which clears **every** override) — that silently threw the
    // previous state away instead of restoring it. It is now a canonical selector
    // with a real `CommandId`, and the alias row is gone.
    assert_eq!(normalize_command("LAYERP"), Some(CommandId::LayerPrevious));
    assert_eq!(
        normalize_command(" layerp "),
        Some(CommandId::LayerPrevious)
    );
    assert_eq!(canonical_command_name("LAYERP"), Some("LAYERP"));
    assert_eq!(command_name(CommandId::LayerPrevious), Some("LAYERP"));
    assert!(admissible_names().contains(&"LAYERP"));
    // No alias maps onto `LAYERP`'s target through the alias table any more, so
    // `canonical_command_name` reaches it through `COMMAND_TABLE` only.
    assert!(
        !COMMAND_ALIASES.iter().any(|(alias, _)| *alias == "LAYERP"),
        "LAYERP must not be an alias row"
    );
    assert!(
        !COMMAND_ALIASES
            .iter()
            .any(|(_, target)| *target == "LAYERP"),
        "no alias may point at LAYERP"
    );
    // The other two restores keep resolving to the one clear path.
    for alias in ["LAYUNISO", "LAYON"] {
        assert_eq!(
            normalize_command(alias),
            Some(CommandId::RestoreLayers),
            "{alias}"
        );
    }
    // It is a session view operation, so a Viewer may run it.
    assert!(!CommandId::LayerPrevious.requires_work_mode());
    // It is neither a measurement selector nor a zoom step.
    assert_eq!(measurement_selector_kind("LAYERP"), None);
    assert_eq!(zoom_step_factor("LAYERP"), None);
}

#[test]
fn area_object_is_a_canonical_multiword_selector_distinct_from_area() {
    // `AREA OBJECT` is our selection-based exact area of one closed object; the
    // bare `AREA` stays the interactive point measurement. Distinct names, no
    // alias between them, no measurement-selector collision.
    assert_eq!(
        normalize_command("AREA OBJECT"),
        Some(CommandId::AreaObject)
    );
    assert_eq!(
        normalize_command(" area object "),
        Some(CommandId::AreaObject)
    );
    assert_eq!(canonical_command_name("AREA OBJECT"), Some("AREA OBJECT"));
    assert_eq!(command_name(CommandId::AreaObject), Some("AREA OBJECT"));
    assert!(admissible_names().contains(&"AREA OBJECT"));
    assert_eq!(
        measurement_selector_kind("AREA"),
        Some(cad_app::MeasurementToolKind::Area),
        "the bare selector keeps its interactive point meaning"
    );
    assert_eq!(measurement_selector_kind("AREA OBJECT"), None);
    // The multi-word name is not an argument form either: `AREA` takes no typed
    // argument, so the vocabulary must not split it into `AREA` + `OBJECT`.
    assert_eq!(typed_command_argument("AREA OBJECT"), None);
    // Work-only like the other measurement commands (it needs Work to measure).
    assert!(CommandId::AreaObject.requires_work_mode());
    // No alias spells it.
    assert!(
        !COMMAND_ALIASES
            .iter()
            .any(|(alias, _)| *alias == "AREA OBJECT"),
        "AREA OBJECT must be canonical, not an alias"
    );
}

#[test]
fn reserved_drawing_names_are_not_measurement_selectors() {
    // `SNAP` is a real command now (grid snap, F9), but it is **not** a
    // measurement selector and must not shadow one. `ANGLE` is not an AutoCAD
    // command at all (the real ones are `DIMANGULAR`/`MEASUREGEOM`), so it must
    // not shadow anything. `PLINE` is now the polyline **draw** selector
    // (`COMMAND_TABLE` → `BeginDraw(Polyline)`), never a measurement selector;
    // the explicit measurement selectors are `MEASUREPOLYLINE` / `MEASUREANGLE`.
    assert_eq!(normalize_command("SNAP"), Some(CommandId::ToggleSnapGrid));
    assert_eq!(measurement_selector_kind("SNAP"), None);
    assert_eq!(canonical_command_name("ANGLE"), None);
    assert_eq!(normalize_command("ANGLE"), None);
    assert!(!admissible_names().contains(&"ANGLE"));
    assert_eq!(normalize_command("PLINE"), Some(CommandId::CreatePolyline));
    assert_eq!(measurement_selector_kind("PLINE"), None);
    assert!(admissible_names().contains(&"PLINE"));
    // An unbound name is refused before the host, leaving the tool untouched.
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    assert!(session.command("ANGLE").is_err());
    assert_eq!(session.snapshot(None, None, 0).tool, None);
    for selector in ["MEASUREPOLYLINE", "MEASUREANGLE"] {
        assert!(
            admissible_names().contains(&selector),
            "{selector} must be advertised"
        );
        assert_eq!(canonical_command_name(selector), Some(selector));
    }
}

#[test]
fn admissible_names_cover_the_vocabulary_exactly_once() {
    let names = admissible_names();
    // Every canonical `CommandId` selector is advertised.
    for (canonical, _) in COMMAND_TABLE {
        assert!(
            names.contains(canonical),
            "{canonical} missing from the admissible list"
        );
    }
    // Every interaction-only selector (measurement kinds + zoom steps) is
    // advertised, so the frontend enables them without a second list.
    for (selector, _) in MEASUREMENT_SELECTORS {
        assert!(
            names.contains(selector),
            "{selector} missing from the admissible list"
        );
    }
    for (selector, _) in ZOOM_STEP_SELECTORS {
        assert!(
            names.contains(selector),
            "{selector} missing from the admissible list"
        );
    }
    // Every alias is advertised (an alias is a name the host admits).
    for (alias, canonical) in COMMAND_ALIASES {
        assert!(
            names.contains(alias),
            "{alias} missing from the admissible list"
        );
        assert!(names.contains(canonical), "{canonical} missing");
    }
    // No duplicates: a frontend may build a set from this list.
    let unique: std::collections::BTreeSet<&str> = names.iter().copied().collect();
    assert_eq!(unique.len(), names.len(), "duplicate admissible name");
    // Every advertised name is actually admitted by the normalizer.
    for name in &names {
        assert!(
            canonical_command_name(name).is_some(),
            "{name} is advertised but does not normalize"
        );
    }
}

/// The measurement selector table is exhaustive over [`cad_app::MeasurementToolKind`]
/// and shares no name with any other selector family.
///
/// `MEASUREMENT_SELECTORS` is hand-written, so without this contract a fifth
/// `MeasurementToolKind` could silently have no selector and a measurement
/// button would start the wrong algorithm. `MeasurementToolKind::key` is an
/// exhaustive `match` in `cad-app` (no wildcard arm), so a new variant cannot
/// compile until it is listed there and in `ALL`; this test then fails until
/// `MEASUREMENT_SELECTORS` matches `ALL` one-to-one. The disjointness is a
/// **tested invariant**, not prose: `CadSession::command` resolves the
/// measurement selectors *before* `normalize_command`, so a name shared with
/// `COMMAND_TABLE`, an alias or `ZOOM_STEP_SELECTORS` would silently prefer the
/// measurement path. No such collision exists today.
#[test]
fn measurement_selectors_are_exhaustive_and_disjoint_from_the_command_vocabulary() {
    // No missing, no extra, no duplicate: one selector per kind, and each
    // selector resolves back to exactly its own kind.
    assert_eq!(
        MEASUREMENT_SELECTORS.len(),
        cad_app::MeasurementToolKind::ALL.len(),
        "MEASUREMENT_SELECTORS must cover MeasurementToolKind::ALL one-to-one"
    );
    for kind in cad_app::MeasurementToolKind::ALL {
        let selectors: Vec<&str> = MEASUREMENT_SELECTORS
            .iter()
            .filter(|(_, mapped)| *mapped == kind)
            .map(|(name, _)| *name)
            .collect();
        assert_eq!(
            selectors.len(),
            1,
            "{kind:?} must have exactly one selector: {selectors:?}"
        );
        assert_eq!(measurement_selector_kind(selectors[0]), Some(kind));
        assert_eq!(canonical_command_name(selectors[0]), Some(selectors[0]));
        assert_eq!(
            normalize_command(selectors[0]),
            None,
            "carries no CommandId"
        );
    }
    let unique: std::collections::BTreeSet<&str> = MEASUREMENT_SELECTORS
        .iter()
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(
        unique.len(),
        MEASUREMENT_SELECTORS.len(),
        "duplicate measurement selector name"
    );

    // Disjoint from every other selector family (the lookup-order invariant).
    for (name, _) in MEASUREMENT_SELECTORS {
        assert!(
            !COMMAND_TABLE.iter().any(|(candidate, _)| candidate == name),
            "{name} collides with COMMAND_TABLE (would silently prefer the measurement path)"
        );
        assert!(
            !COMMAND_ALIASES.iter().any(|(alias, _)| alias == name),
            "{name} collides with a COMMAND_ALIASES alias"
        );
        assert!(
            !COMMAND_ALIASES
                .iter()
                .any(|(_, canonical)| canonical == name),
            "{name} is an alias target and would shadow the measurement dispatch"
        );
        assert!(
            !ZOOM_STEP_SELECTORS
                .iter()
                .any(|(candidate, _)| candidate == name),
            "{name} collides with ZOOM_STEP_SELECTORS"
        );
    }
}
