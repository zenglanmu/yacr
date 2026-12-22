//! The modelled system-variable table, plus the session-only `SYSVARMONITOR`
//! watch set.
//!
//! # One closed set, one reader
//!
//! [`MODELLED_SYSTEM_VARIABLES`] is the **only** list of variables this build
//! models. `SETVAR` (report + write), `SYSVDLG` and `SYSVARMONITOR` all read it,
//! so no report can advertise a name the router cannot handle and no name can be
//! watched that `SETVAR` cannot read.
//!
//! Membership is not the same question as having a value. `INSBASE`, `LIMMIN`,
//! `LIMMAX` and `CVPORT` are modelled but a particular drawing/session may hold
//! no value for them (the importer does not read the three header points, and
//! `CVPORT` has no value outside a paper layout with a viewport). Those cases are
//! [`ModelledValue::Absent`] with a stable reason — never a fabricated `0`, `0,0`
//! or `1`.
//!
//! # Where each value lives (one owner per variable)
//!
//! | variable | owner | write path |
//! |---|---|---|
//! | `PDMODE`, `PDSIZE` | drawing header (`cad-db`) | `PDMODE`/`PDSIZE` commands |
//! | `LTSCALE` | drawing header (`cad-db`) | `LTSCALE` command |
//! | `MAXACTVP` | drawing header (`cad-db`) | `SETVAR MAXACTVP <n>` / `SYSVDLG` (one header revision) |
//! | `INSBASE` | drawing header (`cad-db`) | `BASE` command |
//! | `LIMMIN`, `LIMMAX` | drawing header (`cad-db`) | `LIMITS` command |
//! | `CVPORT` | session (`SessionState`) | `CVPORT` command — **nothing is written to the drawing** |
//! | `ELEV` | session (`SessionState::drafting_extras`) | `ELEV` command — **nothing is written to the drawing** |
//! | `FSMODE` | session (`SessionState::drafting_extras`) | `FSMODE` command — **nothing is written to the drawing** |
//! | `GRID`, `SNAP`, `ORTHO` | session flags | the `GRID`/`SNAP`/`ORTHO` toggles |
//! | `TEXTSIZE` | session tool parameter | the shared `set_tool_parameter` |
//! | `WIPEOUTFRAME` | session display token | the `WIPEOUTFRAME` command |
//! | `AUTOSNAP` | session bitcode | `SETVAR AUTOSNAP <mask>` (also clears `ORTHO` while polar tracking is on) |
//! | `POLARANG`, `POLARADDANG`, `POLARMODE`, `POLARDIST`, `SNAPTYPE` | session polar tokens | `SETVAR <name> <value>` through the session setters |
//! | `SELECTIONCYCLING` | session selection-cycling token | `SETVAR SELECTIONCYCLING <value>`, the Ctrl+W toggle and the status-bar chip — **nothing is written to the drawing** |
//! | `PICKADD` | session click-selection add/replace token (0..=3, initial 2) | `SETVAR PICKADD <value>` and the Properties palette toggle — **nothing is written to the drawing** |
//! | `DYNPIVIS`, `DYNPICOORDS`, `DYNPIFORMAT`, `DYNDIGRIP`, `DYNDIVIS`, `DYNTOOLTIPS`, `DYNINFOTIPS` | session mirror of the persisted `interaction.dyn*` preferences | `SETVAR <name> <value>` / `SYSVDLG <name> <value>` through the host settings write (durable in `preference.json`); the drawing is untouched |
//! | `HPASSOC` | session mirror of the persisted root `hatchAssoc` preference (default `1`) | `SETVAR HPASSOC 0|1` / `SYSVDLG HPASSOC 0|1` through the host settings write (durable in `preference.json`); the drawing is untouched |
//! | `VPLAYEROVERRIDESMODE` | session mirror of the persisted root `vplayerOverridesMode` preference (default `1`) | `SETVAR VPLAYEROVERRIDESMODE 0|1` / `SYSVDLG VPLAYEROVERRIDESMODE 0|1` through the host settings write (durable in `preference.json`); the drawing is untouched |
//! | `VPLAYEROVERRIDES` | read-only query of the active paper layout's current viewport | **read-only**: `SETVAR VPLAYEROVERRIDES <value>` / `SYSVDLG VPLAYEROVERRIDES <value>` are refused; nothing is written |
//! | `ZOOMWHEEL` | session mirror of the persisted root `zoomWheel` preference (default `0`: forward zooms in) | `SETVAR ZOOMWHEEL 0|1` / `SYSVDLG ZOOMWHEEL 0|1` through the host settings write (durable in `preference.json`); the drawing is untouched |
//! | `LAYEREVAL` | session mirror of the drawing `file_settings` value (default `0`, `0..=2`; minor 76, stored only) | `SETVAR`/`SYSVDLG` through the typed `LayerSettings` payload; the host file-settings sync marks the drawing header dirty — no evaluation runs |
//! | `LAYERNOTIFY` | session mirror of the drawing `file_settings` value (default `0`, 6-bit mask `0..=63`; minor 76, stored only) | `SETVAR`/`SYSVDLG` through the typed `LayerSettings` payload; the drawing header is marked dirty — no notification is produced |
//! | `VISRETAIN` | session mirror of the drawing `file_settings` value (default `1`; minor 76, mapped to DXF/DWG `retain_xref_visibility`) | `SETVAR`/`SYSVDLG` through the typed `LayerSettings` payload; the drawing header is marked dirty — consumed by xref attach/reload (`1` keeps host xref layer overrides, `0` replaces them from the source) |
//! | `XREFOVERRIDE` | session mirror of the drawing `file_settings` value (default `0`; minor 76) | `SETVAR`/`SYSVDLG` through the typed `LayerSettings` payload; the drawing header is marked dirty — consumed by open-time xref splice and runtime xref attach/reload (`1` treats imported xref entity properties as ByLayer) |
//! | `LAYEREVALCTL` | session mirror of the persisted root `layerEvalCtl` preference (default `1`) | `SETVAR LAYEREVALCTL 0|1` / `SYSVDLG LAYEREVALCTL 0|1` through the host settings write (durable in `preference.json`); the drawing is untouched — stored/reported only |
//! | `SHOWLAYERUSAGE` | session mirror of the persisted root `showLayerUsage` preference (default `0`) | `SETVAR SHOWLAYERUSAGE 0|1` / `SYSVDLG SHOWLAYERUSAGE 0|1` through the host settings write (durable in `preference.json`); the drawing is untouched |
//! | `VISRETAINMODE` | session mirror of the persisted root `visRetainMode` preference (default `0`, `0..=2047` bitcode) | `SETVAR VISRETAINMODE <mask>` / `SYSVDLG VISRETAINMODE <mask>` through the host settings write (durable in `preference.json`); the drawing is untouched — consumed by xref attach/reload when `VISRETAIN` is `1` |
//!
//! Every one of them is readable **and** writable through `SETVAR`, and the write
//! reuses the ordinary command so there is exactly one setter per value.
//!
//! The AutoCAD "Saved In: Drawing" file-level variables among these
//! (`SNAPUNIT`, `GRID`, `SNAP`, `ORTHO`, `TEXTSIZE`, `WIPEOUTFRAME`, `CVPORT`,
//! `ELEV`, `CECOLOR`, `CELTYPE`, `CELWEIGHT`, `CETRANSPARENCY`, `TEXTSTYLE`)
//! stay session-owned at runtime and are carried into `.ymodel`
//! (`document.json` → `variables.file_settings`) by the host snapshot, so a
//! save/reopen round-trips them. `OSMODE`/`QPMODE`/`QPLOCATION` (registry), the
//! polar-tracking tokens `AUTOSNAP`/`POLARANG`/`POLARADDANG`/`POLARMODE`/
//! `POLARDIST`/`SNAPTYPE` (registry) and `FSMODE`/`EXPLMODE`/`EXPMODE` (not
//! saved) remain session-only: nothing about them is written into the document.
//!
//! # `SYSVARMONITOR`
//!
//! `SYSVARMONITOR ADD <name>` starts watching one modelled variable and records
//! its current value as the snapshot. `REMOVE <name>` stops watching it.
//! `LIST [<name>]` (and the bare selector) reads the live value through the same
//! reader and reports `sysvarmonitor.changed` when the value differs from the
//! snapshot, then updates the snapshot. There is **no background notification**: a
//! change is discovered only when the monitor is queried, and nothing is invented
//! between queries.
//!
//! The monitor is session state only: no transaction, no revision bump, no
//! `cad-history` entry, no `ChangeSet` and no persisted preference.

use super::*;
use crate::app_reports_ext::{diagnostic, report_outcome};
use crate::app_utility::document_drawing;

/// The `SETVAR` closed set: the system variables this build really models, in
/// report order. `SETVAR`, `SYSVDLG` and the `SYSVARMONITOR` watch set read
/// exactly this list, so a report can never advertise a variable the router does
/// not model.
pub const MODELLED_SYSTEM_VARIABLES: [&str; 53] = [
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
        "GRID" => ModelledValue::Value(session.grid_enabled().to_string(), "boolean"),
        "SNAP" => ModelledValue::Value(session.snap_grid_enabled().to_string(), "boolean"),
        "ORTHO" => ModelledValue::Value(session.ortho_enabled().to_string(), "boolean"),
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
        // (`cad_db::drawing::header_geometry`). `None` means this database holds
        // no value at all: the importer does not read these variables, so a
        // default would be indistinguishable from a real one.
        "INSBASE" => match drawing.insertion_base() {
            Some(base) => ModelledValue::Value(
                format!("{},{},{}", base.x, base.y, base.z),
                "point",
            ),
            None => ModelledValue::Absent(
                "setvar.not_stored: INSBASE ($INSBASE) is modelled but this drawing stores no \
                 insertion base point — the importer of this build does not read $INSBASE, so no \
                 origin value is reported as if it were the file's (set it with `BASE <x> <y> \
                 [<z>]`)"
                    .into(),
            ),
        },
        "LIMMIN" => match drawing.limits_min() {
            Some([x, y]) => ModelledValue::Value(format!("{x},{y}"), "point"),
            None => ModelledValue::Absent(
                "setvar.not_stored: LIMMIN ($LIMMIN) is modelled but this drawing stores no minimum \
                 limit corner — the importer of this build does not read it and no command has \
                 written it (set both corners with `LIMITS <min_x> <min_y> <max_x> <max_y>`)"
                    .into(),
            ),
        },
        "LIMMAX" => match drawing.limits_max() {
            Some([x, y]) => ModelledValue::Value(format!("{x},{y}"), "point"),
            None => ModelledValue::Absent(
                "setvar.not_stored: LIMMAX ($LIMMAX) is modelled but this drawing stores no maximum \
                 limit corner — the importer of this build does not read it and no command has \
                 written it (set both corners with `LIMITS <min_x> <min_y> <max_x> <max_y>`)"
                    .into(),
            ),
        },
        _ => return None,
    };
    Some(value)
}

impl Application {
    /// `SETVAR <name>`: report one modelled variable's current value.
    ///
    /// A name outside the closed set is the stable `setvar.unknown_variable`
    /// refusal (unchanged); a modelled name with no current value is
    /// `setvar.not_stored` with the reason. Nothing is ever printed as a default.
    pub(crate) fn setvar_report(
        &self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::SetVar(name) = &command.payload else {
            return Err(CadError::InvalidInput(
                "setvar.needs_name: SETVAR needs a variable name, e.g. `SETVAR PDMODE`".into(),
            ));
        };
        let name = name.trim().to_ascii_uppercase();
        if !self.workspace.documents.contains_key(&command.document) {
            // No document means no paper layout and no current viewport: the
            // documented `VPLAYEROVERRIDES` read is `0`, never a fabricated
            // viewport. `VPLAYEROVERRIDESMODE` is a session mirror and reports
            // its persisted value with the same no-document note.
            let message = match name.as_str() {
                "VPLAYEROVERRIDES" => Some(
                    "SETVAR VPLAYEROVERRIDES = 0 (integer); no document is open, so there is \
                     no paper layout or current viewport"
                        .to_string(),
                ),
                "VPLAYEROVERRIDESMODE" => Some(format!(
                    "SETVAR VPLAYEROVERRIDESMODE = {} (integer); no document is open, so the \
                     session mirror value is reported",
                    if session.vplayer_overrides_mode() {
                        "1"
                    } else {
                        "0"
                    }
                )),
                "ZOOMWHEEL" => Some(format!(
                    "SETVAR ZOOMWHEEL = {} (integer); no document is open, so the session mirror \
                     value is reported",
                    if session.zoom_wheel_reversed() {
                        "1"
                    } else {
                        "0"
                    }
                )),
                _ => None,
            };
            if let Some(message) = message {
                return Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "setvar.value".into(),
                        message,
                    }],
                    measurement: None,
                    point_report: None,
                });
            }
        }
        let drawing = document_drawing(self, command)?;
        let value = modelled_system_variable(&drawing, session, &name).ok_or_else(|| {
            CadError::InvalidInput(format!(
                "setvar.unknown_variable: SETVAR does not model '{name}'; the closed set is {}",
                MODELLED_SYSTEM_VARIABLES.join(", ")
            ))
        })?;
        let (value, kind) = match value {
            ModelledValue::Value(value, kind) => (value, kind),
            ModelledValue::Absent(reason) => return Err(CadError::InvalidInput(reason)),
        };
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "setvar.value".into(),
                message: format!("SETVAR {name} = {value} ({kind})"),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `SETVAR MAXACTVP <n>`: write the drawing-header `$MAXACTVP` value.
    ///
    /// One header-only revision (`ChangeSet` with an empty object change list)
    /// when the value changes; the already stored value is an authoritative
    /// no-op. The write records no undo step (`cad-history` has no
    /// header-variable patch kind), and Viewer mode may report the value but
    /// not set it.
    pub(crate) fn set_max_active_viewports_command(
        &mut self,
        session: &SessionState,
        command: &Command,
        value: u16,
    ) -> CadResult<CommandOutcome> {
        if session.app_mode() == AppMode::Viewer {
            return Err(CadError::PermissionDenied);
        }
        let document_id = command.document;
        let drawing = document_drawing(self, command)?;
        let mut candidate = drawing.as_ref().clone();
        let changeset = candidate.set_max_act_viewports(
            value,
            crate::app_drawing::next_transaction_id(),
            "set MAXACTVP",
        )?;
        let changed = changeset.before != changeset.after;
        self.workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::Invariant("document disappeared while publishing".into()))?
            .drawing = Arc::new(candidate);
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(changeset)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.maxactvp".into(),
                message: format!(
                    "MAXACTVP: drawing header value is now {value}{}",
                    if changed {
                        ""
                    } else {
                        " (already stored, no change)"
                    }
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// Dispatch one `SYSVARMONITOR` action.
    pub(crate) fn sysvar_monitor(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let action =
            match &command.payload {
                CommandPayload::None => SysVarMonitorAction::List(None),
                CommandPayload::SysVarMonitor(action) => action.clone(),
                _ => return Err(CadError::InvalidInput(
                    "sysvarmonitor.invalid_payload: SYSVARMONITOR takes ADD|REMOVE|LIST <name> or \
                     no payload"
                        .into(),
                )),
            };
        let drawing = document_drawing(self, command)?;
        match action {
            SysVarMonitorAction::Add(name) => {
                let name = watched_name(&name)?;
                let (value, kind) = current_value(&drawing, session, &name)?;
                let added = session.sysvar_monitor.add(name.clone(), value.clone());
                let (code, message) = if added {
                    (
                        "sysvarmonitor.added",
                        format!(
                            "SYSVARMONITOR: monitoring {name} = {value} ({kind}); the monitor is \
                             session state only and nothing was written to the drawing"
                        ),
                    )
                } else {
                    (
                        "sysvarmonitor.already_monitored",
                        format!(
                            "SYSVARMONITOR: {name} is already monitored and its earlier snapshot \
                             was kept; LIST reports a change against that snapshot"
                        ),
                    )
                };
                Ok(report_outcome(vec![diagnostic(code, message)]))
            }
            SysVarMonitorAction::Remove(name) => {
                let name = watched_name(&name)?;
                let _ = current_value(&drawing, session, &name)?;
                let removed = session.sysvar_monitor.remove(&name);
                Ok(report_outcome(vec![diagnostic(
                    if removed {
                        "sysvarmonitor.removed"
                    } else {
                        "sysvarmonitor.not_monitored"
                    },
                    if removed {
                        format!(
                            "SYSVARMONITOR: {name} is no longer monitored; the drawing and the \
                             session value were not changed"
                        )
                    } else {
                        format!("SYSVARMONITOR: {name} was not monitored; nothing changed")
                    },
                )]))
            }
            SysVarMonitorAction::List(Some(name)) => {
                let name = watched_name(&name)?;
                let (value, kind) = current_value(&drawing, session, &name)?;
                if !session.sysvar_monitor.contains(&name) {
                    return Ok(report_outcome(vec![diagnostic(
                        "sysvarmonitor.not_monitored",
                        format!(
                            "SYSVARMONITOR LIST: {name} is not monitored; use `SYSVARMONITOR ADD \
                             {name}` to start watching it"
                        ),
                    )]));
                }
                let snapshot = session
                    .sysvar_monitor
                    .snapshot(&name)
                    .map(str::to_string)
                    .unwrap_or_default();
                let (code, message) = monitor_row(&name, &value, kind, &snapshot);
                session.sysvar_monitor.record(&name, value);
                Ok(report_outcome(vec![
                    diagnostic(code, message),
                    summary(1, "SYSVARMONITOR LIST"),
                ]))
            }
            SysVarMonitorAction::List(None) => {
                let names: Vec<String> =
                    session.sysvar_monitor.names().map(str::to_string).collect();
                if names.is_empty() {
                    return Ok(report_outcome(vec![
                        diagnostic(
                            "sysvarmonitor.no_variables",
                            format!(
                                "SYSVARMONITOR: no variables are monitored; use `SYSVARMONITOR ADD \
                                 <name>` with one of {}",
                                MODELLED_SYSTEM_VARIABLES.join(", ")
                            ),
                        ),
                        summary(0, "SYSVARMONITOR"),
                    ]));
                }
                let mut diagnostics = Vec::with_capacity(names.len() + 1);
                let mut changes = 0usize;
                for name in names {
                    let (value, kind) = current_value(&drawing, session, &name)?;
                    let snapshot = session
                        .sysvar_monitor
                        .snapshot(&name)
                        .map(str::to_string)
                        .unwrap_or_default();
                    let (code, message) = monitor_row(&name, &value, kind, &snapshot);
                    if code == "sysvarmonitor.changed" {
                        changes += 1;
                    }
                    diagnostics.push(diagnostic(code, message));
                    session.sysvar_monitor.record(&name, value);
                }
                diagnostics.push(summary(
                    changes,
                    &format!(
                        "SYSVARMONITOR: {} variable(s) monitored",
                        session.sysvar_monitor.len()
                    ),
                ));
                Ok(report_outcome(diagnostics))
            }
        }
    }
}

/// One monitor row: a change against the snapshot, or the current value.
fn monitor_row(name: &str, value: &str, kind: &str, snapshot: &str) -> (&'static str, String) {
    if snapshot == value {
        (
            "sysvarmonitor.value",
            format!("SYSVARMONITOR LIST: {name} = {value} ({kind}); unchanged since the snapshot"),
        )
    } else {
        (
            "sysvarmonitor.changed",
            format!(
                "SYSVARMONITOR: {name} changed from {snapshot} to {value} ({kind}); the snapshot \
                 was updated"
            ),
        )
    }
}

fn summary(changes: usize, prefix: &str) -> Diagnostic {
    diagnostic(
        "sysvarmonitor.summary",
        format!(
            "{prefix}: {changes} change(s) reported; detection runs only when the monitor is \
             queried, so no background notification is claimed"
        ),
    )
}

/// Normalize and validate the name shape (the modelled closed set is checked by
/// [`current_value`], which carries its own stable refusal).
fn watched_name(name: &str) -> CadResult<String> {
    let name = name.trim().to_ascii_uppercase();
    if name.is_empty() {
        return Err(CadError::InvalidInput(
            "sysvarmonitor.invalid_name: SYSVARMONITOR needs a variable name".into(),
        ));
    }
    Ok(name)
}

/// Read one modelled value, refusing an unmodelled name by name and a modelled
/// name with no current value by its own reason.
fn current_value(
    drawing: &cad_db::DrawingDatabase,
    session: &SessionState,
    name: &str,
) -> CadResult<(String, &'static str)> {
    match modelled_system_variable(drawing, session, name) {
        Some(ModelledValue::Value(value, kind)) => Ok((value, kind)),
        Some(ModelledValue::Absent(reason)) => Err(CadError::InvalidInput(reason)),
        None => Err(CadError::InvalidInput(format!(
            "sysvarmonitor.unknown_variable: SYSVARMONITOR does not model '{name}'; the closed set \
             is {}",
            MODELLED_SYSTEM_VARIABLES.join(", ")
        ))),
    }
}
