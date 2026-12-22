// Plot area (What to plot) options and the real printable-margin projection.
//
// The stored `PLOTSETTINGS` record already carries `plot_type` and `margins`.
// The dialog exposes the four kinds this build can actually plot from — Display,
// Extents, Limits and Layout — while View and Window stay visible but disabled:
// they need a stored view/window definition the grammar does not carry. Changing
// the selection appends the trailing `AREA <kind>` option to the `PAGESETUP`
// record write; leaving it unchanged keeps the command byte-identical to before.
import type { CadLayoutPaperStatus, CadPlotMargins } from './drawing-status.ts';
import { pageSetupCommand } from './page-setup.ts';
import type { PageSetupDraft } from './page-setup.ts';
import type { PlotPaperPrintableInset } from './plot-paper-catalog.ts';

/** The stored plot area kinds, using the same tokens as the drawing wire. */
export type PlotAreaKind = 'display' | 'extents' | 'limits' | 'view' | 'window' | 'layout';

/** One option of the Plot area list. */
export interface PlotAreaOption {
  readonly id: PlotAreaKind;
  readonly labelKey: string;
  /** `View`/`Window` need extra view/window data this build does not store. */
  readonly enabled: boolean;
}

/** Official option order with only the truthfully selectable kinds enabled. */
export const PLOT_AREA_OPTIONS: readonly PlotAreaOption[] = Object.freeze([
  { id: 'display', labelKey: 'plot_dialog.value.display', enabled: true },
  { id: 'extents', labelKey: 'plot_dialog.value.extents', enabled: true },
  { id: 'limits', labelKey: 'plot_dialog.value.limits', enabled: true },
  { id: 'view', labelKey: 'plot_dialog.value.view', enabled: false },
  { id: 'window', labelKey: 'plot_dialog.value.window', enabled: false },
  { id: 'layout', labelKey: 'plot_dialog.value.layout', enabled: true },
]);

/** Resolve one wire token exactly (case-sensitive, as the host serializes it). */
export function plotAreaFromToken(token: unknown): PlotAreaKind | null {
  if (typeof token !== 'string') return null;
  return PLOT_AREA_OPTIONS.some(option => option.id === token)
    ? token as PlotAreaKind
    : null;
}

/** The stored plot area of one layout paper, or `null` on an older host. */
export function plotTypeFromStatus(
  paper: Pick<CadLayoutPaperStatus, 'plotType'> | null | undefined,
): PlotAreaKind | null {
  return plotAreaFromToken(paper?.plotType);
}

/** The i18n key of one plot area label. */
export function plotTypeLabelKey(kind: PlotAreaKind): string {
  return `plot_dialog.value.${kind}`;
}

/** Whether one plot area kind is truthfully selectable. */
export function plotAreaOptionEnabled(kind: PlotAreaKind): boolean {
  return PLOT_AREA_OPTIONS.some(option => option.id === kind && option.enabled);
}

/** The Plot area select is writable only with a real stored record and kind. */
export function plotAreaControlEnabled(editable: boolean, plotType: PlotAreaKind | null): boolean {
  return editable && plotType !== null;
}

/** Whether a chosen plot area differs from the stored one. */
export function plotAreaSelectionChanged(
  stored: PlotAreaKind | null,
  selected: PlotAreaKind | null,
): boolean {
  return stored !== null && selected !== null && selected !== stored;
}

/** The `PAGESETUP` tail option for one kind (`AREA extents`). */
export function plotAreaCommandOption(kind: PlotAreaKind): string {
  return `AREA ${kind}`;
}

/**
 * Append `AREA <kind>` to one `PAGESETUP` record write when the selection
 * really differs from the stored kind; otherwise return the line unchanged.
 */
export function appendPlotAreaOption(
  line: string | null,
  storedPlotType: PlotAreaKind | null,
  selectedPlotType: PlotAreaKind | null,
): string | null {
  if (line === null) return null;
  if (!plotAreaSelectionChanged(storedPlotType, selectedPlotType) || selectedPlotType === null) {
    return line;
  }
  return `${line} ${plotAreaCommandOption(selectedPlotType)}`;
}

/** The record-form `PAGESETUP` write with an optional changed plot area. */
export function pageSetupCommandWithPlotArea(
  rawLayout: unknown,
  draft: PageSetupDraft,
  storedPlotType: PlotAreaKind | null,
  selectedPlotType: PlotAreaKind | null,
): string | null {
  return appendPlotAreaOption(
    pageSetupCommand(rawLayout, draft),
    storedPlotType,
    selectedPlotType,
  );
}

/**
 * Project the stored unprintable margins into the paper-preview inset.
 *
 * Zero margins, missing data and malformed values return `null` so the preview
 * draws no printable boundary; the geometry still clamps an inset that leaves
 * no positive print area.
 */
export function plotPrintableInset(
  margins: CadPlotMargins | null | undefined,
): PlotPaperPrintableInset | null {
  if (margins === null || margins === undefined) return null;
  const { left, top, right, bottom } = margins;
  const values = [left, top, right, bottom];
  if (!values.every(value => typeof value === 'number' && Number.isFinite(value) && value >= 0)) {
    return null;
  }
  if (values.every(value => value === 0)) return null;
  return { left, top, right, bottom };
}
