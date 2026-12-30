// The Drawing tray's active-sheet paper-format row: ten buttons (ISO A4-A0 and
// ANSI_A-ANSI_E) that dispatch the host's existing `SHEETFORMAT <format>` through the panel's one
// `run`/`cad_command` funnel. No new IPC channel, storage or command name; the
// buttons are disabled when there is no active paper sheet, and nothing is
// patched optimistically (the host's refusal is shown verbatim by the panel).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

test('the Drawing tray offers the ten ISO and ANSI format buttons for the active sheet', async () => {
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
    source.split("className={`drawing-sheet-format__button${currentFormat === option ? ' is-active' : ''}`}").length - 1,
    1,
    'one button template rendered for each offered format, highlighted only when it matches',
  );
  assert.ok(
    source.includes('const currentFormat = shell.status?.sheetFormat ?? null;'),
    'the current format is read from the host status, never guessed locally',
  );
  assert.ok(
    source.includes('aria-pressed={currentFormat === option}'),
    'the matching format button exposes its pressed state',
  );
  assert.ok(
    source.includes("t('drawing.sheet.format_action', { format: option })"),
    'with the option off each aria label names the active target format through the placeholder key',
  );
  assert.ok(
    source.includes("t('drawing.sheet.format_action_all', { format: option })"),
    'with the option on each aria label names every sheet through the placeholder key',
  );
  assert.ok(
    source.includes('disabled={applyAll ? layouts.length === 0 : activeSheet === null}'),
    'off requires an active paper sheet; on only requires at least one layout',
  );
  assert.ok(
    source.includes('onClick={() => void run(sheetFormatApplyCommand(option, applyAll))}'),
    'clicks go through the panel run funnel with the selected format and the apply-all choice',
  );
  assert.ok(
    source.includes('className="drawing-sheet-format__grid"'),
    'the ten buttons are grouped in the grid wrapper',
  );
  assert.ok(
    source.includes('{option}\n            </button>'),
    'the button text is the format token itself',
  );
  assert.ok(
    source.includes('{currentFormat !== null ? ('),
    'the current format is rendered only when the host reports one',
  );
  assert.ok(
    source.includes("t('drawing.sheet.format_current', { format: currentFormat })"),
    'the current format sentence uses the host-reported format, never a local guess',
  );
  assert.equal(
    (source.match(/sheetFormatApplyCommand\(/g) ?? []).length,
    1,
    'SHEETFORMAT lines are built by the one helper, once',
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
  assert.equal(zh['drawing.sheet.format_current'], '当前：{format}');
  assert.equal(en['drawing.sheet.format_current'], 'Current: {format}');
  assert.equal(zh['drawing.sheet.apply_all'], '应用到所有图纸');
  assert.equal(en['drawing.sheet.apply_all'], 'Apply to all sheets');
  assert.equal(zh['drawing.sheet.format_action_all'], '将所有图纸改为 {format}');
  assert.equal(en['drawing.sheet.format_action_all'], 'Change every sheet to {format}');
});

test('the format-row CSS is present and shared by the mechanical and BIM profiles', async () => {
  const css = await readModule('style.css');
  const scoped = (domain, selector) => {
    const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    return new RegExp(
      `:root\\[data-domain="${domain}"\\]\\s+${escaped.replace(/\\ /g, '\\s+')}\\s*[,{]`,
    ).test(css);
  };
  for (const domain of ['mechanical', 'bim']) {
    for (const [selector, message] of [
      ['.drawing-sheet-format', 'the format row'],
      ['.drawing-sheet-format__button', 'the format buttons small-button style'],
      ['.drawing-sheet-format__button:focus-visible', 'visible keyboard focus'],
      ['.drawing-sheet-format__button.is-active', 'the active format button highlight'],
      ['.drawing-sheet-format__current', 'the current-format sentence'],
    ]) {
      assert.ok(scoped(domain, selector), `${message} is scoped to ${domain}`);
    }
  }
  assert.equal(/:root\[data-domain="(?:cad2d|concept)"\]\s+\.drawing-sheet-format/.test(css), false,
    'the drawing format row never leaks into drafting or concept');
});
