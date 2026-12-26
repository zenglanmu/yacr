// The Drawing tray's active-sheet paper-format row: five A-series buttons that
// dispatch the host's existing `SHEETFORMAT <format>` through the panel's one
// `run`/`cad_command` funnel. No new IPC channel, storage or command name; the
// buttons are disabled when there is no active paper sheet, and nothing is
// patched optimistically (the host's refusal is shown verbatim by the panel).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

test('the Drawing tray offers the five A-series format buttons for the active sheet', async () => {
  const source = await readModule('domains/drawing/SheetList.tsx');
  assert.ok(
    source.includes("const activeSheet = layouts.find(layout => layout.id === activeId) ?? null;"),
    'the active sheet is resolved from the host rows by the active space id',
  );
  assert.ok(source.includes('className="drawing-sheet-format"'), 'the format row exists');
  assert.ok(
    source.includes("aria-label={t('drawing.sheet.format')}"),
    'the row keeps the sheet-format title',
  );
  assert.ok(
    source.includes("{t('drawing.sheet.format')}</span>"),
    'the visible title uses the catalog key',
  );
  assert.ok(source.includes('{SHEET_FORMATS.map(option => ('), 'the buttons derive from the format list');
  assert.equal(
    (source.match(/className="drawing-sheet-format__button"/g) ?? []).length,
    1,
    'one button template rendered for each offered format',
  );
  assert.ok(
    source.includes("aria-label={t('drawing.sheet.format_action', { format: option })}"),
    'each aria label names the target format through the placeholder key',
  );
  assert.ok(
    source.includes('disabled={activeSheet === null}'),
    'the buttons are disabled without an active paper sheet',
  );
  assert.ok(
    source.includes('onClick={() => void run(`SHEETFORMAT ${option}`)}'),
    'clicks go through the panel run funnel with the selected format',
  );
  assert.ok(
    source.includes('>{option}</button>') || source.includes('{option}\n          </button>'),
    'the button text is the format token itself',
  );
  assert.equal(
    (source.match(/`SHEETFORMAT \$\{option\}`/g) ?? []).length,
    1,
    'SHEETFORMAT is built only from the A-series option, once',
  );
});

test('the format row adds no IPC channel, storage, command name or hard-coded CJK', async () => {
  const source = await readModule('domains/drawing/SheetList.tsx');
  assert.equal(
    (source.match(/invoke\('cad_command'/g) ?? []).length,
    2,
    'the panel keeps the SPACE switch and the one command funnel',
  );
  assert.equal(source.includes('fetch('), false, 'no second command channel');
  assert.equal(source.includes('localStorage'), false, 'no new storage');
  assert.equal(source.includes('sessionStorage'), false, 'no new storage');
  assert.equal(/[\u4e00-\u9fff]/.test(source), false, 'no hard-coded CJK in the panel');
  const lines = source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
  assert.ok(lines <= 1000, `SheetList.tsx has ${lines} lines`);
});

test('the format-row copy exists in both catalogs with the {format} placeholder', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['drawing.sheet.format'], '图纸格式');
  assert.equal(en['drawing.sheet.format'], 'Sheet format');
  assert.equal(zh['drawing.sheet.format_action'], '将活动图纸改为 {format}');
  assert.equal(en['drawing.sheet.format_action'], 'Change the active sheet to {format}');
});

test('the format-row CSS is present and scoped to the mechanical profile', async () => {
  const css = await readModule('style.css');
  assert.ok(
    css.includes(':root[data-domain="mechanical"] .drawing-sheet-format {'),
    'the format row is scoped to the mechanical profile',
  );
  assert.ok(
    css.includes(':root[data-domain="mechanical"] .drawing-sheet-format__button {'),
    'the format buttons have their own small-button style',
  );
  assert.ok(
    css.includes(':root[data-domain="mechanical"] .drawing-sheet-format__button:focus-visible'),
    'keyboard focus stays visible',
  );
});
