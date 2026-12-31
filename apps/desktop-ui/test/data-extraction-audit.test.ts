// Data Extraction dialog audit.
//
// This is a source/pure-model audit of the real surface: `DATAEXTRACTION
// <path.csv>` exports the open document's top-level INSERT wide table through
// the one `cad_command` funnel, and the bare word opens this dialog. The audit
// pins the real command and channel, the document/loading/busy/error/success
// states, the path grammar and validation, the accessible names/title/disabled
// mechanics, focus/close ownership while busy, catalogue-key closure (no new
// keys), source hygiene and the scoped/styles CSS (touch targets, ellipsis and
// narrow-window scrolling). Pending DXE/BLK/DFX templates, the wizard, object
// extraction and the in-drawing table are notes, never fabricated controls.
// No DOM mount and no compile/test command is run by this suite; the repo's own
// test command runs it.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  DATA_EXTRACTION_FIXED_COLUMNS,
  DATA_EXTRACTION_SELECTOR,
  dataExtractionCommand,
  dataExtractionPath,
  dataExtractionPathValid,
  dataExtractionReady,
  isDataExtractionDialogCommand,
} from '../src/data-extraction/data-extraction.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function literalKeys(source) {
  return [...new Set(
    [...source.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]),
  )].sort();
}

function selectorsOf(css) {
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.replace(/\s+/g, ' ').trim();
      if (selector !== '' && !selector.startsWith('@')) out.push(selector);
    }
  }
  return out;
}

function declarationsFor(css, selector) {
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = {};
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(part => part.replace(/\s+/g, ' ').trim());
    if (!selectors.includes(selector)) continue;
    for (const part of match[2].split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
    }
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(value ?? '');
  return match === null ? Number.NaN : Number(match[1]);
}

const COMPONENT = 'components/DataExtractionDialog.tsx';
const MODEL = 'data-extraction/data-extraction.ts';
const CSS = 'components/data-extraction-dialog.css';
const DATA_KEYS = [
  'data_extraction.close',
  'data_extraction.description',
  'data_extraction.error.failed',
  'data_extraction.error.not_admitted',
  'data_extraction.error.path',
  'data_extraction.export',
  'data_extraction.field.hint',
  'data_extraction.field.path',
  'data_extraction.field.placeholder',
  'data_extraction.no_document',
  'data_extraction.pending',
  'data_extraction.success',
  'data_extraction.title',
];

test('the model keeps the real DATAEXTRACTION grammar and a quote-preserving command tail', () => {
  assert.equal(DATA_EXTRACTION_SELECTOR, 'DATAEXTRACTION');
  assert.deepEqual([...DATA_EXTRACTION_FIXED_COLUMNS], ['EntityId', 'Block', 'Layer']);
  assert.equal(isDataExtractionDialogCommand('DATAEXTRACTION'), true);
  assert.equal(isDataExtractionDialogCommand(' dataextraction '), true);
  assert.equal(isDataExtractionDialogCommand('DATAEXTRACTION out.csv'), false);
  assert.equal(isDataExtractionDialogCommand('-DATAEXTRACTION'), false);

  assert.equal(dataExtractionPath('/tmp/out.csv'), '/tmp/out.csv');
  assert.equal(dataExtractionPath('C:\\Work\\Plan.CSV'), 'C:\\Work\\Plan.CSV');
  assert.equal(dataExtractionPath('/tmp/My Folder/out.csv'), '/tmp/My Folder/out.csv');
  assert.equal(dataExtractionPath('"C:\\My Folder\\out.CSV"'), 'C:\\My Folder\\out.CSV');
  assert.equal(dataExtractionPath('" out.csv"'), ' out.csv');
  assert.equal(dataExtractionPathValid('" out.csv"'), true);
  assert.equal(dataExtractionCommand('/tmp/out.csv'), 'DATAEXTRACTION /tmp/out.csv');
  assert.equal(
    dataExtractionCommand('  C:\\Work\\Plan.CSV  '),
    'DATAEXTRACTION C:\\Work\\Plan.CSV',
  );
  assert.equal(
    dataExtractionCommand('"/tmp/My Folder/out.csv"'),
    'DATAEXTRACTION /tmp/My Folder/out.csv',
  );
  // The host trims the typed argument before parsing: a quoted name with
  // leading/trailing spaces must keep its quotes to reach the same file.
  assert.equal(dataExtractionCommand('" out.csv"'), 'DATAEXTRACTION " out.csv"');
  assert.equal(dataExtractionCommand('"out.csv "'), null, 'trailing-space names are not .csv');
  for (const bad of [
    '', '   ', 'a.txt', 'a', '.csv', 'a/.csv', '"a.csv', '"a.csv" extra',
    'a"b.csv', '""', 'a\nb.csv', 'a\u0000.csv', 'a.csv\u0007',
  ]) {
    assert.equal(dataExtractionPath(bad), null, JSON.stringify(bad));
    assert.equal(dataExtractionPathValid(bad), false, JSON.stringify(bad));
    assert.equal(dataExtractionCommand(bad), null, JSON.stringify(bad));
  }

  const base = { path: 'out.csv', documentOpen: true, commandAdmitted: true };
  assert.equal(dataExtractionReady(base), true);
  assert.equal(dataExtractionReady({ ...base, documentOpen: false }), false);
  assert.equal(dataExtractionReady({ ...base, commandAdmitted: false }), false);
  assert.equal(dataExtractionReady({ ...base, path: 'out.txt' }), false);
  assert.equal(dataExtractionReady({ ...base, path: '' }), false);
  assert.equal(dataExtractionReady({ ...base, path: '" out.csv"' }), true);
});

test('the dialog reads the host document/loading/busy state and only enables a ready export', async () => {
  const source = await readModule(COMPONENT);
  assert.ok(source.includes('const loading = shell.status?.loading === true;'));
  assert.ok(source.includes('const documentOpen = shell.documentOpen && !loading;'));
  assert.ok(source.includes('const shellBusy = busy || shell.pending;'));
  assert.ok(source.includes('const canExport = dataExtractionReady({'));
  assert.ok(source.includes('}) && !shellBusy;'));
  assert.ok(source.includes('dataExtractionCommand(path)'));
  assert.ok(source.includes('shell.canCommand(command)'));
  assert.ok(source.includes('await shell.submitCommand(command)'));
  assert.ok(source.includes("t(loading ? 'plot_dialog.loading' : 'data_extraction.no_document')"));
  assert.ok(source.includes("t('data_extraction.error.path')"));
  assert.ok(source.includes("t('data_extraction.error.not_admitted')"));
  assert.ok(source.includes("t('data_extraction.error.failed'"));
  assert.ok(source.includes("t('data_extraction.success'"));
  assert.ok(source.includes('disabled={shellBusy}'));
  assert.ok(source.includes('aria-invalid={pathInvalid}'));
  assert.ok(source.includes('role="alert"'));
  assert.ok(source.includes('role="status"'));
  assert.ok(source.includes('data-testid="data-extraction-error"'));
  assert.ok(source.includes('data-testid="data-extraction-success"'));
  assert.ok(source.includes('data-testid="data-extraction-busy"'));
  assert.ok(source.includes('const pathInvalid = path.trim() !== \'\' && command === null;'));
  assert.ok(source.includes("t('data_extraction.pending')"));
  assert.ok(source.includes('data-pending="true"'));
  assert.equal(/<progress\b|setInterval|percent/i.test(source), false,
    'the host has no data-extraction progress channel; busy stays indeterminate');
});

test('the dialog exposes only the real path field and the real Export/Close actions', async () => {
  const source = await readModule(COMPONENT);
  assert.equal(/<select\b/.test(source), false, 'no fabricated data-source selector');
  assert.equal(/<textarea\b/.test(source), false);
  assert.equal(source.includes('type="checkbox"'), false, 'no fabricated object/tag checkboxes');
  assert.equal(source.includes('type="radio"'), false, 'no fabricated data-source radios');
  assert.equal(source.includes('role="tab"'), false, 'no fabricated wizard tabs');
  assert.equal((source.match(/<input\b/g) ?? []).length, 1, 'one path field');
  assert.equal((source.match(/<Button\b/g) ?? []).length, 2, 'Export + Close only');
  assert.equal((source.match(/<IconButton\b/g) ?? []).length, 1, 'the header close glyph');
  for (const invented of [
    'data_extraction.help',
    'data_extraction.next',
    'data_extraction.template',
    'data_extraction.browse',
    'data_extraction.wizard',
  ]) {
    assert.equal(source.includes(invented), false, `${invented} is not a real surface`);
    assert.equal(Object.hasOwn(en, invented), false, `${invented} is not a catalogue key`);
    assert.equal(Object.hasOwn(zh, invented), false, `${invented} is not a catalogue key`);
  }
  assert.ok(source.includes("t('data_extraction.field.path')"));
  assert.ok(source.includes('htmlFor="data-extraction-path"'));
  assert.ok(source.includes('id="data-extraction-path"'));
  assert.ok(source.includes("t('data_extraction.export')"));
  assert.ok(source.includes("t('data_extraction.close')"));
  assert.ok(source.includes("t('data_extraction.description')"));
  assert.ok(source.includes("t('data_extraction.field.hint')"));
  assert.ok(source.includes("t('data_extraction.field.placeholder')"));
});

test('the one real write stays on the command funnel with no direct I/O or status writes', async () => {
  const source = await readModule(COMPONENT);
  const model = await readModule(MODEL);
  assert.ok(source.includes('await shell.submitCommand(command)'));
  assert.ok(source.includes('dataExtractionCommand(path)'));
  assert.ok(source.includes('shell.canCommand(command)'));
  assert.equal(source.includes('invoke('), false, 'no second command channel');
  assert.equal(source.includes('@tauri-apps'), false);
  assert.equal(DIRECT_IO.test(stripComments(source)), false, 'no direct I/O in the dialog');
  assert.equal(DIRECT_IO.test(stripComments(model)), false, 'the model is pure');
  assert.equal(STATUS_WRITE.test(source), false, 'no shell.status write');
  assert.equal(STATUS_WRITE.test(model), false, 'the model never touches status');
  assert.equal(source.includes('setShell'), false, 'no shell store mutation');
  assert.equal(source.includes('writeFile'), false);
  assert.equal(source.includes('readFile'), false);
  assert.ok(model.includes('`${DATA_EXTRACTION_SELECTOR} ${tail}`'));
  assert.ok(source.includes('const target = dataExtractionPath(path) ?? path.trim();'));
  assert.ok(source.includes("t('data_extraction.success', { path: target })"));
});

test('the dialog blocks close/Escape while busy, keeps focus mechanics and reports indeterminate progress', async () => {
  const source = await readModule(COMPONENT);
  assert.ok(source.includes('const requestClose = useCallback(() => {'));
  assert.ok(source.includes('if (busy) return;'));
  assert.ok(source.includes('onClose();'));
  assert.ok(source.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, requestClose)'));
  assert.ok(source.includes('ref={initialRef}'));
  assert.ok(source.includes('tabIndex={-1}'));
  assert.ok(source.includes('role="dialog"'));
  assert.ok(source.includes('aria-modal="true"'));
  assert.ok(source.includes('aria-labelledby="data-extraction-dialog-heading"'));
  assert.ok(source.includes('aria-busy={shellBusy || undefined}'));
  assert.ok(source.includes('aria-busy={busy || undefined}'));
  assert.ok(source.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  assert.ok((source.match(/disabled=\{busy\}/g) ?? []).length >= 2,
    'header close and footer Close disable while busy');
  assert.ok((source.match(/title=\{busy \? t\('linux\.busy'\) : t\('data_extraction\.close'\)\}/g) ?? []).length >= 2);
  assert.ok(source.includes("t('layers.states.busy')"));
  assert.ok(source.includes('if (busy || shell.pending || command === null) return;'));
  // A fresh status object is the completion signal: the same refusal sentence
  // after a retry is still a fresh error, not a success.
  assert.ok(source.includes('const statusBefore = statusRef.current;'));
  assert.ok(source.includes('const current = statusRef.current;'));
  assert.ok(source.includes('if (current === statusBefore) continue;'));
  assert.ok(source.includes('hostReason = statusError(current);'));
  // Enter in the path field submits only through the same ready path; IME
  // composition and key repeat never dispatch a write.
  assert.ok(source.includes("event.key !== 'Enter' || event.nativeEvent.isComposing"));
  assert.ok(source.includes('|| event.keyCode === 229 || event.repeat'));
  assert.ok(source.includes('if (!canExport) return;'));
  assert.ok(source.includes('event.preventDefault();'));
  assert.ok(source.includes('void runExport();'));
  assert.equal(source.includes("addEventListener('keydown'"), false,
    'Escape/Tab mechanics stay in the shared confirm-focus hook');
});

test('long dynamic text carries a title and the field/labels stay wired', async () => {
  const source = await readModule(COMPONENT);
  assert.ok(source.includes('title={path.trim() !== \'\' ? path.trim() : undefined}'));
  assert.ok(source.includes('title={pathErrorText}'));
  assert.ok(source.includes('title={error}'));
  assert.ok(source.includes('title={success}'));
  assert.ok(source.includes('title={exportTitle}'));
  assert.ok(source.includes("title={t('data_extraction.title')}"));
  assert.ok(source.includes('label={t(\'data_extraction.close\')}'));
  assert.ok(source.includes('aria-describedby={describedBy.length > 0 ? describedBy : undefined}'));
  assert.ok(source.includes('data-extraction-path-hint data-extraction-path-error'));
  assert.ok(source.includes('id="data-extraction-no-document"'));
  assert.ok(source.includes('id="data-extraction-path-error"'));
  assert.ok(source.includes('id="data-extraction-error"'));
  assert.ok(source.includes('id="data-extraction-success"'));
  assert.ok(source.includes('autoComplete="off"'));
  assert.ok(source.includes('spellCheck={false}'));
  // The disabled Export button always explains why it is disabled.
  assert.ok(source.includes("? t('plot_dialog.loading')"));
  assert.ok(source.includes("? t('data_extraction.no_document')"));
  assert.ok(source.includes('command === null'));
  assert.ok(source.includes("? t('linux.busy')"));
  assert.ok(source.includes("? t('data_extraction.error.not_admitted')"));
});

test('the dialog, model and stylesheet stay free of CJK, product names, dev notes and direct I/O', async () => {
  const files = [COMPONENT, MODEL, CSS];
  for (const file of files) {
    const source = await readModule(file);
    assert.equal(CJK.test(source), false, `${file}: hardcoded CJK`);
    assert.equal(PRODUCT.test(stripComments(source)), false, `${file}: product name in shipped copy`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${file}: development note marker`);
  }
  const component = stripComments(await readModule(COMPONENT));
  const model = stripComments(await readModule(MODEL));
  assert.equal(DIRECT_IO.test(component), false, 'no direct I/O or storage');
  assert.equal(DIRECT_IO.test(model), false, 'the model is pure');
  assert.equal(STATUS_WRITE.test(component), false, 'no shell.status write');
  assert.equal(STATUS_WRITE.test(model), false, 'no shell.status write in the model');
  assert.equal(component.includes('setShell'), false, 'no shell store mutation');
  assert.equal(/\binvoke\s*\(/.test(component), false, 'no direct invoke');
});

test('every key the dialog uses already exists in both locales and adds no data_extraction key', async () => {
  const source = stripComments(await readModule(COMPONENT));
  const used = new Set(literalKeys(source));
  for (const key of [
    'plot_dialog.loading',
    'data_extraction.no_document',
    'layers.states.busy',
    'linux.busy',
  ]) used.add(key);
  assert.ok(used.size > 0);
  for (const key of used) {
    const allowed = key.startsWith('data_extraction.')
      || key.startsWith('linux.')
      || key === 'plot_dialog.loading'
      || key === 'layers.states.busy';
    assert.ok(allowed, `unexpected key namespace ${key}`);
  }
  for (const catalog of [zh, en]) {
    for (const key of used) {
      assert.equal(typeof catalog[key], 'string', `missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `empty ${key}`);
      assert.equal(PRODUCT.test(catalog[key]), false, `${key} names a product or year`);
    }
  }
  for (const key of used) {
    const zhPlaceholders = [...zh[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }
  const zhDataKeys = Object.keys(zh).filter(key => key.startsWith('data_extraction.')).sort();
  const enDataKeys = Object.keys(en).filter(key => key.startsWith('data_extraction.')).sort();
  assert.deepEqual(enDataKeys, DATA_KEYS);
  assert.deepEqual(zhDataKeys, DATA_KEYS);
  assert.equal(DATA_KEYS.length, 13);

  // The real description/empty-state and pending note wording stays intact.
  assert.match(en['data_extraction.description'], /top-level/i);
  assert.match(en['data_extraction.description'], /INSERT/);
  assert.match(en['data_extraction.description'], /EntityId, Block and Layer/);
  assert.match(en['data_extraction.description'], /RFC 4180/);
  assert.match(en['data_extraction.description'], /UTF-8/);
  assert.match(en['data_extraction.description'], /header only/i);
  assert.match(en['data_extraction.description'], /read-only/i);
  assert.match(zh['data_extraction.description'], /顶层块参照/);
  assert.match(zh['data_extraction.description'], /EntityId/);
  assert.match(zh['data_extraction.description'], /RFC 4180/);
  assert.match(zh['data_extraction.description'], /只写表头/);
  assert.match(zh['data_extraction.description'], /只读/);
  assert.match(en['data_extraction.pending'], /DXE\/BLK\/DFX/);
  assert.match(en['data_extraction.pending'], /non-block object extraction/i);
  assert.match(en['data_extraction.pending'], /in-drawing extraction table/i);
  assert.match(en['data_extraction.pending'], /not available/i);
  assert.match(zh['data_extraction.pending'], /DXE\/BLK\/DFX/);
  assert.match(zh['data_extraction.pending'], /非块对象提取/);
  assert.match(zh['data_extraction.pending'], /图内提取表格/);
});

test('the stylesheet stays scoped, scrollable, touch-safe and ellipsizes long dynamic messages', async () => {
  const css = await readModule(CSS);
  for (const selector of selectorsOf(css)) {
    assert.ok(selector.startsWith('.data-extraction-dialog'),
      `data-extraction-dialog.css selector is out of scope: ${selector}`);
  }
  const dialog = declarationsFor(css, '.data-extraction-dialog');
  assert.equal(dialog.width, 'min(560px, calc(100vw - 32px))');
  assert.equal(dialog['min-height'], '0');
  assert.equal(dialog['min-width'], '0');
  assert.equal(dialog.overflow, 'hidden');
  assert.ok(css.includes('max-height: calc(100vh - 32px);'));
  assert.ok(css.includes('max-height: calc(100dvh - 32px);'));
  assert.equal(declarationsFor(css, '.data-extraction-dialog__backdrop').position, 'fixed');

  const body = declarationsFor(css, '.data-extraction-dialog__body');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overflow-x'], 'hidden');
  assert.equal(body['overscroll-behavior'], 'contain');

  const h2 = declarationsFor(css, '.data-extraction-dialog__head h2');
  assert.equal(h2['text-overflow'], 'ellipsis');
  assert.equal(h2['white-space'], 'nowrap');
  assert.equal(h2.overflow, 'hidden');
  assert.equal(h2['min-width'], '0');

  const row = declarationsFor(css, '.data-extraction-dialog__row');
  assert.equal(row['flex-wrap'], 'wrap');
  assert.equal(row['min-width'], '0');
  const foot = declarationsFor(css, '.data-extraction-dialog__foot');
  assert.equal(foot['flex-wrap'], 'wrap');

  for (const selector of [
    '.data-extraction-dialog__error',
    '.data-extraction-dialog__success',
  ]) {
    const rule = declarationsFor(css, selector);
    assert.equal(rule['min-width'], '0', selector);
    assert.equal(rule['max-width'], '100%', selector);
    assert.equal(rule.overflow, 'hidden', selector);
    assert.equal(rule['text-overflow'], 'ellipsis', selector);
    assert.equal(rule['white-space'], 'nowrap', selector);
  }
  for (const selector of [
    '.data-extraction-dialog__text',
    '.data-extraction-dialog__pending',
  ]) {
    const rule = declarationsFor(css, selector);
    assert.equal(rule['min-width'], '0', selector);
    assert.equal(rule['overflow-wrap'], 'anywhere', selector);
  }
  assert.equal(declarationsFor(css, '.data-extraction-dialog__busy')['min-width'], '0');

  const touch = [
    ['.data-extraction-dialog__head .ui-icon-button', 'min-width', 22],
    ['.data-extraction-dialog__head .ui-icon-button', 'min-height', 22],
    ['.data-extraction-dialog__foot .ui-button', 'min-height', 22],
    ['.data-extraction-dialog__control', 'min-height', 22],
    ['.data-extraction-dialog__control', 'height', 24],
  ];
  for (const [selector, property, minimum] of touch) {
    const value = px(declarationsFor(css, selector)[property]);
    assert.ok(value >= minimum, `${selector} ${property} >= ${minimum}px, got ${value}`);
  }
  assert.equal(declarationsFor(css, '.data-extraction-dialog__control')['min-width'], '0');
  assert.equal(declarationsFor(css, '.data-extraction-dialog__control').flex, '1 1 160px');
});
