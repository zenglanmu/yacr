// The drafting profile's selection-time contextual ribbon tab for tables, shown
// while one table cell object is selected (the reference "Table" tab).
//
// Like the other contextual tabs this is presentation only: every live item is
// a real command or shell action admitted through the shared funnel, and the tab
// is a frozen tail tab outside the permanent `RIBBON_TABS` order. Detection is
// host-truth only: a non-empty, single-unmixed `type` row naming `AcDbTable`;
// anything else opens nothing.
//
// The tab keeps the reference tab's **seven** panels in their reference order:
//
//   Rows          insert above / insert below / delete        (pending without a cell, real with one)
//   Columns       insert left / insert right / delete         (pending without a cell, real with one)
//   Merge         merge cells / unmerge cells                 (pending or real)
//   Cell Styles   table style (live), match cell, cell style,
//                 cell borders, cell margin                   (see below)
//   Cell Format   cell text (live), data format, alignment,
//                 text rotation, text style, text height, text
//                 colour, cell fill, border colour,
//                 lineweight, properties palette (live)       (see below)
//   Insert        block, field, symbol                        (all pending)
//   Data          export table (live), link data,
//                 download data, data extraction             (three pending)
//
// # Two variants of one tab
//
// The host models the table grid as **one entity** and addresses a cell by a
// 1-based `(row, column)` pair typed on the command line (`TABLEDIT <row> <col>
// …`, `MATCHCELL <src> <dst> …`). `cad_status.tableCell` carries the cell the
// user is actually pointing at (the host resolves the click against the table's
// own frame and grid, and omits the block when nothing is picked), so:
//
// * **no cell reported** — [`CONTEXTUAL_TABLE_TAB`] is the pre-existing tab:
//   every cell-addressed row is a labelled, disabled **pending item** whose
//   sentence names the real typed command line and says why the chrome cannot
//   address the cell. Never a fake button, never an invented address.
// * **a cell reported** — the same seven panels, but the rows whose *whole*
//   command is determined by that address become real commands carrying it
//   (`TABLEDIT MERGE`, `TABLEDIT UNMERGE`, `TABLEDIT FORMAT …`, `MATCHCELL …`,
//   and the six current-cell row/column edits `TABLEDIT INSERTROW ABOVE|BELOW`,
//   `DELETEROW`, `INSERTCOL LEFT|RIGHT`, `DELETECOL` — the host anchors those
//   on the same `tableCell`, so their command lines need no typed address).
//   The Data Format row is a shell action that opens the Table Cell Format
//   dialog seeded from the host's real `tableCell.format` (and stays pending
//   when an older host omits that block). A row whose command still needs a
//   value the chrome cannot know (a cell style name, a row-level text
//   style/height, a margin, a block, a field, a symbol, a CSV path typed by
//   hand) stays pending.
//
// The cell-addressed rows that take a **value** offer their real alternatives as
// split-button `variants` (the same mechanism `CIRCLE`/`PEDIT` use), and each
// variant is a complete command line: picking "Top left" runs `TABLEDIT FORMAT
// <row> <col> ALIGN TL` on the picked cell. Nothing is guessed: a variant whose
// address would fall outside the reported grid (a merge span, a `MATCHCELL`
// neighbour) is dropped, and when no alternative survives the row keeps its
// pending sentence.
//
// The four always-live items are the ones that take no cell address:
//
//   * `TABLEDIT` — the cell-text write. Pressing it bare reaches the host, which
//     answers `tabledit.payload` and names the payload it needs (row, col, text),
//     so the cell address and text are typed on the command line; the same
//     pattern `JUSTIFYTEXT` and `HATCHEDIT` use.
//   * `TABLESTYLE` — opens the table-style dialog for the selected table (the
//     real write is `TABLESTYLE <name> [<field> <value> …]`).
//   * `TABLEEXPORT` — the read-only CSV export; the destination path is typed
//     (`TABLEEXPORT <path.csv>`) and the host writes it through its file channel.
//     Pressed bare it reaches the host too, which answers `tableexport.needs_path`
//     (nothing written) and names the one accepted form instead of the chrome
//     guessing a file name.
//   * the properties palette, a chrome-local shell action.
//
// Row/column insertion and deletion are real host writes anchored on the
// reported cell: the six rows stay pending only in the no-cell tab (where there
// is no address to anchor them). The Data Format row opens the Table Cell
// Format dialog (its write is the existing `TABLEDIT FORMAT … DATATYPE … UNIT …
// FMT …` line); named cell styles, data links and extraction still have no
// model in this build at all: those rows name the real typed command line (or
// the absence of one) instead of pretending. Nothing here is a local mirror of
// host state and no item invents a command id.
import type { CadSelection } from '../cad/cad-status-types.ts';
import type { CadTableCellStatus } from '../cad/cad-status-drawing.ts';
import type { RibbonCommandItem, RibbonItem, RibbonPanel, RibbonTab } from './ribbon-model.ts';
import { SHELL_ACTIONS } from './actions.ts';

/** Stable id of the table contextual tab; never part of `RIBBON_TABS`. */
export const CONTEXTUAL_TABLE_TAB_ID = 'contextual-table';

/** Host type names that open the table contextual tab. */
export const TABLE_SELECTION_TYPES = Object.freeze(['AcDbTable']);

/**
 * The seven panels in reference order (id, left to right).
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

/**
 * The catalog sentences that word one pending family (see the rows below).
 *
 * Each sentence names the real typed command line the row would run and, where
 * the build has no model at all, says so instead of implying a hidden command.
 */
export const TABLE_CELL_PENDING_KEYS = Object.freeze({
  rows: 'ribbon.table.pending.rows',
  columns: 'ribbon.table.pending.columns',
  mergeCells: 'ribbon.table.pending.merge_cells',
  unmergeCells: 'ribbon.table.pending.unmerge_cells',
  matchCell: 'ribbon.table.pending.match_cell',
  cellStyle: 'ribbon.table.pending.cell_style',
  borders: 'ribbon.table.pending.borders',
  margin: 'ribbon.table.pending.margin',
  dataFormat: 'ribbon.table.pending.data_format',
  cellLocking: 'ribbon.table.pending.cell_locking',
  alignment: 'ribbon.table.pending.alignment',
  rotation: 'ribbon.table.pending.rotation',
  textStyle: 'ribbon.table.pending.text_style',
  textHeight: 'ribbon.table.pending.text_height',
  textColor: 'ribbon.table.pending.text_color',
  cellFill: 'ribbon.table.pending.cell_fill',
  borderColor: 'ribbon.table.pending.border_color',
  lineweight: 'ribbon.table.pending.lineweight',
  symbol: 'ribbon.table.pending.symbol',
  block: 'ribbon.table.pending.block',
  field: 'ribbon.table.pending.field',
  linkData: 'ribbon.table.pending.link_data',
  downloadData: 'ribbon.table.pending.download_data',
  dataExtraction: 'ribbon.table.pending.data_extraction',
});

/**
 * The old-host cell sentence: `tableCell` is reported but its `format` triple
 * is not, so the format dialog has no real values to seed from and stays
 * disabled while the typed command line remains the write path.
 */
export const TABLE_CELL_DATA_FORMAT_UNREPORTED_KEY = 'ribbon.table.pending.data_format_unreported';

/** One labelled placeholder: no dispatch token, one stable sentence. */
function pendingItem(id: string, labelKey: string, icon: string, pendingKey: string): RibbonItem {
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

/** One panel of the tab. */
function panel(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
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
 * than clamped: the strict status parse already refuses such a payload, and this
 * second check keeps the module honest when a caller hands it a hand-built value.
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
 * The parent button runs the first alternative (the same shape `CIRCLE` uses:
 * the caret lists the whole set, the first row repeating what the button does).
 * A row with no surviving alternative stays a pending item carrying its sentence.
 */
function formatRow(
  id: string,
  labelKey: string,
  icon: string,
  address: TableCellAddress,
  choices: readonly FormatChoice[],
  pendingKey: string,
): RibbonItem {
  const [first, ...rest] = choices;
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
// The no-cell tab (the pre-existing frozen tab).
// ---------------------------------------------------------------------------

/**
 * Rows without a reported cell: the six row/column edits are anchored on the
 * current `tableCell`, which this variant does not have, so the rows stay
 * labelled and disabled and name the real typed commands.
 */
const ROWS_PANEL: RibbonPanel = panel('contextual_table_rows', 'ribbon.panel.table_rows', [
  pendingItem('TABLEROWINSERTABOVE', 'ribbon.table.insert_above', 'plus', TABLE_CELL_PENDING_KEYS.rows),
  pendingItem('TABLEROWINSERTBELOW', 'ribbon.table.insert_below', 'plus', TABLE_CELL_PENDING_KEYS.rows),
  pendingItem('TABLEROWDELETE', 'ribbon.table.delete_row', 'trash', TABLE_CELL_PENDING_KEYS.rows),
]);

/** Columns: same story as Rows (see [`ROWS_PANEL`]). */
const COLUMNS_PANEL: RibbonPanel = panel('contextual_table_columns', 'ribbon.panel.table_columns', [
  pendingItem('TABLECOLUMNINSERTLEFT', 'ribbon.table.insert_left', 'plus', TABLE_CELL_PENDING_KEYS.columns),
  pendingItem('TABLECOLUMNINSERTRIGHT', 'ribbon.table.insert_right', 'plus', TABLE_CELL_PENDING_KEYS.columns),
  pendingItem('TABLECOLUMNDELETE', 'ribbon.table.delete_column', 'trash', TABLE_CELL_PENDING_KEYS.columns),
]);

/**
 * Merge: both rows are real host writes, but each one is anchored on a typed cell
 * address (`TABLEDIT MERGE <row> <col> <height> <width>` /
 * `TABLEDIT UNMERGE <row> <col>`), which the ribbon cannot know without a cell.
 */
const MERGE_PANEL: RibbonPanel = panel('contextual_table_merge', 'ribbon.panel.table_merge', [
  pendingItem('TABLEDITMERGE', 'ribbon.table.merge_cells', 'table', TABLE_CELL_PENDING_KEYS.mergeCells),
  pendingItem('TABLEDITUNMERGE', 'ribbon.table.unmerge_cells', 'table', TABLE_CELL_PENDING_KEYS.unmergeCells),
]);

/**
 * Cell Styles: the table-style dialog is the one live control (it addresses the
 * whole selected table). The per-cell rows need a cell address and stay pending.
 */
const CELL_STYLES_PANEL: RibbonPanel = panel(
  'contextual_table_cell_styles',
  'ribbon.panel.table_cell_styles',
  [
    commandItem('TABLESTYLE', 'draw.kind.tablestyle', 'properties', 'TABLESTYLE',
      'draw.kind.tablestyle.hint', true),
    pendingItem('TABLEDITSTYLE', 'ribbon.table.cell_style', 'table',
      TABLE_CELL_PENDING_KEYS.cellStyle),
    pendingItem('MATCHCELL', 'draw.kind.matchcell', 'matchprop', TABLE_CELL_PENDING_KEYS.matchCell),
    pendingItem('TABLEDITBORDER', 'ribbon.table.cell_borders', 'rectang',
      TABLE_CELL_PENDING_KEYS.borders),
    pendingItem('TABLEDITMARGIN', 'ribbon.table.cell_margin', 'offset',
      TABLE_CELL_PENDING_KEYS.margin),
    pendingItem('TABLEDITLOCK', 'ribbon.table.cell_locking', 'lock',
      TABLE_CELL_PENDING_KEYS.cellLocking),
  ],
);

/**
 * Cell Format: the cell-text write is live (the address is typed after the
 * button), and so is the properties palette. The nine per-cell appearance fields
 * are `TABLEDIT FORMAT <row> <col> …` fields — every one of them needs the
 * address, and text style/height are row-scoped (`TABLESTYLE … ROW …`) rather
 * than per-cell, which the sentences state.
 */
const CELL_FORMAT_PANEL: RibbonPanel = panel(
  'contextual_table_cell_format',
  'ribbon.panel.table_cell_format',
  [
    commandItem('TABLEDIT', 'draw.kind.tabledit', 'properties', 'TABLEDIT',
      'draw.kind.tabledit.hint', true),
    pendingItem('TABLEDITFORMATDATA', 'ribbon.table.data_format', 'properties',
      TABLE_CELL_PENDING_KEYS.dataFormat),
    pendingItem('TABLEDITFORMATALIGN', 'ribbon.table.alignment', 'align',
      TABLE_CELL_PENDING_KEYS.alignment),
    pendingItem('TABLEDITFORMATROTATION', 'ribbon.table.text_rotation', 'angle',
      TABLE_CELL_PENDING_KEYS.rotation),
    pendingItem('TABLEDITFORMATTEXTSTYLE', 'ribbon.table.text_style', 'font',
      TABLE_CELL_PENDING_KEYS.textStyle),
    pendingItem('TABLEDITFORMATHEIGHT', 'ribbon.table.text_height', 'text',
      TABLE_CELL_PENDING_KEYS.textHeight),
    pendingItem('TABLEDITFORMATCOLOR', 'ribbon.table.text_color', 'palette',
      TABLE_CELL_PENDING_KEYS.textColor),
    pendingItem('TABLEDITFORMATFILL', 'ribbon.table.cell_fill', 'palette',
      TABLE_CELL_PENDING_KEYS.cellFill),
    pendingItem('TABLEDITFORMATBORDERCOLOR', 'ribbon.table.border_color', 'palette',
      TABLE_CELL_PENDING_KEYS.borderColor),
    pendingItem('TABLEDITFORMATLINEWEIGHT', 'ribbon.table.lineweight', 'line',
      TABLE_CELL_PENDING_KEYS.lineweight),
    actionItem('PROPERTIES', 'properties.panel', 'properties', SHELL_ACTIONS.properties),
  ],
);

/**
 * Insert: cell content is text only. Block-in-cell (`TINSERT`) and fields
 * (`FIELD`) are named host refusals, and there is no symbol/character palette —
 * the characters are typed into the cell with `TABLEDIT <row> <col> <text>`.
 * Their sentences are this tab's own, so each one names the selector it refuses
 * rather than leaning on the short catalog refusal.
 */
const INSERT_PANEL: RibbonPanel = panel('contextual_table_insert', 'ribbon.panel.table_insert', [
  pendingItem('TINSERT', 'draw.kind.tinsert', 'table', TABLE_CELL_PENDING_KEYS.block),
  pendingItem('FIELD', 'draw.kind.field', 'properties', TABLE_CELL_PENDING_KEYS.field),
  pendingItem('TABLECELLSYMBOL', 'ribbon.table.symbol', 'text', TABLE_CELL_PENDING_KEYS.symbol),
]);

/**
 * Data: the CSV export is live and read-only for the drawing. The data-link rows
 * have no model behind them (nothing links a cell to an external table), so they
 * name the one real data channel instead.
 */
const DATA_PANEL: RibbonPanel = panel('contextual_table_data', 'ribbon.panel.data', [
  commandItem('TABLEEXPORT', 'draw.kind.tableexport', 'save', 'TABLEEXPORT',
    'draw.kind.tableexport.hint', true),
  pendingItem('TABLEDATALINK', 'ribbon.table.link_data', 'reference',
    TABLE_CELL_PENDING_KEYS.linkData),
  pendingItem('TABLEDATADOWNLOAD', 'ribbon.table.download_data', 'open',
    TABLE_CELL_PENDING_KEYS.downloadData),
  pendingItem('TABLEDATAEXTRACTION', 'ribbon.table.data_extraction', 'report',
    TABLE_CELL_PENDING_KEYS.dataExtraction),
]);

/** The frozen contextual Table tab: seven panels, reference order, no cell. */
export const CONTEXTUAL_TABLE_TAB: RibbonTab = Object.freeze({
  id: CONTEXTUAL_TABLE_TAB_ID,
  labelKey: 'ribbon.contextual.table',
  contextual: true,
  panels: Object.freeze([
    ROWS_PANEL,
    COLUMNS_PANEL,
    MERGE_PANEL,
    CELL_STYLES_PANEL,
    CELL_FORMAT_PANEL,
    INSERT_PANEL,
    DATA_PANEL,
  ]),
});

// ---------------------------------------------------------------------------
// The cell-aware tab.
// ---------------------------------------------------------------------------

/**
 * Merge: the three reference merge shapes, each a real `TABLEDIT MERGE` span on
 * the picked cell, minus any span the reported grid cannot hold.
 *
 * `UNMERGE` is fully determined by the address, so it is always real here; an
 * unmerged cell is the host's own named refusal (`table.not_merged`), not a
 * disabled button that hides a legal command.
 */
function cellMergePanel(address: TableCellAddress): RibbonPanel {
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
  const [first, ...rest] = choices;
  const merge = first === undefined
    ? pendingItem('TABLEDITMERGE', 'ribbon.table.merge_cells', 'table',
      TABLE_CELL_PENDING_KEYS.mergeCells)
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

/**
 * Rows with a reported cell: all three rows are real `TABLEDIT` commands. The
 * host anchors each one on the current `tableCell`, so the command line carries
 * only the operation and its visual direction; a last-row delete is the host's
 * own named refusal (`table.op_last_row`), not a disabled button.
 */
function cellRowsPanel(): RibbonPanel {
  return panel('contextual_table_rows', 'ribbon.panel.table_rows', [
    commandItem('TABLEROWINSERTABOVE', 'ribbon.table.insert_above', 'plus',
      'TABLEDIT INSERTROW ABOVE'),
    commandItem('TABLEROWINSERTBELOW', 'ribbon.table.insert_below', 'plus',
      'TABLEDIT INSERTROW BELOW'),
    commandItem('TABLEROWDELETE', 'ribbon.table.delete_row', 'trash',
      'TABLEDIT DELETEROW'),
  ]);
}

/**
 * Columns with a reported cell: insert left/right and delete as real
 * `TABLEDIT` commands anchored on the current cell; a last-column delete is the
 * host's own named refusal (`table.op_last_column`).
 */
function cellColumnsPanel(): RibbonPanel {
  return panel('contextual_table_columns', 'ribbon.panel.table_columns', [
    commandItem('TABLECOLUMNINSERTLEFT', 'ribbon.table.insert_left', 'plus',
      'TABLEDIT INSERTCOL LEFT'),
    commandItem('TABLECOLUMNINSERTRIGHT', 'ribbon.table.insert_right', 'plus',
      'TABLEDIT INSERTCOL RIGHT'),
    commandItem('TABLECOLUMNDELETE', 'ribbon.table.delete_column', 'trash',
      'TABLEDIT DELETECOL'),
  ]);
}

/**
 * Cell Styles with a real `MATCHCELL`: the picked cell is the **source** and the
 * neighbour right or below is the destination — the one reference action that
 * needs no second pick in this build. A neighbour outside the reported grid is
 * dropped (never clamped); with no neighbour left the row keeps its sentence.
 */
function cellStylesPanel(address: TableCellAddress): RibbonPanel {
  const neighbours: readonly (readonly [string, number, number])[] = [
    Object.freeze(['ribbon.table.match_right', address.row, address.col + 1] as const),
    Object.freeze(['ribbon.table.match_down', address.row + 1, address.col] as const),
  ];
  const choices = neighbours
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
    }));
  const [first] = choices;
  const matchCell = first === undefined
    ? pendingItem('MATCHCELL', 'draw.kind.matchcell', 'matchprop', TABLE_CELL_PENDING_KEYS.matchCell)
    : Object.freeze({
      id: 'MATCHCELL',
      labelKey: 'draw.kind.matchcell',
      icon: 'matchprop',
      command: first.command,
      variants: Object.freeze(choices),
    });
  return panel('contextual_table_cell_styles', 'ribbon.panel.table_cell_styles', [
    commandItem('TABLESTYLE', 'draw.kind.tablestyle', 'properties', 'TABLESTYLE',
      'draw.kind.tablestyle.hint', true),
    pendingItem('TABLEDITSTYLE', 'ribbon.table.cell_style', 'table',
      TABLE_CELL_PENDING_KEYS.cellStyle),
    matchCell,
    formatRow('TABLEDITBORDER', 'ribbon.table.cell_borders', 'rectang', address,
      BORDER_CHOICES, TABLE_CELL_PENDING_KEYS.borders),
    pendingItem('TABLEDITMARGIN', 'ribbon.table.cell_margin', 'offset',
      TABLE_CELL_PENDING_KEYS.margin),
    lockRow(address),
  ]);
}

/** The `TABLEDIT LOCK|UNLOCK` split button for the picked cell. */
function lockRow(address: TableCellAddress): RibbonItem {
  const choices = lockChoices(address);
  const [first, ...rest] = choices;
  if (!first) return pendingItem('TABLEDITLOCK', 'ribbon.table.cell_locking', 'lock',
    TABLE_CELL_PENDING_KEYS.cellLocking);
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

/**
 * Cell Format with the picked address: every field whose whole command the
 * address determines becomes a real `TABLEDIT FORMAT` row with its value
 * alternatives. The Data Format row opens the Table Cell Format dialog when the
 * host reported the cell's real `format` triple; an old host that omits it
 * keeps the row pending with its sentence. Text style and text height stay
 * pending — the host scopes them to the row (`TABLESTYLE … ROW …`), not to one
 * cell.
 */
function cellFormatPanel(address: TableCellAddress): RibbonPanel {
  return panel('contextual_table_cell_format', 'ribbon.panel.table_cell_format', [
    commandItem('TABLEDIT', 'draw.kind.tabledit', 'properties', 'TABLEDIT',
      'draw.kind.tabledit.hint', true),
    address.formatReported
      ? actionItem('TABLEDITFORMATDATA', 'ribbon.table.data_format', 'properties',
        SHELL_ACTIONS.tableCellFormat, 'table_cell_format.hint')
      : pendingItem('TABLEDITFORMATDATA', 'ribbon.table.data_format', 'properties',
        TABLE_CELL_DATA_FORMAT_UNREPORTED_KEY),
    formatRow('TABLEDITFORMATALIGN', 'ribbon.table.alignment', 'align', address,
      ALIGN_CHOICES, TABLE_CELL_PENDING_KEYS.alignment),
    formatRow('TABLEDITFORMATROTATION', 'ribbon.table.text_rotation', 'angle', address,
      ROTATION_CHOICES, TABLE_CELL_PENDING_KEYS.rotation),
    pendingItem('TABLEDITFORMATTEXTSTYLE', 'ribbon.table.text_style', 'font',
      TABLE_CELL_PENDING_KEYS.textStyle),
    pendingItem('TABLEDITFORMATHEIGHT', 'ribbon.table.text_height', 'text',
      TABLE_CELL_PENDING_KEYS.textHeight),
    formatRow('TABLEDITFORMATCOLOR', 'ribbon.table.text_color', 'palette', address,
      colorChoices('COLOR', 'BYLAYER', 'ribbon.table.by_layer'), TABLE_CELL_PENDING_KEYS.textColor),
    formatRow('TABLEDITFORMATFILL', 'ribbon.table.cell_fill', 'palette', address,
      colorChoices('FILL', 'NONE', 'ribbon.table.no_fill'), TABLE_CELL_PENDING_KEYS.cellFill),
    formatRow('TABLEDITFORMATBORDERCOLOR', 'ribbon.table.border_color', 'palette', address,
      colorChoices('BORDERCOLOR', 'BYLAYER', 'ribbon.table.by_layer'),
      TABLE_CELL_PENDING_KEYS.borderColor),
    formatRow('TABLEDITFORMATLINEWEIGHT', 'ribbon.table.lineweight', 'line', address,
      lineweightChoices(), TABLE_CELL_PENDING_KEYS.lineweight),
    actionItem('PROPERTIES', 'properties.panel', 'properties', SHELL_ACTIONS.properties),
  ]);
}

/** The lineweight alternatives: `BYLAYER` first, then the canonical weights. */
function lineweightChoices(): readonly FormatChoice[] {
  return Object.freeze([
    Object.freeze({ key: 'BYLAYER', labelKey: 'ribbon.table.by_layer', field: 'LINEWEIGHT BYLAYER' }),
    ...LINEWEIGHT_CHOICES.map(([millimetres, labelKey]) =>
      Object.freeze({ key: millimetres, labelKey, field: `LINEWEIGHT ${millimetres}` })),
  ]);
}

/** The frozen seven-panel table tab for one picked cell. */
function tableCellTab(address: TableCellAddress): RibbonTab {
  return Object.freeze({
    id: CONTEXTUAL_TABLE_TAB_ID,
    labelKey: 'ribbon.contextual.table',
    contextual: true,
    panels: Object.freeze([
      cellRowsPanel(),
      cellColumnsPanel(),
      cellMergePanel(address),
      cellStylesPanel(address),
      cellFormatPanel(address),
      INSERT_PANEL,
      DATA_PANEL,
    ]),
  });
}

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
 * pending-only [`CONTEXTUAL_TABLE_TAB`] is returned **by identity** (so the
 * no-cell contract and its frozen object are unchanged).
 */
export function contextualTableTab(
  selection: CadSelection | null | undefined,
  cell: CadTableCellStatus | null = null,
): RibbonTab | null {
  if (tableSelectionType(selection) === null) return null;
  const address = cellAddress(cell);
  return address === null ? CONTEXTUAL_TABLE_TAB : tableCellTab(address);
}
