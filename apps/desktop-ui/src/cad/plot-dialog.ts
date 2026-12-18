// Plot dialog model (pure data, no React/DOM).
//
// AutoCAD's bare `PLOT` (and its `PRINT` alias) open the Plot dialog; the
// dialog's `OK` runs the host's own `PLOT` command directly. This module
// resolves the typed word and maps the real `cad_status` projection (active
// space, paper layout, stored page setup) to the dialog's title, paper label,
// plot scale and drawing orientation. Everything this build does not model is
// listed here as pending rows so the component can render disabled controls
// only — never a fabricated editable value.
import type { CadLayoutPaperStatus, CadLayoutTab } from './drawing-status.ts';
import type { CadStatus } from './cad-status-shape.ts';

/** Drawing orientation derived from the stored paper rotation (read-only). */
export type PlotOrientation = 'portrait' | 'landscape';

/** The space the Plot dialog titles itself after. */
export type PlotSpace =
  | { readonly kind: 'model'; readonly name: null }
  | { readonly kind: 'paper'; readonly name: string | null };

/** The real paper of the active layout, formatted for the Paper size field. */
export interface PlotDialogPaper {
  readonly name: string;
  readonly width: number;
  readonly height: number;
  /** Official-style label: `ISO A4 (210.00 x 297.00 MM)`. */
  readonly label: string;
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

function layoutsOf(status: Partial<CadStatus> | null | undefined): readonly CadLayoutTab[] {
  return Array.isArray(status?.layouts) ? status.layouts : [];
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
  if (!plotDialogHasDocument(status)) {
    return {
      hasDocument: false,
      space: null,
      paper: null,
      scaleLabel: null,
      orientation: null,
      copies: 1,
      pageSetupName: null,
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
      },
    scaleLabel: paper === null
      ? null
      : `${formatPlotScaleNumber(paper.scaleNumerator)}:${formatPlotScaleNumber(paper.scaleDenominator)}`,
    orientation: paper === null ? null : plotOrientation(paper.rotation),
    copies: 1,
    pageSetupName: null,
  };
}

/** `OK` availability: a ready drawing must be open and the shell must be idle. */
export function plotOkAllowed(
  status: Partial<CadStatus> | null | undefined,
  busy: boolean,
): boolean {
  return plotDialogHasDocument(status) && !busy;
}

/** Catalog key of the visible pending explanation inside the dialog. */
export const PLOT_PENDING_NOTE_KEY = 'plot_dialog.pending.note';
/** Catalog key used as the title of every disabled unmodelled control. */
export const PLOT_PENDING_HINT_KEY = 'plot_dialog.pending.hint';
/** Catalog key used as the title of the real read-only fields. */
export const PLOT_REAL_HINT_KEY = 'plot_dialog.real.hint';

/**
 * Official 2024 `List of Options` order (NOTES-ROUND5 §4.2): the left column
 * groups first, then the footer, then the right column's more-options groups.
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
