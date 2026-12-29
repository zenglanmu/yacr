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
import { ALIGN_CHOICES, BORDER_CHOICES, COLOR_CHOICES, CONTEXTUAL_TABLE_PANEL_IDS, CONTEXTUAL_TABLE_TAB_ID, LINEWEIGHT_CHOICES, ROTATION_CHOICES, TABLE_CELL_DATA_FORMAT_UNREPORTED_KEY, TABLE_SELECTION_TYPES, UNAVAILABLE, actionItem, additional, cellAddress, cellStylesPanel, colorChoices, columnsPanel, commandItem, formatLine, formatRow, lineweightChoices, lockChoices, lockRow, matchCellChoices, mergePanel, panel, pendingItem, positiveCount, rowsPanel, spanFits, subgroup } from "./id-selection.ts";
import type { FormatChoice, TableCellAddress } from "./id-selection.ts";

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
export { CONTEXTUAL_TABLE_PANEL_IDS, CONTEXTUAL_TABLE_TAB_ID, TABLE_CELL_DATA_FORMAT_UNREPORTED_KEY, TABLE_SELECTION_TYPES } from "./id-selection.ts";
