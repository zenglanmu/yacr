#![allow(unused_imports, unused_macros)]
use super::*;

/// The closed set of variables `SETVAR` reports or writes.
pub(crate) const MODELLED_VARIABLES: &[&str] = &[
    "PDMODE",
    "PDSIZE",
    "SNAPUNIT",
    "LTSCALE",
    // `CANNOSCALE` is the drawing's active annotation scale name; the write is
    // validated against the drawing's `ACAD_SCALELIST` (only a stored scale
    // name is accepted) and goes through the same `CANNOSCALE` write handler.
    "CANNOSCALE",
    // `MAXACTVP` is Saved in Drawing (initial 64, range 1..=256): the display
    // side limits active layout viewports, plotting is explicitly unaffected.
    // `SETVAR MAXACTVP <n>` writes the drawing header through its one setter.
    "MAXACTVP",
    "GRID",
    "SNAP",
    "ORTHO",
    // `OSMODE` is the session object-snap mode bitcode (AutoCAD 2024 initial
    // value 4133). Session-only: `SETVAR OSMODE <n>` writes the token, never
    // the drawing; the six modelled bits filter snap candidates and every
    // other bit is stored and preserved verbatim.
    "OSMODE",
    // `QPMODE`/`QPLOCATION` are the session Quick Properties tokens (AutoCAD
    // 2024 initial values -1 and 0): the quick-properties auto-display path
    // reads them from `cad_status` and these writes are session-only, never
    // touching the drawing.
    "QPMODE",
    "QPLOCATION",
    // `SELECTIONCYCLING` is the session/registry token behind overlapping-object
    // selection cycling: `0` off, `1` badge + candidate list box, `2` opens
    // the floating candidate dialog instead of the list box (drawn by the
    // chrome from the real candidate rows) and a negative value = off but the
    // setting is stored (Ctrl+W's toggle). Session-only: the write never
    // touches the drawing, a revision or undo.
    "SELECTIONCYCLING",
    // `PICKADD` controls whether an ordinary click adds to or replaces the
    // current selection set: `0` replace (Shift adds), `1` add (Shift removes),
    // `2` add and keep objects selected after SELECT (initial), `3` replace.
    // User-settings / registry-style session state only: the write never touches
    // the drawing, a revision or undo.
    "PICKADD",
    // The polar-tracking tokens (registry-style, session-only): `AUTOSNAP` (the
    // F10/F11 bitcode, 63 initially), `POLARANG` (increment, 90),
    // `POLARADDANG` (additional angles, `""`), `POLARMODE` (bitcode, 0),
    // `POLARDIST` (PolarSnap distance, 0 = `SNAPUNIT`) and `SNAPTYPE` (0 grid
    // snap, 1 PolarSnap). None of them writes the drawing, a revision or undo.
    "AUTOSNAP",
    "POLARANG",
    "POLARADDANG",
    "POLARMODE",
    "POLARDIST",
    "SNAPTYPE",
    // The seven dynamic-input preference tokens: persisted in the host's
    // `preference.json` (`interaction.dyn*`) and mirrored into the session for
    // the command layer. `SETVAR <name> <value>` writes through the settings
    // path, so the choice survives a restart.
    "DYNPIVIS",
    "DYNPICOORDS",
    "DYNPIFORMAT",
    "DYNDIGRIP",
    "DYNDIVIS",
    "DYNTOOLTIPS",
    "DYNINFOTIPS",
    // `HPASSOC` (registry-scoped hatch associativity, default `1`): persisted in
    // the host's `preference.json` root `hatchAssoc` leaf and mirrored into the
    // session. `SETVAR HPASSOC 0|1` writes through that settings path.
    "HPASSOC",
    // `VPLAYEROVERRIDESMODE` (registry-scoped display/plot gate, default `1`):
    // persisted in the host's `preference.json` root `vplayerOverridesMode`
    // leaf and mirrored into the session. `SETVAR VPLAYEROVERRIDESMODE 0|1`
    // writes through that settings path.
    "VPLAYEROVERRIDESMODE",
    // `VPLAYEROVERRIDES` is read-only (current paper viewport override query);
    // it is listed so `SETVAR VPLAYEROVERRIDES` reports, while a write is
    // refused by name in `setvar_write`.
    "VPLAYEROVERRIDES",
    // `ZOOMWHEEL` (registry-scoped mouse-wheel zoom direction, default `0`:
    // forward zooms in): persisted in the host's `preference.json` root
    // `zoomWheel` leaf and mirrored into the session. `SETVAR ZOOMWHEEL 0|1`
    // writes through that settings path; the drawing is untouched.
    "ZOOMWHEEL",
    // The four stored-only Layer Settings saved in the drawing (minor 76
    // `variables.file_settings` keys): `LAYEREVAL` (`0..=2`), `LAYERNOTIFY`
    // (6-bit mask `0..=63`), `VISRETAIN` (`0|1`) and `XREFOVERRIDE` (`0|1`).
    // `SETVAR` writes go through the typed `LayerSettings` payload and the
    // host file-settings sync marks the drawing header dirty; no layer
    // evaluation/notification/xref behavior is run.
    "LAYEREVAL",
    "LAYERNOTIFY",
    "VISRETAIN",
    "XREFOVERRIDE",
    // The two persisted Layer Settings preferences: `LAYEREVALCTL` (default
    // `1`, root `layerEvalCtl`; stored/reported only) and `SHOWLAYERUSAGE`
    // (default `0`, root `showLayerUsage`; the Layers palette reads it).
    "LAYEREVALCTL",
    "SHOWLAYERUSAGE",
    // `VISRETAINMODE` (registry-scoped xref layer property reload bitcode,
    // default `0`, `0..=2047`): persisted in the host's `preference.json` root
    // `visRetainMode` leaf and mirrored into the session. Consumed by the xref
    // attach/reload merge when the drawing's `VISRETAIN` is `1`.
    "VISRETAINMODE",
    "TEXTSIZE",
    "WIPEOUTFRAME",
    // Wave 31: four values whose storage already existed but that `SETVAR` did
    // not list. Each one writes through its ordinary command (one setter per
    // value): `CVPORT` is session-only and writes **nothing** to the drawing,
    // while `INSBASE`/`LIMMIN`/`LIMMAX` are drawing-header values written by
    // `BASE`/`LIMITS`. The list mirrors the application's
    // `MODELLED_SYSTEM_VARIABLES` closed set (the reader the reports use), so a
    // variable is never writable here without being readable there.
    "CVPORT",
    "INSBASE",
    "LIMMIN",
    "LIMMAX",
    // The two session tokens the create funnel and `FS` read: `ELEV` (the
    // elevation new objects are created at) and `FSMODE` (the `FS` chain mode).
    // Both are session-only: the write goes through the very command the typed
    // `ELEV <height>` / `FSMODE ON|OFF` line dispatches and never touches the
    // drawing.
    "ELEV",
    "FSMODE",
    // `EXPLMODE` (spelled `EXPMODE` in the coverage docs and accepted as an
    // alias) is the non-uniformly scaled block switch the EXPLODE path reads.
    // Session-only, same storage the typed `EXPLODE MODE 0|1` line writes.
    "EXPLMODE",
    "EXPMODE",
    // Session current-property tokens: CECOLOR routes through the existing
    // `COLOR` command; CELTYPE/CELWEIGHT validate against the drawing's
    // linetype table / canonical lineweight list and drive the create funnel.
    "CECOLOR",
    "CELTYPE",
    "CELWEIGHT",
    "CETRANSPARENCY",
    // `TEXTSTYLE` is the session current text style new TEXT/MTEXT/TOLERANCE/
    // ATTDEF/SHAPE entities resolve. The writer validates the name against the
    // open drawing's style table and writes no geometry.
    "TEXTSTYLE",
    // Round 57: real session aliases and session-owned tokens. `GRIDMODE`,
    // `SNAPMODE` and `ORTHOMODE` are the AutoCAD reference names for the
    // existing `GRID`/`SNAP`/`ORTHO` switches (same flag, same setter);
    // `CLAYER` writes the session active layer through the ordinary
    // `SetActiveLayer` command; `VIEWRES` reuses the session `VIEWRES`
    // command; `POLYSIDES`, `FILLETRAD`, `CHAMFERA` and `CHAMFERB` write the
    // existing session tool parameters POLYGON/FILLET/CHAMFER consume. None of
    // them writes the drawing.
    "GRIDMODE",
    "SNAPMODE",
    "ORTHOMODE",
    "CLAYER",
    "VIEWRES",
    "POLYSIDES",
    "FILLETRAD",
    "CHAMFERA",
    "CHAMFERB",
    // `DIMASSOC` (registry-scoped dimension associativity, default `2`):
    // persisted in the host's `preference.json` root `dimAssoc` leaf and
    // mirrored into the session. `SETVAR DIMASSOC 0|1|2` writes through that
    // settings path; `0`/`1` only stop new creation-time records, `2` enables
    // the bounded CIRCLE/ARC source record, and an explicit `DIMREASSOCIATE`
    // attaches a record at every value.
    "DIMASSOC",
    // `HPGAPTOL` (registry-scoped hatch gap tolerance, default `0.0` world
    // units): persisted in the host's `preference.json` root `hpgapTol` leaf
    // and mirrored into the session. `SETVAR HPGAPTOL <decimal>` writes one
    // plain non-negative finite decimal through that settings path; a positive
    // value bridges open `LINE`/`ARC` boundary endpoints within the tolerance
    // when a new hatch is created (`0` bridges nothing).
    "HPGAPTOL",
];
/// The three shell settings `SETVAR` can **write** but not read.
///
/// They are persisted host preferences (`navvcubeDisplay`,
/// `viewCubeIn2d`, `viewCubeIn3d`), not session/drawing sysvars, so
/// `SETVAR <name>` (the report form) stays explicitly unmodelled: it returns a
/// clear "use the setter" refusal rather than a fabricated value.
pub(crate) const WRITE_ONLY_VARIABLES: &[&str] = &[
    "NAVVCUBEDISPLAY",
    "DISPLAYVIEWCUBEIN2D",
    "DISPLAYVIEWCUBEIN3D",
];
