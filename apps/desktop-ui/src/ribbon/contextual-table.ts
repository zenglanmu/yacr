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
//   Rows          insert above / insert below / delete        (all pending)
//   Columns       insert left / insert right / delete         (all pending)
//   Merge         merge cells / unmerge cells                 (both pending)
//   Cell Styles   table style (live), match cell, cell style,
//                 cell borders, cell margin                   (four pending)
//   Cell Format   cell text (live), data format, alignment,
//                 text rotation, text style, text height, text
//                 colour, cell fill, border colour,
//                 lineweight, properties palette (live)       (nine pending)
//   Insert        block, field, symbol                        (all pending)
//   Data          export table (live), link data,
//                 download data, data extraction             (three pending)
//
// Why so few live controls: the host models the table grid as **one entity** and
// addresses a cell by a 1-based `(row, column)` pair typed on the command line
// (`TABLEDIT <row> <col> …`, `MATCHCELL <src> <dst> …`). This build has no
// cell-selection model, so the ribbon cannot name the cell an edit applies to;
// passing an invented address would write the wrong cell. Every such control is
// therefore a **pending item**: labelled, disabled, and its sentence names the
// real typed command line instead of pretending the button ran something.
//
// The four live items are the ones that take no cell address:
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
// The edit commands `TABLEDIT MERGE|UNMERGE|FORMAT|STYLE`, `MATCHCELL`,
// `TINSERT`/`FIELD` (named refusals: no block-in-cell and no field model) and the
// row/column/data-link operations this build does not model at all are named in
// the pending sentences of the rows that would run them. Nothing here is a local
// mirror of host state and no item invents a command id.
import type { CadSelection } from '../cad/cad-status-types.ts';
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
function actionItem(id: string, labelKey: string, icon: string, action: string): RibbonItem {
  return Object.freeze({ id, labelKey, icon, action });
}

/** One panel of the tab. */
function panel(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}

/**
 * Rows: the reference insert/delete rows have no host command at all — the grid
 * is fixed when the table is created, and the merge span is the one structural
 * edit the model has. They stay labelled and disabled rather than inventing a
 * row operation the document cannot store.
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
 * `TABLEDIT UNMERGE <row> <col>`), which the ribbon cannot know.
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

/** The table family named by the host selection's type row, or null. */
export function tableSelectionType(selection: CadSelection | null | undefined): string | null {
  if (!selection || selection.empty === true || !(selection.count > 0)) return null;
  const row = selection.rows.find(candidate => candidate.key === 'type');
  if (!row || row.mixed === true || typeof row.value !== 'string') return null;
  const value = row.value.trim().toLowerCase();
  if (!value) return null;
  return TABLE_SELECTION_TYPES.find(type => type.toLowerCase() === value) ?? null;
}

/** The frozen contextual Table tab: seven panels, reference order. */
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

/** The contextual tab for `selection`, or `null` when it is not table-only. */
export function contextualTableTab(selection: CadSelection | null | undefined): RibbonTab | null {
  return tableSelectionType(selection) === null ? null : CONTEXTUAL_TABLE_TAB;
}
