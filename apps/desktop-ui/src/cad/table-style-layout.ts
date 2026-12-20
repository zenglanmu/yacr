// Table Style dialog layout model (pure data, no React/DOM).
//
// The reference dialog is a style manager plus a three-tab Modify form and a
// Create New form. This build's host only reports the selected table's style
// snapshot (`cad_status.tableStyle`), so the manager lists that one snapshot and
// every named-style-table control is modelled as a disabled `pending` row. Every
// modelled snapshot field is mapped into the closest official groups and stays
// editable: name, description, margins, title/header visibility, and each row
// set's alignment, text style/height/colour, fill, border colour/lineweight,
// double-line flag/spacing, the row data format triple, the table direction and
// the six real border-pattern buttons. Controls with no model field (type, the
// format chooser button, text angle, border linetype, annotative, outside/inside
// border patterns, named style tables) remain disabled `pending` rows.
/** The fixed official tab order of the Modify form. */
export type TableStyleTabId = 'general' | 'text' | 'borders';

/** Host-backed fields exposed by the Modify form. */
export type TableStyleRealField =
  | 'name'
  | 'description'
  | 'horizontalMargin'
  | 'verticalMargin'
  | 'titleShown'
  | 'headerShown'
  | 'alignment'
  | 'textStyleName'
  | 'textHeight'
  | 'fillColor'
  | 'textColor'
  | 'borderColor'
  | 'lineweight'
  | 'doubleLine'
  | 'doubleSpacing'
  | 'format'
  | 'direction';

export type TableStylePendingControl = 'text' | 'select' | 'checkbox' | 'button-icon';

export interface TableStyleRealRow {
  readonly id: string;
  readonly kind: 'real';
  readonly control: 'input' | 'select' | 'checkbox' | 'color' | 'format';
  readonly scope: 'style' | 'row';
  readonly field: TableStyleRealField;
  readonly labelKey: string;
  readonly noteKey?: string;
}

export interface TableStylePendingRow {
  readonly id: string;
  readonly kind: 'pending';
  readonly control: TableStylePendingControl;
  readonly labelKey: string;
  readonly pendingKey: string;
  readonly referenceKey?: string;
  readonly referenceValue?: string;
  readonly referenceChecked?: boolean;
}

export type TableStyleFormRow = TableStyleRealRow | TableStylePendingRow;

export interface TableStyleGroup {
  readonly id: string;
  readonly titleKey: string;
  readonly rows: readonly TableStyleFormRow[];
}

export interface TableStyleTabSpec {
  readonly id: TableStyleTabId;
  readonly labelKey: string;
  readonly pendingNoticeKey: string;
  readonly groups: readonly TableStyleGroup[];
  readonly showCellPreview?: boolean;
  readonly showBorderButtons?: boolean;
}

function realRow(
  control: TableStyleRealRow['control'],
  scope: TableStyleRealRow['scope'],
  field: TableStyleRealField,
  labelKey: string,
  noteKey?: string,
): TableStyleRealRow {
  return Object.freeze({ id: `real.${field}`, kind: 'real', control, scope, field, labelKey, noteKey });
}

function pendingRow(
  id: string,
  control: TableStylePendingControl,
  labelKey: string,
  reference: { readonly referenceKey?: string; readonly referenceValue?: string; readonly referenceChecked?: boolean } = {},
): TableStylePendingRow {
  return Object.freeze({
    id: `pending.${id}`,
    kind: 'pending',
    control,
    labelKey,
    pendingKey: 'table_style.pending.field',
    ...reference,
  });
}

function group(id: string, titleKey: string, rows: readonly TableStyleFormRow[]): TableStyleGroup {
  return Object.freeze({ id, titleKey, rows: Object.freeze([...rows]) });
}

/** General tab: Properties (Fill/Alignment/Format/Type), Margins, merge and row visibility. */
const GENERAL_GROUPS: readonly TableStyleGroup[] = Object.freeze([
  group('properties', 'table_style.group.properties', [
    realRow('color', 'row', 'fillColor', 'table_style.fill_color', 'table_style.note.color_palette'),
    realRow('select', 'row', 'alignment', 'table_style.row_alignment', 'table_style.note.alignment_map'),
    realRow('format', 'row', 'format', 'table_style.format'),
    pendingRow('formatButton', 'button-icon', 'table_style.format_button'),
    pendingRow('type', 'select', 'table_style.type', { referenceKey: 'table_style.row.data' }),
  ]),
  group('margins', 'table_style.group.margins', [
    realRow('input', 'style', 'horizontalMargin', 'table_style.margin_horizontal'),
    realRow('input', 'style', 'verticalMargin', 'table_style.margin_vertical'),
  ]),
  group('options', 'table_style.group.options', [
    pendingRow('mergeCells', 'checkbox', 'table_style.merge_cells', { referenceChecked: false }),
  ]),
  group('rowVisibility', 'table_style.titles_section', [
    realRow('checkbox', 'style', 'titleShown', 'table_style.title_shown'),
    realRow('checkbox', 'style', 'headerShown', 'table_style.header_shown'),
  ]),
]);

/** Text tab: Text style (+ chooser), Text height, Text color, Text angle. */
const TEXT_GROUPS: readonly TableStyleGroup[] = Object.freeze([
  group('properties', 'table_style.group.properties', [
    realRow('select', 'row', 'textStyleName', 'table_style.row_text_style', 'table_style.note.text_map'),
    pendingRow('textStyleButton', 'button-icon', 'table_style.text_style_button'),
    realRow('input', 'row', 'textHeight', 'table_style.row_height'),
    realRow('color', 'row', 'textColor', 'table_style.text_color', 'table_style.note.color_palette'),
    pendingRow('textAngle', 'text', 'table_style.text_angle', { referenceValue: '0' }),
  ]),
]);

/** Borders tab: Lineweight, Linetype, Color, Double line, Spacing + eight border buttons. */
const BORDERS_GROUPS: readonly TableStyleGroup[] = Object.freeze([
  group('properties', 'table_style.group.properties', [
    realRow('select', 'row', 'lineweight', 'table_style.lineweight', 'table_style.note.border_lineweight'),
    pendingRow('linetype', 'select', 'table_style.linetype', { referenceKey: 'table_style.ref.byblock' }),
    realRow('color', 'row', 'borderColor', 'table_style.color', 'table_style.note.border_color_palette'),
    realRow('checkbox', 'row', 'doubleLine', 'table_style.double_line'),
    realRow('input', 'row', 'doubleSpacing', 'table_style.spacing', 'table_style.note.border_spacing'),
  ]),
]);

/** The three official tabs in fixed order. */
export const TABLE_STYLE_TABS: readonly TableStyleTabSpec[] = Object.freeze([
  Object.freeze({
    id: 'general',
    labelKey: 'table_style.tab.general',
    pendingNoticeKey: 'table_style.pending.general',
    groups: GENERAL_GROUPS,
    showCellPreview: true,
  }),
  Object.freeze({
    id: 'text',
    labelKey: 'table_style.tab.text',
    pendingNoticeKey: 'table_style.pending.text',
    groups: TEXT_GROUPS,
  }),
  Object.freeze({
    id: 'borders',
    labelKey: 'table_style.tab.borders',
    pendingNoticeKey: 'table_style.pending.borders',
    groups: BORDERS_GROUPS,
    showBorderButtons: true,
  }),
]);

/** One tab spec by id, falling back to General for an unknown value. */
export function tableStyleTab(id: TableStyleTabId): TableStyleTabSpec {
  return TABLE_STYLE_TABS.find(tab => tab.id === id) ?? TABLE_STYLE_TABS[0];
}

/** Every row of one tab, flattened in official display order. */
export function tableStyleTabRows(tab: TableStyleTabSpec): readonly TableStyleFormRow[] {
  const rows: TableStyleFormRow[] = [];
  for (const groupSpec of tab.groups) rows.push(...groupSpec.rows);
  return rows;
}

/** Host-backed rows of one tab. */
export function tableStyleRealRows(tab: TableStyleTabSpec): readonly TableStyleRealRow[] {
  return tableStyleTabRows(tab).filter((row): row is TableStyleRealRow => row.kind === 'real');
}

/** Disabled placeholder rows of one tab. */
export function tableStylePendingRows(tab: TableStyleTabSpec): readonly TableStylePendingRow[] {
  return tableStyleTabRows(tab).filter((row): row is TableStylePendingRow => row.kind === 'pending');
}

/** The tab that owns a host-backed field, or `null` when it lives in the left column. */
export function tableStyleTabForField(field: TableStyleRealField): TableStyleTabSpec | null {
  for (const tab of TABLE_STYLE_TABS) {
    if (tableStyleRealRows(tab).some(row => row.field === field)) return tab;
  }
  return null;
}

/** One border-pattern button: real toggles an edge of the row set, pending has no model. */
export interface TableStyleBorderButtonSpec {
  readonly id: 'all' | 'outside' | 'inside' | 'bottom' | 'left' | 'top' | 'right' | 'none';
  readonly labelKey: string;
  readonly kind: 'real' | 'pending';
  readonly pendingKey?: string;
}

/**
 * The eight official border-pattern buttons in fixed order.
 *
 * All/Top/Right/Bottom/Left/None toggle the selected row set's edge visibility
 * through the row's `BORDER <edge> …` fields; Outside/Inside depend on a cell's
 * position in the table grid, which the style snapshot does not model, so they
 * stay pending.
 */
export const TABLE_STYLE_BORDER_BUTTONS: readonly TableStyleBorderButtonSpec[] = Object.freeze([
  Object.freeze({ id: 'all', labelKey: 'table_style.border.all', kind: 'real' } as const),
  Object.freeze({
    id: 'outside',
    labelKey: 'table_style.border.outside',
    kind: 'pending',
    pendingKey: 'table_style.pending.border_buttons',
  } as const),
  Object.freeze({
    id: 'inside',
    labelKey: 'table_style.border.inside',
    kind: 'pending',
    pendingKey: 'table_style.pending.border_buttons',
  } as const),
  Object.freeze({ id: 'bottom', labelKey: 'table_style.border.bottom', kind: 'real' } as const),
  Object.freeze({ id: 'left', labelKey: 'table_style.border.left', kind: 'real' } as const),
  Object.freeze({ id: 'top', labelKey: 'table_style.border.top', kind: 'real' } as const),
  Object.freeze({ id: 'right', labelKey: 'table_style.border.right', kind: 'real' } as const),
  Object.freeze({ id: 'none', labelKey: 'table_style.border.none', kind: 'real' } as const),
]);

export interface TableStyleManagerAction {
  readonly id: 'setCurrent' | 'new' | 'modify' | 'delete';
  readonly labelKey: string;
  readonly icon: 'check' | 'plus' | 'pencil' | 'trash';
  readonly enabled: boolean;
  readonly pendingKey?: string;
}

/** Manager right-column actions in official order; only New and Modify have host paths. */
export const TABLE_STYLE_MANAGER_ACTIONS: readonly TableStyleManagerAction[] = Object.freeze([
  Object.freeze({
    id: 'setCurrent',
    labelKey: 'table_style.set_current',
    icon: 'check',
    enabled: false,
    pendingKey: 'table_style.pending.manager',
  }),
  Object.freeze({ id: 'new', labelKey: 'table_style.new', icon: 'plus', enabled: true }),
  Object.freeze({ id: 'modify', labelKey: 'table_style.modify', icon: 'pencil', enabled: true }),
  Object.freeze({
    id: 'delete',
    labelKey: 'table_style.delete',
    icon: 'trash',
    enabled: false,
    pendingKey: 'table_style.pending.manager',
  }),
]);

export interface TableStyleListFilter {
  readonly id: string;
  readonly labelKey: string;
  readonly enabled: boolean;
  readonly pendingKey?: string;
}

/** Manager `List:` dropdown; the host reports no named style table, so it is pending. */
export const TABLE_STYLE_LIST_FILTERS: readonly TableStyleListFilter[] = Object.freeze([
  Object.freeze({
    id: 'all',
    labelKey: 'table_style.list.all_styles',
    enabled: false,
    pendingKey: 'table_style.pending.list',
  }),
]);

export interface TableStyleButtonSpec {
  readonly id: string;
  readonly labelKey: string;
  readonly enabled: boolean;
  readonly pendingKey?: string;
}

/** Manager footer in official order (`Close`, `Help`). */
export const TABLE_STYLE_MANAGER_FOOTER: readonly TableStyleButtonSpec[] = Object.freeze([
  Object.freeze({ id: 'close', labelKey: 'table_style.close', enabled: true }),
  Object.freeze({
    id: 'help',
    labelKey: 'table_style.help',
    enabled: false,
    pendingKey: 'table_style.help_pending',
  }),
]);

/** Create New footer in official order (`Continue`, `Cancel`, `Help`). */
export const TABLE_STYLE_CREATE_BUTTONS: readonly TableStyleButtonSpec[] = Object.freeze([
  Object.freeze({ id: 'continue', labelKey: 'table_style.continue', enabled: true }),
  Object.freeze({ id: 'cancel', labelKey: 'table_style.cancel', enabled: true }),
  Object.freeze({
    id: 'help',
    labelKey: 'table_style.help',
    enabled: false,
    pendingKey: 'table_style.help_pending',
  }),
]);

/** Modify footer in official order with the retained host Reset extension first. */
export const TABLE_STYLE_MODIFY_BUTTONS: readonly TableStyleButtonSpec[] = Object.freeze([
  Object.freeze({ id: 'reset', labelKey: 'table_style.reset', enabled: true }),
  Object.freeze({ id: 'ok', labelKey: 'table_style.ok', enabled: true }),
  Object.freeze({ id: 'cancel', labelKey: 'table_style.cancel', enabled: true }),
  Object.freeze({
    id: 'help',
    labelKey: 'table_style.help',
    enabled: false,
    pendingKey: 'table_style.help_pending',
  }),
]);

/** Left column: `Starting table` picker (pending). */
export const TABLE_STYLE_STARTING_TABLE = Object.freeze({
  titleKey: 'table_style.starting_table',
  labelKey: 'table_style.select_table_from',
  pendingKey: 'table_style.pending.starting_table',
  actions: Object.freeze([
    Object.freeze({ id: 'select', labelKey: 'table_style.select_table', icon: 'select' }),
    Object.freeze({ id: 'remove', labelKey: 'table_style.remove_table', icon: 'trash' }),
  ]),
});

/** Left column: `General` > `Table direction:` (real `down`/`up` control). */
export const TABLE_STYLE_TABLE_DIRECTION = Object.freeze({
  titleKey: 'table_style.general',
  labelKey: 'table_style.table_direction',
  options: Object.freeze([
    Object.freeze({ value: 'down', labelKey: 'table_style.ref.down' }),
    Object.freeze({ value: 'up', labelKey: 'table_style.ref.up' }),
  ]),
});

/** Left column: host-backed style identity fields. */
export const TABLE_STYLE_STYLE_GROUP = Object.freeze({
  id: 'style',
  titleKey: 'table_style.general_section',
  noteKey: 'table_style.note.host_style_fields',
  rows: Object.freeze([
    realRow('input', 'style', 'name', 'table_style.name'),
    realRow('input', 'style', 'description', 'table_style.description'),
  ]) as readonly TableStyleRealRow[],
});

/** Right column: `Cell styles` dropdown + Create/Manage icon buttons (all pending). */
export const TABLE_STYLE_CELL_STYLES = Object.freeze({
  labelKey: 'table_style.cell_styles',
  referenceKey: 'table_style.row.data',
  pendingKey: 'table_style.pending.cell_styles',
  actions: Object.freeze([
    Object.freeze({ id: 'create', labelKey: 'table_style.create_cell_styles', icon: 'plus' }),
    Object.freeze({ id: 'manage', labelKey: 'table_style.manage_cell_styles', icon: 'table' }),
  ]),
});

/** Ordered Modify-form sections for tests (left column then right column). */
export const TABLE_STYLE_MODIFY_SECTIONS = Object.freeze([
  'startingTable',
  'tableDirection',
  'styleFields',
  'preview',
  'cellStyles',
  'rowSets',
  'tabs',
] as const);
