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
// shaded viewport options, plot options, stamp, preview, copies — is either not
// modelled at all or a documented consequence of a fact this build really has,
// and is reported as `pending` with its own reason. No control ever shows a
// fabricated editable value.
import type { CadLayoutPaperStatus, CadLayoutTab } from './drawing-status.ts';
import type { CadStatus } from './cad-status-shape.ts';
import {
  pageSetupChanged,
  pageSetupDraft,
  pageSetupFieldErrorKey,
  quotePageSetupName,
} from './page-setup.ts';
import type { PageSetupDraft } from './page-setup.ts';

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
  /** This build always plots one copy; the field is real and read-only. */
  readonly copies: number;
  /** Named page setups are not modelled, so the real value is always empty. */
  readonly pageSetupName: string | null;
  /** The current paper layout, i.e. the sheet a page-setup edit would write. */
  readonly target: PlotDialogTarget | null;
  /** Whether paper/scale/rotation can be written to `target` right now. */
  readonly editable: boolean;
}

/** One disabled pending row in a modelled official group. */
export interface PlotPendingRow {
  readonly id: string;
  readonly labelKey: string;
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
  return `${paper.name} (${formatPlotDimension(paper.width)} x ${formatPlotDimension(paper.height)} MM)`;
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
 * The quarter turn an orientation radio writes: Portrait is `0`, Landscape is
 * `90`.
 *
 * The official dialog's orientation also covers `Plot upside-down`, which this
 * build's page setup does not model; the dialog therefore only reports
 * `portrait`/`landscape` and leaves a stored `180`/`270` rotation visible as
 * its own value (`plotOrientation` maps it to portrait/landscape).
 */
export function plotOrientationRotation(orientation: PlotOrientation): string {
  return orientation === 'landscape' ? '90' : '0';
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
      copies: 1,
      pageSetupName: null,
      target: null,
      editable: false,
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
    copies: 1,
    pageSetupName: null,
    target,
    // A stored record seeds the draft; without one there is nothing real to
    // edit, so the fields stay read-only instead of starting from invented A4.
    editable: target !== null && paper !== null,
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
 * 1. `Plot to File ⇒ Number of Copies unavailable`. This build's `PLOT` always
 *    writes a vector file through the platform save dialog — it has no device
 *    output at all — so Plot to File is **on and locked**, and the number of
 *    copies is unavailable (it is always one).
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
  readonly copies: PlotControl;
  readonly plotToFile: PlotCheckControl;
  readonly fitToPaper: PlotControl;
  readonly centerPlot: PlotControl;
  readonly scaleLineweights: PlotControl;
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
    // Exclusion 1: Plot to File is always in effect here.
    copies: pendingControl('plot_dialog.copies_hint'),
    plotToFile: {
      checked: true,
      enabled: false,
      pendingKey: 'plot_dialog.plot_to_file_locked',
    },
    // Exclusion 3 cannot fire: no fit flag exists in the record.
    fitToPaper: pendingControl('plot_dialog.pending.fit_to_paper'),
    // Exclusion 2: the offset/center pair is not stored by this build.
    centerPlot: pendingControl('plot_dialog.pending.center_plot'),
    scaleLineweights: pendingControl('plot_dialog.pending.scale_lineweights'),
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
): string | null {
  if (!model.editable || model.target === null) return null;
  if (plotDraftError(model, draft) !== null) return null;
  const layout = quotePageSetupName(model.target.name);
  const paper = quotePageSetupName(draft.paperName);
  if (layout === null || paper === null) return null;
  const [numerator, denominator] = draft.scale.split(':').map(part => part.trim());
  return [
    'PAGESETUP',
    layout,
    paper,
    draft.width.trim(),
    draft.height.trim(),
    `${numerator}:${denominator}`,
    draft.rotation.trim(),
  ].join(' ');
}

/** Catalog key of the visible pending explanation inside the dialog. */
export const PLOT_PENDING_NOTE_KEY = 'plot_dialog.pending.note';
/** Catalog key used as the title of every disabled unmodelled control. */
export const PLOT_PENDING_HINT_KEY = 'plot_dialog.pending.hint';
/** Catalog key used as the title of the real read-only fields. */
export const PLOT_REAL_HINT_KEY = 'plot_dialog.real.hint';
/** Catalog key of the visible note explaining what is editable and by which command. */
export const PLOT_EDIT_HINT_KEY = 'plot_dialog.edit.hint';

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

/** The `Plot options` checkboxes in the official screenshot order (all pending). */
export const PLOT_OPTION_ROWS: readonly PlotPendingRow[] = Object.freeze([
  { id: 'plot_in_background', labelKey: 'plot_dialog.option.plot_in_background' },
  { id: 'plot_object_lineweights', labelKey: 'plot_dialog.option.plot_object_lineweights' },
  { id: 'plot_transparency', labelKey: 'plot_dialog.option.plot_transparency' },
  { id: 'plot_with_plot_styles', labelKey: 'plot_dialog.option.plot_with_plot_styles' },
  { id: 'plot_paperspace_last', labelKey: 'plot_dialog.option.plot_paperspace_last' },
  { id: 'hide_paperspace_objects', labelKey: 'plot_dialog.option.hide_paperspace_objects' },
  { id: 'plot_stamp_on', labelKey: 'plot_dialog.option.plot_stamp_on' },
  { id: 'save_changes_to_layout', labelKey: 'plot_dialog.option.save_changes_to_layout' },
]);

/** The Drawing orientation radio rows in official order. */
export const PLOT_ORIENTATION_ROWS: readonly {
  readonly id: PlotOrientation;
  readonly labelKey: string;
}[] = Object.freeze([
  { id: 'portrait', labelKey: 'plot_dialog.orientation.portrait' },
  { id: 'landscape', labelKey: 'plot_dialog.orientation.landscape' },
]);
