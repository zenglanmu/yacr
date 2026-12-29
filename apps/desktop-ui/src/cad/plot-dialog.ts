// Plot dialog model (pure data, no React/DOM).
//
// The bare `PLOT` (and its `PRINT` alias) open the Plot dialog; the dialog's
// `OK` applies the edited page setup and then runs the host's own `PLOT`
// command. This module resolves the typed word and maps the real `cad_status`
// projection (active space, paper layout, stored page setup) to the dialog's
// title, paper, plot scale and drawing orientation.
//
// What is editable is exactly what the stored page setup carries and what the
// typed `PAGESETUP` write accepts: paper name/width/height, scale and rotation
// (`PlotSettingsRecord`'s four facts, written as one undoable step). Everything
// else the official dialog shows — devices, plot area, offset, plot style,
// shaded viewport options, stamp, preview, copies — is either not modelled at
// all or a documented consequence of a fact this build really has, and is
// reported as `pending` with its own reason. Plot options report their fixed
// truth where the vector writer really has one (object lineweights and
// transparency on; plot styles and background plotting off) and stay pending
// otherwise. No control ever shows a fabricated editable value.
import type { CadLayoutPaperStatus, CadLayoutTab } from './drawing-status.ts';
import type { CadStatus } from './cad-status-shape.ts';
import {
  pageSetupChanged,
  pageSetupDraft,
  pageSetupFieldErrorKey,
  pageSetupLibraryDraft,
  pageSetupLibraryEntry,
  pageSetupLibraryLabel,
  pageSetupOptions,
  pageSetupSaveCommand,
  quotePageSetupName,
} from './page-setup.ts';
import type {
  PageSetupDraft,
  PageSetupLibrary,
  PageSetupLibraryEntry,
} from './page-setup.ts';
import { plotPaperLabelText } from './plot-paper-catalog.ts';
import type { PlotPaperPrintableInset } from './plot-paper-catalog.ts';
import {
  appendPlotAreaOption,
  plotPrintableInset,
  plotTypeFromStatus,
} from './plot-area.ts';
import type { PlotAreaKind } from './plot-area.ts';
import { NO_PAGE_SETUP_KEY, PLOT_SCALE_PRESETS, activeLayout, formatPlotDimension, formatPlotPreviewNumber, formatPlotScaleNumber, isPlotDialogCommand, layoutsOf, pendingControl, plotDialogControls, plotDialogDraft, plotDialogHasDocument, plotDialogModel, plotDialogSpace, plotDialogTarget, plotDraftChanged, plotDraftError, plotDraftErrorKey, plotLayoutTokenError, plotOkAllowed, plotOrientation, plotOrientationRotation, plotPaperForStatus, plotPaperLabel, plotScaleSelection, plotUpsideDown, plotUpsideDownRotation } from "./orientation-space.ts";
import type { PlotCheckControl, PlotControl, PlotControls, PlotDialogModel, PlotDialogPaper, PlotDialogTarget, PlotOptionRow, PlotOrientation, PlotPendingRow, PlotProvenance, PlotSpace } from "./orientation-space.ts";

/**
 * The real `PAGESETUP` write for one draft, or `null` when it is not valid.
 *
 * Shape and grammar are the page-setup form's (`page-setup.ts`), so the Plot
 * dialog and the Page Setup dialog write the same command through the same
 * host funnel — no second write path, no second validation.
 */
export function plotApplyCommand(
  model: PlotDialogModel,
  draft: PageSetupDraft,
  plotType: PlotAreaKind | null = null,
): string | null {
  if (!model.editable || model.target === null) return null;
  if (plotDraftError(model, draft) !== null) return null;
  const layout = quotePageSetupName(model.target.name);
  const paper = quotePageSetupName(draft.paperName);
  if (layout === null || paper === null) return null;
  const [numerator, denominator] = draft.scale.split(':').map(part => part.trim());
  const line = [
    'PAGESETUP',
    layout,
    paper,
    draft.width.trim(),
    draft.height.trim(),
    `${numerator}:${denominator}`,
    draft.rotation.trim(),
  ].join(' ');
  return appendPlotAreaOption(line, model.plotType, plotType);
}

// ---------------------------------------------------------------------------
// The `Page setup` group's **named library** dropdown (`cad_page_setups`).
//
// The drawing keeps a bounded library of named page setups (`PAGESETUP SAVE` /
// `RENAME` / `DELETE`, `crates/cad-app/src/page_setups.rs`); the Plot dialog's
// `Name:` list is that same store, so the two dialogs always agree. Selecting an
// entry **loads** its stored paper/scale/rotation into the editable fields and
// writes nothing by itself: the write is still the ordinary
// `PAGESETUP <layout> <paper> …` on `Apply to Layout` / `OK`, and `Add...`
// captures the current layout under a name with `PAGESETUP SAVE <name> <layout>`.
// The layout stores values, never a name (see `PlotDialogModel.pageSetupName`),
// so the selection is cleared once those values are written instead of implying
// a binding the drawing does not persist.
// ---------------------------------------------------------------------------

/** One entry of the Plot dialog's `Name:` list: `<None>` (`value: ''`) or a library entry. */
export interface PlotPageSetupOption {
  /** The entry's stored name; `''` is the real `<None>` row. */
  readonly value: string;
  /** Catalog key of a non-entry label (`<None>`), else `null`. */
  readonly labelKey: string | null;
  /** Literal label (the stored name), else `null` for `<None>`. */
  readonly label: string | null;
  /** The entry's real stored values, or `null` for `<None>`. */
  readonly entry: PageSetupLibraryEntry | null;
}

/** The Plot dialog's `Page setup` group projection. */
export interface PlotPageSetupModel {
  /** `false` while the read has not answered or the carrier refused it. */
  readonly available: boolean;
  /** Why the list is disabled when the carrier has no lane, else `null`. */
  readonly pendingKey: string | null;
  readonly options: readonly PlotPageSetupOption[];
  /** The list's value: the selected entry's name, or `''` for `<None>`. */
  readonly selected: string;
  readonly entry: PageSetupLibraryEntry | null;
  /** The selected entry's stored values on one line, or `null`. */
  readonly label: string | null;
  /** `This drawing stores no named page setup`, only when the read answered empty. */
  readonly emptyKey: string | null;
  readonly selectEnabled: boolean;
  /** Why the list is disabled, or `null` when it can be used. */
  readonly selectPendingKey: string | null;
  /** `Add...`: capture the current layout's setup under a name. */
  readonly add: { readonly enabled: boolean; readonly pendingKey: string | null };
}

/**
 * The `Page setup` group for one dialog model, the drawing's library and the
 * entry the user picked.
 *
 * A selection that is not in the library (a stale name after a rename/delete)
 * resolves to `<None>` instead of showing a name the drawing no longer stores.
 */
export function plotPageSetupModel(
  model: PlotDialogModel,
  library: PageSetupLibrary | null,
  selected: string | null = null,
): PlotPageSetupModel {
  const available = library !== null;
  const entry = pageSetupLibraryEntry(library, selected);
  const options: PlotPageSetupOption[] = pageSetupOptions(library).map(option => ({
    value: option.value,
    labelKey: option.labelKey,
    label: option.label,
    entry: option.value === '' ? null : pageSetupLibraryEntry(library, option.value),
  }));
  const hasEntries = options.length > 1;
  const selectPendingKey = !available
    ? 'plot_dialog.page_setup.unavailable'
    : !model.editable
      ? 'plot_dialog.pending.no_page_setup'
      : !hasEntries
        ? 'plot_dialog.page_setup.empty'
        : null;
  return {
    available,
    pendingKey: available ? null : 'plot_dialog.page_setup.unavailable',
    options,
    selected: entry === null ? '' : entry.name,
    entry,
    label: entry === null ? null : pageSetupLibraryLabel(entry),
    emptyKey: available && !hasEntries ? 'plot_dialog.page_setup.empty' : null,
    selectEnabled: selectPendingKey === null,
    selectPendingKey,
    add: model.target === null
      ? { enabled: false, pendingKey: 'plot_dialog.page_setup.add_pending' }
      : { enabled: true, pendingKey: null },
  };
}

/** The draft one selected library entry loads into the editable fields. */
export function plotPageSetupDraft(entry: PageSetupLibraryEntry | null): PageSetupDraft | null {
  return entry === null ? null : pageSetupLibraryDraft(entry);
}

/**
 * The `PAGESETUP SAVE <name> <layout>` an `Add...` submits, or `null`.
 *
 * The layout is the dialog's own edit target (the current paper layout). The host
 * captures that layout's **stored** page setup, so an edit that is still only in
 * the fields is not captured until it is applied — which is why the hint says
 * "stored". A name the grammar cannot carry is refused locally by the same token
 * rule as the Manager's form.
 */
export function plotPageSetupSaveCommand(
  model: PlotDialogModel,
  name: unknown,
): string | null {
  if (model.target === null) return null;
  return pageSetupSaveCommand(name, model.target.name);
}

/** Catalog key used as the short neutral title of every unavailable control. */
export const PLOT_UNAVAILABLE_KEY = 'plot_dialog.unavailable';

/**
 * Official `List of Options` order (NOTES-ROUND16 §3): the left column groups
 * first, then the footer, then the right column's more-options groups.
 */
export const PLOT_GROUP_ORDER: readonly string[] = Object.freeze([
  'plot_dialog.group.page_setup',
  'plot_dialog.group.printer_plotter',
  'plot_dialog.group.paper_size',
  'plot_dialog.group.number_of_copies',
  'plot_dialog.group.plot_area',
  'plot_dialog.group.plot_offset',
  'plot_dialog.group.plot_scale',
  'plot_dialog.preview',
  'plot_dialog.apply_to_layout',
  'plot_dialog.more_options',
  'plot_dialog.group.plot_style_table',
  'plot_dialog.group.shaded_viewport_options',
  'plot_dialog.group.plot_options',
  'plot_dialog.group.drawing_orientation',
]);

/**
 * The `Plot options` checkboxes in the official screenshot order, with the
 * truth this build really has:
 *
 * - Object lineweights are always applied and transparency is always honoured
 *   by the vector writer (`true`).
 * - Plot with plot styles and plot in background are always off (`false`):
 *   there is no PC3/CTB/STB plot style table and PLOT does not run in the
 *   background.
 * - Plot paperspace last, Hide paperspace objects, Plot stamp on and Save
 *   changes to layout are not stored by the page setup, so they stay pending
 *   (`null`) with their own reason instead of a fake editable checkbox.
 */
export const PLOT_OPTION_ROWS: readonly PlotOptionRow[] = Object.freeze([
  {
    id: 'plot_in_background',
    labelKey: 'plot_dialog.option.plot_in_background',
    checked: false,
    reasonKey: 'plot_dialog.option.plot_in_background_off',
  },
  {
    id: 'plot_object_lineweights',
    labelKey: 'plot_dialog.option.plot_object_lineweights',
    checked: true,
    reasonKey: 'plot_dialog.option.plot_object_lineweights_on',
  },
  {
    id: 'plot_transparency',
    labelKey: 'plot_dialog.option.plot_transparency',
    checked: true,
    reasonKey: 'plot_dialog.option.plot_transparency_on',
  },
  {
    id: 'plot_with_plot_styles',
    labelKey: 'plot_dialog.option.plot_with_plot_styles',
    checked: false,
    reasonKey: 'plot_dialog.option.plot_with_plot_styles_off',
  },
  {
    id: 'plot_paperspace_last',
    labelKey: 'plot_dialog.option.plot_paperspace_last',
    checked: null,
    reasonKey: 'plot_dialog.option.plot_paperspace_last_pending',
  },
  {
    id: 'hide_paperspace_objects',
    labelKey: 'plot_dialog.option.hide_paperspace_objects',
    checked: null,
    reasonKey: 'plot_dialog.option.hide_paperspace_objects_pending',
  },
  {
    id: 'plot_stamp_on',
    labelKey: 'plot_dialog.option.plot_stamp_on',
    checked: null,
    reasonKey: 'plot_dialog.option.plot_stamp_pending',
  },
  {
    id: 'save_changes_to_layout',
    labelKey: 'plot_dialog.option.save_changes_to_layout',
    checked: null,
    reasonKey: 'plot_dialog.option.save_changes_pending',
  },
]);

/**
 * Page Setup's Plot options rows: the official Page Setup group has five
 * options (no Plot in background, Plot stamp on or Save changes to layout).
 */
export const PAGE_SETUP_OPTION_ROWS: readonly PlotOptionRow[] = Object.freeze(
  PLOT_OPTION_ROWS.filter(row => (
    row.id !== 'plot_in_background'
    && row.id !== 'plot_stamp_on'
    && row.id !== 'save_changes_to_layout'
  )),
);

/**
 * The reference exclusion of the Plot options group: Plot with plot styles
 * overrides object lineweights, so both can never be on together. This build
 * always plots without plot styles, which is why object lineweights stays on.
 */
export const PLOT_OPTION_MUTUAL_EXCLUSIONS: readonly {
  readonly id: string;
  readonly excludes: readonly string[];
}[] = Object.freeze([
  Object.freeze({ id: 'plot_with_plot_styles', excludes: Object.freeze(['plot_object_lineweights']) }),
]);

/** Whether a set of Plot options obeys the modelled exclusions. */
export function plotOptionsRespectExclusions(
  rows: readonly PlotOptionRow[] = PLOT_OPTION_ROWS,
): boolean {
  for (const rule of PLOT_OPTION_MUTUAL_EXCLUSIONS) {
    const on = rows.find(row => row.id === rule.id)?.checked === true;
    if (!on) continue;
    if (rows.some(row => rule.excludes.includes(row.id) && row.checked === true)) return false;
  }
  return true;
}

/** The Drawing orientation radio rows in official order. */
export const PLOT_ORIENTATION_ROWS: readonly {
  readonly id: PlotOrientation;
  readonly labelKey: string;
}[] = Object.freeze([
  { id: 'portrait', labelKey: 'plot_dialog.orientation.portrait' },
  { id: 'landscape', labelKey: 'plot_dialog.orientation.landscape' },
]);
export { PLOT_SCALE_PRESETS, formatPlotDimension, formatPlotPreviewNumber, formatPlotScaleNumber, isPlotDialogCommand, plotDialogControls, plotDialogDraft, plotDialogHasDocument, plotDialogModel, plotDialogSpace, plotDialogTarget, plotDraftChanged, plotDraftError, plotDraftErrorKey, plotLayoutTokenError, plotOkAllowed, plotOrientation, plotOrientationRotation, plotPaperLabel, plotScaleSelection, plotUpsideDown, plotUpsideDownRotation } from "./orientation-space.ts";
export type { PlotCheckControl, PlotControl, PlotControls, PlotDialogModel, PlotDialogPaper, PlotDialogTarget, PlotOptionRow, PlotOrientation, PlotPendingRow, PlotProvenance, PlotSpace } from "./orientation-space.ts";
