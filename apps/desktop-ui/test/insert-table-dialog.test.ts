// Insert Table dialog contract (bare `TABLE`): the selector route, the pure
// model (seed values from real status, field validation, the exact command
// string, OK availability), the reference-layout groups/order, the chrome
// surface wiring, the funnel submit path and the bilingual catalog.
//
// The Rust `TABLE` command stays the authority for creation and every refusal;
// this suite pins the frontend dialog and its catalog rows.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS, LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import {
  INSERT_TABLE_CELL_STYLE_ROWS,
  INSERT_TABLE_DEFAULTS,
  INSERT_TABLE_FIELDS,
  INSERT_TABLE_MAX_CELLS,
  INSERT_TABLE_MAX_COLS,
  INSERT_TABLE_MAX_ROWS,
  INSERT_TABLE_PREVIEW_MAX_COLUMNS,
  INSERT_TABLE_PREVIEW_MAX_ROWS,
  formatInsertTableNumber,
  insertTableCellPreview,
  insertTableDefaults,
  insertTableFieldError,
  insertTableFieldErrors,
  insertTableFieldLimit,
  insertTableHasDocument,
  insertTableModel,
  insertTableOkAllowed,
  insertTableOrigin,
  insertTablePlan,
  isInsertTableDialogCommand,
} from '../src/cad/insert-table-dialog.ts';
import {
  chromeSurfaceSnapshot,
  closeInsertTable,
  openInsertTable,
  openTableStyleDialog,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';
import { CJK, DRAFT, PRODUCT, en, status, zh } from "./bare-opens.ts";

test('the Insert Table copy carries no development wording or long notes', () => {
  const DEV = /not modelled|not modeled|this build|reference implementation|\bhost\b|pending|本构建|未建模|参考实现|宿主|尚未/i;
  for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('insert_table_dialog.')) continue;
      assert.equal(DEV.test(value), false, `${locale} ${key}: ${value}`);
      assert.ok(value.length <= 180, `${locale} ${key} is too long: ${value}`);
    }
  }
  assert.equal(en['insert_table_dialog.pending.note'], undefined, 'long pending note removed');
  assert.equal(zh['insert_table_dialog.pending.note'], undefined, 'long pending note removed');
  assert.equal(en['insert_table_dialog.pending.tag'], 'Unavailable');
  assert.equal(zh['insert_table_dialog.pending.tag'], '当前不可用');
  assert.equal(en['insert_table_dialog.pending.hint'], 'Unavailable');
  assert.equal(zh['insert_table_dialog.pending.hint'], '当前不可用');
});
