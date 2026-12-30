// Drawing Units / Direction Control / Drawing Properties dialog audit.
//
// These three document-settings dialogs project host status and write only the
// existing typed commands (`UNITS ...`, `UNITS ANGLE DIRECTION ...`,
// `DWGPROPS ...`). This suite pins the focus/escape/nested-dialog mechanics,
// role and described-by wiring, exact command mapping, validation/disabled
// states, cancel-vs-apply semantics, source hygiene (no I/O, status writes,
// hardcoded copy or product names), catalog-key closure (no new keys), scoped
// CSS, narrow-window scrolling and >=22px touch targets. It is a source/pure-
// model audit: no DOM mount and no compile/test command is run by the suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  ANGLE_FORMAT_COMMANDS,
  ANGLE_FORMAT_TOKENS,
  LENGTH_FORMAT_TOKENS,
  PRECISION_OPTIONS,
  formatBaseDegrees,
  unitsDialogPlan,
  unitsDraft,
  unitsDraftErrorKey,
} from '../src/cad/units-dialog.ts';
import {
  BASE_ANGLE_OPTIONS,
  directionDraft,
  directionPlan,
  directionDraftErrorKey,
  directionDegreesText,
  presetDegreesLabel,
} from '../src/cad/units-direction.ts';
import {
  DRAWING_PROPERTY_FIELDS,
  DRAWING_PROPERTY_GENERAL_ATTRIBUTES,
  DRAWING_PROPERTY_GENERAL_FIELDS,
  DRAWING_PROPERTY_STATISTICS_FIELDS,
  DRAWING_PROPERTY_SUMMARY_PENDING_FIELDS,
  DRAWING_PROPERTY_TABS,
  customPropertyCommand,
  drawingPropertiesPlan,
  drawingPropertiesSnapshot,
  drawingPropertyCommand,
  drawingPropertyFieldKey,
  drawingPropertyLabelKey,
  drawingPropertyTabLabelKey,
} from '../src/properties/drawing-properties.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|2024)\b/i;
const IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b|host\/invoke/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX)\b/;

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

/** Every comma-separated selector in a stylesheet, normalized to one space. */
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

/** All declarations belonging to rules that contain `selector` in their list. */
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

function functionBlock(source, startNeedle, endNeedle) {
  const start = source.indexOf(startNeedle);
  assert.ok(start >= 0, `missing ${startNeedle}`);
  const end = source.indexOf(endNeedle, start + startNeedle.length);
  assert.ok(end > start, `missing ${endNeedle} after ${startNeedle}`);
  return source.slice(start, end);
}

const baseUnits = {
  lengthUnit: 'mm',
  lengthFormat: 'decimal',
  lengthPrecision: 4,
  angleFormat: 'decimal_degrees',
  anglePrecision: 4,
  angleBaseDegrees: 0,
  angleClockwise: false,
};

test('the dialog fields map to the exact existing UNITS / DWGPROPS commands', () => {
  const draft = unitsDraft(baseUnits);
  assert.deepEqual(unitsDialogPlan(baseUnits, draft), {
    commands: [], errorKey: null, changed: false,
  });
  assert.deepEqual(
    unitsDialogPlan(baseUnits, { ...draft, lengthPrecision: '2' }),
    { commands: ['UNITS mm 2'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    unitsDialogPlan(baseUnits, { ...draft, lengthFormat: 'architectural' }),
    { commands: ['UNITS LENGTH architectural'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    unitsDialogPlan(baseUnits, { ...draft, angleFormat: 'degrees_minutes_seconds', anglePrecision: '3' }),
    { commands: ['UNITS ANGLE dms 3'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    unitsDialogPlan(baseUnits, { ...draft, angleClockwise: true }),
    { commands: ['UNITS ANGLE DIRECTION east CW'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    unitsDialogPlan(baseUnits, { ...draft, directionPreset: 'south' }),
    { commands: ['UNITS ANGLE DIRECTION south CCW'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    unitsDialogPlan(baseUnits, { ...draft, directionPreset: 'other', directionDegrees: '45.5' }),
    { commands: ['UNITS ANGLE DIRECTION other 45.5 CCW'], errorKey: null, changed: true },
  );
  assert.deepEqual(ANGLE_FORMAT_COMMANDS, {
    decimal_degrees: 'decimal',
    degrees_minutes_seconds: 'dms',
    gradians: 'gradians',
    radians: 'radians',
    surveyors_units: 'surveyors',
  });
  assert.deepEqual([...PRECISION_OPTIONS], [0, 1, 2, 3, 4, 5, 6, 7, 8]);
  assert.deepEqual([...LENGTH_FORMAT_TOKENS], [
    'scientific', 'decimal', 'engineering', 'architectural', 'fractional',
  ]);
  assert.deepEqual([...ANGLE_FORMAT_TOKENS], [
    'decimal_degrees', 'degrees_minutes_seconds', 'gradians', 'radians', 'surveyors_units',
  ]);
  assert.equal(unitsDraftErrorKey({ ...draft, lengthPrecision: '9' }), 'units_dialog.error.precision');
  assert.equal(
    unitsDraftErrorKey({ ...draft, directionPreset: 'other', directionDegrees: 'abc' }),
    'units_dialog.error.base_angle',
  );
  const legacy = { ...baseUnits };
  delete legacy.lengthUnit;
  const legacyDraft = unitsDraft(legacy);
  assert.equal(
    unitsDialogPlan(legacy, { ...legacyDraft, lengthPrecision: '2' }).errorKey,
    'units_dialog.error.unit_required',
  );
  assert.equal(formatBaseDegrees(-0), '0');

  const direction = directionDraft(baseUnits);
  assert.deepEqual(direction, { preset: 'east', degrees: '0' });
  assert.deepEqual(directionPlan(baseUnits, direction), {
    command: null, errorKey: null, changed: false, baseDegrees: 0,
  });
  assert.deepEqual(directionPlan(baseUnits, { preset: 'north', degrees: '90' }), {
    command: 'UNITS ANGLE DIRECTION north CCW', errorKey: null, changed: true, baseDegrees: 90,
  });
  assert.deepEqual(directionPlan({ ...baseUnits, angleClockwise: true }, { preset: 'other', degrees: '45.5' }), {
    command: 'UNITS ANGLE DIRECTION other 45.5 CW', errorKey: null, changed: true, baseDegrees: 45.5,
  });
  assert.equal(directionDraftErrorKey({ preset: 'other', degrees: 'Infinity' }), 'units_direction.error.angle');
  assert.equal(directionDegreesText({ preset: 'other', degrees: ' 45.50 ' }), '45.5');
  assert.equal(presetDegreesLabel('north'), '90.00');
  assert.deepEqual(BASE_ANGLE_OPTIONS.map(option => option.preset), ['east', 'north', 'west', 'south']);

  assert.equal(drawingPropertyCommand('title', ' Plan A '), 'DWGPROPS TITLE Plan A');
  assert.equal(drawingPropertyCommand('comments', ''), 'DWGPROPS COMMENTS ""');
  assert.equal(drawingPropertyCommand('author', 'a"b'), null);
  assert.equal(customPropertyCommand('Project Name', ' North '), 'DWGPROPS CUSTOM "Project Name" North');
  assert.equal(customPropertyCommand('Project', ''), 'DWGPROPS CUSTOM Project ""');
  const snapshot = drawingPropertiesSnapshot({
    documentProperties: {
      title: 'Plan A', author: null, subject: null, keywords: null, comments: null,
      custom: [{ name: 'Project', value: 'North' }],
    },
  });
  const plan = drawingPropertiesPlan(snapshot, {
    fields: { ...snapshot.fields, title: 'Plan B', author: 'A. Drafter' },
    customValues: { Project: 'South' },
    added: [{ name: 'Client', value: 'ACME' }],
    removed: [],
  });
  assert.deepEqual(plan, {
    lines: [
      'DWGPROPS TITLE Plan B',
      'DWGPROPS AUTHOR A. Drafter',
      'DWGPROPS CUSTOM Project South',
      'DWGPROPS CUSTOM Client ACME',
    ],
    errorKey: null,
  });
  assert.deepEqual(drawingPropertiesPlan(snapshot, {
    fields: { ...snapshot.fields, title: 'Bad "quote"' },
    customValues: {}, added: [], removed: [],
  }), { lines: [], errorKey: 'drawing_properties.error.quotes' });
});

test('dialog sources stay host-projected, read-only of status and free of I/O or hardcoded copy', async () => {
  const files = [
    'components/UnitsDialog.tsx',
    'components/UnitsDirectionDialog.tsx',
    'components/DrawingPropertiesDialog.tsx',
    'components/units-dialog.css',
    'components/drawing-properties.css',
  ];
  for (const file of files) {
    const source = await readModule(file);
    assert.equal(CJK.test(source), false, `${file}: hardcoded CJK`);
    assert.equal(PRODUCT.test(stripComments(source)), false, `${file}: product name in shipped copy`);
    assert.equal(DEV_NOTE.test(source), false, `${file}: development note marker`);
    if (file.endsWith('.tsx')) {
      assert.equal(IO.test(source), false, `${file}: direct I/O or storage`);
      assert.equal(STATUS_WRITE.test(source), false, `${file}: shell.status write`);
      assert.equal(source.includes('setShell'), false, `${file}: shell store mutation`);
    }
  }
  const units = await readModule('components/UnitsDialog.tsx');
  const direction = await readModule('components/UnitsDirectionDialog.tsx');
  const drawing = await readModule('components/DrawingPropertiesDialog.tsx');
  assert.ok(units.includes("import './units-dialog.css'"));
  assert.ok(units.includes("import { UnitsDirectionDialog } from './UnitsDirectionDialog.tsx'"));
  assert.ok(drawing.includes("import './drawing-properties.css'"));
  assert.ok(units.includes('await shell.submitCommand(line)'));
  assert.ok(direction.includes('await shell.submitCommand(command)'));
  assert.ok(drawing.includes('await shell.submitCommand(line)'));
});

test('all catalog keys used by the three dialogs exist in both locales without new namespaces', async () => {
  const units = stripComments(await readModule('components/UnitsDialog.tsx'));
  const direction = stripComments(await readModule('components/UnitsDirectionDialog.tsx'));
  const drawing = stripComments(await readModule('components/DrawingPropertiesDialog.tsx'));

  const unitsKeys = new Set(literalKeys(units));
  for (const token of LENGTH_FORMAT_TOKENS) unitsKeys.add(`units_dialog.length_format.${token}`);
  for (const token of ANGLE_FORMAT_TOKENS) unitsKeys.add(`units_dialog.angle_format.${token}`);
  for (const key of [
    'units_dialog.error.precision', 'units_dialog.error.base_angle', 'units_dialog.error.unit_required',
  ]) unitsKeys.add(key);
  for (const key of unitsKeys) {
    assert.ok(
      key.startsWith('units_dialog.') || key.startsWith('dialog.options.'),
      `unexpected key namespace ${key}`,
    );
  }

  const directionKeys = new Set(literalKeys(direction));
  for (const option of BASE_ANGLE_OPTIONS) directionKeys.add(`units_dialog.direction.${option.preset}`);
  directionKeys.add('units_dialog.direction.other');
  directionKeys.add('units_direction.error.angle');
  for (const key of directionKeys) {
    assert.ok(
      key.startsWith('units_dialog.') || key.startsWith('units_direction.')
        || key.startsWith('dialog.options.'),
      `unexpected key namespace ${key}`,
    );
  }

  const drawingKeys = new Set(literalKeys(drawing));
  for (const tab of DRAWING_PROPERTY_TABS) drawingKeys.add(drawingPropertyTabLabelKey(tab));
  for (const field of DRAWING_PROPERTY_FIELDS) drawingKeys.add(drawingPropertyFieldKey(field));
  for (const field of [
    ...DRAWING_PROPERTY_GENERAL_FIELDS,
    ...DRAWING_PROPERTY_GENERAL_ATTRIBUTES,
    ...DRAWING_PROPERTY_STATISTICS_FIELDS,
    ...DRAWING_PROPERTY_SUMMARY_PENDING_FIELDS,
    'attributes',
  ]) drawingKeys.add(drawingPropertyLabelKey(field));
  drawingKeys.add('drawing_properties.error.quotes');
  drawingKeys.add('drawing_properties.error.name_invalid');
  for (const key of drawingKeys) {
    assert.ok(
      key.startsWith('drawing_properties.') || key.startsWith('dialog.options.'),
      `unexpected key namespace ${key}`,
    );
  }

  const allKeys = new Set([...unitsKeys, ...directionKeys, ...drawingKeys]);
  assert.ok(allKeys.size > 0);
  for (const catalog of [zh, en]) {
    for (const key of allKeys) {
      assert.equal(typeof catalog[key], 'string', `missing catalog key ${key}`);
      assert.ok(catalog[key].trim().length > 0, `empty catalog key ${key}`);
    }
  }
});

test('each dialog traps Tab, closes on Escape, restores focus and blocks close while busy', async () => {
  const units = await readModule('components/UnitsDialog.tsx');
  const direction = await readModule('components/UnitsDirectionDialog.tsx');
  const drawing = await readModule('components/DrawingPropertiesDialog.tsx');
  for (const [label, source, heading] of [
    ['UnitsDialog', units, 'units-dialog-heading'],
    ['UnitsDirectionDialog', direction, 'units-direction-heading'],
    ['DrawingPropertiesDialog', drawing, 'drawing-properties-heading'],
  ]) {
    assert.ok(source.includes('role="dialog"'), `${label}: dialog role`);
    assert.ok(source.includes('aria-modal="true"'), `${label}: modal`);
    assert.ok(source.includes(`aria-labelledby="${heading}"`), `${label}: labelledby`);
    assert.ok(source.includes(`id="${heading}"`), `${label}: heading id`);
    assert.ok(source.includes('aria-describedby='), `${label}: describedby`);
    assert.ok(source.includes('tabIndex={-1}'), `${label}: fallback focus target`);
    assert.ok(source.includes("event.key !== 'Tab'"), `${label}: Tab trap`);
    assert.ok(source.includes('event.shiftKey'), `${label}: reverse Tab trap`);
    assert.ok(source.includes('first.focus()') && source.includes('last.focus()'), `${label}: wrap focus`);
    assert.ok(source.includes('node.focus()'), `${label}: empty focus fallback`);
    assert.ok(source.includes('document.activeElement instanceof HTMLElement'), `${label}: captures opener`);
    assert.ok(source.includes('document.contains(target)'), `${label}: restore only mounted opener`);
    assert.ok(source.includes('target.focus({ preventScroll: true })'), `${label}: restores focus`);
    assert.ok(source.includes("window.addEventListener('keydown', onKeyDown, true)"), `${label}: capture keydown`);
    assert.ok(source.includes("if (event.key === 'Escape')"), `${label}: Escape`);
    assert.ok(source.includes('event.preventDefault()'), `${label}: Escape default prevented`);
    assert.ok(source.includes('event.stopPropagation()'), `${label}: Escape stopped`);
    assert.ok(source.includes('!busy'), `${label}: backdrop ignores pointer while busy`);
    assert.ok((source.match(/disabled=\{busy\}/g) ?? []).length >= 2, `${label}: close/cancel disabled while busy`);
  }
  assert.ok(units.includes('if (event.key !== \'Tab\' || directionOpen) return;'),
    'parent Tab trap stands down for the nested Direction dialog');
  assert.ok(units.includes('if (directionOpen || busy) return;'),
    'parent Escape delegates to the nested Direction dialog');
  assert.ok(units.includes('ref={initialRef}'), 'Units focuses its first real field on open');
  assert.ok(direction.includes('ref={index === 0 ? initialRef : undefined}'),
    'Direction Control focuses its first real preset on open');
  assert.ok(direction.includes('ref={dialogRef}'), 'Direction Control keeps a fallback focus target');
  assert.ok(drawing.includes('firstRef.current?.focus?.({ preventScroll: true })'),
    'Drawing Properties focuses the Title field on open');
  assert.ok(drawing.includes('[data-testid="add-custom-property"]'),
    'parent traps Tab inside the nested Add Custom Property dialog');
  assert.ok(drawing.includes('addButtonRef.current'), 'focus returns to Add... after the nested dialog closes');
  assert.ok(drawing.includes("if (event.key === 'ArrowRight')"));
  assert.ok(drawing.includes("if (event.key === 'ArrowLeft')"));
  assert.ok(drawing.includes("if (event.key === 'Home')"));
  assert.ok(drawing.includes("if (event.key === 'End')"));
});

test('OK applies and closes, Cancel discards, and validation blocks writes with alert roles', async () => {
  const units = await readModule('components/UnitsDialog.tsx');
  const direction = await readModule('components/UnitsDirectionDialog.tsx');
  const drawing = await readModule('components/DrawingPropertiesDialog.tsx');

  const unitsApply = functionBlock(units, 'async function apply', 'const disabled =');
  const unchanged = unitsApply.slice(
    unitsApply.indexOf('if (!plan.changed)'),
    unitsApply.indexOf('setBusy(true)'),
  );
  assert.ok(unchanged.includes('onClose();'), 'unchanged OK closes without a write');
  assert.equal(unchanged.includes('submitCommand'), false);
  const unitsSubmit = unitsApply.indexOf('await shell.submitCommand(line)');
  assert.ok(unitsApply.indexOf('onClose();', unitsSubmit) > unitsSubmit,
    'changed OK closes after the command loop succeeds');
  const unitsCatch = unitsApply.slice(
    unitsApply.indexOf('catch (reason)'),
    unitsApply.indexOf('finally'),
  );
  assert.ok(unitsCatch.includes("setError(t('units_dialog.error.failed'"));
  assert.equal(unitsCatch.includes('onClose'), false, 'failed write keeps the dialog open');
  assert.ok(units.includes('role="alert"'));
  assert.ok(units.includes('id="units-dialog-plan-error"'));
  assert.ok(units.includes('id="units-dialog-error"'));
  assert.ok(units.includes("aria-describedby={describedBy.length > 0 ? describedBy : undefined}"));
  assert.ok(units.includes('role="status"'));
  assert.ok(units.includes('disabled={disabled || !plan || plan.errorKey !== null}'));
  assert.ok(units.includes('if (directionOpen || busy) return;'));
  assert.ok(units.includes('units-dialog-plan-error') && units.includes('units-dialog-error'));

  const directionApply = functionBlock(direction, 'async function apply', 'const disabled =');
  assert.ok(directionApply.includes(
    'if (!plan || !plan.changed || plan.errorKey !== null || plan.command === null || busy) return;',
  ));
  const directionSubmit = directionApply.indexOf('await shell.submitCommand(command)');
  assert.ok(directionApply.indexOf('onApplied?.(', directionSubmit) > directionSubmit);
  assert.ok(directionApply.indexOf('onClose();', directionSubmit) > directionSubmit);
  const directionCatch = directionApply.slice(
    directionApply.indexOf('catch (reason)'),
    directionApply.indexOf('finally'),
  );
  assert.ok(directionCatch.includes("t('units_direction.error.failed'"));
  assert.equal(directionCatch.includes('onClose'), false);
  assert.ok(direction.includes('role="alert"'));
  assert.ok(direction.includes('id="units-direction-plan-error"'));
  assert.ok(direction.includes('id="units-direction-error"'));
  assert.ok(direction.includes('aria-describedby={describedBy.length > 0 ? describedBy : undefined}'));
  assert.ok(direction.includes('role="status"'));
  assert.ok(direction.includes('disabled={disabled || !plan || !plan.changed || plan.errorKey !== null}'));
  assert.ok(direction.includes("disabled={disabled || activeDraft.preset !== 'other'}"));

  const drawingSubmit = functionBlock(drawing, 'async function submit', 'const disabled =');
  assert.ok(drawingSubmit.includes("if (plan.errorKey !== null)"));
  assert.ok(drawingSubmit.includes('setError(t(plan.errorKey));'));
  assert.ok(drawingSubmit.includes('if (plan.lines.length === 0)'));
  const drawingLines = drawingSubmit.indexOf('for (const line of plan.lines)');
  assert.ok(drawingSubmit.indexOf('onClose();', drawingLines) > drawingLines,
    'changed OK closes after the write loop');
  const drawingCatch = drawingSubmit.slice(
    drawingSubmit.indexOf('catch (reason)'),
    drawingSubmit.indexOf('finally'),
  );
  assert.ok(drawingCatch.includes("t('drawing_properties.error.failed'"));
  assert.equal(drawingCatch.includes('onClose'), false);
  assert.ok(drawing.includes('role="alert"'));
  assert.ok(drawing.includes('id="drawing-properties-error"'));
  assert.ok(drawing.includes('id="drawing-properties-hint"'));
  assert.ok(drawing.includes("aria-describedby={error !== null"));
  assert.ok(drawing.includes('role="status"'));
  assert.ok(drawing.includes('role="tablist"'));
  assert.ok(drawing.includes('role="tab"'));
  assert.ok(drawing.includes('role="tabpanel"'));
  assert.ok(drawing.includes('aria-controls={`drawing-properties-panel-${entry}`}'));
  assert.ok(drawing.includes('aria-selected={selected}'));
  assert.ok(drawing.includes('tabIndex={selected ? 0 : -1}'));
  assert.ok(drawing.includes('aria-pressed={isSelected}'));
  assert.ok(drawing.includes('role="list"'));
  assert.ok(drawing.includes('if (addOpen)'));
  const drawingEscape = functionBlock(
    drawing,
    "if (event.key === 'Escape')",
    "if (event.key !== 'Tab')",
  );
  const addBranch = drawingEscape.indexOf('if (addOpen)');
  const addClose = drawingEscape.indexOf('setAddOpen(false);', addBranch);
  assert.ok(addBranch >= 0 && addClose > addBranch
    && drawingEscape.indexOf('onClose();', addClose) > addClose,
    'Escape closes the nested Add dialog before the parent');
  assert.ok(drawing.includes('disabled={disabled}'));
  assert.ok(drawing.includes('data-pending="true"'));
  assert.ok(drawing.includes('aria-describedby="drawing-properties-help-pending"'));
});

test('dialog stylesheets stay scoped, scroll on narrow cards and keep touch targets >=22px', async () => {
  const unitsCss = await readModule('components/units-dialog.css');
  const drawingCss = await readModule('components/drawing-properties.css');

  for (const selector of selectorsOf(unitsCss)) {
    assert.ok(
      selector.startsWith('.units-dialog') || selector.startsWith('.units-direction')
        || selector === '.scale-list__footer .ui-button',
      `units-dialog.css selector is out of block scope: ${selector}`,
    );
  }
  for (const selector of selectorsOf(drawingCss)) {
    assert.ok(
      selector.startsWith('.drawing-properties') || selector.startsWith('.add-custom-property'),
      `drawing-properties.css selector is out of block scope: ${selector}`,
    );
  }

  const unitsCard = declarationsFor(unitsCss, '.units-dialog');
  assert.equal(unitsCard.width, 'min(350px, calc(100vw - 32px))');
  assert.ok(unitsCss.includes('max-height: calc(100vh - 32px);'));
  assert.ok(unitsCss.includes('max-height: calc(100dvh - 32px);'));
  assert.equal(unitsCard['min-height'], '0');
  assert.equal(unitsCard.overflow, 'hidden');
  const unitsBody = declarationsFor(unitsCss, '.units-dialog__body');
  assert.equal(unitsBody['min-height'], '0');
  assert.equal(unitsBody.flex, '1 1 auto');
  assert.equal(unitsBody['overflow-y'], 'auto');
  assert.equal(unitsBody['overscroll-behavior'], 'contain');

  const directionCard = declarationsFor(unitsCss, '.units-direction');
  assert.equal(directionCard.width, 'min(340px, calc(100vw - 32px))');
  assert.equal(directionCard['min-height'], '0');
  assert.equal(directionCard.overflow, 'hidden');
  assert.equal(declarationsFor(unitsCss, '.units-direction__body')['overflow-y'], 'auto');

  const drawingCard = declarationsFor(drawingCss, '.drawing-properties');
  assert.equal(drawingCard.width, 'min(480px, calc(100vw - 32px))');
  assert.ok(drawingCss.includes('max-height: calc(100vh - 32px);'));
  assert.ok(drawingCss.includes('max-height: calc(100dvh - 32px);'));
  assert.equal(drawingCard['min-height'], '0');
  assert.equal(drawingCard.overflow, 'hidden');
  const drawingBody = declarationsFor(drawingCss, '.drawing-properties__body');
  assert.equal(drawingBody['min-height'], '0');
  assert.equal(drawingBody.flex, '1 1 auto');
  assert.equal(drawingBody['overflow-y'], 'auto');
  assert.equal(drawingBody['overscroll-behavior'], 'contain');
  assert.equal(declarationsFor(drawingCss, '.drawing-properties__tabs')['overflow-x'], 'auto');
  assert.ok(unitsCss.includes('@media (max-width: 360px)'));
  assert.ok(unitsCss.includes('.units-dialog__layout { grid-template-columns: minmax(0, 1fr); }'));
  assert.ok(unitsCss.includes('.units-dialog__footer { grid-template-columns: repeat(2, minmax(0, 1fr)); }'));

  const touch = [
    [unitsCss, '.units-dialog__field select', 'min-height'],
    [unitsCss, '.units-dialog__field input', 'min-height'],
    [unitsCss, '.units-dialog__check', 'min-height'],
    [unitsCss, '.units-dialog__footer .ui-button', 'min-height'],
    [unitsCss, '.units-dialog__head .ui-icon-button', 'min-height'],
    [unitsCss, '.units-dialog__head .ui-icon-button', 'min-width'],
    [unitsCss, '.units-direction__head .ui-icon-button', 'min-height'],
    [unitsCss, '.units-direction__head .ui-icon-button', 'min-width'],
    [unitsCss, '.units-direction__radio', 'min-height'],
    [unitsCss, '.units-direction__angle input', 'min-height'],
    [unitsCss, '.units-direction__footer .ui-button', 'min-height'],
    [drawingCss, '.drawing-properties__tab', 'min-height'],
    [drawingCss, '.drawing-properties__control', 'min-height'],
    [drawingCss, '.drawing-properties__check', 'min-height'],
    [drawingCss, '.drawing-properties__custom-pick', 'min-height'],
    [drawingCss, '.drawing-properties__custom-actions .ui-button', 'min-height'],
    [drawingCss, '.drawing-properties__head .ui-icon-button', 'min-height'],
    [drawingCss, '.drawing-properties__head .ui-icon-button', 'min-width'],
    [drawingCss, '.add-custom-property__field input', 'min-height'],
  ];
  for (const [css, selector, prop] of touch) {
    const value = px(declarationsFor(css, selector)[prop]);
    assert.ok(value >= 22, `${selector} ${prop} is ${value}px, expected >=22px`);
  }
});
