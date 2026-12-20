// Pure, localized view of the selection for the floating properties palette.
//
// The wire block (`cad_status.selection`, validated by `selection-wire.ts`) is
// the only input: rows arrive with a stable machine `key`, a `group`, an
// `editable` flag and an editing `kind`. This module turns that into the
// AutoCAD-style inspector model — category sections in a fixed order, one row
// per property, and the editor the row can honestly offer:
//
//   * `select`   — an enum whose options the host delivered (order preserved),
//                  or a boolean's two named states;
//   * `number`   — a numeric field with the key's real range, never a clamp;
//   * `text`     — a text field whose grammar is checked before the write;
//   * `value`    — a plain read-only value, never a disabled input.
//
// A mixed row (one `count > 1` selection whose objects disagree) displays the
// existing `properties.mixed` placeholder. Nothing here invents a value: an
// unknown key/group is shown by its raw machine name, exactly like the label
// switch in `property-labels.ts`.
import { propertyGroupLabel, propertyRowLabel } from './property-labels.ts';
import type { CadSelection, PropertyRowKind, SelectionPropertyRow } from '../cad/selection-wire.ts';
import type { Translator } from '../i18n.ts';

/**
 * Stable section order, matching the backend's row order within each group.
 *
 * AutoCAD 2024 has no separate Display section on a selected object: the
 * display attributes (`color`, `linetype`, `lineweight`, `transparency`) live
 * in `General`, which is the host's `entity` group. `display` rows are folded
 * into `entity` by [`groupPropertyRows`], so the section order is General
 * (`entity`) → Geometry → Text → Parameters, with the BIM extension appended
 * after Parameters exactly as before.
 */
export const PROPERTY_GROUP_ORDER: readonly string[] = Object.freeze([
  'entity',
  'geometry',
  'text',
  'param',
]);

/**
 * AutoCAD 2024's selected-object General row order (the properties screenshot:
 * Color, Layer, Linetype, Linetype scale, Plot style, Lineweight, Transparency,
 * Hyperlink, Thickness). Plot style, Hyperlink and Thickness are not modelled
 * by this build, so the rows the host does send are ordered by the subset below
 * and every other host row keeps its relative order after them.
 */
export const GENERAL_ROW_ORDER: readonly string[] = Object.freeze([
  'color',
  'layer',
  'linetype',
  'linetype_scale',
  'lineweight',
  'transparency',
]);

/** The numeric bounds a key's field shows (the client mirror only rejects). */
export interface PropertyNumberRange {
  readonly min: number;
  readonly max: number;
}

/**
 * Ranges the host enforces for numeric keys (the client mirror only *rejects*,
 * it never clamps). A numeric key without an entry is still a number field; its
 * grammar is the host's authority and the field sends the typed string verbatim.
 */
export const PROPERTY_NUMBER_RANGES: Readonly<Record<string, PropertyNumberRange>> = Object.freeze({
  transparency: Object.freeze({ min: 0, max: 90 }),
});

/** The editor a row can offer, from `editable` + `kind` + delivered options. */
export type PropertyEditor = 'value' | 'select' | 'number' | 'text';

/** One section: a backend group and its rows in backend order. */
export interface PropertyGroupRows {
  readonly group: string;
  readonly rows: SelectionPropertyRow[];
}

/** One localized row view: labels, display value, editor and range. */
export interface PropertyRowView {
  readonly key: string;
  readonly group: string;
  readonly label: string;
  readonly kind: PropertyRowKind;
  readonly editable: boolean;
  readonly mixed: boolean;
  readonly rawValue: string | null;
  readonly value: string | null;
  readonly mixedText: string | null;
  readonly mixedHelp: string | null;
  readonly options: string[];
  readonly editor: PropertyEditor;
  readonly range: PropertyNumberRange | null;
}

/** One rendered section: the group's localized heading plus its row views. */
export interface PropertySection {
  readonly group: string;
  readonly label: string;
  readonly rows: PropertyRowView[];
}

/** The whole palette view. */
export interface PropertiesView {
  readonly kind: 'empty' | 'single' | 'multi';
  readonly count: number;
  readonly countLabel: string | null;
  readonly mixedHelp: string | null;
  /**
   * The top selection strip's text: the single selection's `type` row when the
   * host sent one, the localized count for a multi-selection, and `null` for the
   * empty state (the palette renders its own `properties.empty` there). It is
   * never an invented entity type.
   */
  readonly contextLabel: string | null;
  readonly sections: PropertySection[];
  /**
   * The visible note listing the official selected-object properties this build
   * does not model (General's Plot style/Hyperlink/Thickness and 3D
   * Visualization's Material). `null` for the empty state; the rows are never
   * faked as placeholders.
   */
  readonly unmodelledNote: string | null;
}

/** The editor a row can offer, from `editable` + `kind` + delivered options. */
export function propertyEditor(row: SelectionPropertyRow | null | undefined): PropertyEditor {
  if (!row || row.editable !== true) return 'value';
  const options = Array.isArray(row.options) ? row.options : [];
  switch (row.kind) {
    case 'enum':
      return options.length > 0 ? 'select' : 'text';
    case 'number':
      return 'number';
    // A boolean has two named states, so it reads as a two-choice select (the
    // wire string is still `true`/`false`). The writable boolean rows are the
    // AcDbViewport frame's `viewport_locked` / `viewport_hide_plot` / `viewport_off`.
    case 'bool':
      return 'select';
    case 'text':
    default:
      return 'text';
  }
}

/** The section a wire group renders under: `display` folds into General (`entity`). */
export function propertySectionGroup(group: string): string {
  return group === 'display' ? 'entity' : group;
}

/**
 * Order a General section's rows: the AutoCAD 2024 General relative order for
 * the keys this build models, then every remaining host row in its original
 * relative order. The sort is stable (original index breaks ties).
 */
function orderGeneralRows(rows: SelectionPropertyRow[]): SelectionPropertyRow[] {
  const rank = (key: string): number => {
    const index = GENERAL_ROW_ORDER.indexOf(key);
    return index === -1 ? GENERAL_ROW_ORDER.length : index;
  };
  return rows
    .map((row, index) => ({ row, index }))
    .sort((left, right) => rank(left.row.key) - rank(right.row.key) || left.index - right.index)
    .map(entry => entry.row);
}

/**
 * Group rows by their backend `group`, keeping the backend's row order inside a
 * section. Known groups follow [`PROPERTY_GROUP_ORDER`]; a group the catalog does
 * not know is appended in first-seen order rather than dropped or merged.
 *
 * The backend's `display` group is not its own section: its rows join the
 * `entity` (General) bucket and are ordered by [`GENERAL_ROW_ORDER`], exactly
 * like the 2024 properties palette.
 */
export function groupPropertyRows(
  rows: readonly SelectionPropertyRow[] | null | undefined,
): PropertyGroupRows[] {
  const grouped = new Map<string, SelectionPropertyRow[]>();
  for (const row of rows ?? []) {
    const group = propertySectionGroup(row.group);
    const bucket = grouped.get(group);
    if (bucket) bucket.push(row);
    else grouped.set(group, [row]);
  }
  const order = [...PROPERTY_GROUP_ORDER];
  for (const group of grouped.keys()) {
    if (!order.includes(group)) order.push(group);
  }
  return order
    .filter(group => grouped.has(group))
    .map(group => ({
      group,
      rows: group === 'entity'
        ? orderGeneralRows(grouped.get(group) ?? [])
        : grouped.get(group) ?? [],
    }));
}

/** One localized row view: labels, display value, editor and range. */
export function propertyRowView(
  row: SelectionPropertyRow,
  t: Translator,
  mixedHelp: string | null = null,
): PropertyRowView {
  // A dynamic row carries the source's own name (a PSet property, …): it is
  // data, not catalog copy, so it is shown verbatim. Everything else falls back
  // to the key's catalog label, exactly like before.
  const label = typeof row.label === 'string' && row.label.length > 0
    ? row.label
    : propertyRowLabel(t, row.key);
  const mixed = row.mixed === true;
  // The placeholder carries the row's own label so a mixed row reads as
  // "Multiple values: Layer" instead of an unexplained dash.
  const mixedText = mixed ? t('properties.mixed', { keys: label }) : null;
  return {
    key: row.key,
    group: propertySectionGroup(row.group),
    label,
    kind: row.kind,
    editable: row.editable === true,
    mixed,
    rawValue: row.value,
    value: mixedText ?? row.value,
    mixedText,
    // Mixed rows are the only rows whose write reaches every selected object;
    // the palette shows this once above the sections and as each editor's title.
    mixedHelp: mixed ? mixedHelp : null,
    options: Array.isArray(row.options) ? row.options.slice() : [],
    editor: propertyEditor(row),
    range: row.kind === 'number' ? PROPERTY_NUMBER_RANGES[row.key] ?? null : null,
  };
}

/**
 * The single-selection strip label: the host's `type` row verbatim when it has
 * one, otherwise the panel title. An unknown/blank/mixed type never becomes a
 * guessed entity class.
 */
function singleContextLabel(
  rows: readonly SelectionPropertyRow[],
  t: Translator,
): string {
  for (const row of rows) {
    if (row.key !== 'type' || row.mixed === true) continue;
    if (typeof row.value === 'string' && row.value.trim().length > 0) return row.value;
  }
  return t('properties.panel');
}

/**
 * The whole palette view.
 *
 * `empty` is the explicit no-selection state. For `count >= 1` the same grouped
 * rows render; `multi` additionally carries the count line and the
 * apply-to-everything note, so a multi-selection is a comfortable read rather
 * than a summary with the real values hidden.
 */
export function propertiesView(
  selection: CadSelection | null | undefined,
  t: Translator,
): PropertiesView {
  if (!selection || selection.empty || selection.count === 0) {
    return {
      kind: 'empty',
      count: 0,
      countLabel: null,
      mixedHelp: null,
      contextLabel: null,
      sections: [],
      unmodelledNote: null,
    };
  }
  const multiple = selection.count > 1;
  const mixedHelp = multiple
    ? t('properties.edit.mixed_help', { count: selection.count })
    : null;
  const countLabel = multiple ? t('properties.selected_count', { count: selection.count }) : null;
  const sections = groupPropertyRows(selection.rows).map(({ group, rows }) => ({
    group,
    label: propertyGroupLabel(t, group),
    rows: rows.map(row => propertyRowView(row, t, mixedHelp)),
  }));
  return {
    kind: multiple ? 'multi' : 'single',
    count: selection.count,
    countLabel,
    mixedHelp,
    contextLabel: multiple ? countLabel : singleContextLabel(selection.rows, t),
    sections,
    unmodelledNote: t('properties.selected.unmodelled_note'),
  };
}
