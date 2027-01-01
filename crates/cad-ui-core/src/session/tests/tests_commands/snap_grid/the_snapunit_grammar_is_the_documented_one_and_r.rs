#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn the_snapunit_grammar_is_the_documented_one_and_reuses_the_argument_machinery() {
    assert_eq!(parse_snap_unit_argument("25"), Some(25.0));
    assert_eq!(parse_snap_unit_argument("0.5"), Some(0.5));
    assert_eq!(parse_snap_unit_argument("2.5"), Some(2.5));
    assert_eq!(parse_snap_unit_argument(" 10.0 "), Some(10.0));
    for refused in [
        "0", "0.0", "-5", "+5", "abc", "2 3", ".5", "5.", "1e3", "ALL", "NaN", "inf", "",
    ] {
        assert_eq!(parse_snap_unit_argument(refused), None, "{refused:?}");
    }
    // The shared splitter knows every argument-taking selector.
    assert_eq!(
        ARGUMENT_SELECTORS,
        &[
            "ZOOM",
            "SNAPUNIT",
            "PDMODE",
            "PDSIZE",
            "SPACE",
            "TORIENT",
            "TCASE",
            "PEDIT",
            // The interactive modify option lines (2026-11-09).
            "JOIN",
            "OFFSET",
            "MIRROR",
            // `EXPLODE MODE 0|1` (`EXPLMODE`), present in the table on the base
            // commit but missing from this golden list (pre-existing drift).
            "EXPLODE",
            "CHAMFER",
            "FILLET",
            "HATCHEDIT",
            // FLATSHOT REPLACE / FLATSHOT EXPORT <path.dxf> typed options (Round 63).
            "FLATSHOT",
            // HATCH / -HATCH typed pattern-name forms (2026-11-16).
            "HATCH",
            "-HATCH",
            // ARRAY / -ARRAY / ARRAYCLASSIC typed RECT/POLAR forms (2026-11-16).
            "ARRAY",
            "-ARRAY",
            "ARRAYCLASSIC",
            "MEASUREGEOM",
            // `MEASURE <distance>`: the drawing command's typed interval
            // (2026-12-19). The distance measurement it used to name is `DIST`.
            "MEASURE",
            // The one typed 3D-primitive line (2026-11-24).
            "PYRAMID",
            "JUSTIFYTEXT",
            "TSCALE",
            "TEXTALIGN",
            "TCOUNT",
            "TCIRCLE",
            "LAYERSTATE",
            "LAYERSTATESAVE",
            "LAYWALK",
            "LTSCALE",
            "LAYERPMODE",
            "-LAYER",
            // `-PARAMETERS` is the command-line Parameter Manager write form.
            "-PARAMETERS",
            "QSELECT",
            "FILTER",
            "GETSEL",
            "SSX",
            "FIND",
            "-FIND",
            "AUDIT",
            "PURGE",
            "RENAME",
            "SETVAR",
            "SYSVARMONITOR",
            // `JULIAN <date>`: the calendar-to-Julian report form.
            "JULIAN",
            // Document summary/unit writes and the system-variable dialog line
            // (2026-11-24).
            "DWGPROPS",
            "FIELD",
            "UNITS",
            "-UNITS",
            "SYSVDLG",
            // `ACADINFO <file.json>`, in the table on the base commit but missing
            // from this golden list (pre-existing drift).
            "ACADINFO",
            // The annotation-scale table's typed writes (2026-11-16).
            "SCALELISTEDIT",
            "-SCALELISTEDIT",
            // `CANNOSCALE <name>`: the active annotation-scale write.
            "CANNOSCALE",
            // The two vector-header writes (2026-11-16).
            "BASE",
            "LIMITS",
            "MREDO",
            "MULTIPLE",
            // The 2026-11-07 draw/modify batch.
            "DONUT",
            "SOLID",
            "HELIX",
            "MLINE",
            "MLSTYLE",
            "TREX",
            "MPEDIT",
            "DRAWORDER",
            // `ARRAYPATH <count> [ALIGN]` is the typed path-array form.
            "ARRAYPATH",
            // The raster-image typed forms (`IMAGEATTACH`, `IMAGECLIP`,
            // `IMAGEADJUST`/`-IMAGEADJUST`).
            "IMAGEATTACH",
            "IMAGECLIP",
            "XCLIP",
            // `CLIP` is the generic boundary form over the same two clip models;
            // `CLIPIT` takes no argument (the selection is its whole input).
            "CLIP",
            "IMAGEADJUST",
            "-IMAGEADJUST",
            // The table typed forms (`TABLE`, `-TABLE`, `TABLEDIT`) plus the
            // post-creation cell/style/export forms.
            "TABLE",
            "-TABLE",
            "TABLEDIT",
            "EXPORT",
            "MATCHCELL",
            "TABLESTYLE",
            "TABLEEXPORT",
            "BOMEXPORT",
            "DESIGNTABLEEXPORT",
            "DESIGNTABLEIMPORT",
            "LOADFAMILY",
            "LOADFAMILYTYPE",
            // `LINKIFC`/`LINKIFCMODEL` and `LINKREVIT`/`LINKREVITMODEL` link one
            // external model from a host-read user-named file.
            "LINKIFC",
            "LINKIFCMODEL",
            "LINKREVIT",
            "LINKREVITMODEL",
            // `WORKSETS <name> [ASSIGN]`, `SYNC` and `RELOADLATEST`: the round-9
            // BIM worksharing typed lines.
            "WORKSETS",
            "SYNC",
            "RELOADLATEST",
            // The round-10 BIM typed lines: profile openings, freestanding
            // openings and family type parameter editing.
            "OPENINGPROFILE",
            "OPENINGFREE",
            "FAMILYTYPEEDIT",
            // The round-11 BIM typed lines: slab profile openings, the static
            // schedule and the static legend.
            "OPENINGPROFILESLAB",
            "SCHEDULE",
            "LEGEND",
            "WELDCUTLISTEXPORT",
            "MATLISTEXPORT",
            "SHEETLISTEXPORT",
            "REVISIONTABLEEXPORT",
            "BIMEXPORT",
            "DATAEXTRACTION",
            // `EXPORTPDF <path.pdf>`: the multi-page layout PDF destination.
            "EXPORTPDF",
            // `PUBLISH PDF <path.pdf> [layout...]`: the selected-layout PDF
            // subset of PUBLISH (bare `PUBLISH` is a read-only host report
            // naming the typed forms; `-PUBLISH` keeps its named refusal).
            "PUBLISH",
            // `WBLOCK <block-name> <path.dxf|path.dwg>` / `-WBLOCK …`: the
            // typed block-to-file form (bare selectors keep their refusal).
            "WBLOCK",
            "-WBLOCK",
            // `BEDIT <block-name>` / `-BEDIT <block-name>` and
            // `BCLOSE SAVE|DISCARD`: the bounded block-definition editor (R62).
            "BEDIT",
            "-BEDIT",
            "BCLOSE",
            // `BSAVEAS <new-name>`: save the block-edit working set as a new
            // named block definition (R63).
            "BSAVEAS",
            // `SPLINEDIT <option>`: bounded typed NURBS edits of one selected
            // SPLINE — MOVE/ADD/DELETE/CLOSE/OPEN/REVERSE/WEIGHT (R58).
            "SPLINEDIT",
            // `GEOGRAPHICLOCATION [REPORT|RESET|CLEAR|SET ...]`: the stored
            // document georeference report/SET/RESET (R59).
            "GEOGRAPHICLOCATION",
            // `DIMARC` / `DIMJOGGED`: the arc-length and jogged large-radius
            // dimension typed forms (R56).
            "DIMARC",
            "DIMJOGGED",
            // The 2026-11-07 view batch.
            "VIEW",
            "VIEWGO",
            "VIEWSOURCE",
            "VIEWRANGE",
            "PAINT",
            "SCENE",
            "SOFTENEDGES",
            "-INSERT",
            "INSERT",
            "BLOCK",
            "FLIP",
            "GUIDE",
            "MATERIAL",
            "DIST",
            "CAMERA",
            "WALK",
            "LOOKAROUND",
            "TEXT3D",
            // The drawing-BOM row/column/template edits the BOM panel sends.
            "BOMSET",
            "BOMDELETE",
            "BOMINSERT",
            "BOMCOPY",
            "BOMMOVEUP",
            "BOMMOVEDOWN",
            "BOMSORT",
            "BOMCOLUMN",
            "BOMDERIVED",
            "BOMTEMPLATE",
            "BOMTEMPLATESAVE",
            "BOMTEMPLATEAPPLY",
            "BOMTEMPLATEDELETE",
            // The 2D sketch constraint typed forms.
            "GEOMCONSTRAINT",
            "DIMCONSTRAINT",
            // The drawing-sheet / mechanical / weldment typed forms.
            "DRAWNOTE",
            "WELDCUTLIST",
            "SHEETLIST",
            "MATLIST",
            "BIMTABLE",
            "BALLOON",
            "BALLOONSTACK",
            "DATUMFEATURE",
            "GEOMTOL",
            "SURFACEFINISH",
            "HOLECALLOUT",
            "DRAWTITLE",
            "MAKEDRAWING",
            "NEWSHEET",
            "DRAWDIM",
            "DRAWVIEW",
            "SECTIONVIEW",
            "DETAILVIEW",
            "VIEWDETAIL",
            "VIEWSECTION",
            "FEATUREEDIT",
            "FEATURESUPPRESS",
            "FEATUREUNSUPPRESS",
            "FEATUREDELETE",
            "FEATUREREORDER",
            "ROLLBACK",
            "ROLLFORWARD",
            "ENDTRIM",
            "WELDSYMBOL",
            "STRUCTURALMEMBER",
            "ENDCAP",
            "GUSSET",
            "WELDBEAD",
            "WELDPROFILE",
            "PROTRACTOR",
            "SHADOWS",
            "FOG",
            "SECTIONPLANE",
            "EDGECOLOR",
            "VPOINT",
            "NEWVIEW",
            "CVPORT",
            // The session tokens and the two payload-only commands that gained a
            // typed form: `ELEV` (create-funnel elevation), `FSMODE` (the `FS`
            // chain mode), `MSTRETCH` (base + delta + logical windows) and
            // `ALIGNSPACE` (two model<->paper point pairs).
            "ELEV",
            "FSMODE",
            "MSTRETCH",
            "ALIGNSPACE",
            // The 2026-11-07 layout/viewport batch plus the typed page-setup
            // writes and MVIEW. The dash spellings are distinct selectors.
            "LAYOUT",
            "LAYOUTMERGE",
            "LAYOUTWIZARD",
            "PAGESETUP",
            "-PAGESETUP",
            "PSETUPIN",
            "-PSETUPIN",
            "MVIEW",
            "VPORTS",
            "VPCLIP",
            "VPSCALE",
            // `VPSYNC [<master>]` (2026-11-24): the optional 0-based master
            // viewport index.
            "VPSYNC",
            "LAYVPI",
            // `LAYFRZ VP [<index>,...]` (2026-11-24): the per-viewport freeze
            // scope, an argument form of the layer command.
            "LAYFRZ",
            // ADR-0055 M3 block-attribute typed forms.
            "ATTDEF",
            "-ATTDEF",
            "ATTEDIT",
            "-ATTEDIT",
            "EATTEDIT",
            "ATTIPEDIT",
            "GATTE",
            "ATTSYNC",
            "ATTREDEF",
            "BATTORDER",
            // `BATTMAN EDIT ...` / `BATTMAN REMOVE ...`: the manager's typed
            // definition writes. The bare `BATTMAN` stays the report/dialog.
            "BATTMAN",
            "ATTDISP",
            // Attribute export/import (`ATTOUT`/`ATTIN`): present in the table,
            // missing from this golden list until the 2026-12-06 audit.
            "ATTOUT",
            "ATTIN",
            // Classic attribute extraction (`ATTEXT` / `-EATTEXT` / `EATTEXT`):
            // typed file lane, read-only; `-ATTEXT` stays a named refusal and
            // is deliberately absent.
            "ATTEXT",
            "-EATTEXT",
            "EATTEXT",
            // The dimension argument forms.
            "DIMSPACE",
            "STYLE",
            "-STYLE",
            "MLEADERSTYLE",
            "DIMSTYLE",
            "DIMTEDIT",
            "DIMEDIT",
            "DIMOVERRIDE",
            "DIMJOGLINE",
            // `QDIM <mode>` is QDIM's argument form.
            "QDIM",
            // The 2026-11-07 annotation/group batch.
            "GROUP",
            "UNGROUP",
            "GROUPEDIT",
            "QLEADER",
            "LEADER",
            "TEXTFIT",
            "HATCHSETORIGIN",
            // The 2026-11-24 centre-mark/line typed forms.
            "CENTERMARK",
            "CENTERLINE",
            // The 2026-11-07 extras batch.
            "PAN",
            "TRACE",
            "MOCORO",
            "VIEWRES",
            "VSCURRENT",
            // `IBL ON|OFF` (also `1`/`0`): the session PBR environment-lighting
            // switch. The bare selector toggles and is not an argument form.
            "IBL",
            // The system-variable spelling of `WIPEOUT Frames` (same token).
            "WIPEOUTFRAME",
            // The session current-colour token (`-COLOR` is its prompt spelling).
            "COLOR",
            "-COLOR",
            "LINETYPE",
            // The 2026-11 P3 option batch.
            "OVERKILL",
            "REVCLOUD",
            "WIPEOUT",
            "TEXTMASK",
            "TXT2MTXT",
            // The extended read-only report selectors that already took an
            // argument when this list was written.
            "VPLAYER",
            "MVSETUP",
            "APERTURE",
            "PTYPE",
            "REVCLOUDPROPERTIES",
            "SPACETRANS",
            // The 2026-11-12 SHAPE family.
            "SHAPE",
            "MINSERT",
            "ADDSELECTED",
            // The 2026-11-12 MULTILEADER/MLEDIT/TOLERANCE typed forms.
            "MLEDIT",
            "-MLEDIT",
            // `MLEADER`'s typed creation line (2026-11-16).
            "MLEADER",
            "MLEADERALIGN",
            "MLEADEREDIT",
            "TOLERANCE",
            // `MAKE2D [view] [CUT <coordinate>] [VISIBLE|HIDDEN|BOTH]`: the
            // hidden-line 2D projection argument form.
            "MAKE2D",
            // `RECTANG <width>,<height>` (or space-separated): the typed
            // rectangle extents.
            "RECTANG",
            // `SCALE AXES <x> <y> <z>`: per-axis scale of the selection.
            "SCALE",
            // `SLOT <x1> <y1> <x2> <y2> <width>` and the world-axis transforms.
            "SLOT",
            "SKETCHFILLET",
            "SKETCHCHAMFER",
            "MIRROR3D",
            "ROTATE3D",
            // The 2026-11-12 in-place block-edit option lines.
            "REFSET",
            "REFCLOSE",
            // `-XREF DETACH <name...>`: the runtime external-reference detach
            // form (the bare `-XREF` keeps its read-only report).
            "-XREF",
            "ADCINSERT",
            // The 2026-11-12 session-only vocabulary controls.
            "UNDEFINE",
            "REDEFINE",
            "ALIASEDIT",
            // ADR-0056 action-recorder typed lines.
            "ACTRECORD",
            "ACTSTOP",
            "-ACTSTOP",
            "ACTUSERINPUT",
            "ACTUSERMESSAGE",
            "-ACTUSERMESSAGE",
            "ACTMANAGER",
            // The mechanical assembly typed lines.
            "MATE",
            "INSERTCOMPONENT",
            "REPLACECOMPONENT",
            "COMPONENTPATTERN",
            "MIRRORCOMPONENT",
            "EXPLODEASSEMBLY",
            // The mechanical reference-geometry typed lines.
            "DATUMPLANE",
            "DATUMAXIS",
            "DRAFTCHECK",
            "INTERFERENCECHECK",
            "THICKEN",
            "HOLE",
            "EXTRUDECUT",
            "WALL",
            "LEVEL",
            "LEVELEDIT",
            "GRIDLINE",
            "ROOM",
            "ELEVATION",
            "DOOR",
            "WINDOW",
            "OPENING",
            "FLOOR",
            "ROOF",
            "BEAM",
            "BRACE",
            "COLUMN",
            // The 2026-12-16 BIM expansion typed lines.
            "CEILING",
            "STAIR",
            "RAMP",
            "FOOTING",
            "DUCT",
            "CABLETRAY",
            "PIPE",
            "CONDUIT",
            "BIMAREA",
            "BIMSPACE",
            // The round-1 BIM element typed lines.
            "RAILING",
            "TRUSS",
            "WALLFOUNDATION",
            "PILEFOUNDATION",
            "REBAR",
            "REBARSET",
            "MECHANICALEQUIPMENT",
            "PLUMBINGFIXTURE",
            "ELECTRICALEQUIPMENT",
            "LIGHTINGFIXTURE",
            "DUCTFITTING",
            "PIPEFITTING",
            "TAG",
            "SYMBOL",
            // The round-2 BIM element typed lines.
            "CALLOUT",
            "DUPLICATEVIEW",
            "TOPOSURFACE",
            "BUILDINGPAD",
            "BIMZONE",
            "HVACZONE",
            "MASSINSITU",
            "MATERIALTAG",
            "COLORFILLLEGEND",
            "PLATE",
            "BOLTS",
            "WELDS",
            // The round-5 BIM element typed lines.
            "PRECASTELEMENT",
            "PRECASTREBAR",
            "PRECASTCONNECTION",
            "PRECASTSEGMENT",
            "SITESPLIT",
            // The round-6 BIM typed lines and the work-plane session commands.
            "COVER",
            "WALLBYFACE",
            "ROOFBYFACE",
            "WORKPLANESET",
            "WORKPLANESHOW",
            // The round-7 BIM typed lines.
            "PHASING",
            "CURTAINBYFACE",
            "SHORTEN",
            "MITER",
            // The round-8 BIM typed lines.
            "CORNERCUT",
            "COPE",
            "CONNECTION",
            "MODIFYCONNECTION",
            "STRUCTURALCONNECTION",
            "STEELAUTOMATION",
            "COPYMONITOR",
            "COORDINATIONREVIEW",
            "COLORSCHEME",
            // The typed UCS family and point-cloud attach forms.
            "UCS",
            "UCSMAN",
            "PLAN",
            "UCSICON",
            "POINTCLOUDATTACH",
            "-POINTCLOUDATTACH",
            "REVISION",
            "REVISIONTABLE",
            "SHEETFORMAT",
            "MATEFLIP",
            "LOFT",
            // The round-12 BIM family geometry loader.
            "LOADFAMILYGEOM",
            // The round-13 BIM view templates.
            "VIEWTEMPLATE",
            // The round-14 BIM design options, datum points and scope box.
            "DESIGNOPTIONS",
            "PROJECTBASEPOINT",
            "SURVEYPOINT",
            "SCOPEBOX",
            // The round-15 BIM view filters, reference lines and keynote.
            "VIEWFILTER",
            "ROOMSEPARATOR",
            "AREABOUNDARY",
            "PROPERTYLINE",
            "KEYNOTE",
            // The round-16 BIM global parameters, section box, scope crop and
            // room tag.
            "GLOBALPARAM",
            "SECTIONBOX",
            "SCOPECROP",
            "ROOMTAG",
            // The round-17 BIM leadered keynote and spot elevation.
            "KEYNOTELEADER",
            "SPOTELEVATION",
            // The round-18 BIM keynote library, type selector and spot
            // coordinate.
            "KEYNOTEKEY",
            "SETTYPE",
            "SPOTCOORDINATE",
            // The round-19 DETAIL session token (shared base command; the
            // selector table appends it last so no shipped row moves).
            "DETAIL",
            // The round-20 BIM area-tag and space-tag annotations.
            "AREATAG",
            "SPACETAG",
            // The round-21 BIM in-place schedule refresh.
            "SCHEDULEREFRESH",
            // The round-22 BIM in-place legend refresh.
            "LEGENDREFRESH",
            // The round-23 BIM family type row lifecycle.
            "FAMILYTYPE",
            // The round-25 BIM document project information.
            "PROJECTINFO",
            "ASSEMBLY",
            // Round-27 BIM assembly delete and list.
            "ASSEMBLYDELETE",
            "ASSEMBLYLIST",
            // Round-28 BIM assembly rename.
            "ASSEMBLYRENAME",
            // Round-31 BIM vertical mullion.
            "MULLION",
            // Round-36 BIM horizontal mullion.
            "MULLIONH",
            // Round-45 BIM curtain grid.
            "CURTAINGRID",
            // Round-52 BIM assembly view.
            "ASSEMBLYVIEW",
            "VIEWBASE",
            "VIEWPROJ",
        ]
    );
    assert_eq!(
        typed_command_argument("SNAPUNIT 5"),
        Some(("SNAPUNIT", "5"))
    );
    assert_eq!(
        typed_command_argument("  snapunit\t0.5  "),
        Some(("SNAPUNIT", "0.5"))
    );
    assert_eq!(
        typed_command_argument("SNAPUNIT"),
        None,
        "a bare name has no argument"
    );
    assert_eq!(
        typed_command_argument("SNAP 5"),
        None,
        "SNAP takes no argument"
    );
    assert_eq!(typed_command_argument("LINE 2"), None);
    // `SNAPUNIT` is advertised, `SNAPUNIT 5` is not a name.
    assert!(admissible_names().contains(&"SNAPUNIT"));
    assert!(admissible_names().contains(&"SNAP"));
    assert_eq!(
        normalize_command("SNAPUNIT"),
        Some(CommandId::SetSnapSpacing)
    );
    assert_eq!(normalize_command("SNAP"), Some(CommandId::ToggleSnapGrid));
    // No alias turns SNAP into OSNAP, GRID or ORTHO: the drafting aids are only
    // ever named by their own canonical selectors.
    assert!(
        alias_rows_for("SNAP").is_empty(),
        "SNAP must have no alias rows: {:?}",
        alias_rows_for("SNAP")
    );
    // The shell gate queues the full typed line (never just the name), exactly
    // like `ZOOM 2`; an out-of-grammar value is still admitted by name because
    // the session — not the gate — validates it.
    let mut state = crate::shell::ShellState::new(true);
    crate::shell::admit_command(&mut state, "snapunit 5")
        .expect("a typed spacing line is admitted");
    assert_eq!(state.cad_commands, vec!["SNAPUNIT 5".to_string()]);
    crate::shell::admit_command(&mut state, "SNAPUNIT 0").expect("admitted by name");
    assert_eq!(
        state.cad_commands.last().map(String::as_str),
        Some("SNAPUNIT 0")
    );
    assert!(crate::shell::admit_command(&mut state, "SNAP 5").is_err());
    assert_eq!(state.cad_commands.len(), 2);
}
/// Every alias row that names `name` on either side, for the invariant that no
/// alias silently re-points a drafting aid at another one.
pub(crate) fn alias_rows_for(name: &str) -> Vec<&'static str> {
    COMMAND_ALIASES
        .iter()
        .filter(|(alias, target)| *alias == name || *target == name)
        .map(|(alias, _)| *alias)
        .collect()
}
