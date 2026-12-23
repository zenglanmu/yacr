// Pure readers for the Model Info > Dimensions and Text style lists.
//
// Every row comes from the drawing's real `cad_status.dimStyles` /
// `cad_status.textStyles` projections. Only fields the host stored are copied
// into the view: a missing number, name or flag stays unavailable instead of
// becoming a guessed default. The dimension `current` marker is true only when
// the host says so; a text-style row is current only when the host's real
// session token (`cad_status.currentProperties.textStyle`) names it, never
// because of its list position. Order is preserved and there is no display cap.
import type {
  CadDimStyleStatus,
  CadTextStyleStatus,
} from '../../cad/cad-status-drawing.ts';
import { textStyleIsCurrent } from '../../properties/text-style.ts';

export type ModelInfoStylesState =
  | 'loading'
  | 'no-document'
  | 'unavailable'
  | 'empty'
  | 'rows';

/** One read-only label/value field on a style card. */
export interface ModelInfoStyleField {
  readonly id: string;
  readonly labelKey: string;
  readonly available: boolean;
  /** Literal stored text or formatted real number. */
  readonly value?: string;
  /** Catalog key for a localized token (yes/no). */
  readonly valueKey?: string;
}

export interface ModelInfoDimStyleRow {
  /** Stable host-order key: only the position in the reported list. */
  readonly id: string;
  /** The stored style name, trimmed; `null` when absent. */
  readonly name: string | null;
  /** True only when the host reports this row as the current style. */
  readonly current: boolean;
  /** The reported usage flag, or `null` when the host omitted it. */
  readonly inUse: boolean | null;
  readonly fields: readonly ModelInfoStyleField[];
}

export interface ModelInfoTextStyleRow {
  readonly id: string;
  readonly name: string | null;
  /** True only when the host's current text-style token names this row. */
  readonly current: boolean;
  readonly inUse: boolean | null;
  readonly fields: readonly ModelInfoStyleField[];
}

export interface ModelInfoDimStylesView {
  readonly state: ModelInfoStylesState;
  readonly rows: readonly ModelInfoDimStyleRow[];
  readonly total: number;
}

export interface ModelInfoTextStylesView {
  readonly state: ModelInfoStylesState;
  readonly rows: readonly ModelInfoTextStyleRow[];
  readonly total: number;
  /** The real session text-style token, trimmed; `null` when not reported. */
  readonly currentStyle: string | null;
  /** True when the reported current style names one of the listed rows. */
  readonly currentStyleListed: boolean;
}

export interface ModelInfoDimStylesSource {
  readonly documentLabel?: string | null;
  readonly loading?: boolean;
  /** The additive `cad_status.dimStyles` projection; absent when not reported. */
  readonly dimStyles?: readonly CadDimStyleStatus[] | null;
}

export interface ModelInfoTextStylesSource {
  readonly documentLabel?: string | null;
  readonly loading?: boolean;
  /** The additive `cad_status.textStyles` projection; absent when not reported. */
  readonly textStyles?: readonly CadTextStyleStatus[] | null;
  /**
   * The real session `TEXTSTYLE` token
   * (`cad_status.currentProperties.textStyle`); absent on an older host.
   */
  readonly currentStyle?: string | null;
}

function storedText(value: unknown): string | null {
  if (typeof value !== 'string') return null;
  const trimmed = value.trim();
  return trimmed === '' ? null : trimmed;
}

function formattedNumber(value: unknown): string | null {
  if (typeof value !== 'number' || !Number.isFinite(value)) return null;
  return Object.is(value, -0) ? '0' : String(value);
}

function textField(id: string, labelKey: string, value: unknown): ModelInfoStyleField {
  const text = storedText(value);
  return text === null
    ? { id, labelKey, available: false }
    : { id, labelKey, available: true, value: text };
}

function numberField(id: string, labelKey: string, value: unknown): ModelInfoStyleField {
  const number = formattedNumber(value);
  return number === null
    ? { id, labelKey, available: false }
    : { id, labelKey, available: true, value: number };
}

function flagField(
  id: string,
  labelKey: string,
  value: unknown,
  yesKey: string,
  noKey: string,
): ModelInfoStyleField {
  if (typeof value !== 'boolean') return { id, labelKey, available: false };
  return { id, labelKey, available: true, valueKey: value ? yesKey : noKey };
}

function resolveStyles<T>(
  source: { readonly documentLabel?: string | null; readonly loading?: boolean } | null | undefined,
  raw: readonly T[] | null | undefined,
): { readonly state: ModelInfoStylesState; readonly entries: readonly T[] } {
  if (source?.loading === true) return { state: 'loading', entries: [] };
  if (storedText(source?.documentLabel) === null) return { state: 'no-document', entries: [] };
  if (raw === undefined || raw === null || !Array.isArray(raw)) {
    return { state: 'unavailable', entries: [] };
  }
  if (raw.length === 0) return { state: 'empty', entries: [] };
  return { state: 'rows', entries: raw };
}

const EMPTY_DIM_ROWS: readonly ModelInfoDimStyleRow[] = Object.freeze([]);
const EMPTY_TEXT_ROWS: readonly ModelInfoTextStyleRow[] = Object.freeze([]);

function dimStyleRow(entry: unknown, index: number): ModelInfoDimStyleRow {
  const record = (entry ?? null) as Partial<CadDimStyleStatus> | null;
  return {
    id: `dim-${index}`,
    name: storedText(record?.name),
    current: record?.current === true,
    inUse: typeof record?.inUse === 'boolean' ? record.inUse : null,
    fields: [
      numberField('textHeight', 'concept.model_info.dimensions.text_height', record?.textHeight),
      numberField('arrowSize', 'concept.model_info.dimensions.arrow_size', record?.arrowSize),
      numberField('scale', 'concept.model_info.dimensions.scale', record?.scale),
      numberField('decimals', 'concept.model_info.dimensions.decimals', record?.decimals),
      textField('textStyleName', 'concept.model_info.dimensions.text_style', record?.textStyleName),
    ],
  };
}

function textStyleRow(
  entry: unknown,
  index: number,
  currentStyle: string | null,
): ModelInfoTextStyleRow {
  const record = (entry ?? null) as Partial<CadTextStyleStatus> | null;
  const name = storedText(record?.name);
  return {
    id: `text-${index}`,
    name,
    current: name !== null && textStyleIsCurrent(name, currentStyle),
    inUse: typeof record?.inUse === 'boolean' ? record.inUse : null,
    fields: [
      textField('fontName', 'concept.model_info.text.font', record?.fontName),
      textField('fontStyle', 'concept.model_info.text.font_style', record?.fontStyle),
      textField('bigFont', 'concept.model_info.text.big_font', record?.bigFont),
      flagField(
        'useBigFont',
        'concept.model_info.text.use_big_font',
        record?.useBigFont,
        'concept.model_info.text.yes',
        'concept.model_info.text.no',
      ),
      numberField('height', 'concept.model_info.text.height', record?.height),
      numberField('widthFactor', 'concept.model_info.text.width_factor', record?.widthFactor),
      flagField(
        'annotative',
        'concept.model_info.text.annotative',
        record?.annotative,
        'concept.model_info.text.yes',
        'concept.model_info.text.no',
      ),
    ],
  };
}

/**
 * Resolve the Dimensions page style list from the real status.
 *
 * Precedence: loading, no open document, an absent/unreadable projection
 * (`unavailable`), an empty list, then rows in host order. No row is marked
 * current unless the host's own boolean says so.
 */
export function modelInfoDimStyles(
  source: ModelInfoDimStylesSource | null | undefined,
): ModelInfoDimStylesView {
  const { state, entries } = resolveStyles(source, source?.dimStyles);
  if (state !== 'rows') {
    return { state, rows: EMPTY_DIM_ROWS, total: 0 };
  }
  const rows = entries.map((entry, index) => dimStyleRow(entry, index));
  return { state, rows: Object.freeze(rows), total: rows.length };
}

/**
 * Resolve the Text page style list from the real status.
 *
 * The host text-style rows have no current flag of their own: the real session
 * `TEXTSTYLE` token (`currentStyle`) is the only source of the row `current`
 * marker, using the same trimmed, case-insensitive name match as the Text Style
 * dialog. A missing or blank token marks no row; a token that names no listed
 * row leaves every row unmarked and is reported separately so the page can
 * show the real current name without inventing a row.
 */
export function modelInfoTextStyles(
  source: ModelInfoTextStylesSource | null | undefined,
): ModelInfoTextStylesView {
  const { state, entries } = resolveStyles(source, source?.textStyles);
  if (state !== 'rows') {
    return {
      state,
      rows: EMPTY_TEXT_ROWS,
      total: 0,
      currentStyle: null,
      currentStyleListed: false,
    };
  }
  const currentStyle = storedText(source?.currentStyle);
  const rows = entries.map((entry, index) => textStyleRow(entry, index, currentStyle));
  return {
    state,
    rows: Object.freeze(rows),
    total: rows.length,
    currentStyle,
    currentStyleListed: rows.some(row => row.current),
  };
}
