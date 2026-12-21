// The Options dialog's tab/field tables and the host command names they use.
import { GPU_FIELDS, fieldVisible } from './gpu-fields.ts';
import { IMPORT_FIELDS } from './import-fields.ts';
import { MSAA_FIELDS } from './msaa-fields.ts';
import { ORBIT_POLE_FIELDS } from './orbit-fields.ts';
import type { OptionField } from './unit-fields.ts';
import { UNIT_FIELDS } from './unit-fields.ts';

/** Stable refusal codes the host returns (the dialog maps each to catalog copy). */
export const SETTINGS_ERROR = Object.freeze({
  invalidValue: 'settings.invalid_value',
  invalidPlotFormat: 'settings.invalid_plot_format',
  unknownKey: 'settings.unknown_key',
});

/** The only plot formats the host can produce (`"svg" | "pdf"`). */
export const PLOT_FORMATS: readonly string[] = Object.freeze(['svg', 'pdf']);

/**
 * The DXF container versions a Save-As may write (`"2010" | "2013" | "2018"`).
 *
 * These are the host's `ui.export.dxfVersion` tokens, default first: `2010`
 * writes inline SAT text, `2013`/`2018` write the SAB blob in `ACDSDATA`. They
 * are a **save-time** choice — the next DXF save uses the value, the open
 * drawing is never re-encoded — and the host accepts exactly this list (a
 * `"2019"` is refused, never folded back onto a default).
 */
export const DXF_VERSIONS: readonly string[] = Object.freeze(['2010', '2013', '2018']);

/**
 * The ACIS payload versions a Save-As may write (`"7.0" | "21.0"`).
 *
 * The host's `ui.export.acisVersion` tokens, default first. The version selects
 * the header version of a 3DSOLID's ACIS payload (`7.0` = header 700, `21.0` =
 * ASM header 21800), not which solids are exported, and it is applied when the
 * file is saved. `21.0` needs a DXF of 2013 or later.
 */
export const ACIS_VERSIONS: readonly string[] = Object.freeze(['7.0', '21.0']);

/**
 * The graphics backends the user may ask WGPU for (`"auto" | "vulkan" | "dx12"`).
 *
 * The values are the shared wire contract: the host stores the choice under the
 * JSON key `wgpu_backend` with exactly these spellings, and `"auto"` is the
 * default. The renderer decides per platform what a choice can actually do, so
 * the list is the same everywhere; this dialog only reports and writes it.
 */
export const WGPU_BACKENDS: readonly string[] = Object.freeze(['auto', 'vulkan', 'dx12']);

/** The UI languages this build ships (`localStorage['yacr.locale']`). */
export const LOCALE_CHOICES: readonly string[] = Object.freeze(['zh-CN', 'en']);

/**
 * The two UI themes the host really draws (`"dark" | "light"`).
 *
 * The tokens are the host's `theme` setting values (the same closed set the
 * theme toggle writes), default first. The dialog only reads and writes them;
 * the theme is applied by `theme/theme.ts` after the host confirms it.
 */
export const THEME_CHOICES: readonly string[] = Object.freeze(['dark', 'light']);

/**
 * The dialog's own catalog keys. The tab/field/help/unit/error keys live on the
 * descriptors below, so every catalog key has exactly one declaration site.
 */
export const OPTIONS_KEYS = Object.freeze({
  title: 'dialog.options.title',
  ribbonEntry: 'file.options',
  apply: 'dialog.options.apply',
  ok: 'dialog.options.ok',
  cancel: 'dialog.options.cancel',
  help: 'dialog.options.help',
  helpPending: 'dialog.options.help_pending',
  currentProfile: 'dialog.options.current_profile',
  currentDrawing: 'dialog.options.current_drawing',
  profileUnavailable: 'dialog.options.profile_unavailable',
  close: 'dialog.options.close',
  retry: 'dialog.options.retry',
  loading: 'dialog.options.loading',
  saving: 'dialog.options.saving',
  readOnly: 'dialog.options.read_only',
  noChanges: 'dialog.options.no_changes',
  changed: 'dialog.options.changed',
  missing: 'options.value.missing',
  errorGeneric: 'options.error.generic',
  errorLoad: 'options.error.load_failed',
  errorNotVisible: 'options.error.not_visible',
});

/** One entry of the tab rail. */
export interface OptionTab {
  readonly id: string;
  readonly labelKey: string;
  readonly icon: string;
  /**
   * An unmodelled official tab: it owns no settings field and renders the
   * pending panel naming the official groups this build does not model.
   *
   * Without this flag [`optionsTabs`] would drop the tab for owning no field,
   * which would hide the pending boundary instead of stating it.
   */
  readonly pending?: boolean;
  /**
   * The tab draws its own content instead of the staged settings list.
   *
   * `plugins` is the one such tab: its rows are not `cad_settings` keys, its
   * actions take effect on the host immediately, and it owns its loading /
   * unsupported / failed states. Without this flag [`optionsTabs`] would drop it
   * for owning no field and the rail would silently lose the tab.
   */
  readonly selfRendered?: boolean;
}

/**
 * The tab bar, official 2024 order, followed by this build's Plugins extension.
 * `fields` are resolved from [`OPTIONS_FIELDS`] so a control cannot appear in
 * two places; see [`optionsTabs`] for the filtered list the dialog actually
 * renders (empty tabs are dropped, except the pending shells and the
 * self-rendered Plugins tab).
 *
 * Plugins sits last, after the official settings tabs: it is the only tab whose
 * changes are not staged and restart-gated, so it must not read as one more
 * settings page. `system` and `profiles` are unmodelled shells; `files` keeps
 * the fonts rows and shows the pending statement for the rest of its official
 * groups, while `modeling3d` keeps the real ZOOMWHEEL row and states its
 * remaining official groups as an omitted notice.
 */
export const OPTIONS_TABS: readonly OptionTab[] = Object.freeze<OptionTab[]>([
  { id: 'files', labelKey: 'options.tab.files', icon: 'open' },
  { id: 'display', labelKey: 'options.tab.display', icon: 'grid' },
  { id: 'openSave', labelKey: 'options.tab.openSave', icon: 'save' },
  { id: 'plot', labelKey: 'options.tab.plot', icon: 'printer' },
  { id: 'system', labelKey: 'options.tab.system', icon: 'settings', pending: true },
  { id: 'user', labelKey: 'options.tab.user', icon: 'language' },
  { id: 'drafting', labelKey: 'options.tab.drafting', icon: 'snap' },
  { id: 'modeling3d', labelKey: 'options.tab.modeling3d', icon: 'view' },
  { id: 'selection', labelKey: 'options.tab.selection', icon: 'select' },
  { id: 'profiles', labelKey: 'options.tab.profiles', icon: 'properties', pending: true },
  { id: 'plugins', labelKey: 'options.tab.plugins', icon: 'settings', selfRendered: true },
]);

/**
 * Old or alternate page ids a shell entry may still hand to
 * [`requestOptionsTab`]. The dialog resolves them before selecting a tab; an
 * id outside this table and the tab list falls back to the first tab.
 *
 * `drafting` and `files` keep their ids (the tabs still exist), so they need no
 * alias: `drafting` now means the official Drafting page and `files` the
 * official Files page. The three aliases below cover semantic entries that no
 * longer name a single tab (`Units & Files` was split across `user` and
 * `openSave`).
 */
export const OPTIONS_TAB_ALIASES: Readonly<Record<string, string>> = Object.freeze({
  'drafting-selection': 'drafting',
  draftingSelection: 'drafting',
  'open-and-save': 'openSave',
  openAndSave: 'openSave',
  'units-files': 'user',
  unitsFiles: 'user',
  units: 'user',
  modeling: 'modeling3d',
});

/**
 * The complete control table.
 *
 * `wire` is the `cad_settings` field, `key` is the `cad_set_setting` key (absent
 * for the two non-settings controls: the read-only effective fonts directory and
 * the UI language). `kind` selects the editor: `bool`, `number`, `real`, `color`,
 * `select`, `path`, `readonly`, `locale`. Number fields carry the host's own range
 * and the unit suffix key; a value outside it is refused, never clamped. A
 * `select` field whose options have their own copy carries `choiceKeyPrefix`, and
 * its refusal code can be overridden with `errorCode` when the host reports a more
 * specific one.
 */
export const OPTIONS_FIELDS: readonly OptionField[] = Object.freeze<OptionField[]>([
  {
    // Official Display > Window Elements > Color theme. The host already
    // persists `theme` (`dark`/`light`), reports it as `cad_settings.theme` and
    // `cad_status.theme`, and applies the matching canvas backgrounds when the
    // write lands. This row exposes that existing setting; it invents neither a
    // new key nor a document property. A staged choice changes nothing until
    // Apply/OK, and the theme is applied only after the read-back confirms it.
    id: 'theme',
    tab: 'display',
    kind: 'select',
    wire: 'theme',
    key: 'theme',
    choices: THEME_CHOICES,
    choiceKeyPrefix: 'options.theme',
    labelKey: 'options.field.theme',
    helpKey: 'options.help.theme',
  },
  {
    id: 'backgroundModel',
    tab: 'display',
    kind: 'color',
    wire: 'backgroundModel',
    key: 'backgroundModel',
    labelKey: 'options.field.backgroundModel',
    helpKey: 'options.help.backgroundModel',
  },
  {
    id: 'backgroundPaper',
    tab: 'display',
    kind: 'color',
    wire: 'backgroundPaper',
    key: 'backgroundPaper',
    labelKey: 'options.field.backgroundPaper',
    helpKey: 'options.help.backgroundPaper',
  },
  {
    id: 'crosshairSize',
    tab: 'display',
    kind: 'number',
    wire: 'crosshairPercent',
    key: 'crosshairSize',
    min: 1,
    max: 100,
    unitKey: 'options.unit.percent',
    labelKey: 'options.field.crosshairSize',
    helpKey: 'options.help.crosshairSize',
  },
  {
    id: 'grid',
    tab: 'display',
    kind: 'bool',
    wire: 'grid',
    key: 'grid',
    labelKey: 'options.field.grid',
    helpKey: 'options.help.grid',
  },
  {
    id: 'axes',
    tab: 'display',
    kind: 'bool',
    wire: 'axes',
    key: 'axes',
    labelKey: 'options.field.axes',
    helpKey: 'options.help.axes',
  },
  {
    id: 'selectionHighlight',
    tab: 'display',
    kind: 'bool',
    wire: 'selectionHighlight',
    key: 'selectionHighlight',
    labelKey: 'options.field.selectionHighlight',
    helpKey: 'options.help.selectionHighlight',
  },
  {
    id: 'snapHints',
    tab: 'display',
    kind: 'bool',
    wire: 'snapHints',
    key: 'snapHints',
    labelKey: 'options.field.snapHints',
    helpKey: 'options.help.snapHints',
  },
  ...GPU_FIELDS,
  ...MSAA_FIELDS,
  {
    id: 'snapEnabled',
    tab: 'drafting',
    kind: 'bool',
    wire: 'snapEnabled',
    key: 'snapEnabled',
    labelKey: 'options.field.snapEnabled',
    helpKey: 'options.help.snapEnabled',
  },
  {
    // Selection preview: official Selection > Preview. It stays with the
    // selection rows instead of the drafting page.
    id: 'hoverPreview',
    tab: 'selection',
    kind: 'bool',
    wire: 'hoverPreview',
    key: 'hoverPreview',
    labelKey: 'options.field.hoverPreview',
    helpKey: 'options.help.hoverPreview',
  },
  {
    // `SNAPUNIT`: the grid-snap spacing in drawing units. The host accepts **any
    // finite spacing strictly greater than zero**, integer or fractional
    // (`crates/cad-app/src/snap.rs::snap_spacing_is_valid`), so this row must be
    // the decimal editor: the integer parser would refuse a legal `2.5`.
    //
    // `min` is `Number.MIN_VALUE`, the smallest positive double, which makes the
    // inclusive range check exactly the host's `spacing > 0`. The host has **no**
    // upper bound; `max` is only a typo guard here, so a larger value is refused
    // visibly (never clamped into something the user did not type). The host
    // re-validates every write and its refusal is the authoritative one.
    id: 'snapSpacing',
    tab: 'drafting',
    kind: 'real',
    wire: 'snapSpacing',
    key: 'snapSpacing',
    min: Number.MIN_VALUE,
    max: 1_000_000,
    unitKey: 'options.unit.drawing_units',
    labelKey: 'options.field.snapSpacing',
    helpKey: 'options.help.snapSpacing',
  },
  {
    // Official Selection > Pickbox Size.
    id: 'pickboxSize',
    tab: 'selection',
    kind: 'number',
    wire: 'pickboxSize',
    key: 'pickboxSize',
    min: 1,
    max: 50,
    unitKey: 'options.unit.pixel',
    labelKey: 'options.field.pickboxSize',
    helpKey: 'options.help.pickboxSize',
  },
  {
    // Aperture box of the selecting cursor. The official Drafting page also
    // lists "Aperture Size"; this build keeps the aperture with the other
    // selection rows (pickbox / preview / drag) so the Selection page carries
    // the complete pointer feedback.
    id: 'apertureSize',
    tab: 'selection',
    kind: 'number',
    wire: 'apertureSize',
    key: 'apertureSize',
    min: 1,
    max: 50,
    unitKey: 'options.unit.pixel',
    labelKey: 'options.field.apertureSize',
    helpKey: 'options.help.apertureSize',
  },
  {
    // The grip display limit (`GRIPOBJLIMIT`): grips are hidden when more than
    // this many objects are selected. The host's range is the system variable's
    // own `0..=32767`, and `0` is its documented "grips are always displayed"
    // value, so the row's floor is `0` while the official Options spinner starts
    // at 1 — the persisted preference has to keep a stored `0` meaning "no
    // limit" across restarts. The host re-validates every write.
    id: 'gripObjLimit',
    tab: 'selection',
    kind: 'number',
    wire: 'gripObjLimit',
    key: 'gripObjLimit',
    min: 0,
    max: 32767,
    unitKey: 'options.unit.objects',
    labelKey: 'options.field.gripObjLimit',
    helpKey: 'options.help.gripObjLimit',
  },
  {
    // The grip square size (`GRIPSIZE`): the side of the square a handle is
    // drawn with **and** the square a press grabs. The host derives both from
    // this one logical-pixel value (`view.grip.size`, default 5), so a larger
    // setting draws and hits a larger square; `0` is not a size and is refused,
    // which is why the row's floor is 1 while `GRIPOBJLIMIT` starts at 0. The
    // host re-validates every write.
    id: 'gripSize',
    tab: 'selection',
    kind: 'number',
    wire: 'gripSize',
    key: 'gripSize',
    min: 1,
    max: 255,
    unitKey: 'options.unit.pixel',
    labelKey: 'options.field.gripSize',
    helpKey: 'options.help.gripSize',
  },
  {
    // The 2D input scheme: when on, a primary-button drag pans instead of
    // box-selecting. The `cad_settings` field, the `cad_set_setting` key and the
    // persisted leaf are the same camelCase `leftDragPans`, and the host
    // re-validates every write. It changes what dragging in the drawing area
    // does to a selection window, so it belongs with the Selection rows.
    id: 'leftDragPans',
    tab: 'selection',
    kind: 'bool',
    wire: 'leftDragPans',
    key: 'leftDragPans',
    labelKey: 'options.field.leftDragPans',
    helpKey: 'options.help.leftDragPans',
  },
  {
    // The 3D orbit drag rate as a percentage of the base rate: 100 is the base
    // rate (`ORBIT_RADIANS_PER_PIXEL` in `cad/orbit.ts`), 25 is a quarter of it
    // and 200 twice. One multiplier for both mouse drags and touch swipes, so
    // the orientation ball and a one-finger drag across the surface speed up together.
    // Read from `cad_settings.orbitSensitivityPercent`, written through the
    // `cad_set_setting` key of the same spelling; the host re-validates `25..=200`
    // and its refusal is authoritative.
    //
    // `real`, not `number`: the host's rule is a closed **f64** interval
    // (`25.0..=200.0`, no integer requirement), so a hand-edited `60.5` is a
    // legal host value. The integer editor would seed it as "not reported" and
    // make the real setting uneditable; the decimal editor seeds and writes it.
    //
    // The official 3D Modeling page is an unmodelled shell in this build, so
    // the orbit and two-finger rows stay on Drafting rather than being placed
    // beside controls the host does not model.
    id: 'orbitSensitivity',
    tab: 'drafting',
    kind: 'real',
    wire: 'orbitSensitivityPercent',
    key: 'orbitSensitivityPercent',
    min: 25,
    max: 200,
    unitKey: 'options.unit.percent',
    labelKey: 'options.field.orbitSensitivity',
    helpKey: 'options.help.orbitSensitivity',
  },
  ...ORBIT_POLE_FIELDS,
  {
    // Two-finger gesture arbitration: centroid travel that commits a pan. The
    // chrome's pointer binding reads it from `cad_status.navigation`; the host
    // persists and reports it. The range is the schema's own `2..=48` CSS px,
    // and an out-of-range value is refused, never clamped.
    id: 'pinchPanDeadzone',
    tab: 'drafting',
    kind: 'number',
    wire: 'pinchPanDeadzonePx',
    key: 'pinchPanDeadzonePx',
    min: 2,
    max: 48,
    unitKey: 'options.unit.pixel',
    labelKey: 'options.field.pinchPanDeadzone',
    helpKey: 'options.help.pinchPanDeadzone',
  },
  {
    // The same threshold for the zoom channel: finger-distance change.
    id: 'pinchZoomDeadzone',
    tab: 'drafting',
    kind: 'number',
    wire: 'pinchZoomDeadzonePx',
    key: 'pinchZoomDeadzonePx',
    min: 2,
    max: 48,
    unitKey: 'options.unit.pixel',
    labelKey: 'options.field.pinchZoomDeadzone',
    helpKey: 'options.help.pinchZoomDeadzone',
  },
  {
    // Off (default) locks one channel until every finger lifts; on lets a
    // clearly dominant opposite motion re-commit mid-gesture.
    id: 'pinchSwitchChannel',
    tab: 'drafting',
    kind: 'bool',
    wire: 'pinchSwitchChannel',
    key: 'pinchSwitchChannel',
    labelKey: 'options.field.pinchSwitchChannel',
    helpKey: 'options.help.pinchSwitchChannel',
  },
  {
    // The official 3D Modeling > 3D Navigation > Reverse Mouse Wheel Zoom row
    // (`ZOOMWHEEL`, saved in the registry in the reference, persisted here in
    // `preference.json` as the root `zoomWheel` leaf and mirrored into the
    // session). The wire field, the `cad_set_setting` key and the persisted leaf
    // are the same camelCase spelling. Unchecked (false) = `0`: rolling the
    // wheel forward zooms in and rolling it backward zooms out; checked (true) =
    // `1` reverses that direction. The host re-validates the boolean and a
    // failed persistence rolls the session mirror back.
    id: 'zoomWheel',
    tab: 'modeling3d',
    kind: 'bool',
    wire: 'zoomWheel',
    key: 'zoomWheel',
    labelKey: 'options.field.zoomWheel',
    helpKey: 'options.help.zoomWheel',
  },
  {
    id: 'plotFormat',
    tab: 'plot',
    kind: 'select',
    wire: 'plotFormat',
    key: 'plotFormat',
    choices: PLOT_FORMATS,
    errorCode: SETTINGS_ERROR.invalidPlotFormat,
    labelKey: 'options.field.plotFormat',
    helpKey: 'options.help.plotFormat',
  },
  {
    // The DXF container written by the next Save-As (`ui.export.dxfVersion`).
    // A **save-time** choice: the host persists it and the exporter reads it when
    // it builds the file, so changing the row touches neither the open drawing
    // nor the session. The snapshot field, the write key and the config leaf are
    // the same camelCase `dxfVersion`; a value outside the list is refused with
    // the host's generic `settings.invalid_value`, never clamped to `2010`.
    //
    // Container before payload: the DXF row precedes the ACIS row, matching how
    // a saved file nests them (a DXF wraps whatever 3DSOLID payload it holds).
    id: 'dxfVersion',
    tab: 'openSave',
    kind: 'select',
    wire: 'dxfVersion',
    key: 'dxfVersion',
    choices: DXF_VERSIONS,
    labelKey: 'options.setting.dxf_version.label',
    helpKey: 'options.setting.dxf_version.help',
  },
  {
    // The ACIS payload version written into a saved 3DSOLID
    // (`ui.export.acisVersion`). Same staging and same save-time semantics as the
    // DXF row above: it changes only the encoding of the payload the next save
    // writes, never which solids are exportable and never the open drawing.
    id: 'acisVersion',
    tab: 'openSave',
    kind: 'select',
    wire: 'acisVersion',
    key: 'acisVersion',
    choices: ACIS_VERSIONS,
    labelKey: 'options.setting.acis_version.label',
    helpKey: 'options.setting.acis_version.help',
  },
  ...IMPORT_FIELDS,
  ...UNIT_FIELDS,
  {
    // The persisted **choice** for the drawing's font directory
    // (`ui.paths.fontsDir`). `wire` is the host's own `fontsDirOverride` field
    // while the **write** key is `fontsDir`, the name `cad_set_setting` accepts:
    // the two spellings are the host's and never folded together here. An empty
    // row is the documented "nothing saved" value, so clearing writes `""`
    // rather than inventing a path. The host re-validates every write; this row
    // accepts any single-line text because only the host can say what its
    // filesystem holds.
    //
    // The editable row exists only on a carrier that can read local directories
    // (the reported `native-below`); `OptionsDialog` hides it on `dom-canvas` and
    // on an unrecognised mode, where the picker would be a dead button. The
    // effective row below always renders, so the user still sees the directory
    // actually in use.
    id: 'fontsDir',
    tab: 'files',
    kind: 'path',
    wire: 'fontsDirOverride',
    key: 'fontsDir',
    labelKey: 'options.field.fontsDir',
    helpKey: 'options.help.fontsDir',
  },
  {
    // The directory the host is **actually** reading (`fontsDir`), which is not
    // the choice when it is unset or when the saved one is gone. Pure display
    // data: it carries no write key, and the dialog never derives it.
    id: 'fontsDirEffective',
    tab: 'files',
    kind: 'readonly',
    wire: 'fontsDir',
    labelKey: 'options.field.fontsDirEffective',
    helpKey: 'options.help.fontsDirEffective',
  },
  {
    id: 'language',
    tab: 'user',
    kind: 'locale',
    labelKey: 'options.field.language',
    helpKey: 'options.help.language',
  },
  {
    // The WGPU backend choice. Both the snapshot field and the write key are the
    // shared snake_case `wgpu_backend` (never camelCased into `wgpuBackend`), so
    // the host config key and this control cannot drift apart.
    id: 'wgpuBackend',
    tab: 'user',
    kind: 'select',
    wire: 'wgpu_backend',
    key: 'wgpu_backend',
    choices: WGPU_BACKENDS,
    choiceKeyPrefix: 'options.wgpuBackend',
    labelKey: 'options.field.wgpuBackend',
    helpKey: 'options.help.wgpuBackend',
  },
  {
    // The open-time format notice (`open.notice.*`, ADR-0041 D5). One switch for
    // every reverse-engineered format (DWG, DGN, SKP, RVT): a **root-level**
    // preference with no per-format record, so off silences them all and on
    // restores them all. `true` (the host default) shows the card once per open;
    // the card's own "Don't show again" button writes the same key through the
    // same `cad_set_setting` command, so the two entry points cannot disagree.
    // A host that does not report it leaves the row "not reported" rather than
    // seeding a `true` the host never said.
    id: 'formatNoticeEnabled',
    tab: 'user',
    kind: 'bool',
    wire: 'formatNoticeEnabled',
    key: 'formatNoticeEnabled',
    labelKey: 'options.field.formatNotice',
    helpKey: 'options.help.formatNotice',
  },
]);

export const FIELD_BY_ID = new Map<string, OptionField>(OPTIONS_FIELDS.map(field => [field.id, field]));

export const HEX_COLOUR = /^#[0-9a-fA-F]{6}$/;
