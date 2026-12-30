// The Drawing tray's "apply to all sheets" option: unchecked (the default) the
// ten format buttons keep sending `SHEETFORMAT <format>` for the active
// sheet; checked they send `SHEETFORMAT <format> ALL`, the host line that
// migrates every drawing layout in one transaction. Only the helper builds the
// line; the panel never builds a raw SHEETFORMAT token itself.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  SHEET_FORMATS,
  sheetFormatApplyCommand,
  sheetFormatCommand,
} from '../src/domains/drawing/sheet-actions.ts';
import { readModule } from './helpers.ts';

test('sheetFormatApplyCommand builds the active-sheet and all-sheets lines', () => {
  assert.equal(sheetFormatApplyCommand('A4', false), 'SHEETFORMAT A4');
  assert.equal(sheetFormatApplyCommand('A3', true), 'SHEETFORMAT A3 ALL');
  assert.equal(sheetFormatApplyCommand('ANSI_A', false), 'SHEETFORMAT ANSI_A');
  assert.equal(sheetFormatApplyCommand('ANSI_E', true), 'SHEETFORMAT ANSI_E ALL');
  for (const format of SHEET_FORMATS) {
    assert.equal(sheetFormatApplyCommand(format, false), `SHEETFORMAT ${format}`);
    assert.equal(sheetFormatApplyCommand(format, true), `SHEETFORMAT ${format} ALL`);
  }
  // The two helpers stay distinct: NEWSHEET creation vs SHEETFORMAT migration.
  assert.equal(sheetFormatCommand('A4'), 'NEWSHEET');
  assert.equal(sheetFormatCommand('A3'), 'NEWSHEET A3');
  assert.equal(sheetFormatCommand('ANSI_B'), 'NEWSHEET ANSI_B');
});

test('sheetFormatApplyCommand rejects anything outside the ISO and ANSI formats', () => {
  for (const value of [
    '', 'a4', 'a3 all', 'A5', 'B4', 'A4 ALL', 'A4 ', ' A4', 'SHEETFORMAT',
    'ansi_a', 'ANSI', 'ANSI_F', 'ANSI A', 'ANSI_', 'ANSI_AA',
    null, undefined, 42,
  ]) {
    assert.equal(sheetFormatApplyCommand(value, false), null, JSON.stringify(value));
    assert.equal(sheetFormatApplyCommand(value, true), null, JSON.stringify(value));
  }
});

test('the Sheet List has an off-by-default apply-all checkbox wired by state', async () => {
  const source = await readModule('domains/drawing/SheetList.tsx');
  assert.ok(source.includes('const [applyAll, setApplyAll] = useState(false);'), 'default is unchecked');
  assert.ok(source.includes('type="checkbox"'), 'the option is a real checkbox');
  assert.ok(source.includes('checked={applyAll}'), 'the checkbox reflects the state');
  assert.ok(
    source.includes('onChange={event => setApplyAll(event.currentTarget.checked)}'),
    'the checkbox updates the state from the event',
  );
  assert.ok(source.includes("t('drawing.sheet.apply_all')"), 'the checkbox label uses the catalog key');
  assert.ok(
    source.includes('sheetFormatApplyCommand(option, applyAll)'),
    'the format buttons call the helper with the current checkbox state',
  );
});

test('the Sheet List switches dispatch, aria label and enabled rule with the option', async () => {
  const source = await readModule('domains/drawing/SheetList.tsx');
  assert.ok(
    source.includes('disabled={applyAll ? layouts.length === 0 : activeSheet === null}'),
    'off requires an active paper sheet; on only requires at least one layout',
  );
  assert.ok(
    source.includes("? t('drawing.sheet.format_action_all', { format: option })") &&
      source.includes(": t('drawing.sheet.format_action', { format: option })"),
    'the aria label names every sheet when checked and the active sheet when not',
  );
  assert.ok(
    source.includes('aria-pressed={currentFormat === option}'),
    'the pressed/highlight state still describes the active sheet only',
  );
  assert.ok(
    source.includes('onClick={() => void run(sheetFormatApplyCommand(option, applyAll))}'),
    'the click goes through the one run funnel with the helper line',
  );
});

test('the apply-all checkbox alignment CSS is shared by the mechanical and BIM profiles', async () => {
  const css = await readModule('style.css');
  for (const domain of ['mechanical', 'bim']) {
    assert.ok(
      css.includes(`:root[data-domain="${domain}"] .drawing-sheet-format__apply,`)
        || css.includes(`:root[data-domain="${domain}"] .drawing-sheet-format__apply {`),
      `the apply-all row is scoped to ${domain}`,
    );
    assert.ok(
      css.includes(`:root[data-domain="${domain}"] .drawing-sheet-format__apply input {`),
      `the apply-all checkbox keeps its alignment in ${domain}`,
    );
  }
});
