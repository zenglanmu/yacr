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

/** Drawing orientation derived from the stored paper rotation (read-only). */
export type PlotOrientation = 'portrait' | 'landscape';

/** The space the Plot dialog titles itself after. */
export type PlotSpace =
  | { readonly kind: 'model'; readonly name: null }
  | { readonly kind: 'paper'; readonly name: string | null };

/** Where the stored page setup came from (`PlotProvenance` on the wire). */
export type PlotProvenance = 'imported' | 'authored' | 'default';

/** The real paper of the active layout, formatted for the Paper size field. */
export interface PlotDialogPaper {
  readonly name: string;
  readonly width: number;
  readonly height: number;
  /** Official-style label: `ISO A4 (210.00 x 297.00 MM)`. */
  readonly label: string;
  readonly scaleNumerator: number;
  readonly scaleDenominator: number;
  readonly rotation: number;
  readonly provenance: PlotProvenance;
}

/** The layout whose page setup the dialog edits (`PAGESETUP <name> ...`). */
export interface PlotDialogTarget {
  readonly id: number;
  readonly name: string;
}

/** The dialog projection for one drawing status. */
export interface PlotDialogModel {
  readonly hasDocument: boolean;
  readonly space: PlotSpace | null;
  readonly paper: PlotDialogPaper | null;
  readonly scaleLabel: string | null;
  readonly orientation: PlotOrientation | null;
  /** Whether the stored rotation carries the 180° `Plot upside-down` turn. */
  readonly upsideDown: boolean;
  /** This build always plots one copy; the field is real and read-only. */
  readonly copies: number;
  /**
   * The **named** page setup the current layout is bound to, or `null`.
   *
   * The drawing keeps a named library (`cad_page_setups`) and this dialog can
   * load one of its entries into the fields, but it stores **no name-to-layout
   * binding**: the layout's `PLOTSETTINGS` record carries the paper/scale/
   * rotation values and their provenance, never the name they were captured
   * from. So this value stays empty rather than claiming a binding the drawing
   * does not have; the dropdown in {@link plotPageSetupModel} is the projection
   * of the library itself.
   */
  readonly pageSetupName: string | null;
  /** The current paper layout, i.e. the sheet a page-setup edit would write. */
  readonly target: PlotDialogTarget | null;
  /** Whether paper/scale/rotation can be written to `target` right now. */
  readonly editable: boolean;
  /** The stored read-only printer/plotter device name, or `null` when none. */
  readonly plotDevice: string | null;
  /** The stored read-only plot style table name, or `null` when none. */
  readonly plotStyle: string | null;
  /** The stored plot area kind, or `null` when no paper data/older host. */
  readonly plotType: PlotAreaKind | null;
  /** Real printable inset from stored margins, or `null` when none/zero. */
  readonly printableInset: PlotPaperPrintableInset | null;
}

/** One disabled pending row in a modelled official group. */
export interface PlotPendingRow {
  readonly id: string;
  readonly labelKey: string;
}

/**
 * One row of the Plot options group: a real read-only checkbox value where the
 * host has a fixed truth, or `checked: null` with the pending reason.
 */
export interface PlotOptionRow extends PlotPendingRow {
  /** `true`/`false` is the fixed value this build always plots with; `null` = not modelled. */
  readonly checked: boolean | null;
  /** Why the checkbox is read-only: the fixed truth or the pending reason. */
  readonly reasonKey: string;
}

/**
 * Whether typed text is the bare Plot dialog selector (`PLOT` or `PRINT`).
 *
 * Only exactly one token (whitespace-trimmed, case-insensitive) matches. The
 * dashed `-PLOT` form and any argument form stay router lines.
 */
export function isPlotDialogCommand(text: unknown): boolean {
  const word = String(text ?? '').trim().toUpperCase();
  return word === 'PLOT' || word === 'PRINT';
}

/** Format a stored paper dimension with the official two decimals. */
export function formatPlotDimension(value: number): string {
  return Number.isFinite(value) ? value.toFixed(2) : '';
}

/** Format a stored paper dimension compactly for the paper preview. */
export function formatPlotPreviewNumber(value: number): string {
  if (!Number.isFinite(value)) return '';
  const text = String(value);
  return text === '-0' ? '0' : text;
}

/** Format one side of the stored plot scale (`1:1`) without trailing `.0`. */
export function formatPlotScaleNumber(value: number): string {
  if (!Number.isFinite(value)) return '';
  const text = String(value);
  return text === '-0' ? '0' : text;
}

/** The official `Paper size` label for a stored layout paper. */
export function plotPaperLabel(paper: CadLayoutPaperStatus): string {
  return plotPaperLabelText(paper.name, paper.width, paper.height);
}

/**
 * Map a stored paper rotation to the official drawing orientation.
 *
 * `0`/`180` degrees are portrait; `90`/`270` are landscape. Any other angle has
 * no modelled orientation and returns `null` instead of being guessed.
 */
export function plotOrientation(rotation: number): PlotOrientation | null {
  if (typeof rotation !== 'number' || !Number.isFinite(rotation)) return null;
  const normalized = ((rotation % 360) + 360) % 360;
  if (normalized === 0 || normalized === 180) return 'portrait';
  if (normalized === 90 || normalized === 270) return 'landscape';
  return null;
}

/**
 * Whether a stored rotation carries the `Plot upside-down` turn.
 *
 * The official dialog's Drawing orientation is two facts over the stored
 * `PlotRotation`: Portrait/Landscape (0/90) and `Plot upside-down` (the extra
 * 180°). The drawing stores only the four exact quarter turns, so 180° is
 * Portrait + upside-down and 270° is Landscape + upside-down; any other angle
 * has no modelled orientation and is not upside-down.
 */
export function plotUpsideDown(rotation: number): boolean {
  if (typeof rotation !== 'number' || !Number.isFinite(rotation)) return false;
  const normalized = ((rotation % 360) + 360) % 360;
  return normalized === 180 || normalized === 270;
}

/**
 * The quarter turn an orientation radio writes, preserving the upside-down
 * flag: Portrait is `0`/`180`, Landscape is `90`/`270`.
 */
export function plotOrientationRotation(
  orientation: PlotOrientation,
  upsideDown = false,
): string {
  const base = orientation === 'landscape' ? 90 : 0;
  return String(upsideDown ? base + 180 : base);
}

/**
 * The quarter turn the `Plot upside-down` checkbox writes from the current
 * draft rotation: toggling keeps the base orientation and adds or removes the
 * 180° turn (0↔180, 90↔270). An unrecognised angle falls back to Portrait for
 * the base instead of guessing a quarter turn from it.
 */
export function plotUpsideDownRotation(rawRotation: unknown, upsideDown: boolean): string {
  const rotation = typeof rawRotation === 'number'
    ? rawRotation
    : Number(String(rawRotation ?? '').trim());
  const base = plotOrientation(rotation) === 'landscape' ? 90 : 0;
  return String(upsideDown ? base + 180 : base);
}

function layoutsOf(status: Partial<CadStatus> | null | undefined): readonly CadLayoutTab[] {
  return Array.isArray(status?.layouts) ? status.layouts : [];
}

function activeLayout(
  status: Partial<CadStatus> | null | undefined,
): CadLayoutTab | null {
  const active = status?.activeSpace;
  if (active?.kind !== 'paper') return null;
  return layoutsOf(status).find(item => item.id === active.id) ?? null;
}

/** Whether a ready drawing is open (loading counts as not ready). */
export function plotDialogHasDocument(status: Partial<CadStatus> | null | undefined): boolean {
  return Boolean(status?.documentLabel) && status?.loading !== true;
}

/** The current space name source: `Model`, the active paper layout, or none. */
export function plotDialogSpace(
  status: Partial<CadStatus> | null | undefined,
): PlotSpace | null {
  if (!plotDialogHasDocument(status)) return null;
  const active = status?.activeSpace;
  if (active?.kind === 'paper') {
    const layout = layoutsOf(status).find(item => item.id === active.id);
    return { kind: 'paper', name: layout?.name ?? null };
  }
  return { kind: 'model', name: null };
}

/**
 * The sheet a page-setup edit would write: the current paper layout.
 *
 * Model space has no page setup of its own in this build (`PLOT` then falls
 * back to a populated sheet the dialog cannot name), so there is no target and
 * the fields stay read-only.
 */
export function plotDialogTarget(
  status: Partial<CadStatus> | null | undefined,
): PlotDialogTarget | null {
  if (!plotDialogHasDocument(status)) return null;
  const layout = activeLayout(status);
  return layout === null ? null : { id: layout.id, name: layout.name };
}

function plotPaperForStatus(
  status: Partial<CadStatus> | null | undefined,
): CadLayoutPaperStatus | null {
  const layouts = layoutsOf(status);
  const active = status?.activeSpace;
  if (active?.kind === 'paper') {
    const layout = layouts.find(item => item.id === active.id);
    return layout?.paper ?? null;
  }
  // Model space has no page setup of its own: fall back to the first paper
  // layout that stores one, or report no paper data instead of inventing one.
  const withPaper = layouts.find(item => item.paper != null);
  return withPaper?.paper ?? null;
}

/** The full dialog projection for one drawing status. */
export function plotDialogModel(
  status: Partial<CadStatus> | null | undefined,
): PlotDialogModel {
  const target = plotDialogTarget(status);
  if (!plotDialogHasDocument(status)) {
    return {
      hasDocument: false,
      space: null,
      paper: null,
      scaleLabel: null,
      orientation: null,
      upsideDown: false,
      copies: 1,
      pageSetupName: null,
      target: null,
      editable: false,
      plotDevice: null,
      plotStyle: null,
      plotType: null,
      printableInset: null,
    };
  }
  const paper = plotPaperForStatus(status);
  return {
    hasDocument: true,
    space: plotDialogSpace(status),
    paper: paper === null
      ? null
      : {
        name: paper.name,
        width: paper.width,
        height: paper.height,
        label: plotPaperLabel(paper),
        scaleNumerator: paper.scaleNumerator,
        scaleDenominator: paper.scaleDenominator,
        rotation: paper.rotation,
        provenance: paper.provenance,
      },
    scaleLabel: paper === null
      ? null
      : `${formatPlotScaleNumber(paper.scaleNumerator)}:${formatPlotScaleNumber(paper.scaleDenominator)}`,
    orientation: paper === null ? null : plotOrientation(paper.rotation),
    upsideDown: paper === null ? false : plotUpsideDown(paper.rotation),
    copies: 1,
    pageSetupName: null,
    target,
    // A stored record seeds the draft; without one there is nothing real to
    // edit, so the fields stay read-only instead of starting from invented A4.
    editable: target !== null && paper !== null,
    plotDevice: paper?.plotDevice ?? null,
    plotStyle: paper?.plotStyle ?? null,
    plotType: paper === null ? null : plotTypeFromStatus(paper),
    printableInset: paper === null ? null : plotPrintableInset(paper.margins),
  };
}

/** `OK` availability: a ready drawing must be open and the shell must be idle. */
export function plotOkAllowed(
  status: Partial<CadStatus> | null | undefined,
  busy: boolean,
): boolean {
  return plotDialogHasDocument(status) && !busy;
}

/** One control's admission: enabled, or disabled with the catalog key saying why. */
export interface PlotControl {
  readonly enabled: boolean;
  readonly pendingKey: string | null;
}

/** One checkbox whose real state is known even though it cannot be changed. */
export interface PlotCheckControl extends PlotControl {
  readonly checked: boolean;
}

/**
 * The dialog's control states, derived once so the component never invents a
 * `disabled` rule of its own.
 *
 * The three official mutual exclusions (NOTES-ROUND16 §3) resolve like this:
 *
 * 1. `Plot to File ⇒ Number of Copies unavailable`. No plotter device is
 *    selected, so Plot to file shows the official unchecked + disabled shape
 *    and the number of copies is unavailable (this build always plots one
 *    copy). The real file output is still the platform save dialog's `.svg` or
 *    `.pdf`; `PDF Options...` stays available for that real output.
 * 2. `Plot Area = Layout ⇒ Center the Plot unavailable`. Plot area/offset are
 *    not part of the stored page setup, so both the area select and Center stay
 *    pending with their own reason instead of a fake editable state.
 * 3. `Fit to Paper ⇒ Scale greyed`. There is no fit flag in the stored page
 *    setup, so Fit to Paper stays pending and the scale is a real editable
 *    value; the exclusion cannot fire because Fit can never be on.
 */
export interface PlotControls {
  /** Paper name/width/height. */
  readonly paperSize: PlotControl;
  readonly scale: PlotControl;
  readonly orientation: PlotControl;
  readonly upsideDown: PlotControl;
  readonly copies: PlotControl;
  readonly plotToFile: PlotCheckControl;
  readonly fitToPaper: PlotControl;
  readonly centerPlot: PlotControl;
  readonly scaleLineweights: PlotControl;
  /** Plot area select: real only with a stored page setup that names one. */
  readonly plotArea: PlotControl;
}

const NO_PAGE_SETUP_KEY = 'plot_dialog.pending.no_page_setup';

function pendingControl(pendingKey: string): PlotControl {
  return { enabled: false, pendingKey };
}

/** The full control projection for one dialog model. */
export function plotDialogControls(model: PlotDialogModel): PlotControls {
  const pageSetup: PlotControl = model.editable
    ? { enabled: true, pendingKey: null }
    : pendingControl(NO_PAGE_SETUP_KEY);
  return {
    paperSize: pageSetup,
    scale: pageSetup,
    orientation: pageSetup,
    upsideDown: pageSetup,
    // Exclusion 1: no plotter is selected, so Plot to file stays unchecked and
    // disabled (official None-device shape); copies remain fixed at one.
    copies: pendingControl('plot_dialog.copies_hint'),
    plotToFile: {
      checked: false,
      enabled: false,
      pendingKey: 'plot_dialog.plot_to_file_unavailable',
    },
    // Exclusion 3 cannot fire: no fit flag exists in the record.
    fitToPaper: pendingControl('plot_dialog.pending.fit_to_paper'),
    // Exclusion 2: the offset/center pair is not stored by this build.
    centerPlot: pendingControl('plot_dialog.pending.center_plot'),
    scaleLineweights: pendingControl('plot_dialog.pending.scale_lineweights'),
    plotArea: model.editable && model.plotType !== null
      ? { enabled: true, pendingKey: null }
      : pendingControl(model.editable ? 'plot_dialog.unavailable' : NO_PAGE_SETUP_KEY),
  };
}

/**
 * The plot-scale presets offered by the dialog's list.
 *
 * Every entry is a ratio the host's `PAGESETUP` grammar accepts
 * (`<numerator>:<denominator>`, positive finite); the list is a convenience,
 * not a capability claim — a typed custom ratio is accepted just as well.
 */
export const PLOT_SCALE_PRESETS: readonly string[] = Object.freeze([
  '1:1',
  '1:2',
  '1:5',
  '1:10',
  '1:20',
  '1:50',
  '1:100',
]);

/** Which list entry a draft's scale currently matches, or `custom`. */
export function plotScaleSelection(scale: unknown): string {
  const text = String(scale ?? '').trim();
  return PLOT_SCALE_PRESETS.includes(text) ? text : 'custom';
}

/** The editable draft for the current layout's stored page setup, or `null`. */
export function plotDialogDraft(model: PlotDialogModel): PageSetupDraft | null {
  if (!model.editable || model.paper === null) return null;
  return pageSetupDraft(model.paper);
}

/** Local validation key for one draft field, reusing the page-setup grammar. */
export function plotDraftErrorKey(
  field: keyof PageSetupDraft,
  raw: unknown,
): string | null {
  return pageSetupFieldErrorKey(field, raw);
}

/** Whether a valid draft differs from the stored page setup of the layout. */
export function plotDraftChanged(
  model: PlotDialogModel,
  draft: PageSetupDraft,
): boolean | null {
  if (!model.editable || model.paper === null) return null;
  return pageSetupChanged(model.paper, draft);
}

/** The first invalid draft field's catalog key, or `null` when the draft is valid. */
export function plotDraftError(model: PlotDialogModel, draft: PageSetupDraft): string | null {
  const layoutError = model.target === null ? null : plotLayoutTokenError(model.target.name);
  if (layoutError !== null) return layoutError;
  for (const field of ['paperName', 'width', 'height', 'scale', 'rotation'] as const) {
    const key = plotDraftErrorKey(field, draft[field]);
    if (key !== null) return key;
  }
  return null;
}

/**
 * The layout name must be representable as one `PAGESETUP` name token.
 *
 * A name with spaces is quoted (`"Layout 1"`), exactly like the host parser
 * accepts it; a name with a `"` inside cannot be represented and is reported
 * instead of composing a command the host would refuse.
 */
export function plotLayoutTokenError(layoutName: unknown): string | null {
  return quotePageSetupName(layoutName) === null ? 'page_setup.error.layout_name' : null;
}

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
