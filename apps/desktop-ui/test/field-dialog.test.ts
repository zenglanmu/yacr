// Field dialog contract (bare `FIELD`): the selector route, the supported
// category/field/format model, the real preview and expression, the exact
// typed creation line, the chrome surface wiring and the bilingual catalog.
//
// The Rust `FIELD` command stays the authority for validation, evaluation and
// writing; this suite pins the frontend dialog and its catalog rows.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS, LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import {
  FIELD_CATEGORY_OPTIONS,
  FIELD_DATE_FORMATS,
  FIELD_DEFINITIONS,
  applyDocumentFormat,
  defaultFieldForCategory,
  defaultFieldFormat,
  fieldById,
  fieldCode,
  fieldDraftDefaults,
  fieldExpression,
  fieldFormatOptions,
  fieldHasDocument,
  fieldHeightSeed,
  fieldNamesForCategory,
  fieldOkAllowed,
  fieldPlan,
  fieldPointSeed,
  fieldPreviewText,
  formatFieldDate,
  formatFieldNumber,
  isFieldDialogCommand,
  normalizeFieldFormat,
} from '../src/cad/field-dialog.ts';
import {
  chromeSurfaceSnapshot,
  closeField,
  openField,
  openInsertTable,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /autocad|2024/i;

function status(overrides = {}) {
  return { documentLabel: 'fixture.dwg', loading: false, ...overrides };
}

const DATE = fieldById('Date')!;
const TITLE = fieldById('Title')!;
const AUTHOR = fieldById('Author')!;

test('bare FIELD opens the dialog while every typed creation line stays a router line', () => {
  for (const text of ['FIELD', 'field', ' Field ', '\tfIeLd\n']) {
    assert.equal(isFieldDialogCommand(text), true, JSON.stringify(text));
  }
  for (const text of [
    'FIELD DATE Date AT 0 0',
    'FIELD DOCUMENT Title AT 0 0',
    'FIELD DATE Date FORMAT "yyyy-MM-dd" AT 10 20',
    'FIELD2',
    'FIELDS',
    '',
    null,
  ]) {
    assert.equal(isFieldDialogCommand(text), false, JSON.stringify(text));
  }

  assert.deepEqual(localSelectorFor('FIELD', 'desktop'), { kind: 'field' });
  assert.deepEqual(localSelectorFor(' field ', 'mobile'), { kind: 'field' });
  for (const text of [
    'FIELD DATE Date AT 0 0',
    'FIELD DOCUMENT Title FORMAT %tc1 AT 0 0',
  ]) {
    assert.equal(localSelectorFor(text, 'desktop'), null, text);
  }
  // The bare word is chrome-local: the host vocabulary keeps FIELD and the
  // typed creation form is still admitted.
  assert.equal(LOCAL_CHROME_COMMANDS.includes('FIELD'), false);
  setCommandCatalog(['OPEN', 'NEW', 'SAVE', 'FIELD', 'FIT', 'UPDATEFIELD']);
  assert.deepEqual(
    admitCommandText('FIELD DATE Date FORMAT "yyyy-MM-dd" AT 10 20', { status: status() }),
    {
      kind: 'admitted',
      command: 'FIELD DATE Date FORMAT "yyyy-MM-dd" AT 10 20',
      reasonKey: null,
    },
  );
  assert.equal(ARGUMENT_COMMANDS.FIELD.parse('DATE Date FORMAT "yyyy-MM-dd" AT 10 20'), true);
  for (const bad of ['', 'DATE', 'DATE Date FORMAT', 'DATE Date UNKNOWN 1', 'DATE Date AT 1']) {
    assert.equal(ARGUMENT_COMMANDS.FIELD.parse(bad), false, JSON.stringify(bad));
  }
});

test('the categories and field names are the real supported subset', () => {
  assert.deepEqual(FIELD_CATEGORY_OPTIONS.map(option => option.id), ['all', 'date_time', 'document']);
  assert.deepEqual(FIELD_CATEGORY_OPTIONS.map(option => option.labelKey), [
    'field.category.all', 'field.category.date_time', 'field.category.document',
  ]);
  assert.deepEqual(FIELD_DEFINITIONS.map(field => field.id), [
    'Date', 'Title', 'Author', 'Subject', 'Keywords', 'Comments',
  ]);
  assert.deepEqual(fieldNamesForCategory('all').map(field => field.id), [
    'Date', 'Title', 'Author', 'Subject', 'Keywords', 'Comments',
  ]);
  assert.deepEqual(fieldNamesForCategory('date_time').map(field => field.id), ['Date']);
  assert.deepEqual(fieldNamesForCategory('document').map(field => field.id), [
    'Title', 'Author', 'Subject', 'Keywords', 'Comments',
  ]);
  assert.equal(defaultFieldForCategory('all').id, 'Date');
  assert.equal(defaultFieldForCategory('date_time').id, 'Date');
  assert.equal(defaultFieldForCategory('document').id, 'Title');
  assert.equal(fieldById('Login'), null);
  assert.equal(fieldById('Date')?.kind, 'date');
});

test('formats and the field expression follow the stored field code', () => {
  assert.deepEqual(FIELD_DATE_FORMATS, [
    'yyyy-MM-dd', 'yyyy/MM/dd', 'MM/dd/yyyy', 'M/d/yyyy', 'dd MMM yyyy',
    'dddd, MMMM d, yyyy', 'HH:mm:ss', 'yyyy-MM-dd HH:mm:ss',
  ]);
  assert.deepEqual(fieldFormatOptions(DATE).map(option => option.id), [...FIELD_DATE_FORMATS]);
  assert.deepEqual(fieldFormatOptions(TITLE).map(option => option.id), ['', '%tc1', '%tc2', '%tc3', '%tc4']);
  assert.deepEqual(fieldFormatOptions(TITLE).map(option => option.labelKey), [
    'field.format.none', 'field.format.uppercase', 'field.format.lowercase',
    'field.format.first_capital', 'field.format.title_case',
  ]);
  assert.equal(defaultFieldFormat(DATE), 'yyyy-MM-dd');
  assert.equal(defaultFieldFormat(TITLE), '');
  assert.equal(normalizeFieldFormat(DATE, '%tc1'), 'yyyy-MM-dd');
  assert.equal(normalizeFieldFormat(TITLE, 'yyyy-MM-dd'), '');

  assert.equal(fieldCode(DATE, 'yyyy-MM-dd'), '\\AcVar Date \\f "yyyy-MM-dd"');
  assert.equal(fieldCode(TITLE, ''), '\\AcVar Title');
  assert.equal(fieldCode(AUTHOR, '%tc1'), '\\AcVar Author \\f "%tc1"');
  assert.equal(fieldExpression(DATE, 'yyyy-MM-dd'), '%<\\AcVar Date \\f "yyyy-MM-dd">%');
  assert.equal(fieldExpression(TITLE, ''), '%<\\AcVar Title>%');
  assert.equal(fieldExpression(AUTHOR, '%tc1'), '%<\\AcVar Author \\f "%tc1">%');
});

test('the preview uses real document metadata and the real UTC clock, never invented data', () => {
  const properties = status({
    documentProperties: {
      title: 'Pump Station',
      author: '  lin  ',
      subject: '',
      keywords: 'pump, station',
      comments: 'first draft',
    },
  });
  assert.equal(fieldPreviewText(properties, TITLE, ''), 'Pump Station');
  assert.equal(fieldPreviewText(properties, AUTHOR, ''), 'lin');
  assert.equal(fieldPreviewText(properties, TITLE, '%tc1'), 'PUMP STATION');
  assert.equal(fieldPreviewText(properties, TITLE, '%tc2'), 'pump station');
  assert.equal(fieldPreviewText(properties, AUTHOR, '%tc3'), 'Lin');
  assert.equal(fieldPreviewText(properties, fieldById('Keywords')!, '%tc4'), 'Pump, Station');
  assert.equal(fieldPreviewText(properties, fieldById('Comments')!, '%tc1'), 'FIRST DRAFT');
  // A missing/empty property is the host's no-value text.
  assert.equal(fieldPreviewText(properties, fieldById('Subject')!, ''), '----');
  assert.equal(fieldPreviewText(status(), TITLE, ''), '----');
  assert.equal(fieldPreviewText(null, TITLE, ''), '----');
  assert.equal(applyDocumentFormat(undefined, '%tc1'), '----');
  assert.equal(applyDocumentFormat('  ', '%tc1'), '----');

  // A real UTC instant with the acadrust picture tokens.
  const instant = new Date(Date.UTC(2001, 11, 13, 8, 16, 48));
  assert.equal(formatFieldDate(instant, 'yyyy-MM-dd'), '2001-12-13');
  assert.equal(formatFieldDate(instant, 'yyyy/MM/dd'), '2001/12/13');
  assert.equal(formatFieldDate(instant, 'MM/dd/yyyy'), '12/13/2001');
  assert.equal(formatFieldDate(instant, 'M/d/yyyy'), '12/13/2001');
  assert.equal(formatFieldDate(instant, 'dd MMM yyyy'), '13 Dec 2001');
  assert.equal(formatFieldDate(instant, 'dddd, MMMM d, yyyy'), 'Thursday, December 13, 2001');
  assert.equal(formatFieldDate(instant, 'HH:mm:ss'), '08:16:48');
  assert.equal(formatFieldDate(instant, 'yyyy-MM-dd HH:mm:ss'), '2001-12-13 08:16:48');
  assert.equal(fieldPreviewText(properties, DATE, 'yyyy-MM-dd', instant), '2001-12-13');
  // Without a document the preview stays the neutral placeholder.
  assert.equal(fieldPreviewText(null, DATE, 'yyyy-MM-dd', instant), '----');
});

test('the draft seeds only from reported cursor and text height values', () => {
  assert.deepEqual(fieldPointSeed(status({ cursorWorld: [12.5, -3, 0] })), { x: '12.5', y: '-3' });
  assert.deepEqual(fieldPointSeed(status({ cursorWorld: [Number.NaN, 2, 0] })), { x: '', y: '2' });
  assert.deepEqual(fieldPointSeed(status()), { x: '', y: '' });
  assert.deepEqual(fieldPointSeed(null), { x: '', y: '' });
  assert.equal(fieldHeightSeed(status({ currentProperties: { textHeight: 2.5 } })), '2.5');
  assert.equal(fieldHeightSeed(status({ currentProperties: { textHeight: 0 } })), '');
  assert.equal(fieldHeightSeed(status()), '');
  assert.deepEqual(
    fieldDraftDefaults(status({ cursorWorld: [0.1 + 0.2, -0, 0], currentProperties: { textHeight: 4 } })),
    { x: '0.3', y: '0', height: '4' },
  );
  assert.deepEqual(fieldDraftDefaults(null), { x: '', y: '', height: '' });
  assert.equal(formatFieldNumber(2.5), '2.5');
  assert.equal(formatFieldNumber(-0), '0');
  assert.equal(formatFieldNumber(Number.NaN), '');
  assert.equal(formatFieldNumber(1e21), '');
});

test('the plan assembles the exact FIELD line and refuses an incomplete draft', () => {
  assert.deepEqual(
    fieldPlan(DATE, 'yyyy-MM-dd', { x: '10', y: '20', height: '' }),
    { kind: 'command', command: 'FIELD DATE Date FORMAT "yyyy-MM-dd" AT 10 20' },
  );
  assert.deepEqual(
    fieldPlan(DATE, 'dd MMM yyyy', { x: '-1.5', y: '2', height: '3.5' }),
    {
      kind: 'command',
      command: 'FIELD DATE Date FORMAT "dd MMM yyyy" AT -1.5 2 HEIGHT 3.5',
    },
  );
  assert.deepEqual(
    fieldPlan(TITLE, '', { x: '0', y: '0', height: '' }),
    { kind: 'command', command: 'FIELD DOCUMENT Title AT 0 0' },
  );
  assert.deepEqual(
    fieldPlan(AUTHOR, '%tc1', { x: '1', y: '2', height: '2.5' }),
    { kind: 'command', command: 'FIELD DOCUMENT Author FORMAT %tc1 AT 1 2 HEIGHT 2.5' },
  );
  for (const draft of [
    { x: '', y: '2', height: '' },
    { x: '1', y: '', height: '' },
    { x: 'x', y: '2', height: '' },
    { x: '1', y: 'NaN', height: '' },
  ]) {
    assert.deepEqual(
      fieldPlan(DATE, 'yyyy-MM-dd', draft),
      { kind: 'refused', reasonKey: 'field.error.point' },
      JSON.stringify(draft),
    );
  }
  for (const height of ['0', '-1', 'x']) {
    assert.deepEqual(
      fieldPlan(DATE, 'yyyy-MM-dd', { x: '1', y: '2', height }),
      { kind: 'refused', reasonKey: 'field.error.height' },
      height,
    );
  }
  // The generated lines are admitted by the frontend grammar predicate.
  for (const [field, format, draft] of [
    [DATE, 'yyyy-MM-dd', { x: '10', y: '20', height: '' }],
    [DATE, 'dd MMM yyyy', { x: '-1.5', y: '2', height: '3.5' }],
    [TITLE, '', { x: '0', y: '0', height: '' }],
    [AUTHOR, '%tc1', { x: '1', y: '2', height: '2.5' }],
  ] as const) {
    const plan = fieldPlan(field, format, draft);
    assert.equal(plan.kind, 'command');
    if (plan.kind === 'command') {
      assert.equal(
        ARGUMENT_COMMANDS.FIELD.parse(plan.command.slice(5).trimStart()),
        true,
        plan.command,
      );
    }
  }
});

test('OK needs a valid line, a ready document and an idle shell', () => {
  const plan = fieldPlan(DATE, 'yyyy-MM-dd', { x: '10', y: '20', height: '' });
  assert.equal(fieldOkAllowed(status(), false, plan), true);
  assert.equal(fieldOkAllowed(status(), true, plan), false);
  assert.equal(fieldOkAllowed(status({ loading: true }), false, plan), false);
  assert.equal(fieldOkAllowed({ documentLabel: null }, false, plan), false);
  assert.equal(fieldOkAllowed(null, false, plan), false);
  assert.equal(
    fieldOkAllowed(status(), false, { kind: 'refused', reasonKey: 'field.error.point' }),
    false,
  );
  assert.equal(fieldHasDocument(status()), true);
  assert.equal(fieldHasDocument({ documentLabel: '  ' }), false);
});

test('the chrome surface store opens and closes the Field dialog idempotently', () => {
  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().field, false);
  openField();
  assert.equal(chromeSurfaceSnapshot().field, true);
  openInsertTable();
  assert.equal(chromeSurfaceSnapshot().field, false, 'one chrome float at a time');
  assert.equal(chromeSurfaceSnapshot().insertTable, true);
  openField();
  closeField();
  assert.equal(chromeSurfaceSnapshot().field, false);
  closeField();
  assert.equal(chromeSurfaceSnapshot().field, false, 'a repeat close is a success');
  resetChromeSurfaces();
});

test('the dialog renders the reference layout with real previews and disabled Help', async () => {
  const dialog = await readModule('components/FieldDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="field-dialog-heading"'));
  assert.ok(dialog.includes('useConfirmDialogFocus('));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  assert.ok(dialog.includes("import './field-dialog.css'"));
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');
  assert.equal(PRODUCT.test(dialog), false, 'no reference product name in the dialog');

  for (const key of [
    'field.title', 'field.category.label', 'field.names.label', 'field.value.label',
    'field.format.label', 'field.expression.label', 'field.insertion.title',
    'field.insertion.x', 'field.insertion.y', 'field.insertion.height',
    'field.insertion.hint', 'field.ok', 'field.cancel', 'field.help',
    'field.pending.unavailable', 'field.no_document', 'field.loading',
    'field.error.point', 'field.error.height', 'field.error.not_admitted',
  ]) {
    assert.ok(dialog.includes(`'${key}'`), key);
  }
  // The model is the only source of the preview, expression and typed line.
  for (const call of [
    'fieldPreviewText(shell.status, field, selectedFormat)',
    'fieldExpression(field, selectedFormat)',
    'fieldPlan(field, selectedFormat, draft)',
    'fieldOkAllowed(shell.status, shellBusy, plan)',
    'fieldNamesForCategory(category)',
    'fieldFormatOptions(field)',
    'normalizeFieldFormat(field, formatId)',
    'fieldDraftDefaults(shell.status)',
    'fieldHasDocument(shell.status)',
  ]) {
    assert.ok(dialog.includes(call), call);
  }
  assert.ok(dialog.includes('defaultFieldForCategory('));
  assert.ok(dialog.includes('defaultFieldFormat('));
  // The value and expression are read-only and driven by the model.
  assert.match(dialog, /data-testid="field-dialog-value"[\s\S]{0,160}readOnly/);
  assert.match(dialog, /data-testid="field-dialog-expression"[\s\S]{0,160}readOnly/);
  // OK goes through the one funnel; the host's own error text is kept verbatim.
  assert.ok(dialog.includes('shell.submitCommand(line)'));
  assert.ok(dialog.includes('setError(reasonText(reason))'));
  assert.equal(dialog.includes("invoke('cad_command'"), false);
  assert.equal(dialog.includes('host/invoke.ts'), false);
  assert.ok(dialog.includes('shell.canCommand(plan.command)'));
  assert.ok(dialog.includes('role="alert"'));
  // Help is disabled with the short neutral status; no other fake control is.
  assert.match(
    dialog,
    /disabled\s+title=\{unavailableTitle\}[\s\S]{0,120}\{t\('field\.help'\)\}/,
  );
  assert.ok(dialog.includes('disabled={!canOk}'), 'OK is disabled by its own availability rule');

  const css = await readModule('components/field-dialog.css');
  for (const rule of [
    '.field-dialog__backdrop', '.field-dialog__columns', '.field-dialog__list',
    '.field-dialog__expression', '.field-dialog__insertion', '.field-dialog__footer',
  ]) {
    assert.ok(css.includes(rule), rule);
  }
  assert.ok(css.includes('width: min(602px, calc(100vw - 32px))'));
  assert.equal(CJK.test(css), false, 'no hardcoded CJK in the stylesheet');
});

test('the surface, App, ChromeSurfaces and selector table wire bare FIELD to the dialog', async () => {
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly field: boolean'));
  assert.ok(surfaces.includes('field: false,'));
  assert.ok(surfaces.includes('export function openField()'));
  assert.ok(surfaces.includes('export function closeField()'));

  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes("import { FieldDialog } from './FieldDialog.tsx'"));
  assert.ok(chrome.includes('{state.field ? <FieldDialog onClose={closeField} /> : null}'));

  const app = await readModule('App.tsx');
  assert.equal(app.split('openField').length - 1, 2, 'App imports and hosts the opener');

  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("import { isFieldDialogCommand } from '../cad/field-dialog.ts'"));
  assert.ok(selectors.includes('readonly openField: () => void;'));
  assert.ok(selectors.includes("if (isFieldDialogCommand(text)) return { kind: 'field' };"));
  assert.ok(selectors.includes("case 'field': openField(); break;"));
});

test('the Field catalog keys exist in both languages without a product name', () => {
  const keys = [
    'field.cancel', 'field.category.all', 'field.category.date_time', 'field.category.document',
    'field.category.label', 'field.close', 'field.error.height', 'field.error.not_admitted',
    'field.error.point', 'field.expression.label', 'field.format.first_capital',
    'field.format.label', 'field.format.lowercase', 'field.format.none',
    'field.format.title_case', 'field.format.uppercase', 'field.help',
    'field.insertion.height', 'field.insertion.hint', 'field.insertion.title',
    'field.insertion.x', 'field.insertion.y', 'field.loading', 'field.name.author',
    'field.name.comments', 'field.name.date', 'field.name.keywords', 'field.name.subject',
    'field.name.title', 'field.names.label', 'field.no_document', 'field.ok',
    'field.pending.unavailable', 'field.title', 'field.value.label',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.equal(PRODUCT.test(en[key]), false, `en product name ${key}`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh-CN product name ${key}`);
    const zhPlaceholders = [...zh[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
      .map(match => match[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
      .map(match => match[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }
  assert.equal(en['field.title'], 'Field');
  assert.equal(en['field.category.date_time'], 'Date & Time');
  assert.equal(en['field.format.uppercase'], 'Uppercase');
  assert.equal(en['field.ok'], 'OK');
  assert.equal(en['field.help'], 'Help');
});
