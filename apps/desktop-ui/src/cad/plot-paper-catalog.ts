// Standard paper-size catalog and paper preview geometry (pure data, no
// React/DOM).
//
// The Plot / Page Setup `Paper size` group is a real `<select>` over a static
// list of standard sheets. The stored paper name/width/height remain the only
// authority: selecting an entry only fills those three draft fields, and the
// write is still the ordinary `PAGESETUP` command with the host's own
// validation. A stored paper that does not match a catalog entry stays
// selectable as its own extra option, and `Custom...` reveals the three
// editable fields, so a layout is never silently rewritten to a standard size.
//
// Labels use the same official-style format as the stored paper label:
// `ISO A4 (210.00 x 297.00 MM)`.

/** The paper facts the dialog edits and previews. */
export interface PlotPaperFacts {
  readonly name: string;
  readonly width: number;
  readonly height: number;
}

/** One standard paper entry. */
export interface PlotPaperCatalogEntry extends PlotPaperFacts {
  readonly label: string;
}

/** Format one paper dimension with two decimals (official style). */
export function formatPlotPaperDimension(value: number): string {
  return Number.isFinite(value) ? value.toFixed(2) : '';
}

/** The official-style paper label: `ISO A4 (210.00 x 297.00 MM)`. */
export function plotPaperLabelText(name: string, width: number, height: number): string {
  return `${name} (${formatPlotPaperDimension(width)} x ${formatPlotPaperDimension(height)} MM)`;
}

function paper(name: string, width: number, height: number): PlotPaperCatalogEntry {
  return { name, width, height, label: plotPaperLabelText(name, width, height) };
}

/** The static standard paper list, portrait dimensions in millimetres. */
export const PLOT_PAPER_CATALOG: readonly PlotPaperCatalogEntry[] = Object.freeze([
  paper('ISO A0', 841, 1189),
  paper('ISO A1', 594, 841),
  paper('ISO A2', 420, 594),
  paper('ISO A3', 297, 420),
  paper('ISO A4', 210, 297),
  paper('ANSI A', 216, 279),
  paper('ANSI B', 279, 432),
  paper('ANSI C', 432, 559),
  paper('ANSI D', 559, 864),
  paper('ANSI E', 864, 1118),
]);

/** The select value of the stored paper when it is not a standard entry. */
export const PLOT_PAPER_STORED_VALUE = '__stored__';
/** The select value of the `Custom...` entry (reveals the three fields). */
export const PLOT_PAPER_CUSTOM_VALUE = '__custom__';

/** The select value of one standard catalog entry. */
export function plotPaperCatalogOptionValue(entry: PlotPaperFacts): string {
  return `catalog:${entry.name}`;
}

/**
 * Match a stored/draft paper against the standard catalog.
 *
 * Name, width and height must all match: a stored paper named `ISO A3` with
 * landscape dimensions is a different sheet from the catalog's portrait entry
 * and is kept as its own option instead of being reshaped.
 */
export function matchPlotPaperCatalog(
  name: unknown,
  width: unknown,
  height: unknown,
): PlotPaperCatalogEntry | null {
  const wantedName = String(name ?? '').trim();
  const widthText = typeof width === 'string' ? width.trim() : width;
  const heightText = typeof height === 'string' ? height.trim() : height;
  const wantedWidth = widthText === '' ? Number.NaN : Number(widthText);
  const wantedHeight = heightText === '' ? Number.NaN : Number(heightText);
  if (!Number.isFinite(wantedWidth) || !Number.isFinite(wantedHeight)) return null;
  return PLOT_PAPER_CATALOG.find(entry => (
    entry.name === wantedName
    && entry.width === wantedWidth
    && entry.height === wantedHeight
  )) ?? null;
}

/** One option of the Paper size `<select>`. */
export interface PlotPaperSelectOption {
  readonly value: string;
  readonly label: string;
  /** Standard paper facts, or `null` for the stored/custom rows. */
  readonly paper: PlotPaperFacts | null;
}

/** The Paper size select state for one stored/draft paper. */
export interface PlotPaperSelectInput {
  readonly name: string;
  readonly width: string;
  readonly height: string;
  /** Label of the stored paper when the draft has no renderable dimensions. */
  readonly fallbackLabel?: string | null;
  /** The user picked `Custom...` (the three fields stay visible). */
  readonly custom?: boolean;
}

export interface PlotPaperSelectState {
  /** The `<select>` value: a catalog entry, the stored paper, or custom. */
  readonly selected: string;
  readonly options: readonly PlotPaperSelectOption[];
  /** The matched standard entry, or `null`. */
  readonly match: PlotPaperCatalogEntry | null;
  /** Whether the three name/width/height fields are shown. */
  readonly showInputs: boolean;
}

/**
 * Build the Paper size select state for one draft (or stored paper).
 *
 * An unknown stored paper becomes an extra option labelled with its own real
 * dimensions; the three fields stay visible so its values remain inspectable
 * and editable. Invalid draft dimensions never fabricate a standard match.
 */
export function plotPaperSelectState(
  input: PlotPaperSelectInput,
  customLabel: string,
): PlotPaperSelectState {
  const rawName = String(input.name ?? '');
  const name = rawName.trim();
  const widthText = String(input.width ?? '').trim();
  const heightText = String(input.height ?? '').trim();
  const width = widthText === '' ? Number.NaN : Number(widthText);
  const height = heightText === '' ? Number.NaN : Number(heightText);
  const match = matchPlotPaperCatalog(name, width, height);
  const custom = input.custom === true;
  const options: PlotPaperSelectOption[] = PLOT_PAPER_CATALOG.map(entry => ({
    value: plotPaperCatalogOptionValue(entry),
    label: entry.label,
    paper: { name: entry.name, width: entry.width, height: entry.height },
  }));
  if (match === null) {
    let label: string;
    if (name !== '' && Number.isFinite(width) && Number.isFinite(height) && width > 0 && height > 0) {
      label = plotPaperLabelText(name, width, height);
    } else if (name !== '') {
      label = name;
    } else {
      label = String(input.fallbackLabel ?? '');
    }
    options.push({ value: PLOT_PAPER_STORED_VALUE, label, paper: null });
  }
  options.push({ value: PLOT_PAPER_CUSTOM_VALUE, label: customLabel, paper: null });
  const selected = custom
    ? PLOT_PAPER_CUSTOM_VALUE
    : match !== null
      ? plotPaperCatalogOptionValue(match)
      : PLOT_PAPER_STORED_VALUE;
  return {
    selected,
    options,
    match,
    showInputs: custom || match === null,
  };
}

/** A printable-area inset measured from each paper edge (millimetres). */
export interface PlotPaperPrintableInset {
  readonly left: number;
  readonly top: number;
  readonly right: number;
  readonly bottom: number;
}

/** One box in the paper preview SVG coordinate space. */
export interface PlotPaperPreviewBox {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

/** One dimension line in the paper preview SVG coordinate space. */
export interface PlotPaperPreviewLine {
  readonly x1: number;
  readonly y1: number;
  readonly x2: number;
  readonly y2: number;
}

/** The paper preview geometry in a 96 x 88 SVG viewBox. */
export interface PlotPaperPreviewGeometry {
  readonly sheet: PlotPaperPreviewBox;
  readonly widthLine: PlotPaperPreviewLine;
  readonly heightLine: PlotPaperPreviewLine;
  /** The real printable area when an inset was supplied, else `null`. */
  readonly printArea: PlotPaperPreviewBox | null;
}

/** Maximum sheet box in the preview SVG coordinate space. */
export const PLOT_PAPER_PREVIEW_MAX_WIDTH = 64;
export const PLOT_PAPER_PREVIEW_MAX_HEIGHT = 68;

/**
 * Fit a paper rectangle into the preview box preserving its aspect ratio and
 * place the width/height dimension lines around it.
 *
 * Returns `null` when either dimension is not a positive finite number or the
 * fitted box cannot be represented as a positive finite rectangle (extreme
 * subnormal/overflow dimensions), so the component draws an empty frame instead
 * of inventing a shape. `printArea` is only produced from a real non-negative
 * inset that leaves a positive area; without one there is no red boundary to
 * draw.
 */
export function plotPaperPreviewGeometry(
  width: number,
  height: number,
  inset?: PlotPaperPrintableInset | null,
): PlotPaperPreviewGeometry | null {
  if (!Number.isFinite(width) || !Number.isFinite(height) || width <= 0 || height <= 0) return null;
  const scale = Math.min(
    PLOT_PAPER_PREVIEW_MAX_WIDTH / width,
    PLOT_PAPER_PREVIEW_MAX_HEIGHT / height,
  );
  const sheetWidth = width * scale;
  const sheetHeight = height * scale;
  if (!Number.isFinite(sheetWidth) || !Number.isFinite(sheetHeight)
    || sheetWidth <= 0 || sheetHeight <= 0) {
    return null;
  }
  const x = 4 + (PLOT_PAPER_PREVIEW_MAX_WIDTH - sheetWidth) / 2;
  const y = 14 + (PLOT_PAPER_PREVIEW_MAX_HEIGHT - sheetHeight) / 2;
  const sheet: PlotPaperPreviewBox = { x, y, width: sheetWidth, height: sheetHeight };
  const widthLine: PlotPaperPreviewLine = {
    x1: x,
    y1: y - 5,
    x2: x + sheetWidth,
    y2: y - 5,
  };
  const heightLine: PlotPaperPreviewLine = {
    x1: x + sheetWidth + 5,
    y1: y,
    x2: x + sheetWidth + 5,
    y2: y + sheetHeight,
  };
  let printArea: PlotPaperPreviewBox | null = null;
  if (inset !== undefined && inset !== null) {
    const { left, top, right, bottom } = inset;
    const values = [left, top, right, bottom];
    if (values.every(value => Number.isFinite(value) && value >= 0)
      && left + right < width && top + bottom < height) {
      printArea = {
        x: x + (left / width) * sheetWidth,
        y: y + (top / height) * sheetHeight,
        width: ((width - left - right) / width) * sheetWidth,
        height: ((height - top - bottom) / height) * sheetHeight,
      };
    }
  }
  return { sheet, widthLine, heightLine, printArea };
}
