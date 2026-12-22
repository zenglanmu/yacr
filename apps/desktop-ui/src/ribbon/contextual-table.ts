// The drafting profile's selection-time contextual ribbon tab for tables, shown
// while one table cell object is selected.
//
// Like the other contextual tabs this is presentation only: every live item is
// a real command or shell action admitted through the shared funnel, and the tab
// is a frozen tail tab outside the permanent `RIBBON_TABS` order. Detection is
// host-truth only: a non-empty, single-unmixed `type` row naming `AcDbTable`;
// anything else opens nothing.
//
// The tab keeps the seven documented panels in order, with the documented rows
// of each panel first and the documented row order inside it:
//
//   Rows          Insert Above / Insert Below / Delete Row(s)
//   Columns       Insert Left / Insert Right / Delete Column(s)
//   Merge         Merge Cells / Unmerge Cells
//   Cell Styles   Match Cell / Alignment / Table Cell Styles /
//                 Table Cell Background Color / Cell Borders
//   Cell Format   Cell Locking / Data Format / Preview / Format / Precision /
//                 List Separator / Symbol / Append Symbol / Negative Numbers /
//                 X, Y, and Z / Additional Format / Examples
//   Insert        Block / Field / Formula / Manage Cell Contents
//   Data          Link Cell / Download from Source
//
// Every documented row that has no model is a labelled, disabled placeholder
// carrying the shared short status (`ribbon.pending.unavailable`), never a fake
// button. Real controls with no documented row (the table-style dialog, the
// cell-text write `TABLEDIT`, the per-cell rotation/text colour/border colour/
// lineweight rows, the properties palette, the CSV export and data extraction)
// sit in an `Additional` subgroup at the end of the panel that owns the same
// concern, so the documented order above stays clean and no capability is lost.
//
// # Two variants of one tab
//
// The host models the table grid as **one entity** and addresses a cell by a
// 1-based `(row, column)` pair typed on the command line (`TABLEDIT <row> <col>
// …`, `MATCHCELL <src> <dst> …`). `cad_status.tableCell` carries the cell the
// user is actually pointing at (the host resolves the click against the table's
// own frame and grid, and omits the block when nothing is picked), so:
//
// * **no cell reported** — every cell-addressed documented row is a disabled
//   placeholder. Never a fake button, never an invented address.
// * **a cell reported** — the rows whose whole command the address determines
//   become real commands carrying it (`TABLEDIT MERGE`, `TABLEDIT UNMERGE`,
//   `TABLEDIT FORMAT …`, `MATCHCELL …`, and the six current-cell row/column
//   edits). The Data Format row opens the Table Cell Format dialog seeded from
//   the host's real `tableCell.format` (and stays pending when an older host
//   omits that block).
//
// The cell-addressed value rows offer their real alternatives as split-button
// `variants`; a variant whose address would fall outside the reported grid (a
// merge span, a `MATCHCELL` neighbour) is dropped. Nothing here is a local
// mirror of host state and no item invents a command id.
import type { CadSelection } from '../cad/cad-status-types.ts';
import type { CadTableCellStatus } from '../cad/cad-status-drawing.ts';
import type { RibbonCommandItem, RibbonItem, RibbonPanel, RibbonSubgroup, RibbonTab } from './ribbon-model.ts';
import { SHELL_ACTIONS } from './actions.ts';

/** Stable id of the table contextual tab; never part of `RIBBON_TABS`. */
export const CONTEXTUAL_TABLE_TAB_ID = 'contextual-table';

/** Host type names that open the table contextual tab. */
export const TABLE_SELECTION_TYPES = Object.freeze(['AcDbTable']);

/**
 * The seven panels in documented order (id, left to right).
 *
 * Exported as data so a test can assert the order without re-deriving it from
 * the frozen tab.
 */
export const CONTEXTUAL_TABLE_PANEL_IDS = Object.freeze([
  'contextual_table_rows',
  'contextual_table_columns',
  'contextual_table_merge',
  'contextual_table_cell_styles',
  'contextual_table_cell_format',
  'contextual_table_insert',
  'contextual_table_data',
]);

/** The shared short status every unmodelled documented row carries. */
const UNAVAILABLE = 'ribbon.pending.unavailable';

/**
 * The old-host cell sentence: `tableCell` is reported but its `format` triple
 * is not, so the format dialog has no real values to seed from.
 */
export const TABLE_CELL_DATA_FORMAT_UNREPORTED_KEY = 'ribbon.table.pending.data_format_unreported';

/** One labelled placeholder: no dispatch token, one stable short status. */
function pendingItem(
  id: string,
  labelKey: string,
  icon: string,
  pendingKey = UNAVAILABLE,
): RibbonItem {
  return Object.freeze({ id, labelKey, icon, pendingKey });
}

/** One live router command (a name-only selector; the host owns the arguments). */
function commandItem(
  id: string,
  labelKey: string,
  icon: string,
  command: string,
  hintKey?: string,
  large = false,
): RibbonCommandItem {
  return Object.freeze({
    id,
    labelKey,
    icon,
    command,
    ...(hintKey ? { hintKey } : {}),
    ...(large ? { large: true } : {}),
  });
}

/** A live shell action that never touches the CAD protocol. */
function actionItem(
  id: string,
  labelKey: string,
  icon: string,
  action: string,
  hintKey?: string,
): RibbonItem {
  return Object.freeze({
    id,
    labelKey,
    icon,
    action,
    ...(hintKey ? { hintKey } : {}),
  });
}

function subgroup(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonSubgroup {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}

/** One panel of the tab: its documented rows plus any additional subgroup. */
function panel(
  id: string,
  titleKey: string,
  items: readonly RibbonItem[],
  subgroups: readonly RibbonSubgroup[] = [],
): RibbonPanel {
  return Object.freeze({
    id,
    titleKey,
    items: Object.freeze([...items]),
    ...(subgroups.length > 0 ? { subgroups: Object.freeze([...subgroups]) } : {}),
  });
}

/** The `Additional` subgroup of a panel: real controls with no documented row. */
function additional(id: string, items: readonly RibbonItem[]): RibbonSubgroup {
  return subgroup(id, 'ribbon.subgroup.additional', items);
}

// ---------------------------------------------------------------------------
// The current cell address.
// ---------------------------------------------------------------------------

/**
 * The validated 1-based address the cell-addressed rows are built from.
 *
 * `rows`/`cols` are the table's real grid dimensions when the host reported
 * them (`null` otherwise); they are used only to prove an address in range, so an
 * unknown grid never blocks a row whose address is the picked cell itself.
 */
interface TableCellAddress {
  readonly row: number;
  readonly col: number;
  readonly rows: number | null;
  readonly cols: number | null;
  /** Whether the host reported the cell's real format triple (new hosts). */
  readonly formatReported: boolean;
}

/** A positive integer, or `null` for anything the 1-based address space excludes. */
function positiveCount(raw: unknown): number | null {
  return typeof raw === 'number' && Number.isInteger(raw) && raw > 0 ? raw : null;
}

/**
 * The address one reported `tableCell` block names, or `null` when this tab
 * cannot address it.
 *
 * A zero/negative/fractional or out-of-grid address is **rejected** here rather
 * than clamped.
 */
function cellAddress(cell: CadTableCellStatus | null | undefined): TableCellAddress | null {
  if (!cell) return null;
  const row = positiveCount(cell.row);
  const col = positiveCount(cell.col);
  if (row === null || col === null) return null;
  if (typeof cell.entityId !== 'string' || cell.entityId.trim() === '') return null;
  const rows = cell.rows === undefined ? null : positiveCount(cell.rows);
  const cols = cell.cols === undefined ? null : positiveCount(cell.cols);
  if (rows === null && cell.rows !== undefined) return null;
  if (cols === null && cell.cols !== undefined) return null;
  if (rows !== null && row > rows) return null;
  if (cols !== null && col > cols) return null;
  const format = cell.format;
  const formatReported = format !== undefined && format !== null
    && typeof format === 'object'
    && typeof format.dataType === 'string'
    && typeof format.unitType === 'string'
    && typeof format.formatString === 'string';
  return { row, col, rows, cols, formatReported };
}

/** Whether a span of `height` rows x `width` columns fits at the address. */
function spanFits(address: TableCellAddress, height: number, width: number): boolean {
  if (address.rows !== null && address.row + height - 1 > address.rows) return false;
  if (address.cols !== null && address.col + width - 1 > address.cols) return false;
  return true;
}

/** `TABLEDIT FORMAT <row> <col> <field>` on the picked cell. */
function formatLine(address: TableCellAddress, field: string): string {
  return `TABLEDIT FORMAT ${address.row} ${address.col} ${field}`;
}

/** One value alternative of a format row: the label key plus the command tail. */
interface FormatChoice {
  readonly key: string;
  readonly labelKey: string;
  readonly field: string;
}

/** The nine canonical cell-alignment codes (the DXF label set). */
const ALIGN_CHOICES: readonly FormatChoice[] = Object.freeze([
  Object.freeze({ key: 'TL', labelKey: 'ribbon.table.align.tl', field: 'ALIGN TL' }),
  Object.freeze({ key: 'TC', labelKey: 'ribbon.table.align.tc', field: 'ALIGN TC' }),
  Object.freeze({ key: 'TR', labelKey: 'ribbon.table.align.tr', field: 'ALIGN TR' }),
  Object.freeze({ key: 'ML', labelKey: 'ribbon.table.align.ml', field: 'ALIGN ML' }),
  Object.freeze({ key: 'MC', labelKey: 'ribbon.table.align.mc', field: 'ALIGN MC' }),
  Object.freeze({ key: 'MR', labelKey: 'ribbon.table.align.mr', field: 'ALIGN MR' }),
  Object.freeze({ key: 'BL', labelKey: 'ribbon.table.align.bl', field: 'ALIGN BL' }),
  Object.freeze({ key: 'BC', labelKey: 'ribbon.table.align.bc', field: 'ALIGN BC' }),
  Object.freeze({ key: 'BR', labelKey: 'ribbon.table.align.br', field: 'ALIGN BR' }),
]);

/** The four quarter-turn text rotations (degrees relative to the table frame). */
const ROTATION_CHOICES: readonly FormatChoice[] = Object.freeze([
  Object.freeze({ key: '0', labelKey: 'ribbon.table.rotation.0', field: 'ROTATION 0' }),
  Object.freeze({ key: '90', labelKey: 'ribbon.table.rotation.90', field: 'ROTATION 90' }),
  Object.freeze({ key: '180', labelKey: 'ribbon.table.rotation.180', field: 'ROTATION 180' }),
  Object.freeze({ key: '270', labelKey: 'ribbon.table.rotation.270', field: 'ROTATION 270' }),
]);

/** The seven named ACI colours a cell's text, fill or border can carry. */
const COLOR_CHOICES: readonly (readonly [string, string])[] = Object.freeze([
  Object.freeze(['1', 'ribbon.table.aci.red'] as const),
  Object.freeze(['2', 'ribbon.table.aci.yellow'] as const),
  Object.freeze(['3', 'ribbon.table.aci.green'] as const),
  Object.freeze(['4', 'ribbon.table.aci.cyan'] as const),
  Object.freeze(['5', 'ribbon.table.aci.blue'] as const),
  Object.freeze(['6', 'ribbon.table.aci.magenta'] as const),
  Object.freeze(['7', 'ribbon.table.aci.white'] as const),
]);

/** The canonical border lineweights this build can store exactly (mm). */
const LINEWEIGHT_CHOICES: readonly (readonly [string, string])[] = Object.freeze([
  Object.freeze(['0.13', 'ribbon.table.lineweight.mm_013'] as const),
  Object.freeze(['0.25', 'ribbon.table.lineweight.mm_025'] as const),
  Object.freeze(['0.35', 'ribbon.table.lineweight.mm_035'] as const),
  Object.freeze(['0.50', 'ribbon.table.lineweight.mm_050'] as const),
  Object.freeze(['0.70', 'ribbon.table.lineweight.mm_070'] as const),
]);

/** The four per-cell border states `TABLEDIT FORMAT … BORDER` accepts. */
const BORDER_CHOICES: readonly FormatChoice[] = Object.freeze([
  Object.freeze({ key: 'ON', labelKey: 'ribbon.table.border.on', field: 'BORDER ON' }),
  Object.freeze({ key: 'OFF', labelKey: 'ribbon.table.border.off', field: 'BORDER OFF' }),
  Object.freeze({ key: 'SINGLE', labelKey: 'ribbon.table.border.single', field: 'BORDER SINGLE' }),
  Object.freeze({ key: 'DOUBLE', labelKey: 'ribbon.table.border.double', field: 'BORDER DOUBLE' }),
]);

/** The six cell lock/unlock lines on the picked cell. */
function lockChoices(address: TableCellAddress): readonly FormatChoice[] {
  const scopes: readonly (readonly [string, string, string])[] = Object.freeze([
    Object.freeze(['LOCK', 'CONTENT', 'ribbon.table.lock.content'] as const),
    Object.freeze(['LOCK', 'FORMAT', 'ribbon.table.lock.format'] as const),
    Object.freeze(['LOCK', 'ALL', 'ribbon.table.lock.all'] as const),
    Object.freeze(['UNLOCK', 'CONTENT', 'ribbon.table.unlock.content'] as const),
    Object.freeze(['UNLOCK', 'FORMAT', 'ribbon.table.unlock.format'] as const),
    Object.freeze(['UNLOCK', 'ALL', 'ribbon.table.unlock.all'] as const),
  ]);
  return Object.freeze(scopes.map(([verb, scope, labelKey]) => Object.freeze({
    key: `${verb} ${scope}`,
    labelKey,
    field: `TABLEDIT ${verb} ${address.row} ${address.col} ${scope}`,
  })));
}

/** One `TABLEDIT FORMAT` choice, with `BYLAYER`/`NONE` prepended when named. */
function colorChoices(fieldName: string, clearWord: string, clearLabelKey: string): readonly FormatChoice[] {
  return Object.freeze([
    Object.freeze({ key: clearWord, labelKey: clearLabelKey, field: `${fieldName} ${clearWord}` }),
    ...COLOR_CHOICES.map(([index, labelKey]) =>
      Object.freeze({ key: index, labelKey, field: `${fieldName} ${index}` })),
  ]);
}

/**
 * One cell-format row: a real command for every value alternative.
 *
 * The parent button runs the first alternative; the caret lists the whole set.
 * A row with no surviving alternative stays a pending item.
 */
function formatRow(
  id: string,
  labelKey: string,
  icon: string,
  address: TableCellAddress,
  choices: readonly FormatChoice[],
  pendingKey = UNAVAILABLE,
): RibbonItem {
  const [first] = choices;
  if (!first) return pendingItem(id, labelKey, icon, pendingKey);
  const variants = choices.map(choice => Object.freeze({
    id: `${id} ${choice.key}`,
    labelKey: choice.labelKey,
    icon,
    command: formatLine(address, choice.field),
  }));
  return Object.freeze({
    id,
    labelKey,
    icon,
    command: formatLine(address, first.field),
    variants: Object.freeze(variants),
  });
}

// ---------------------------------------------------------------------------
// The seven panels, built for the no-cell or the cell-aware variant.
// ---------------------------------------------------------------------------

/** Rows: real `TABLEDIT` commands anchored on the current cell, else pending. */
function rowsPanel(address: TableCellAddress | null): RibbonPanel {
  return panel('contextual_table_rows', 'ribbon.panel.table_rows', [
    address === null
      ? pendingItem('TABLEROWINSERTABOVE', 'ribbon.table.insert_above', 'plus')
      : commandItem('TABLEROWINSERTABOVE', 'ribbon.table.insert_above', 'plus', 'TABLEDIT INSERTROW ABOVE'),
    address === null
      ? pendingItem('TABLEROWINSERTBELOW', 'ribbon.table.insert_below', 'plus')
      : commandItem('TABLEROWINSERTBELOW', 'ribbon.table.insert_below', 'plus', 'TABLEDIT INSERTROW BELOW'),
    address === null
      ? pendingItem('TABLEROWDELETE', 'ribbon.table.delete_row', 'trash')
      : commandItem('TABLEROWDELETE', 'ribbon.table.delete_row', 'trash', 'TABLEDIT DELETEROW'),
  ]);
}

/** Columns: real `TABLEDIT` commands anchored on the current cell, else pending. */
function columnsPanel(address: TableCellAddress | null): RibbonPanel {
  return panel('contextual_table_columns', 'ribbon.panel.table_columns', [
    address === null
      ? pendingItem('TABLECOLUMNINSERTLEFT', 'ribbon.table.insert_left', 'plus')
      : commandItem('TABLECOLUMNINSERTLEFT', 'ribbon.table.insert_left', 'plus', 'TABLEDIT INSERTCOL LEFT'),
    address === null
      ? pendingItem('TABLECOLUMNINSERTRIGHT', 'ribbon.table.insert_right', 'plus')
      : commandItem('TABLECOLUMNINSERTRIGHT', 'ribbon.table.insert_right', 'plus', 'TABLEDIT INSERTCOL RIGHT'),
    address === null
      ? pendingItem('TABLECOLUMNDELETE', 'ribbon.table.delete_column', 'trash')
      : commandItem('TABLECOLUMNDELETE', 'ribbon.table.delete_column', 'trash', 'TABLEDIT DELETECOL'),
  ]);
}

/**
 * Merge: the three merge shapes (each a real `TABLEDIT MERGE` span on the picked
 * cell, minus any span the reported grid cannot hold) and `UNMERGE`.
 */
function mergePanel(address: TableCellAddress | null): RibbonPanel {
  if (address === null) {
    return panel('contextual_table_merge', 'ribbon.panel.table_merge', [
      pendingItem('TABLEDITMERGE', 'ribbon.table.merge_cells', 'table'),
      pendingItem('TABLEDITUNMERGE', 'ribbon.table.unmerge_cells', 'table'),
    ]);
  }
  const spans: readonly (readonly [string, number, number])[] = [
    Object.freeze(['ribbon.table.merge_down', 2, 1] as const),
    Object.freeze(['ribbon.table.merge_right', 1, 2] as const),
    Object.freeze(['ribbon.table.merge_block', 2, 2] as const),
  ];
  const choices = spans
    .filter(([, height, width]) => spanFits(address, height, width))
    .map(([labelKey, height, width], index) => Object.freeze({
      id: `TABLEDITMERGE ${height}x${width}`,
      labelKey,
      icon: 'table',
      command: `TABLEDIT MERGE ${address.row} ${address.col} ${height} ${width}`,
      ...(index === 0 ? { large: true } : {}),
    }));
  const [first] = choices;
  const merge = first === undefined
    ? pendingItem('TABLEDITMERGE', 'ribbon.table.merge_cells', 'table')
    : Object.freeze({
      id: 'TABLEDITMERGE',
      labelKey: 'ribbon.table.merge_cells',
      icon: 'table',
      command: first.command,
      variants: Object.freeze(choices),
    });
  const unmerge = commandItem('TABLEDITUNMERGE', 'ribbon.table.unmerge_cells', 'table',
    `TABLEDIT UNMERGE ${address.row} ${address.col}`);
  return panel('contextual_table_merge', 'ribbon.panel.table_merge', [merge, unmerge]);
}

/** One neighbour-copy alternative (`MATCHCELL <src> <dst>`). */
function matchCellChoices(address: TableCellAddress): readonly RibbonCommandItem[] {
  const neighbours: readonly (readonly [string, number, number])[] = [
    Object.freeze(['ribbon.table.match_right', address.row, address.col + 1] as const),
    Object.freeze(['ribbon.table.match_down', address.row + 1, address.col] as const),
  ];
  return Object.freeze(neighbours
    .filter(([, row, col]) => {
      if (address.cols !== null && col > address.cols) return false;
      if (address.rows !== null && row > address.rows) return false;
      return true;
    })
    .map(([labelKey, row, col], index) => Object.freeze({
      id: `MATCHCELL ${labelKey}`,
      labelKey,
      icon: 'matchprop',
      command: `MATCHCELL ${address.row} ${address.col} ${row} ${col}`,
      ...(index === 0 ? { large: true } : {}),
    })));
}

/** Cell Styles: documented rows first, then the additional table-style controls. */
function cellStylesPanel(address: TableCellAddress | null): RibbonPanel {
  const matchCell: RibbonItem = address === null
    ? pendingItem('MATCHCELL', 'ribbon.table.match_cell', 'matchprop')
    : (() => {
      const choices = matchCellChoices(address);
      const [first] = choices;
      return first === undefined
        ? pendingItem('MATCHCELL', 'ribbon.table.match_cell', 'matchprop')
        : Object.freeze({
          id: 'MATCHCELL',
          labelKey: 'ribbon.table.match_cell',
          icon: 'matchprop',
          command: first.command,
          variants: choices,
        });
    })();
  const alignment: RibbonItem = address === null
    ? pendingItem('TABLEDITFORMATALIGN', 'ribbon.table.alignment', 'align')
    : formatRow('TABLEDITFORMATALIGN', 'ribbon.table.alignment', 'align', address, ALIGN_CHOICES);
  const background: RibbonItem = address === null
    ? pendingItem('TABLEDITFORMATFILL', 'ribbon.table.cell_background_color', 'palette')
    : formatRow('TABLEDITFORMATFILL', 'ribbon.table.cell_background_color', 'palette', address,
      colorChoices('FILL', 'NONE', 'ribbon.table.no_fill'));
  const borders: RibbonItem = address === null
    ? pendingItem('TABLEDITBORDER', 'ribbon.table.cell_borders', 'rectang')
    : formatRow('TABLEDITBORDER', 'ribbon.table.cell_borders', 'rectang', address, BORDER_CHOICES);
  return panel(
    'contextual_table_cell_styles',
    'ribbon.panel.table_cell_styles',
    [
      matchCell,
      alignment,
      pendingItem('TABLECELLSTYLES', 'ribbon.table.table_cell_styles', 'table'),
      background,
      borders,
    ],
    [
      additional('contextual_table_cell_styles_extra', [
        commandItem('TABLESTYLE', 'draw.kind.tablestyle', 'properties', 'TABLESTYLE',
          'ribbon.table.tablestyle.hint', true),
        pendingItem('TABLEDITSTYLE', 'ribbon.table.cell_style', 'table'),
        pendingItem('TABLEDITMARGIN', 'ribbon.table.cell_margin', 'offset'),
      ]),
    ],
  );
}

/** The `TABLEDIT LOCK|UNLOCK` split button for the picked cell. */
function lockRow(address: TableCellAddress): RibbonItem {
  const choices = lockChoices(address);
  const [first] = choices;
  if (!first) return pendingItem('TABLEDITLOCK', 'ribbon.table.cell_locking', 'lock');
  return Object.freeze({
    id: 'TABLEDITLOCK',
    labelKey: 'ribbon.table.cell_locking',
    icon: 'lock',
    command: first.field,
    variants: Object.freeze(choices.map(choice => Object.freeze({
      id: `TABLEDITLOCK ${choice.key}`,
      labelKey: choice.labelKey,
      icon: 'lock',
      command: choice.field,
    }))),
  });
}

/** The lineweight alternatives: `BYLAYER` first, then the canonical weights. */
function lineweightChoices(): readonly FormatChoice[] {
  return Object.freeze([
    Object.freeze({ key: 'BYLAYER', labelKey: 'ribbon.table.by_layer', field: 'LINEWEIGHT BYLAYER' }),
    ...LINEWEIGHT_CHOICES.map(([millimetres, labelKey]) =>
      Object.freeze({ key: millimetres, labelKey, field: `LINEWEIGHT ${millimetres}` })),
  ]);
}

/** Cell Format: documented rows first, then the additional per-cell controls. */
function cellFormatPanel(address: TableCellAddress | null): RibbonPanel {
  const locking: RibbonItem = address === null
    ? pendingItem('TABLEDITLOCK', 'ribbon.table.cell_locking', 'lock')
    : lockRow(address);
  const dataFormat: RibbonItem = address === null
    ? pendingItem('TABLEDITFORMATDATA', 'ribbon.table.data_format', 'properties')
    : address.formatReported
      ? actionItem('TABLEDITFORMATDATA', 'ribbon.table.data_format', 'properties',
        SHELL_ACTIONS.tableCellFormat, 'ribbon.table.data_format.hint')
      : pendingItem('TABLEDITFORMATDATA', 'ribbon.table.data_format', 'properties',
        TABLE_CELL_DATA_FORMAT_UNREPORTED_KEY);
  const rotation: RibbonItem = address === null
    ? pendingItem('TABLEDITFORMATROTATION', 'ribbon.table.text_rotation', 'angle')
    : formatRow('TABLEDITFORMATROTATION', 'ribbon.table.text_rotation', 'angle', address, ROTATION_CHOICES);
  const color: RibbonItem = address === null
    ? pendingItem('TABLEDITFORMATCOLOR', 'ribbon.table.text_color', 'palette')
    : formatRow('TABLEDITFORMATCOLOR', 'ribbon.table.text_color', 'palette', address,
      colorChoices('COLOR', 'BYLAYER', 'ribbon.table.by_layer'));
  const borderColor: RibbonItem = address === null
    ? pendingItem('TABLEDITFORMATBORDERCOLOR', 'ribbon.table.border_color', 'palette')
    : formatRow('TABLEDITFORMATBORDERCOLOR', 'ribbon.table.border_color', 'palette', address,
      colorChoices('BORDERCOLOR', 'BYLAYER', 'ribbon.table.by_layer'));
  const lineweight: RibbonItem = address === null
    ? pendingItem('TABLEDITFORMATLINEWEIGHT', 'ribbon.table.lineweight', 'line')
    : formatRow('TABLEDITFORMATLINEWEIGHT', 'ribbon.table.lineweight', 'line', address, lineweightChoices());
  return panel(
    'contextual_table_cell_format',
    'ribbon.panel.table_cell_format',
    [
      locking,
      dataFormat,
      pendingItem('TABLECELLPREVIEW', 'ribbon.table.preview', 'table'),
      pendingItem('TABLECELLFORMAT', 'ribbon.table.format', 'table'),
      pendingItem('TABLECELLPRECISION', 'ribbon.table.precision', 'table'),
      pendingItem('TABLECELLLISTSEPARATOR', 'ribbon.table.list_separator', 'table'),
      pendingItem('TABLECELLSYMBOL', 'ribbon.table.symbol', 'text'),
      pendingItem('TABLECELLAPPENDSYMBOL', 'ribbon.table.append_symbol', 'text'),
      pendingItem('TABLECELLNEGATIVENUMBERS', 'ribbon.table.negative_numbers', 'table'),
      pendingItem('TABLECELLXYZ', 'ribbon.table.xyz', 'table'),
      pendingItem('TABLECELLADDITIONALFORMAT', 'ribbon.table.additional_format', 'table'),
      pendingItem('TABLECELLEXAMPLES', 'ribbon.table.examples', 'table'),
    ],
    [
      additional('contextual_table_cell_format_extra', [
        commandItem('TABLEDIT', 'draw.kind.tabledit', 'properties', 'TABLEDIT',
          'ribbon.table.tabledit.hint', true),
        rotation,
        pendingItem('TABLEDITFORMATTEXTSTYLE', 'ribbon.table.text_style', 'font'),
        pendingItem('TABLEDITFORMATHEIGHT', 'ribbon.table.text_height', 'text'),
        color,
        borderColor,
        lineweight,
        actionItem('PROPERTIES', 'properties.panel', 'properties', SHELL_ACTIONS.properties),
      ]),
    ],
  );
}

/** Insert: the four documented rows, all disabled (no model behind them). */
const INSERT_PANEL = panel('contextual_table_insert', 'ribbon.panel.table_insert', [
  pendingItem('TINSERT', 'ribbon.table.block', 'table'),
  pendingItem('FIELD', 'ribbon.table.field', 'properties'),
  pendingItem('TABLECELLFORMULA', 'ribbon.table.formula', 'table'),
  pendingItem('TABLECELLMANAGECONTENTS', 'ribbon.table.manage_cell_contents', 'table'),
]);

/** Data: documented Link Cell / Download from Source, then the CSV export group. */
const DATA_PANEL = panel('contextual_table_data', 'ribbon.panel.data', [
  pendingItem('TABLEDATALINK', 'ribbon.table.link_data', 'reference'),
  pendingItem('TABLEDATADOWNLOAD', 'ribbon.table.download_data', 'open'),
], [
  additional('contextual_table_data_extra', [
    commandItem('TABLEEXPORT', 'draw.kind.tableexport', 'save', 'TABLEEXPORT',
      'ribbon.table.export.hint', true),
    pendingItem('TABLEDATAEXTRACTION', 'ribbon.table.data_extraction', 'report',
      'ribbon.table.pending.data_extraction'),
  ]),
]);

/** Build the seven-panel tab for one address (or for no cell). */
function tableTab(address: TableCellAddress | null): RibbonTab {
  return Object.freeze({
    id: CONTEXTUAL_TABLE_TAB_ID,
    labelKey: 'ribbon.contextual.table',
    contextual: true,
    panels: Object.freeze([
      rowsPanel(address),
      columnsPanel(address),
      mergePanel(address),
      cellStylesPanel(address),
      cellFormatPanel(address),
      INSERT_PANEL,
      DATA_PANEL,
    ]),
  });
}

/** The frozen contextual Table tab: seven panels, documented order, no cell. */
export const CONTEXTUAL_TABLE_TAB: RibbonTab = tableTab(null);

/** The table family named by the host selection's type row, or null. */
export function tableSelectionType(selection: CadSelection | null | undefined): string | null {
  if (!selection || selection.empty === true || !(selection.count > 0)) return null;
  const row = selection.rows.find(candidate => candidate.key === 'type');
  if (!row || row.mixed === true || typeof row.value !== 'string') return null;
  const value = row.value.trim().toLowerCase();
  if (!value) return null;
  return TABLE_SELECTION_TYPES.find(type => type.toLowerCase() === value) ?? null;
}

/**
 * The contextual tab for `selection`, or `null` when it is not table-only.
 *
 * `cell` is `cad_status.tableCell`: when the host reports a cell, the returned
 * tab carries the real cell-addressed commands; without it the pre-existing
 * pending-only [`CONTEXTUAL_TABLE_TAB`] is returned **by identity**.
 */
export function contextualTableTab(
  selection: CadSelection | null | undefined,
  cell: CadTableCellStatus | null = null,
): RibbonTab | null {
  if (tableSelectionType(selection) === null) return null;
  const address = cellAddress(cell);
  return address === null ? CONTEXTUAL_TABLE_TAB : tableTab(address);
}
