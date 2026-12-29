// Split out of `options-tables.ts` (piece 2) to keep both files within the 500-line gate.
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
  close: 'dialog.options.close',
  retry: 'dialog.options.retry',
  loading: 'dialog.options.loading',
  saving: 'dialog.options.saving',
  readOnly: 'dialog.options.read_only',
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
   * `profiles` and `plugins` are such tabs: their rows are not the staged
   * settings list, their actions take effect on the host immediately, and each
   * owns its own states. Without this flag [`optionsTabs`] would drop them for
   * owning no field and the rail would silently lose the tabs.
   */
  readonly selfRendered?: boolean;
}

/**
 * The tab bar, official 2024 order, followed by this build's Plugins extension.
 * `fields` are resolved from [`OPTIONS_FIELDS`] so a control cannot appear in
 * two places; see [`optionsTabs`] for the filtered list the dialog actually
 * renders (empty tabs are dropped, except the pending shells and the
 * self-rendered tabs).
 *
 * Plugins sits last, after the official settings tabs: the profiles page and
 * Plugins both write host actions instead of the staged draft, so neither reads
 * as one more settings page. `system` is an unmodelled shell; `profiles` and
 * `plugins` are self-rendered pages; `files` keeps the fonts rows and shows the
 * pending layout for the rest of its official groups, while `modeling3d` places
 * the real ZOOMWHEEL row inside its grouped official layout.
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
  { id: 'profiles', labelKey: 'options.tab.profiles', icon: 'properties', selfRendered: true },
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
