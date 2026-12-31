// Field dialog hardening audit.
//
// The suite reads the dialog, the pure model, the shared modal-focus hook and
// the stylesheet as text and exercises the pure model builders. It pins:
//
//   * the real supported Field category / name / format subset and the exact
//     `FIELD <DATE|DOCUMENT> <name> [FORMAT <fmt>] AT <x> <y> [HEIGHT <h>]`
//     lines, including quoting of date pictures with spaces and commas;
//   * distinct empty / no-document / loading / error / busy states (the dialog
//     is selection-independent and never invents an insertion point);
//   * plain-decimal input validation, the 6-decimal printer limit and the
//     no-silent-rounding rule;
//   * preview truthfulness against the host's AcVar evaluation conventions;
//   * busy close protection (close / Cancel / backdrop / Escape all share one
//     guarded requestClose), button title/aria/disabled wiring, initial focus,
//     focus restoration and the shared Tab/Escape trap;
//   * long-name ellipsis + full-text titles, >=22px touch targets, narrow
//     window stacking and scrolling;
//   * catalog-key closure with no new keys, no CJK/product copy, no extra I/O
//     and no status writes, and a fully scoped stylesheet.
//
// Source and pure-model assertions only: no DOM mount and no compile/test
// command is run by this suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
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

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|Fusion 360|BricsCAD|ZWCAD|GstarCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const EXTRA_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const DIRECT_INVOKE = /\binvoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

const COMPONENTS = {
  dialog: 'components/FieldDialog.tsx',
  model: 'cad/field-dialog.ts',
  css: 'components/field-dialog.css',
  focus: 'components/confirm-focus.ts',
};

const DATE = fieldById('Date');
const TITLE = fieldById('Title');
const AUTHOR = fieldById('Author');
const SUBJECT = fieldById('Subject');
const KEYWORDS = fieldById('Keywords');
const COMMENTS = fieldById('Comments');

function status(overrides = {}) {
  return { documentLabel: 'fixture.dwg', loading: false, ...overrides };
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function selectorsOf(css) {
  const code = stripComments(css);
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
  const code = stripComments(css);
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
  const match = /^(-?[\d.]+)px$/.exec(String(value ?? '').trim());
  return match === null ? Number.NaN : Number(match[1]);
}

function buttonSliceAt(source, textIndex) {
  const start = source.lastIndexOf('<Button', textIndex);
  const end = source.indexOf('</Button>', textIndex);
  return source.slice(start, end);
}

function iconButtonSliceAt(source, textIndex) {
  const start = source.lastIndexOf('<IconButton', textIndex);
  const end = source.indexOf('/>', textIndex) + 2;
  return source.slice(start, end);
}

function functionSlice(source, name) {
  const start = source.indexOf(`function ${name}(`);
  assert.ok(start >= 0, `function ${name} exists`);
  const end = source.indexOf('\n  }', start);
  assert.ok(end > start, `function ${name} closes`);
  return source.slice(start, end);
}

function parseFieldLine(line) {
  assert.ok(line.startsWith('FIELD '), line);
  return ARGUMENT_COMMANDS.FIELD.parse(line.slice('FIELD '.length));
}

test('empty, no-document, loading, error and busy states stay distinct and never fabricate a point', async () => {
  assert.equal(fieldHasDocument(status()), true);
  assert.equal(fieldHasDocument(status({ loading: true })), false);
  assert.equal(fieldHasDocument({ documentLabel: null }), false);
  assert.equal(fieldHasDocument({ documentLabel: '  ' }), false);
  assert.equal(fieldHasDocument({}), false);
  assert.equal(fieldHasDocument(null), false);

  // No reported cursor / text height means an empty draft, not 0/0.
  assert.deepEqual(fieldPointSeed(null), { x: '', y: '' });
  assert.deepEqual(fieldPointSeed(status()), { x: '', y: '' });
  assert.deepEqual(fieldPointSeed(status({ cursorWorld: 'x' })), { x: '', y: '' });
  assert.deepEqual(fieldPointSeed(status({ cursorWorld: [1] })), { x: '', y: '' });
  assert.deepEqual(fieldPointSeed(status({ cursorWorld: [Number.NaN, 2, 0] })), { x: '', y: '2' });
  assert.equal(fieldHeightSeed(null), '');
  assert.equal(fieldHeightSeed(status()), '');
  assert.equal(fieldHeightSeed(status({ currentProperties: { textHeight: 0 } })), '');
  assert.equal(fieldHeightSeed(status({ currentProperties: { textHeight: -2 } })), '');
  assert.equal(fieldHeightSeed(status({ currentProperties: { textHeight: Number.POSITIVE_INFINITY } })), '');
  assert.equal(fieldHeightSeed(status({ currentProperties: { textHeight: '2' } })), '');
  assert.deepEqual(fieldDraftDefaults(null), { x: '', y: '', height: '' });
  assert.deepEqual(fieldDraftDefaults(status()), { x: '', y: '', height: '' });

  // The empty draft is a named refusal, distinct from the height refusal.
  const empty = fieldPlan(DATE, 'yyyy-MM-dd', fieldDraftDefaults(status()));
  assert.deepEqual(empty, { kind: 'refused', reasonKey: 'field.error.point' });
  const badHeight = fieldPlan(DATE, 'yyyy-MM-dd', { x: '1', y: '2', height: '0' });
  assert.deepEqual(badHeight, { kind: 'refused', reasonKey: 'field.error.height' });
  assert.notEqual(empty.reasonKey, badHeight.reasonKey);

  // No document / loading suppress the preview to the neutral placeholder.
  assert.equal(fieldPreviewText(null, TITLE, ''), '----');
  assert.equal(fieldPreviewText(status(), TITLE, ''), '----');
  assert.equal(fieldPreviewText(status({ loading: true, documentProperties: { title: 'Pump' } }), TITLE, ''), '----');
  assert.equal(fieldPreviewText(null, DATE, 'yyyy-MM-dd', new Date(Date.UTC(2001, 11, 13, 8, 16, 48))), '----');

  const plan = fieldPlan(DATE, 'yyyy-MM-dd', { x: '10', y: '20', height: '' });
  assert.equal(fieldOkAllowed(status(), false, plan), true);
  assert.equal(fieldOkAllowed(status(), true, plan), false);
  assert.equal(fieldOkAllowed(status({ loading: true }), false, plan), false);
  assert.equal(fieldOkAllowed({ documentLabel: null }, false, plan), false);
  assert.equal(fieldOkAllowed(null, false, plan), false);
  assert.equal(fieldOkAllowed(status(), false, empty), false);

  const dialog = await readModule(COMPONENTS.dialog);
  // Loading and no-document are separate sentences on one status notice.
  assert.ok(dialog.includes('const loading = shell.status?.loading === true;'));
  assert.ok(dialog.includes("t(loading ? 'field.loading' : 'field.no_document')"));
  assert.ok(dialog.includes('role="status"'));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('id="field-dialog-notice"'));
  assert.ok(dialog.includes('id="field-dialog-refusal"'));
  assert.ok(dialog.includes('id="field-dialog-not-admitted"'));
  assert.ok(dialog.includes('id="field-dialog-host-error"'));
  assert.ok(dialog.includes('aria-describedby={describedBy.length > 0 ? describedBy : undefined}'));
  // Busy/refusal/invalid states are distinct; the host message is kept verbatim.
  assert.ok(dialog.includes('const [busy, setBusy] = useState(false);'));
  assert.ok(dialog.includes("if (busy || !canOk || plan.kind !== 'command') return;"));
  assert.ok(dialog.includes('setBusy(true);'));
  assert.ok(dialog.includes('setError(null);'));
  assert.ok(dialog.includes('setError(reasonText(reason));'));
  assert.ok(dialog.includes("t(plan.reasonKey)"));
  assert.ok(dialog.includes("t('field.error.not_admitted')"));
  // The dialog is selection-independent: it never reads a selection to create.
  assert.equal(/selection/.test(stripComments(dialog)), false, 'no selection state is consulted');
});

test('categories, field names and formats are the real supported subset', () => {
  assert.deepEqual(FIELD_CATEGORY_OPTIONS.map(option => option.id), ['all', 'date_time', 'document']);
  assert.deepEqual(FIELD_CATEGORY_OPTIONS.map(option => option.labelKey), [
    'field.category.all', 'field.category.date_time', 'field.category.document',
  ]);
  for (const option of FIELD_CATEGORY_OPTIONS) {
    assert.equal(typeof en[option.labelKey], 'string', `en ${option.labelKey}`);
    assert.equal(typeof zh[option.labelKey], 'string', `zh-CN ${option.labelKey}`);
    assert.ok(en[option.labelKey].trim().length > 0, `en ${option.labelKey} non-empty`);
    assert.ok(zh[option.labelKey].trim().length > 0, `zh-CN ${option.labelKey} non-empty`);
  }

  assert.deepEqual(FIELD_DEFINITIONS.map(field => field.id), [
    'Date', 'Title', 'Author', 'Subject', 'Keywords', 'Comments',
  ]);
  assert.deepEqual(FIELD_DEFINITIONS.map(field => [field.id, field.category, field.kind]), [
    ['Date', 'date_time', 'date'],
    ['Title', 'document', 'document'],
    ['Author', 'document', 'document'],
    ['Subject', 'document', 'document'],
    ['Keywords', 'document', 'document'],
    ['Comments', 'document', 'document'],
  ]);
  for (const field of FIELD_DEFINITIONS) {
    assert.equal(typeof en[field.nameKey], 'string', `en ${field.nameKey}`);
    assert.equal(typeof zh[field.nameKey], 'string', `zh-CN ${field.nameKey}`);
    assert.ok(en[field.nameKey].trim().length > 0, `en ${field.nameKey} non-empty`);
    assert.ok(zh[field.nameKey].trim().length > 0, `zh-CN ${field.nameKey} non-empty`);
  }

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
  // Unknown names never silently map to a supported one.
  assert.equal(fieldById('Login'), null);
  assert.equal(fieldById('date'), null);
  assert.equal(fieldById('CustomDP.Project'), null);
  assert.equal(fieldById(''), null);

  assert.deepEqual(FIELD_DATE_FORMATS, [
    'yyyy-MM-dd', 'yyyy/MM/dd', 'MM/dd/yyyy', 'M/d/yyyy', 'dd MMM yyyy',
    'dddd, MMMM d, yyyy', 'HH:mm:ss', 'yyyy-MM-dd HH:mm:ss',
  ]);
  assert.deepEqual(fieldFormatOptions(DATE).map(option => option.id), [...FIELD_DATE_FORMATS]);
  assert.deepEqual(
    fieldFormatOptions(DATE).map(option => [option.label, option.labelKey, option.hostFormat]),
    FIELD_DATE_FORMATS.map(format => [format, null, format]),
  );
  assert.deepEqual(fieldFormatOptions(TITLE).map(option => option.id), ['', '%tc1', '%tc2', '%tc3', '%tc4']);
  assert.deepEqual(fieldFormatOptions(TITLE).map(option => option.hostFormat), ['', '%tc1', '%tc2', '%tc3', '%tc4']);
  assert.deepEqual(fieldFormatOptions(TITLE).map(option => option.labelKey), [
    'field.format.none', 'field.format.uppercase', 'field.format.lowercase',
    'field.format.first_capital', 'field.format.title_case',
  ]);
  for (const option of fieldFormatOptions(TITLE)) {
    assert.equal(typeof en[option.labelKey], 'string', `en ${option.labelKey}`);
    assert.equal(typeof zh[option.labelKey], 'string', `zh-CN ${option.labelKey}`);
    assert.equal(option.label, null);
  }
  // No fake date-case or text-picture options leak across kinds.
  assert.equal(fieldFormatOptions(DATE).some(option => option.id.startsWith('%tc')), false);
  assert.equal(fieldFormatOptions(TITLE).some(option => option.id === ''), true);
  assert.equal(fieldFormatOptions(TITLE).some(option => option.labelKey === null), false);

  assert.equal(defaultFieldFormat(DATE), 'yyyy-MM-dd');
  assert.equal(defaultFieldFormat(TITLE), '');
  assert.equal(normalizeFieldFormat(DATE, '%tc1'), 'yyyy-MM-dd');
  assert.equal(normalizeFieldFormat(TITLE, 'yyyy-MM-dd'), '');
  assert.equal(normalizeFieldFormat(DATE, 'yyyy/MM/dd'), 'yyyy/MM/dd');
  assert.equal(normalizeFieldFormat(TITLE, '%tc4'), '%tc4');
});

test('the preview, expression and generated command follow the real host field code', () => {
  const properties = status({
    documentProperties: {
      title: 'Pump Station',
      author: '  lin  ',
      subject: '',
      keywords: 'pump, station',
      comments: 'first draft',
    },
  });
  // Summary values trim whitespace, empty/whitespace/missing is the host's
  // no-value text, and each text case matches the host's `%tcN` conversion.
  assert.equal(fieldPreviewText(properties, TITLE, ''), 'Pump Station');
  assert.equal(fieldPreviewText(properties, AUTHOR, ''), 'lin');
  assert.equal(fieldPreviewText(properties, TITLE, '%tc1'), 'PUMP STATION');
  assert.equal(fieldPreviewText(properties, TITLE, '%tc2'), 'pump station');
  assert.equal(fieldPreviewText(properties, AUTHOR, '%tc3'), 'Lin');
  assert.equal(fieldPreviewText(properties, KEYWORDS, '%tc4'), 'Pump, Station');
  assert.equal(fieldPreviewText(properties, SUBJECT, ''), '----');
  assert.equal(fieldPreviewText(properties, SUBJECT, '%tc1'), '----');
  assert.equal(fieldPreviewText(properties, COMMENTS, '%tc1'), 'FIRST DRAFT');
  assert.equal(fieldPreviewText(status(), TITLE, ''), '----');
  assert.equal(applyDocumentFormat(undefined, '%tc1'), '----');
  assert.equal(applyDocumentFormat(42, ''), '----');
  assert.equal(applyDocumentFormat('  ', '%tc4'), '----');
  assert.equal(applyDocumentFormat('  A  ', ''), 'A');

  const instant = new Date(Date.UTC(2001, 11, 13, 8, 16, 48));
  assert.equal(formatFieldDate(instant, 'yyyy-MM-dd'), '2001-12-13');
  assert.equal(formatFieldDate(instant, 'yyyy/MM/dd'), '2001/12/13');
  assert.equal(formatFieldDate(instant, 'MM/dd/yyyy'), '12/13/2001');
  assert.equal(formatFieldDate(instant, 'M/d/yyyy'), '12/13/2001');
  assert.equal(formatFieldDate(instant, 'dd MMM yyyy'), '13 Dec 2001');
  assert.equal(formatFieldDate(instant, 'dddd, MMMM d, yyyy'), 'Thursday, December 13, 2001');
  assert.equal(formatFieldDate(instant, 'HH:mm:ss'), '08:16:48');
  assert.equal(formatFieldDate(instant, 'yyyy-MM-dd HH:mm:ss'), '2001-12-13 08:16:48');
  assert.equal(formatFieldDate(instant, "'Year' yyyy"), 'Year 2001');
  assert.equal(formatFieldDate(instant, "yyyy'/'MM'/'dd"), '2001/12/13');
  assert.equal(formatFieldDate(instant, 'h tt'), '8 AM');
  assert.equal(fieldPreviewText(properties, DATE, 'yyyy-MM-dd', instant), '2001-12-13');
  for (const format of FIELD_DATE_FORMATS) {
    assert.ok(fieldPreviewText(properties, DATE, format, instant).length > 0, format);
  }

  // The stored field code and the read-only expression.
  assert.equal(fieldCode(DATE, 'yyyy-MM-dd'), '\\AcVar Date \\f "yyyy-MM-dd"');
  assert.equal(fieldCode(TITLE, ''), '\\AcVar Title');
  assert.equal(fieldCode(AUTHOR, '%tc1'), '\\AcVar Author \\f "%tc1"');
  assert.equal(fieldExpression(DATE, 'yyyy-MM-dd'), '%<\\AcVar Date \\f "yyyy-MM-dd">%');
  assert.equal(fieldExpression(TITLE, ''), '%<\\AcVar Title>%');
  assert.equal(fieldExpression(AUTHOR, '%tc1'), '%<\\AcVar Author \\f "%tc1">%');

  // Exact typed lines.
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

  // Date pictures with spaces/commas are quoted so they stay one token; a
  // document case format is a bare token. The local grammar agrees.
  const commaPicture = fieldPlan(DATE, 'dddd, MMMM d, yyyy', { x: '0', y: '0', height: '' });
  assert.deepEqual(commaPicture, {
    kind: 'command',
    command: 'FIELD DATE Date FORMAT "dddd, MMMM d, yyyy" AT 0 0',
  });
  assert.equal(parseFieldLine(commaPicture.command), true);
  assert.equal(ARGUMENT_COMMANDS.FIELD.parse('DATE Date FORMAT "dd MMM yyyy" AT 0 0'), true);
  assert.equal(ARGUMENT_COMMANDS.FIELD.parse('DATE Date FORMAT dd MMM yyyy AT 0 0'), false,
    'an unquoted picture with spaces splits into unknown option words');

  // Every real field × real format combination produces an admitted line.
  for (const field of FIELD_DEFINITIONS) {
    for (const option of fieldFormatOptions(field)) {
      const plan = fieldPlan(field, option.id, { x: '0', y: '0', height: '' });
      assert.equal(plan.kind, 'command', `${field.id} ${option.id}`);
      if (plan.kind === 'command') assert.equal(parseFieldLine(plan.command), true, plan.command);
    }
  }
});

test('typed drafts are validated as plain decimals and never silently rounded', async () => {
  const base = { x: '1', y: '2', height: '' };
  const okDraft = draft => fieldPlan(DATE, 'yyyy-MM-dd', draft);
  assert.deepEqual(okDraft({ x: '+2', y: '.5', height: '5.' }), {
    kind: 'command',
    command: 'FIELD DATE Date FORMAT "yyyy-MM-dd" AT 2 0.5 HEIGHT 5',
  });
  assert.deepEqual(okDraft({ x: '1e3', y: '0', height: '' }), {
    kind: 'command',
    command: 'FIELD DATE Date FORMAT "yyyy-MM-dd" AT 1000 0',
  });
  assert.deepEqual(okDraft({ x: '0.000001', y: '-0', height: '0.000001' }), {
    kind: 'command',
    command: 'FIELD DATE Date FORMAT "yyyy-MM-dd" AT 0.000001 0 HEIGHT 0.000001',
  });
  assert.equal(okDraft({ x: '0', y: '0', height: '' }).kind, 'command');

  for (const bad of [
    '', ' ', 'x', 'NaN', 'Infinity', '-Infinity', '1e309', '0x10', '0b10', '0o7',
    '1_000', '1,5', '0.0000001', '1e-7', '1.23456789',
  ]) {
    assert.deepEqual(
      okDraft({ ...base, x: bad }),
      { kind: 'refused', reasonKey: 'field.error.point' },
      `x ${JSON.stringify(bad)}`,
    );
    assert.deepEqual(
      okDraft({ ...base, y: bad }),
      { kind: 'refused', reasonKey: 'field.error.point' },
      `y ${JSON.stringify(bad)}`,
    );
  }
  for (const bad of ['0', '-1', 'x', 'NaN', 'Infinity', '0.0000001', '1e-7', '0x10']) {
    assert.deepEqual(
      okDraft({ ...base, height: bad }),
      { kind: 'refused', reasonKey: 'field.error.height' },
      `height ${JSON.stringify(bad)}`,
    );
  }
  // An empty height omits HEIGHT entirely; valid point + bad height still blocks.
  const validHeight = okDraft({ x: '1', y: '2', height: '2.5' });
  assert.equal(validHeight.kind, 'command');
  if (validHeight.kind === 'command') assert.ok(validHeight.command.endsWith(' HEIGHT 2.5'));

  // The printer is a plain 6-decimal spelling; overflow never becomes an exponent.
  assert.equal(formatFieldNumber(2.5), '2.5');
  assert.equal(formatFieldNumber(-0), '0');
  assert.equal(formatFieldNumber(Number.NaN), '');
  assert.equal(formatFieldNumber(Number.POSITIVE_INFINITY), '');
  assert.equal(formatFieldNumber(1e21), '');
  assert.equal(formatFieldNumber(1e20), '100000000000000000000');
  assert.equal(formatFieldNumber(1.23456789), '1.234568');
  assert.equal(formatFieldNumber(0.1 + 0.2), '0.3');
  assert.equal(formatFieldNumber(1e-7), '0');

  // Reported seeds feed the plan directly and are admitted.
  const seeded = status({ cursorWorld: [12.5, -3, 0], currentProperties: { textHeight: 2.5 } });
  const seededDraft = fieldDraftDefaults(seeded);
  assert.deepEqual(seededDraft, { x: '12.5', y: '-3', height: '2.5' });
  const seededPlan = fieldPlan(DATE, 'yyyy-MM-dd', seededDraft);
  assert.equal(seededPlan.kind, 'command');
  if (seededPlan.kind === 'command') assert.equal(parseFieldLine(seededPlan.command), true);

  const dialog = await readModule(COMPONENTS.dialog);
  assert.equal((dialog.match(/aria-invalid=/g) ?? []).length, 3);
  assert.equal((dialog.match(/aria-invalid=\{plan\.kind === 'refused' && plan\.reasonKey === 'field\.error\.point' \|\| undefined\}/g) ?? []).length, 2);
  assert.ok(dialog.includes("aria-invalid={plan.kind === 'refused' && plan.reasonKey === 'field.error.height' || undefined}"));
  assert.equal((dialog.match(/inputMode="decimal"/g) ?? []).length, 3);
  assert.equal((dialog.match(/disabled=\{busy\}/g) ?? []).length, 8,
    'category/name/format/point controls plus Close and Cancel are locked while busy');
});

test('busy close, footer actions and OK titles are wired without a second close path', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  // One guarded requestClose behind Escape, backdrop, Close and Cancel.
  assert.ok(dialog.includes('const requestClose = useCallback(() => {'));
  assert.ok(dialog.includes('if (busy) return;'));
  assert.ok(dialog.includes('onClose();'));
  assert.ok(dialog.includes('}, [busy, onClose]);'));
  assert.ok(dialog.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, requestClose);'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  for (const name of ['chooseCategory', 'chooseField', 'chooseFormat', 'setDraftField']) {
    assert.ok(functionSlice(dialog, name).includes('if (busy) return;'), `${name} ignores edits while busy`);
  }

  const closeIndex = dialog.indexOf("label={t('field.close')}");
  const closeSlice = iconButtonSliceAt(dialog, closeIndex);
  assert.ok(closeSlice.includes('title={busy ? t(\'linux.busy\') : t(\'field.close\')}'));
  assert.ok(closeSlice.includes('disabled={busy}'));
  assert.ok(closeSlice.includes('onClick={requestClose}'));
  assert.ok(closeSlice.includes("label={t('field.close')}"));

  const okIndex = dialog.indexOf("t('field.ok')");
  const okSlice = buttonSliceAt(dialog, okIndex);
  assert.ok(okSlice.includes('ref={openWithOk ? initialRef : undefined}'));
  assert.ok(okSlice.includes('disabled={!canOk}'));
  assert.ok(okSlice.includes('title={okTitle}'));
  assert.ok(okSlice.includes('aria-busy={busy || undefined}'));
  assert.ok(okSlice.includes("data-testid=\"field-dialog-ok\""));
  assert.ok(okSlice.includes('onClick={() => { void runCreate(); }}'));

  const cancelIndex = dialog.indexOf("t('field.cancel')");
  const cancelSlice = buttonSliceAt(dialog, cancelIndex);
  assert.ok(cancelSlice.includes('ref={openWithOk ? undefined : initialRef}'));
  assert.ok(cancelSlice.includes('disabled={busy}'));
  assert.ok(cancelSlice.includes("title={busy ? t('linux.busy') : undefined}"));
  assert.ok(cancelSlice.includes('onClick={requestClose}'));

  const helpIndex = dialog.indexOf("t('field.help')");
  const helpSlice = buttonSliceAt(dialog, helpIndex);
  assert.ok(helpSlice.includes('disabled'));
  assert.ok(helpSlice.includes('title={unavailableTitle}'));
  assert.ok(helpSlice.includes('data-testid="field-dialog-help"'));

  // OK title covers no-document/loading, busy, local refusal and admission.
  const okTitleStart = dialog.indexOf('const okTitle = ');
  const okTitleBlock = dialog.slice(okTitleStart, dialog.indexOf('const valueLabel', okTitleStart));
  const noDocumentAt = okTitleBlock.indexOf('!hasDocument');
  const busyAt = okTitleBlock.indexOf('shellBusy');
  const refusedAt = okTitleBlock.indexOf("plan.kind === 'refused'");
  const admittedAt = okTitleBlock.indexOf('!admitted');
  assert.ok(noDocumentAt >= 0 && busyAt > noDocumentAt && refusedAt > busyAt && admittedAt > refusedAt);
  assert.ok(okTitleBlock.includes("t(loading ? 'field.loading' : 'field.no_document')"));
  assert.ok(okTitleBlock.includes("t('linux.busy')"));
  assert.ok(okTitleBlock.includes('t(plan.reasonKey)'));
  assert.ok(okTitleBlock.includes("t('field.error.not_admitted')"));

  // Run sequence: guard, busy, one funnel, verbatim host error, close on success.
  const run = functionSlice(dialog, 'runCreate');
  assert.ok(run.includes("if (busy || !canOk || plan.kind !== 'command') return;"));
  assert.ok(run.includes('setBusy(true);'));
  assert.ok(run.includes('await shell.submitCommand(line);'));
  assert.ok(run.includes('setError(reasonText(reason));'));
  assert.ok(run.includes('setBusy(false);'));
  assert.ok(run.includes('onClose();'));
  assert.ok(run.indexOf('setBusy(true);') < run.indexOf('await shell.submitCommand(line);'));
  assert.ok(run.indexOf('await shell.submitCommand(line);') < run.indexOf('onClose();'));

  // A stale host message clears when the user changes the selection or draft.
  for (const name of ['chooseCategory', 'chooseField', 'chooseFormat', 'setDraftField']) {
    assert.ok(functionSlice(dialog, name).includes('setError(null);'), `${name} clears the old host error`);
  }

  // The dialog root advertises busy alongside the OK button.
  const rootStart = dialog.indexOf('className="field-dialog"');
  const rootSlice = dialog.slice(
    dialog.lastIndexOf('<div', rootStart),
    dialog.indexOf('data-testid="field-dialog"', rootStart),
  );
  assert.ok(rootSlice.includes('aria-busy={busy || undefined}'));
  assert.ok(rootSlice.includes('aria-describedby={describedBy.length > 0 ? describedBy : undefined}'));
  assert.equal(dialog.includes('disabled={!canOk}'), true);
});

test('labels, titles, titles on long values and initial focus use real controls', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const css = await readModule(COMPONENTS.css);

  // Every visible control has an associated label or a section name.
  for (const pair of [
    ['field-dialog-category', 'field.category.label'],
    ['field-dialog-names', 'field.names.label'],
    ['field-dialog-value', 'field.value.label'],
    ['field-dialog-format', 'field.format.label'],
    ['field-dialog-expression', 'field.expression.label'],
    ['field-dialog-x', 'field.insertion.x'],
    ['field-dialog-y', 'field.insertion.y'],
    ['field-dialog-height', 'field.insertion.height'],
  ]) {
    assert.ok(dialog.includes(`htmlFor="${pair[0]}"`), `label for ${pair[0]}`);
    assert.ok(dialog.includes(`id="${pair[0]}"`), `control id ${pair[0]}`);
    assert.ok(dialog.includes(`'${pair[1]}'`), `label key ${pair[1]}`);
  }
  assert.ok(dialog.includes('aria-labelledby="field-dialog-heading"'));
  assert.ok(dialog.includes('<h2 id="field-dialog-heading">'));
  assert.ok(dialog.includes('aria-labelledby="field-dialog-insertion-heading"'));
  assert.ok(dialog.includes('id="field-dialog-insertion-heading"'));
  assert.ok(dialog.includes('aria-label={t(\'field.names.label\')}'));
  assert.ok(dialog.includes('aria-label={t(\'field.format.label\')}'));

  // Read-only previews carry their full value as a title.
  assert.ok(dialog.includes("const valueLabel = t('field.value.label', { field: t(field.nameKey) });"));
  assert.ok(dialog.includes('title={valueLabel}'));
  assert.ok(dialog.includes('title={preview}'));
  assert.ok(dialog.includes('title={expression}'));
  assert.ok(dialog.includes('title={t(entry.nameKey)}'));
  assert.ok(dialog.includes('title={label}'));
  assert.match(dialog, /data-testid="field-dialog-value"[\s\S]{0,200}readOnly/);
  assert.match(dialog, /data-testid="field-dialog-expression"[\s\S]{0,200}readOnly/);
  assert.ok(dialog.includes('spellCheck={false}'));

  // Initial focus: OK when it can submit, else the safe Cancel action.
  assert.ok(dialog.includes('const [openWithOk] = useState(() => canOk);'));
  assert.ok(dialog.includes('ref={openWithOk ? initialRef : undefined}'));
  assert.ok(dialog.includes('ref={openWithOk ? undefined : initialRef}'));
  const hookAt = dialog.indexOf('useConfirmDialogFocus(');
  assert.ok(hookAt >= 0);
  assert.ok(dialog.slice(hookAt, hookAt + 120).includes('dialog: dialogRef'));
  assert.ok(dialog.slice(hookAt, hookAt + 120).includes('initial: initialRef'));

  // Long labels ellipsize; the dialog title already does.
  const label = declarationsFor(css, '.field-dialog__label');
  for (const [property, value] of Object.entries({
    'min-width': '0',
    overflow: 'hidden',
    'text-overflow': 'ellipsis',
    'white-space': 'nowrap',
  })) {
    assert.equal(label[property], value, `.field-dialog__label ${property}`);
  }
  const heading = declarationsFor(css, '.field-dialog__head h2');
  assert.equal(heading['text-overflow'], 'ellipsis');
  assert.equal(heading['white-space'], 'nowrap');
  assert.equal(heading['min-width'], '0');
});

test('focus, Tab containment, Escape, IME guard and restore stay owned by the shared hook', async () => {
  const focus = await readModule(COMPONENTS.focus);
  const dialog = await readModule(COMPONENTS.dialog);

  // The shared hook's mechanics the dialog relies on.
  assert.ok(focus.includes('export function useConfirmDialogFocus'));
  for (const selector of [
    "'button:not([disabled])'", "'[href]'", "'input:not([disabled])'",
    "'select:not([disabled])'", "'textarea:not([disabled])'", "'[tabindex]:not([tabindex=\"-1\"])'",
  ]) {
    assert.ok(focus.includes(selector), `focusable ${selector}`);
  }
  assert.ok(focus.includes('initial.current?.focus({ preventScroll: true });'));
  assert.ok(focus.includes('const target = restoreRef.current;'));
  assert.ok(focus.includes('document.contains(target)'));
  assert.ok(focus.includes('target.focus({ preventScroll: true });'));
  assert.ok(focus.includes("if (event.key === 'Escape')"));
  assert.ok(focus.includes('event.preventDefault();'));
  assert.ok(focus.includes('onCancel();'));
  assert.ok(focus.includes('if (event.isComposing || event.keyCode === 229) return;'));
  assert.ok(focus.includes("if (event.key !== 'Tab' || !node) return;"));
  assert.ok(focus.includes('event.shiftKey && (!inside || active === first)'));
  assert.ok(focus.includes('!event.shiftKey && (!inside || active === last)'));
  assert.ok(focus.includes("window.addEventListener('keydown', onKeyDown);"));
  assert.ok(focus.includes("window.removeEventListener('keydown', onKeyDown);"));

  // The dialog hands the hook a guarded close callback, so Escape cannot
  // dismiss an in-flight write; the dialog owns no second Escape path.
  assert.ok(dialog.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, requestClose);'));
  const requestStart = dialog.indexOf('const requestClose = useCallback(');
  const requestSlice = dialog.slice(requestStart, dialog.indexOf('}, [busy, onClose]);', requestStart));
  assert.ok(requestSlice.includes('if (busy) return;'));
  assert.ok(requestSlice.includes('onClose();'));
  assert.equal(dialog.includes("event.key === 'Escape'"), false, 'Escape has one owner (the hook)');
  assert.equal((dialog.match(/role="dialog"/g) ?? []).length, 1, 'one modal level');
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('tabIndex={-1}'));
  assert.ok(dialog.includes('ref={dialogRef}'));
  assert.ok(dialog.includes('createPortal('));
});

test('sources use only existing catalog keys and add no CJK, product copy, extra I/O or status writes', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const model = await readModule(COMPONENTS.model);
  const css = await readModule(COMPONENTS.css);

  for (const [name, source] of [
    [COMPONENTS.dialog, dialog],
    [COMPONENTS.model, model],
    [COMPONENTS.css, css],
  ]) {
    assert.equal(CJK.test(source), false, `${name}: no hardcoded CJK`);
    assert.equal(PRODUCT.test(source), false, `${name}: no product names`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${name}: no development notes`);
  }
  for (const [name, source] of [[COMPONENTS.dialog, dialog], [COMPONENTS.model, model]]) {
    const code = stripComments(source);
    assert.equal(EXTRA_IO.test(code), false, `${name}: no extra I/O`);
    assert.equal(STATUS_WRITE.test(code), false, `${name}: never writes shell.status`);
    assert.equal(DIRECT_INVOKE.test(code), false, `${name}: no direct invoke()`);
    assert.equal(code.includes('@tauri-apps'), false, `${name}: no Tauri API import`);
    assert.equal(code.includes('cad_status'), false, `${name}: no status write command`);
    assert.equal(code.includes('sendCadCommand'), false, `${name}: no raw command send`);
    assert.equal(code.includes('stepToolParameter'), false, `${name}: no tool-parameter write`);
  }
  // Pure model: no React or DOM.
  assert.equal(model.includes("from 'react'"), false);
  assert.equal(/\b(?:document|window)\./.test(stripComments(model)), false);
  // Writer must be the one command funnel, exactly once.
  assert.equal((stripComments(dialog).match(/shell\.submitCommand\(line\)/g) ?? []).length, 1);
  assert.ok(stripComments(dialog).includes('shell.canCommand(plan.command)'));
  assert.ok(stripComments(dialog).includes('shell.submitCommand(line)'));
  assert.equal(isFieldDialogCommand(' field '), true);
  assert.equal(isFieldDialogCommand('FIELD DATE Date AT 0 0'), false);

  // Every static catalog key referenced by the sources (plus the keys the pure
  // model exports through its option tables) exists in both catalogs with the
  // same placeholders. No new key may be introduced by the dialog.
  const keys = new Set();
  for (const source of [dialog, model]) {
    for (const match of stripComments(source).matchAll(/'([a-z][a-z0-9_]*\.[A-Za-z0-9_.]+)'/g)) {
      if (match[1].startsWith('field.') || match[1].startsWith('linux.')) keys.add(match[1]);
    }
  }
  for (const option of FIELD_CATEGORY_OPTIONS) keys.add(option.labelKey);
  for (const field of FIELD_DEFINITIONS) keys.add(field.nameKey);
  for (const field of [DATE, TITLE]) {
    for (const option of fieldFormatOptions(field)) {
      if (option.labelKey !== null) keys.add(option.labelKey);
    }
  }
  assert.ok(keys.size > 30, 'the source really references the Field catalog rows');

  const placeholders = text => [...String(text).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
    .map(match => match[1]).sort();
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en catalog has ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog has ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is non-empty`);
    assert.equal(PRODUCT.test(en[key]), false, `en ${key} names no product`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh ${key} names no product`);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
  // Every shipped `field.*` row is used by the dialog/model: a new row would
  // show up here as an unreferenced key, so no key was added for this work.
  for (const catalog of [en, zh]) {
    for (const key of Object.keys(catalog)) {
      if (!key.startsWith('field.')) continue;
      assert.ok(keys.has(key), `shipped key ${key} is referenced by the Field dialog`);
    }
  }
});

test('stylesheets stay scoped, scroll on narrow windows and keep >=22px touch targets', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const css = await readModule(COMPONENTS.css);
  assert.ok(dialog.includes("import './field-dialog.css'"));
  assert.ok(dialog.includes('className="field-dialog__backdrop"'));
  assert.ok(dialog.includes('className="field-dialog"'));

  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    assert.ok(selector.startsWith('.field-dialog'), `scoped selector ${selector}`);
  }
  assert.equal(css.includes('@import'), false, 'no global import');
  assert.equal(CJK.test(css), false, 'no CJK in the stylesheet');
  assert.equal(PRODUCT.test(css), false, 'no product names in the stylesheet');

  // Viewport-bounded card; the body owns vertical scrolling.
  const backdrop = declarationsFor(css, '.field-dialog__backdrop');
  assert.equal(backdrop.position, 'fixed');
  assert.equal(backdrop.inset, '0');
  assert.equal(backdrop.padding, '16px');
  const card = declarationsFor(css, '.field-dialog');
  assert.equal(card.width, 'min(602px, calc(100vw - 32px))');
  assert.equal(card['max-height'], 'calc(100dvh - 32px)');
  assert.equal(card['min-height'], '0');
  assert.equal(card.overflow, 'hidden');
  const body = declarationsFor(css, '.field-dialog__body');
  assert.equal(body['min-width'], '0');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  assert.equal(declarationsFor(css, '.field-dialog__columns')['min-width'], '0');
  assert.equal(declarationsFor(css, '.field-dialog__insertion')['min-width'], '0');
  const footer = declarationsFor(css, '.field-dialog__footer');
  assert.equal(footer['flex-wrap'], 'wrap');
  assert.equal(footer['min-width'], '0');
  const pointRow = declarationsFor(css, '.field-dialog__point-row');
  assert.equal(pointRow['flex-wrap'], 'wrap');
  const expressionRow = declarationsFor(css, '.field-dialog__expression-row');
  assert.equal(expressionRow['min-width'], '0');
  // The point/height inputs keep their fixed short width inside the wrapping row.
  assert.equal(declarationsFor(css, '.field-dialog__control--short')['width'], '84px');
  // Narrow windows stack the two columns instead of squeezing them.
  assert.match(
    css,
    /@media \(max-width: 520px\) \{\s*\.field-dialog__columns \{ grid-template-columns: minmax\(0, 1fr\); \}\s*\}/,
  );

  // Touch targets: every button, icon button, input and list row is >=22px.
  const touch = [
    ['.field-dialog .ui-button', 'min-height'],
    ['.field-dialog .ui-icon-button', 'min-width'],
    ['.field-dialog .ui-icon-button', 'min-height'],
    ['.field-dialog__control', 'height'],
    ['.field-dialog__list option', 'min-height'],
    ['.field-dialog__list--formats', 'min-height'],
  ];
  for (const [selector, property] of touch) {
    const value = px(declarationsFor(css, selector)[property]);
    assert.ok(value >= 22, `${selector} ${property} is ${value}px, expected >=22px`);
  }
});
