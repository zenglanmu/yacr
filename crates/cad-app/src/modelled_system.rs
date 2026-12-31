/// The `SETVAR` closed set: the system variables this build really models, in
/// report order. `SETVAR`, `SYSVDLG` and the `SYSVARMONITOR` watch set read
/// exactly this list, so a report can never advertise a variable the router does
/// not model.
pub const MODELLED_SYSTEM_VARIABLES: [&str; 64] = [
    "PDMODE",
    "PDSIZE",
    "SNAPUNIT",
    "LTSCALE",
    // The drawing's active annotation scale (`CANNOSCALE`, Saved in Drawing):
    // only a name already stored in `ACAD_SCALELIST` is accepted (official
    // rule), written by the one `CANNOSCALE` / `SETVAR CANNOSCALE` handler.
    "CANNOSCALE",
    // The drawing-global maximum number of active layout viewports (Saved in
    // Drawing, initial 64, range 1..=256). The display builder applies it; the
    // plot builder explicitly does not.
    "MAXACTVP",
    "GRID",
    "SNAP",
    "ORTHO",
    "TEXTSIZE",
    "WIPEOUTFRAME",
    // Wave 31: the four values whose storage already existed (or was added with
    // the same command) but that `SETVAR` did not list.
    "CVPORT",
    "INSBASE",
    "LIMMIN",
    "LIMMAX",
    // Wave 32: the two session tokens the create funnel and `FS` read. Both are
    // session-only (their writers write nothing to the drawing), and both are
    // reported here so `SETVAR`/`SYSVDLG`/`SYSVARMONITOR` cannot advertise a name
    // the router does not model.
    "ELEV",
    "FSMODE",
    // `EXPLMODE` (also accepted as `EXPMODE`) is the non-uniformly scaled block
    // switch the EXPLODE path reads. Session-only, written by
    // `EXPLODE MODE 0|1` / `SETVAR EXPLMODE 0|1`; nothing is written to the
    // drawing.
    "EXPLMODE",
    "EXPMODE",
    // Session current-property tokens read by the Properties palette / Ribbon:
    // `CECOLOR` uses the existing session COLOR ACI, `CELTYPE`/`CELWEIGHT` are
    // the session tokens the create funnel stamps on every new entity.
    "CECOLOR",
    "CELTYPE",
    "CELWEIGHT",
    "CETRANSPARENCY",
    // `TEXTSTYLE` is the session current text-style token the create funnel
    // resolves; session-only, validated against the open drawing's style table
    // by `SETVAR`/`SYSVDLG` before it is stored.
    "TEXTSTYLE",
    // `OSMODE` is the session object-snap mode bitcode (AutoCAD 2024 initial
    // value 4133). Session-only: the snap candidate paths filter by the six
    // modelled bits; the rest are stored and preserved verbatim.
    "OSMODE",
    // `QPMODE`/`QPLOCATION` are the session Quick Properties tokens (AutoCAD
    // 2024 initial values -1 and 0): the chrome reads them from `cad_status`
    // and the Drafting Settings Quick Properties page writes them through
    // `SETVAR`. Session-only; nothing is written to the drawing.
    "QPMODE",
    "QPLOCATION",
    // `SELECTIONCYCLING` controls the overlapping-object display options: `0`
    // off, `1` badge + candidate list box, `2` opens the floating candidate
    // dialog instead of the list box (rendered by the chrome from the real
    // candidate rows) and a negative value = off but the setting is stored
    // (Ctrl+W's toggle). Session/registry state only.
    "SELECTIONCYCLING",
    // `PICKADD` controls whether an ordinary click adds to or replaces the
    // current selection set: `0` replace (Shift adds), `1` add (Shift removes),
    // `2` add and keep objects selected after SELECT (initial), `3` replace.
    // User-settings / registry-style session state only: nothing is written to
    // the drawing.
    "PICKADD",
    // The polar-tracking tokens (registry-style, session-only): `AUTOSNAP` is the
    // bitcode F10/F11 flip (`63` initially), `POLARANG` the increment (`90`),
    // `POLARADDANG` the additional angles (`""`), `POLARMODE` the measurement/
    // tracking bitcode (`0`), `POLARDIST` the PolarSnap distance (`0` = use
    // `SNAPUNIT`) and `SNAPTYPE` the snap style (`0` grid, `1` PolarSnap).
    "AUTOSNAP",
    "POLARANG",
    "POLARADDANG",
    "POLARMODE",
    "POLARDIST",
    "SNAPTYPE",
    // The seven dynamic-input preference tokens: registry-style in the
    // reference, persisted in this build's `preference.json` as the
    // `interaction.dyn*` leaves. The session mirror is seeded from the effective
    // preference; only `DYNPIVIS` and `DYNPICOORDS` have a live consumer today.
    "DYNPIVIS",
    "DYNPICOORDS",
    "DYNPIFORMAT",
    "DYNDIGRIP",
    "DYNDIVIS",
    "DYNTOOLTIPS",
    "DYNINFOTIPS",
    // The HATCH associativity switch: registry-scoped in the reference, persisted
    // here in `preference.json` as the root `hatchAssoc` leaf and mirrored into
    // the session. `1` (default) records the boundary source association on a
    // newly created hatch; `0` creates it non-associative.
    "HPASSOC",
    // `VPLAYEROVERRIDESMODE`: registry-scoped switch (default `1`), persisted
    // in `preference.json` as the root `vplayerOverridesMode` leaf and mirrored
    // into the session; `0` makes display and plot ignore viewport layer
    // overrides without preventing `VPLAYER`/`LAYVPI` from storing them.
    "VPLAYEROVERRIDESMODE",
    // `VPLAYEROVERRIDES`: read-only `0`/`1` reporting whether the current paper
    // layout's current viewport stores any layer override. Model space and a
    // layout without a viewport report `0` (never a fabricated viewport).
    "VPLAYEROVERRIDES",
    // `ZOOMWHEEL`: registry-scoped mouse-wheel zoom direction (default `0`:
    // wheel forward zooms in, backward zooms out). Persisted in
    // `preference.json` as the root `zoomWheel` leaf and mirrored into the
    // session; `1` reverses the direction. Never a drawing value.
    "ZOOMWHEEL",
    // The four Layer Settings saved in the drawing (minor 76
    // `variables.file_settings` keys): `LAYEREVAL` (`0..=2`), `LAYERNOTIFY`
    // (6-bit mask `0..=63`), `VISRETAIN` (`0|1`; DXF/DWG
    // `retain_xref_visibility`) and `XREFOVERRIDE` (`0|1`). Writes go through
    // the typed `LayerSettings` payload; the values round-trip in `.ymodel`.
    // `VISRETAIN` and `XREFOVERRIDE` are consumed by xref merge; no layer
    // evaluation or notification runs.
    "LAYEREVAL",
    "LAYERNOTIFY",
    "VISRETAIN",
    "XREFOVERRIDE",
    // The persisted Layer Settings preferences: `LAYEREVALCTL` (default `1`,
    // mirrored from the root `layerEvalCtl` leaf; no behavior consumer),
    // `SHOWLAYERUSAGE` (default `0`, mirrored from the root `showLayerUsage`
    // leaf; the Layers palette reads it) and `VISRETAINMODE` (default `0`,
    // mirrored from the root `visRetainMode` leaf; the xref merge reads it).
    "LAYEREVALCTL",
    "SHOWLAYERUSAGE",
    // `VISRETAINMODE` (registry-scoped bitcode, default `0`, `0..=2047`):
    // persisted in the host's `preference.json` root `visRetainMode` leaf and
    // mirrored into the session. Each set bit reloads that one xref layer
    // property from the referenced drawing when the drawing's `VISRETAIN` is
    // `1`; `0` keeps every host override.
    "VISRETAINMODE",
    // Round 57: real session aliases and session-owned tokens whose storage and
    // consumers already existed. `GRIDMODE`/`SNAPMODE`/`ORTHOMODE` are the
    // AutoCAD reference names for the `GRID`/`SNAP`/`ORTHO` session switches
    // (one flag, one reader); `CLAYER` is the session active layer the create
    // funnel stamps on new entities; `VIEWRES` is the session circle
    // tessellation percentage the display build consumes; `POLYSIDES`,
    // `FILLETRAD`, `CHAMFERA` and `CHAMFERB` are the existing session tool
    // parameters POLYGON/FILLET/CHAMFER read. None of them writes the drawing.
    "GRIDMODE",
    "SNAPMODE",
    "ORTHOMODE",
    "CLAYER",
    "VIEWRES",
    "POLYSIDES",
    "FILLETRAD",
    "CHAMFERA",
    "CHAMFERB",
    // Round 59: the dimension-associativity switch (registry-scoped, default
    // `2`), persisted in this build's `preference.json` as the root `dimAssoc`
    // leaf and mirrored into the session. `2` records the bounded source
    // association on newly created entity-picked radial/diameter/arc-length/
    // jogged dimensions; `0` and `1` create them non-associative (`0`'s
    // "explode into separate entities" behaviour is not implemented); an
    // explicit DIMREASSOCIATE still attaches a record at every value.
    "DIMASSOC",
    // Round 60: the hatch gap tolerance (registry-scoped, default `0.0`, world
    // units), persisted in this build's `preference.json` as the root
    // `hpgapTol` leaf and mirrored into the session. A positive value bridges
    // open `LINE`/`ARC` boundary chains whose free endpoints are within the
    // tolerance when a new hatch is created; `0` bridges nothing (the exact
    // pre-HPGAPTOL behaviour).
    "HPGAPTOL",
];

/// The modelled system variables that are **read-only**: a write through
/// `SETVAR` or `SYSVDLG` is refused by name and nothing is stored.
pub const READ_ONLY_SYSTEM_VARIABLES: [&str; 1] = ["VPLAYEROVERRIDES"];

/// Whether `name` (already upper-cased) is a read-only modelled system variable.
pub fn is_read_only_system_variable(name: &str) -> bool {
    READ_ONLY_SYSTEM_VARIABLES.contains(&name)
}

/// What a modelled variable reads as right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelledValue {
    /// The current value and its kind word (`integer`, `real`, `boolean`,
    /// `point`).
    Value(String, &'static str),
    /// The name **is** modelled, but this drawing/session holds no value for it.
    /// The string is the stable, user-visible reason; nothing is fabricated.
    Absent(String),
}

/// Read one modelled system variable, or `None` when the name is outside
/// [`MODELLED_SYSTEM_VARIABLES`].
pub fn modelled_system_variable(
    drawing: &cad_db::DrawingDatabase,
    session: &SessionState,
    name: &str,
) -> Option<ModelledValue> {
    let value = match name {
        "PDMODE" => ModelledValue::Value(drawing.point_display_mode().to_string(), "integer"),
        "PDSIZE" => ModelledValue::Value(drawing.point_display_size().to_string(), "real"),
        "SNAPUNIT" => ModelledValue::Value(session.snap_spacing().to_string(), "real"),
        "LTSCALE" => ModelledValue::Value(drawing.linetype_scale().to_string(), "real"),
        "CANNOSCALE" => match drawing.active_annotation_scale() {
            Some(active) => ModelledValue::Value(active.name.clone(), "string"),
            None => ModelledValue::Absent(
                "setvar.not_stored: CANNOSCALE is modelled but this drawing stores no active \
                 annotation scale; set one with `CANNOSCALE <name>` using a scale from the \
                 drawing's scale list (SCALELISTEDIT lists and adds rows)"
                    .into(),
            ),
        },
        "MAXACTVP" => ModelledValue::Value(drawing.max_act_viewports().to_string(), "integer"),
        "GRID" | "GRIDMODE" => {
            ModelledValue::Value(session.grid_enabled().to_string(), "boolean")
        }
        "SNAP" | "SNAPMODE" => {
            ModelledValue::Value(session.snap_grid_enabled().to_string(), "boolean")
        }
        "ORTHO" | "ORTHOMODE" => {
            ModelledValue::Value(session.ortho_enabled().to_string(), "boolean")
        }
        "OSMODE" => ModelledValue::Value(session.osnap_mode().to_string(), "integer"),
        "QPMODE" => ModelledValue::Value(session.qp_mode().to_string(), "integer"),
        "QPLOCATION" => ModelledValue::Value(session.qp_location().to_string(), "integer"),
        // Selection cycling is the session/registry token Ctrl+W flips; the value
        // is reported verbatim (a negative value is the documented remembered-off
        // state, never normalised).
        "SELECTIONCYCLING" => {
            ModelledValue::Value(session.selection_cycling().to_string(), "integer")
        }
        // `PICKADD`: the session click-selection add/replace token (0..=3,
        // initial 2), reported verbatim as an integer.
        "PICKADD" => ModelledValue::Value(session.pickadd().to_string(), "integer"),
        // The polar-tracking tokens: `AUTOSNAP`/`POLARMODE` are bitcodes
        // (`integer`), `POLARANG`/`POLARDIST` are reals, `POLARADDANG` is the
        // canonical `;`-separated list string and `SNAPTYPE` the `0`/`1` style.
        "AUTOSNAP" => ModelledValue::Value(session.autosnap().to_string(), "integer"),
        "POLARANG" => ModelledValue::Value(session.polar_increment().to_string(), "real"),
        "POLARADDANG" => ModelledValue::Value(session.polar_additional_text(), "string"),
        "POLARMODE" => ModelledValue::Value(session.polar_mode().to_string(), "integer"),
        "POLARDIST" => ModelledValue::Value(session.polar_distance().to_string(), "real"),
        "SNAPTYPE" => ModelledValue::Value(session.snap_type().to_string(), "integer"),
        // Round 57: the session active layer is reported by its drawing row name;
        // an active id with no row is `Absent` instead of a fabricated name.
        "CLAYER" => match drawing.layer(session.active_layer) {
            Some(layer) => ModelledValue::Value(layer.name.clone(), "string"),
            None => ModelledValue::Absent(format!(
                "setvar.not_stored: CLAYER is modelled but the session's active layer id {} is \
                 not in this drawing's layer table; nothing was fabricated",
                session.active_layer.0
            )),
        },
        // `VIEWRES` is the session chord-tessellation percentage the display
        // build consumes; the command layer validates 1..=1000.
        "VIEWRES" => ModelledValue::Value(
            session.view_extras.viewres_percent.to_string(),
            "integer",
        ),
        // The four session tool parameters the POLYGON/FILLET/CHAMFER handlers
        // read at execute time. They are numeric by construction; a non-number
        // value would be named rather than reported as a fabricated `0`.
        "POLYSIDES" => tool_parameter_value(
            session,
            ToolParameter::PolygonSides,
            "POLYSIDES",
            "integer",
        ),
        "FILLETRAD" => tool_parameter_value(
            session,
            ToolParameter::FilletRadius,
            "FILLETRAD",
            "real",
        ),
        "CHAMFERA" => tool_parameter_value(
            session,
            ToolParameter::ChamferDistanceA,
            "CHAMFERA",
            "real",
        ),
        "CHAMFERB" => tool_parameter_value(
            session,
            ToolParameter::ChamferDistanceB,
            "CHAMFERB",
            "real",
        ),
        // `DIMASSOC` is the persisted dimension-associativity switch (`0`/`1`/
        // `2`, default `2`). The session mirror is seeded from the host
        // preference and written through the settings path, so the report
        // cannot drift from `preference.json`.
        "DIMASSOC" => ModelledValue::Value(session.dim_assoc().to_string(), "integer"),
        // `HPGAPTOL` is the persisted hatch gap tolerance (default `0.0`, world
        // units). Reported as the shortest round-trip decimal (`0`, `0.5`, `10`)
        // with no meaningless trailing zeros; the session mirror is seeded from
        // the host preference and written through the settings path.
        "HPGAPTOL" => ModelledValue::Value(
            SessionState::format_hpgap_tol(session.hpgap_tol()),
            "real",
        ),
        // The seven dynamic-input preference tokens: stored as persisted
        // `interaction.*` leaves and mirrored into the session for the command
        // layer. Reported one integer each; nothing is fabricated.
        name if DynInputSetting::from_name(name).is_some() => {
            let setting = DynInputSetting::from_name(name)
                .expect("the guarded token resolves to its dynamic-input setting");
            ModelledValue::Value(session.dyn_input_setting(setting).to_string(), "integer")
        }
        // `ELEV` is the session elevation the create funnel applies to every new
        // entity; `FSMODE` is the `FS` chain mode. Neither is drawing state: the
        // values live in `SessionState::drafting_extras`.
        "ELEV" => ModelledValue::Value(session.drafting_extras.elev().to_string(), "real"),
        "FSMODE" => ModelledValue::Value(session.drafting_extras.fs_mode().to_string(), "boolean"),
        "EXPLMODE" | "EXPMODE" => ModelledValue::Value(
            if session.explode_mode() { "1" } else { "0" }.to_string(),
            "integer",
        ),
        "CECOLOR" => ModelledValue::Value(
            match session.drafting_extras.current_color() {
                256 => "BYLAYER".to_string(),
                0 => "BYBLOCK".to_string(),
                aci => aci.to_string(),
            },
            "string",
        ),
        "CELTYPE" => ModelledValue::Value(
            session.drafting_extras.current_linetype().to_string(),
            "string",
        ),
        "CELWEIGHT" => ModelledValue::Value(
            session.drafting_extras.current_lineweight().to_string(),
            "string",
        ),
        "CETRANSPARENCY" => ModelledValue::Value(
            session.drafting_extras.current_transparency().to_string(),
            "string",
        ),
        "TEXTSTYLE" => ModelledValue::Value(
            session.drafting_extras.current_text_style().to_string(),
            "string",
        ),
        // `HPASSOC` is the persisted hatch-associativity switch (`1`/`0`). The
        // session mirror is seeded from the host preference and written through
        // the settings path, so the report cannot drift from `preference.json`.
        "HPASSOC" => ModelledValue::Value(
            if session.hatch_assoc() { "1" } else { "0" }.to_string(),
            "integer",
        ),
        // `VPLAYEROVERRIDESMODE` is the persisted display/plot gate (`1`/`0`).
        // The session mirror is seeded from the host preference and written
        // through the settings path, so the report cannot drift from
        // `preference.json`.
        "VPLAYEROVERRIDESMODE" => ModelledValue::Value(
            if session.vplayer_overrides_mode() {
                "1"
            } else {
                "0"
            }
            .to_string(),
            "integer",
        ),
        // `VPLAYEROVERRIDES` is the read-only live query of the current paper
        // layout's current viewport. Model space, no layout/viewport, or a
        // stale marker answers `0`; it never fabricates a current viewport.
        "VPLAYEROVERRIDES" => ModelledValue::Value(
            if crate::session_state::current_viewport_has_layer_overrides(drawing, session) {
                "1"
            } else {
                "0"
            }
            .to_string(),
            "integer",
        ),
        // `ZOOMWHEEL` is the persisted mouse-wheel zoom direction (`1`/`0`).
        // The session mirror is seeded from the host preference and written
        // through the settings path, so the report cannot drift from
        // `preference.json`.
        "ZOOMWHEEL" => ModelledValue::Value(
            if session.zoom_wheel_reversed() {
                "1"
            } else {
                "0"
            }
            .to_string(),
            "integer",
        ),
        // Layer Settings (minor 76): the four drawing values and the two
        // persisted preference mirrors. Reported as integers; the behavior
        // boundary is documented on each writer.
        "LAYEREVAL" => ModelledValue::Value(session.layereval().to_string(), "integer"),
        "LAYERNOTIFY" => ModelledValue::Value(session.layernotify().to_string(), "integer"),
        "VISRETAIN" => ModelledValue::Value(
            if session.visretain() { "1" } else { "0" }.to_string(),
            "integer",
        ),
        "XREFOVERRIDE" => ModelledValue::Value(
            if session.xrefoverride() { "1" } else { "0" }.to_string(),
            "integer",
        ),
        "LAYEREVALCTL" => ModelledValue::Value(
            if session.layer_eval_ctl() { "1" } else { "0" }.to_string(),
            "integer",
        ),
        "SHOWLAYERUSAGE" => ModelledValue::Value(
            if session.show_layer_usage() { "1" } else { "0" }.to_string(),
            "integer",
        ),
        "VISRETAINMODE" => {
            ModelledValue::Value(session.vis_retain_mode().to_string(), "integer")
        },
        "TEXTSIZE" => match session.tool_parameter(ToolParameter::TextHeight) {
            ToolValue::Number(height) => ModelledValue::Value(height.to_string(), "real"),
            ToolValue::Flag(flag) => ModelledValue::Value(flag.to_string(), "boolean"),
        },
        // `WIPEOUTFRAME` is session display state (`0`/`1`/`2`), not a drawing
        // header value: the report reads the same token the
        // `WIPEOUTFRAME`/`WIPEOUT Frames` commands write.
        "WIPEOUTFRAME" => ModelledValue::Value(
            session.drafting_extras.wipeout_frames().value().to_string(),
            "integer",
        ),
        // `CVPORT` is the session's current-viewport marker of the **active paper
        // layout**, reported one-based like the command line. Model space (and a
        // layout with no viewport) has no such value, so it is `Absent` with the
        // reason instead of a fabricated `1`.
        "CVPORT" => match &session.active_space {
            SpaceId::Paper(layout) => match drawing.layout(*layout) {
                Some(row) if !row.viewports.is_empty() => {
                    let marker = session.viewport_marker(*layout);
                    ModelledValue::Value((marker + 1).to_string(), "integer")
                }
                Some(row) => ModelledValue::Absent(format!(
                    "setvar.not_stored: CVPORT is modelled but layout {} ('{}') has no viewport, so \
                     there is no current viewport to report (create one with VPORTS or MVIEW); \
                     nothing was fabricated",
                    row.id.0, row.name
                )),
                None => ModelledValue::Absent(format!(
                    "setvar.not_stored: CVPORT is modelled but the session's active paper layout \
                     {} is not in the drawing's layout table, so there is no current viewport to \
                     report",
                    layout.0
                )),
            },
            _ => ModelledValue::Absent(
                "setvar.not_stored: CVPORT is modelled but it is a paper-space value; the current \
                 space is model space, which has no current viewport (switch with PSPACE first)"
                    .into(),
            ),
        },
        // The three vector header values are stored by `BASE`/`LIMITS`
        // (`cad_db::drawing::header_geometry`) and seeded from the source header
        // on DXF/DWG import. `None` means this database holds no value at all
        // (a blank document, or no command has written one), so a default would
        // be indistinguishable from a real stored value.
        "INSBASE" => match drawing.insertion_base() {
            Some(base) => ModelledValue::Value(
                format!("{},{},{}", base.x, base.y, base.z),
                "point",
            ),
            None => ModelledValue::Absent(
                "setvar.not_stored: INSBASE ($INSBASE) is modelled but this drawing stores no \
                 insertion base point — neither an import nor a command has written one, so no \
                 origin value is reported as if it were stored (set it with `BASE <x> <y> \
                 [<z>]`)"
                    .into(),
            ),
        },
        "LIMMIN" => match drawing.limits_min() {
            Some([x, y]) => ModelledValue::Value(format!("{x},{y}"), "point"),
            None => ModelledValue::Absent(
                "setvar.not_stored: LIMMIN ($LIMMIN) is modelled but this drawing stores no minimum \
                 limit corner — neither an import nor a command has written one (set both \
                 corners with `LIMITS <min_x> <min_y> <max_x> <max_y>`)"
                    .into(),
            ),
        },
        "LIMMAX" => match drawing.limits_max() {
            Some([x, y]) => ModelledValue::Value(format!("{x},{y}"), "point"),
            None => ModelledValue::Absent(
                "setvar.not_stored: LIMMAX ($LIMMAX) is modelled but this drawing stores no maximum \
                 limit corner — neither an import nor a command has written one (set both \
                 corners with `LIMITS <min_x> <min_y> <max_x> <max_y>`)"
                    .into(),
            ),
        },
        _ => return None,
    };
    Some(value)
}

/// Read one numeric session tool parameter as a modelled value, naming a
/// non-number instead of fabricating a default.
fn tool_parameter_value(
    session: &SessionState,
    parameter: ToolParameter,
    name: &str,
    kind: &'static str,
) -> ModelledValue {
    match session.tool_parameter(parameter).number() {
        Some(value) => ModelledValue::Value(value.to_string(), kind),
        None => ModelledValue::Absent(format!(
            "setvar.not_stored: {name} is modelled but its session tool parameter is not a \
             numeric value; nothing was fabricated"
        )),
    }
}
