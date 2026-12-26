// Quick Mates follow-up options (Flip Alignment / Lock Rotation).
//
// The pure model is imported and executed; the component and catalogs are
// checked as text like the other selection-toolbar contracts. These follow-ups
// name the real `MATEFLIP` and `MATE LOCKROTATION` router commands and reuse the
// shared `canCommand` admission; the model adds no IPC, storage, selection
// state or dispatch of its own. Flip Alignment follows only parallel; Lock
// Rotation follows coincident, concentric and parallel; tangent and symmetric
// have neither.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  QUICK_MATE_FLIP_ALIGNMENT_ENTRY,
  QUICK_MATE_LOCK_ROTATION_ENTRY,
  nextQuickMateFollowUp,
  quickMateFollowUps,
  quickMateKindOfCommand,
  quickMateSelectionIdentity,
} from '../src/domains/mechanical/selection-quick-mate-options.ts';
import {
  SELECTION_QUICK_MATES_ENTRIES,
  quickMateEntryEnabled,
} from '../src/domains/mechanical/selection-quick-mates.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const MODEL = 'domains/mechanical/selection-quick-mate-options.ts';
const QUICK_MATES_MODEL = 'domains/mechanical/selection-quick-mates.ts';
const COMPONENT = 'domains/mechanical/SelectionQuickMates.tsx';
const CSS = 'domains/mechanical/mechanical-selection-quick-mates.css';
const ICONS = 'icons.tsx';

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function selectorsOf(css) {
  return css
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);
}

test('Flip Alignment follows only parallel; Lock Rotation follows coincident, concentric and parallel; tangent and symmetric offer none', () => {
  const parallel = quickMateFollowUps('parallel');
  assert.deepEqual(
    parallel.map(entry => entry.id),
    [
      'mechanical.selection_toolbar.flip_alignment',
      'mechanical.selection_toolbar.lock_rotation',
    ],
    'the official order is Flip Alignment then Lock Rotation',
  );
  assert.deepEqual(
    parallel.map(entry => entry.command),
    ['MATEFLIP', 'MATE LOCKROTATION'],
  );
  assert.deepEqual(parallel.map(entry => entry.icon), ['align', 'lock']);
  assert.deepEqual(
    parallel.map(entry => entry.labelKey),
    [
      'mechanical.context_toolbar.flip_alignment',
      'mechanical.context_toolbar.lock_rotation',
    ],
  );
  assert.equal(parallel.every(entry => entry.action === undefined), true);
  assert.equal(Object.isFrozen(parallel), true);
  assert.equal(Object.isFrozen(QUICK_MATE_FLIP_ALIGNMENT_ENTRY), true);
  assert.equal(Object.isFrozen(QUICK_MATE_LOCK_ROTATION_ENTRY), true);

  const coincident = quickMateFollowUps('coincident');
  assert.deepEqual(
    coincident.map(entry => entry.id),
    ['mechanical.selection_toolbar.lock_rotation'],
    'the origin-coincident quick mate has no alignment to flip',
  );
  assert.deepEqual(coincident.map(entry => entry.command), ['MATE LOCKROTATION']);

  const concentric = quickMateFollowUps('concentric');
  assert.deepEqual(
    concentric.map(entry => entry.id),
    ['mechanical.selection_toolbar.lock_rotation'],
    'the concentric quick mate offers only Lock Rotation',
  );
  assert.deepEqual(concentric.map(entry => entry.command), ['MATE LOCKROTATION']);

  const tangent = quickMateFollowUps('tangent');
  assert.deepEqual(
    tangent.map(entry => entry.id),
    [],
    'the tangent quick mate has no follow-up option',
  );
  assert.equal(Object.isFrozen(tangent), true);

  const symmetric = quickMateFollowUps('symmetric');
  assert.deepEqual(
    symmetric.map(entry => entry.id),
    [],
    'the symmetric quick mate has no follow-up option',
  );
  assert.equal(Object.isFrozen(symmetric), true);

  const ids = [
    ...quickMateFollowUps('parallel').map(entry => entry.id),
    ...quickMateFollowUps('coincident').map(entry => entry.id),
    ...quickMateFollowUps('concentric').map(entry => entry.id),
    ...quickMateFollowUps('symmetric').map(entry => entry.id),
    ...quickMateFollowUps('tangent').map(entry => entry.id),
  ];
  assert.equal(new Set(ids).size, 2, 'the two follow-ups have distinct ids');
  // The six-row Quick Mates menu itself does not gain the follow-ups.
  assert.deepEqual(
    SELECTION_QUICK_MATES_ENTRIES.map(entry => entry.id),
    [
      'mechanical.selection_toolbar.mate_coincident',
      'mechanical.selection_toolbar.mate_concentric',
      'mechanical.selection_toolbar.mate_parallel',
      'mechanical.selection_toolbar.mate_symmetric',
      'mechanical.selection_toolbar.mate_tangent',
      'mechanical.selection_toolbar.more_mates',
    ],
    'the six-row Quick Mates menu itself does not gain the follow-ups',
  );
});

test('the follow-up icons already exist in the shared icon set', async () => {
  const icons = stripComments(await readModule(ICONS));
  for (const name of [
    QUICK_MATE_FLIP_ALIGNMENT_ENTRY.icon,
    QUICK_MATE_LOCK_ROTATION_ENTRY.icon,
  ]) {
    assert.match(icons, new RegExp(`\\b${name}:\\s`), `${name} is an existing icon name`);
  }
});

test('the follow-up rows reuse shared canCommand admission and never dispatch while disabled', async () => {
  const calls = [];
  const shell = {
    canCommand(command) {
      calls.push(command);
      return command === 'MATEFLIP';
    },
  };
  assert.equal(quickMateEntryEnabled(QUICK_MATE_FLIP_ALIGNMENT_ENTRY, shell), true);
  assert.equal(quickMateEntryEnabled(QUICK_MATE_LOCK_ROTATION_ENTRY, shell), false);
  assert.deepEqual(calls, ['MATEFLIP', 'MATE LOCKROTATION']);
  assert.equal(quickMateEntryEnabled(QUICK_MATE_LOCK_ROTATION_ENTRY, { canCommand: () => false }), false);

  const component = stripComments(await readModule(COMPONENT));
  assert.ok(component.includes('const enabled = quickMateEntryEnabled(entry, shell);'));
  assert.ok(component.includes('aria-disabled={enabled ? undefined : \'true\'}'));
  const guardAt = component.indexOf('if (!enabled || entry.command === undefined) return;');
  const dispatchAt = component.indexOf('shell.runCommand(entry.command);');
  assert.ok(guardAt > 0, 'the follow-up guard exists');
  assert.ok(dispatchAt > guardAt, 'a disabled follow-up returns before the shared dispatch');
  assert.equal(component.includes(' disabled='), false, 'disabled state uses aria-disabled, not a disabled button attribute');
});

test('quickMateKindOfCommand maps only the five real Quick Mates commands', () => {
  assert.equal(quickMateKindOfCommand('MATE COINCIDENT'), 'coincident');
  assert.equal(quickMateKindOfCommand('MATE CONCENTRIC'), 'concentric');
  assert.equal(quickMateKindOfCommand('MATE PARALLEL'), 'parallel');
  assert.equal(quickMateKindOfCommand('MATE SYMMETRIC'), 'symmetric');
  assert.equal(quickMateKindOfCommand('MATE TANGENT'), 'tangent');
  for (const other of ['MATE', 'MATE DISTANCE', 'MATEFLIP', 'MATE LOCKROTATION', '']) {
    assert.equal(quickMateKindOfCommand(other), null);
  }
});

test('the selection identity reuses the single-selection breadcrumb helper and clears on empty or changes', () => {
  const single = {
    count: 1,
    rows: [
      { key: 'id', value: '7' },
      { key: 'type', value: 'AcDbLine' },
    ],
  };
  assert.equal(quickMateSelectionIdentity(single), 'AcDbLine\u00007');
  assert.equal(quickMateSelectionIdentity({ count: 1, rows: [{ key: 'id', value: '7' }] }), '\u00007');
  assert.equal(
    quickMateSelectionIdentity({ count: 1, rows: [{ key: 'type', value: 'AcDbCircle' }] }),
    'AcDbCircle\u0000',
  );
  assert.equal(quickMateSelectionIdentity({ count: 0, rows: [] }), null, 'an empty selection has no identity');
  assert.equal(quickMateSelectionIdentity(null), null);
  assert.equal(quickMateSelectionIdentity(undefined), null);
  assert.equal(quickMateSelectionIdentity({ count: 1, rows: [] }), null, 'a single object with no id/type cannot be tracked');
  assert.equal(
    quickMateSelectionIdentity({
      count: 2,
      rows: [
        { key: 'id', value: '7' },
        { key: 'type', value: 'AcDbLine' },
      ],
    }),
    null,
    'a multi selection is not the single quick-mate context',
  );
  const otherType = {
    count: 1,
    rows: [
      { key: 'id', value: '7' },
      { key: 'type', value: 'AcDbCircle' },
    ],
  };
  assert.notEqual(quickMateSelectionIdentity(single), quickMateSelectionIdentity(otherType));
});

test('nextQuickMateFollowUp records a dispatch, keeps the same identity and clears on change or empty', () => {
  const first = nextQuickMateFollowUp(null, 'AcDbLine\u00007', 'parallel');
  assert.deepEqual(first, { kind: 'parallel', selectionIdentity: 'AcDbLine\u00007' });
  assert.equal(Object.isFrozen(first), true);
  assert.equal(nextQuickMateFollowUp(first, 'AcDbLine\u00007', null), first, 'the same selection keeps the state');
  assert.equal(nextQuickMateFollowUp(first, 'AcDbLine\u00008', null), null, 'a changed selection clears it');
  assert.equal(nextQuickMateFollowUp(first, null, null), null, 'an empty selection clears it');
  assert.equal(nextQuickMateFollowUp(first, null, 'coincident'), null, 'no identity records nothing');
  assert.equal(nextQuickMateFollowUp(null, 'AcDbLine\u00007', null), null);
  assert.deepEqual(
    nextQuickMateFollowUp(first, 'AcDbLine\u00007', 'coincident'),
    { kind: 'coincident', selectionIdentity: 'AcDbLine\u00007' },
    'a newer quick mate on the same selection updates the kind',
  );
  assert.deepEqual(
    nextQuickMateFollowUp(first, 'AcDbLine\u00008', 'parallel'),
    { kind: 'parallel', selectionIdentity: 'AcDbLine\u00008' },
    'a dispatch on a new selection records the new identity',
  );
});

test('both catalogs carry the requested follow-up and preference copy and keep the same key set', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(
    zh['mechanical.context_toolbar.show_flip_alignment_lock_rotation'],
    '快速配合后显示翻转对齐和锁定旋转',
  );
  assert.equal(
    en['mechanical.context_toolbar.show_flip_alignment_lock_rotation'],
    'Show flip alignment and lock rotation after quick mates',
  );
  assert.equal(zh['mechanical.context_toolbar.flip_alignment'], '翻转对齐');
  assert.equal(en['mechanical.context_toolbar.flip_alignment'], 'Flip Alignment');
  assert.equal(zh['mechanical.context_toolbar.lock_rotation'], '锁定旋转');
  assert.equal(en['mechanical.context_toolbar.lock_rotation'], 'Lock Rotation');
  for (const entry of [
    ...quickMateFollowUps('parallel'),
    ...quickMateFollowUps('coincident'),
    ...quickMateFollowUps('concentric'),
    ...quickMateFollowUps('symmetric'),
    ...quickMateFollowUps('tangent'),
  ]) {
    for (const catalog of [zh, en]) {
      const value = catalog[entry.labelKey];
      assert.equal(typeof value, 'string');
      assert.ok(value.length > 0);
    }
  }
});

test('the follow-up model and component add no IPC, storage, selector model or second dispatch path', async () => {
  const model = stripComments(await readModule(MODEL));
  const component = stripComments(await readModule(COMPONENT));
  for (const [name, source] of [['model', model], ['component', component]]) {
    for (const banned of [
      '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest',
      'cad_', 'cad_command', 'queueCadCommand',
    ]) {
      assert.equal(source.includes(banned), false, `${name} must not add ${banned}`);
    }
  }
  assert.equal(model.includes('runCommand'), false, 'the model dispatches nothing');
  assert.equal(model.includes('invoke'), false, 'the model performs no IPC');
  assert.equal(model.includes('React'), false, 'the model stays pure');
  assert.equal(model.includes('window'), false, 'the model has no DOM/global reference');
  assert.equal(model.includes('document'), false, 'the model has no DOM/global reference');
  assert.ok(model.includes("from './selection-breadcrumb.ts';"), 'the selection identity comes from the existing helper module');
  assert.equal(model.includes('selectionCount('), false, 'the model does not invent a second selection count');
  assert.ok(component.includes("from './selection-quick-mate-options.ts';"));
  assert.ok(component.includes('quickMateFollowUps(followUp.kind)'));
  assert.ok(component.includes('shell.runCommand(entry.command);'));
  assert.equal(component.split('shell.runCommand(').length - 1, 2);
});

test('the stylesheet stays mechanical-scoped and the touched files stay within the size gate', async () => {
  const css = await readModule(CSS);
  const selectors = selectorsOf(css);
  assert.ok(selectors.length >= 2);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(':root[data-domain="mechanical"]'), `unscoped selector: ${part.trim()}`);
      assert.ok(part.includes('.sw-breadcrumbs__quick-mates'), `not the quick-mates wrapper: ${part.trim()}`);
    }
  }
  assert.ok(css.includes('.sw-breadcrumbs__quick-mates .sw-breadcrumbs__tool'));

  const files = [
    ['selection-quick-mate-options.ts', await readModule(MODEL)],
    ['selection-quick-mates.ts', await readModule(QUICK_MATES_MODEL)],
    ['SelectionQuickMates.tsx', await readModule(COMPONENT)],
    ['mechanical-selection-quick-mates.css', css],
    ['mechanical-quick-mate-options.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
    ['mechanical-selection-quick-mates.test.ts', await readFile(new URL('./mechanical-selection-quick-mates.test.ts', import.meta.url), 'utf8')],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} has ${lines} lines`);
  }
});
