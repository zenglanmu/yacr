// The mechanical PropertyManager feature-edit round.
//
// The design tree's double click / Edit feature item begins an edit in a
// chrome-local store, which switches the manager strip to the PropertyManager.
// This suite exercises the two pure stores directly (default, subscribe,
// switching, update, cancel, document mismatch), and pins the component,
// dispatcher, stylesheet and catalog wiring by reading the shipped source. No
// DOM, React or host is involved. The keyboard contract is pure and imported
// directly: Enter submits only from a number input, Escape cancels from the
// whole edit root, and busy / IME / handled events do nothing.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  mechanicalManagerSnapshot,
  setMechanicalManager,
  subscribeMechanicalManager,
} from '../src/domains/mechanical/manager-store.ts';
import {
  beginFeatureEdit,
  cancelFeatureEdit,
  clearFeatureEdit,
  discardFeatureEditForDocument,
  failFeatureEdit,
  featureEditForDocument,
  featureEditSnapshot,
  setFeatureEditBusy,
  setFeatureEditError,
  subscribeFeatureEdit,
  updateFeatureEdit,
} from '../src/domains/mechanical/feature-edit-store.ts';
import { propertyKeyboardAction } from '../src/domains/mechanical/property-keyboard.ts';

const COMPONENT = 'domains/mechanical/MechanicalPropertyManager.tsx';
const CSS = 'domains/mechanical/mechanical-property.css';
const ACTIONS = 'domains/mechanical/feature-edit-actions.ts';
const MANAGER_STORE = 'domains/mechanical/manager-store.ts';
const EDIT_STORE = 'domains/mechanical/feature-edit-store.ts';
const KEYBOARD = 'domains/mechanical/property-keyboard.ts';
const TRAY = 'domains/mechanical/tray.ts';
const SLOTS = 'domains/ui/slots.ts';
const TRAY_BODY = 'domains/ui/tray-body.tsx';
const DOMAIN_TRAY = 'domains/ui/DomainTray.tsx';
const TREE = 'domains/mechanical/MechanicalTree.tsx';
const SCOPE = ':root[data-domain="mechanical"]';

function resetStores() {
  cancelFeatureEdit();
  setMechanicalManager('mechanical.tree');
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '');
}

function scopedRules(css) {
  const clean = stripComments(css);
  const rules = [];
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    rules.push({ selector, body: chunk.slice(open + 1) });
  }
  return rules;
}

function blockFor(css, selector) {
  const found = scopedRules(css).find(rule => rule.selector === selector);
  assert.ok(found, `missing rule: ${selector}`);
  return found.body;
}

test('the manager store defaults to the design tree and notifies subscribers', () => {
  resetStores();
  assert.deepEqual(mechanicalManagerSnapshot(), { active: 'mechanical.tree' });

  let calls = 0;
  const unsubscribe = subscribeMechanicalManager(() => { calls += 1; });

  setMechanicalManager('mechanical.properties');
  assert.deepEqual(mechanicalManagerSnapshot(), { active: 'mechanical.properties' });
  assert.equal(calls, 1, 'a real change notifies once');

  const first = mechanicalManagerSnapshot();
  setMechanicalManager('mechanical.properties');
  assert.equal(calls, 1, 'selecting the active manager is a no-op');
  assert.equal(mechanicalManagerSnapshot(), first, 'the snapshot stays referentially stable');

  setMechanicalManager('   ');
  assert.deepEqual(mechanicalManagerSnapshot(), { active: 'mechanical.properties' });
  assert.equal(calls, 1, 'an empty manager id is ignored');

  setMechanicalManager('mechanical.tree');
  assert.equal(calls, 2);

  unsubscribe();
  setMechanicalManager('mechanical.properties');
  assert.equal(calls, 2, 'unsubscribed listeners are not called');
  resetStores();
});

test('beginFeatureEdit stores the real row values and switches to the PropertyManager', () => {
  resetStores();
  assert.equal(featureEditSnapshot().edit, null);

  let calls = 0;
  const unsubscribe = subscribeFeatureEdit(() => { calls += 1; });

  beginFeatureEdit({ document: '/parts/blade.dwg', order: 2, value: 10.5, label: 'Extrude' });

  const edit = featureEditSnapshot().edit;
  assert.ok(edit, 'the edit is live');
  assert.deepEqual(edit, {
    document: '/parts/blade.dwg',
    order: '2',
    value: '10.5',
    label: 'Extrude',
    error: '',
    busy: false,
  });
  assert.equal(calls, 1, 'begin publishes one snapshot');
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.properties');
  assert.deepEqual(featureEditForDocument('/parts/blade.dwg'), edit);
  assert.equal(featureEditForDocument('/parts/other.dwg'), null);
  assert.equal(featureEditForDocument(null), null);
  unsubscribe();
  resetStores();
});

test('a row value of null begins an empty distance and invalid rows are ignored', () => {
  resetStores();
  beginFeatureEdit({ document: 'part.dwg', order: 0, value: null, label: 'Extrude' });
  assert.equal(featureEditSnapshot().edit?.value, '');

  resetStores();
  beginFeatureEdit({ document: '', order: 0, value: 10, label: 'Extrude' });
  assert.equal(featureEditSnapshot().edit, null, 'an empty document is not editable');

  beginFeatureEdit({ document: 'part.dwg', order: -1, value: 10, label: 'Extrude' });
  assert.equal(featureEditSnapshot().edit, null, 'a negative order is not editable');

  beginFeatureEdit({ document: 'part.dwg', order: 2.5, value: 10, label: 'Extrude' });
  assert.equal(featureEditSnapshot().edit, null, 'a non-integer order is not editable');

  beginFeatureEdit({ document: 'part.dwg', order: 0, value: Number.NaN, label: 'Extrude' });
  assert.equal(featureEditSnapshot().edit, null, 'a non-finite distance is not editable');
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.tree', 'a refused begin does not switch');
  resetStores();
});

test('updateFeatureEdit edits the fields, clears the error and respects busy', () => {
  resetStores();
  beginFeatureEdit({ document: 'part.dwg', order: 2, value: 10, label: 'Extrude' });
  updateFeatureEdit({ order: '3', value: '12.5' });
  assert.equal(featureEditSnapshot().edit?.order, '3');
  assert.equal(featureEditSnapshot().edit?.value, '12.5');

  failFeatureEdit('feature.not_found: no feature at 3');
  assert.equal(featureEditSnapshot().edit?.error, 'feature.not_found: no feature at 3');
  assert.equal(featureEditSnapshot().edit?.busy, false);

  updateFeatureEdit({ value: '20' });
  assert.equal(featureEditSnapshot().edit?.error, '', 'editing clears the old refusal');
  assert.equal(featureEditSnapshot().edit?.value, '20');

  setFeatureEditBusy(true);
  assert.equal(featureEditSnapshot().edit?.busy, true);
  updateFeatureEdit({ value: '999' });
  assert.equal(featureEditSnapshot().edit?.value, '20', 'fields are frozen while submitting');

  setFeatureEditError('still busy');
  failFeatureEdit('feature.refused');
  assert.equal(featureEditSnapshot().edit?.busy, false);
  assert.equal(featureEditSnapshot().edit?.error, 'feature.refused');
  resetStores();
});

test('cancel clears the edit and writes nothing; the stores have no IPC', async () => {
  resetStores();
  beginFeatureEdit({ document: 'part.dwg', order: 2, value: 10, label: 'Extrude' });
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.properties');

  let calls = 0;
  const unsubscribe = subscribeFeatureEdit(() => { calls += 1; });
  cancelFeatureEdit();
  assert.equal(featureEditSnapshot().edit, null);
  assert.equal(calls, 1);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.properties', 'cancelling keeps the manager tab');
  unsubscribe();

  const editor = await readModule(EDIT_STORE);
  const manager = await readModule(MANAGER_STORE);
  const cleanEditor = stripComments(editor).replace(/\/\/[^\n]*/g, '');
  const cleanManager = stripComments(manager).replace(/\/\/[^\n]*/g, '');
  for (const clean of [cleanEditor, cleanManager]) {
    assert.doesNotMatch(clean, /\b(invoke|fetch|navigator|XMLHttpRequest)\b/);
    assert.doesNotMatch(clean, /'cad_[a-z_]+'|@tauri-apps/);
    assert.doesNotMatch(clean, /window\.|document\./);
  }
  assert.doesNotMatch(cleanEditor, /\bglobalThis\b/);
  assert.doesNotMatch(cleanEditor, /localStorage|sessionStorage|indexedDB/);
  assert.doesNotMatch(cleanManager, /sessionStorage|indexedDB/);
  resetStores();
});

test('a document switch discards an edit that belongs to the previous document', () => {
  resetStores();
  beginFeatureEdit({ document: 'part-a.dwg', order: 2, value: 10, label: 'Extrude' });

  assert.equal(discardFeatureEditForDocument('part-a.dwg'), false);
  assert.ok(featureEditSnapshot().edit, 'the same document keeps its edit');

  assert.equal(discardFeatureEditForDocument('part-b.dwg'), true);
  assert.equal(featureEditSnapshot().edit, null);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.properties');

  beginFeatureEdit({ document: 'part-a.dwg', order: 2, value: 10, label: 'Extrude' });
  assert.equal(discardFeatureEditForDocument(null), true, 'closing the document also discards');
  assert.equal(featureEditSnapshot().edit, null);

  beginFeatureEdit({ document: 'part-a.dwg', order: 2, value: 10, label: 'Extrude' });
  clearFeatureEdit();
  assert.equal(featureEditSnapshot().edit, null);
  resetStores();
});

test('the PropertyManager shows the real label, fields, alert and check/close actions', async () => {
  const component = await readModule(COMPONENT);

  assert.match(component, /<span className="mechanical-property__title" title=\{edit\.label\}>\{edit\.label\}<\/span>/);
  assert.match(component, /<Icon name="check" size=\{14\} \/>/);
  assert.match(component, /<Icon name="close" size=\{14\} \/>/);
  assert.match(component, /title=\{t\('mechanical\.tree\.edit_apply'\)\}/);
  assert.match(component, /aria-label=\{t\('mechanical\.tree\.edit_apply'\)\}/);
  assert.match(component, /title=\{t\('tool\.cancel'\)\}/);
  assert.match(component, /aria-label=\{t\('tool\.cancel'\)\}/);
  assert.match(component, /aria-busy=\{edit\.busy\}/);
  assert.match(component, /disabled=\{edit\.busy\}/);
  assert.match(component, /role="alert"/);
  assert.match(component, /t\('mechanical\.tree\.edit_order'\)/);
  assert.match(component, /t\('mechanical\.tree\.edit_value'\)/);
  assert.match(component, /value=\{edit\.order\}/);
  assert.match(component, /value=\{edit\.value\}/);
  assert.match(component, /updateFeatureEdit\(\{ order: event\.currentTarget\.value \}\)/);
  assert.match(component, /updateFeatureEdit\(\{ value: event\.currentTarget\.value \}\)/);
});

test('with no edit the panel shows the active tool, or falls back to the reused EntityInfo body', async () => {
  const component = await readModule(COMPONENT);

  assert.match(component, /import \{ EntityInfoBody \} from '\.\.\/ui\/tray-bodies\.tsx';/);
  assert.match(component, /import \{ MechanicalToolPropertyManager \} from '\.\/MechanicalToolPropertyManager\.tsx';/);
  assert.match(component, /import \{ activeToolForPropertyManager \} from '\.\/tool-manager-transition\.ts';/);
  assert.match(component, /return <EntityInfoBody \/>;/);
  assert.match(
    component,
    /if \(activeToolForPropertyManager\(shell\.status\?\.tool \?\? null\) === null\) return <EntityInfoBody \/>;/,
  );
  assert.match(component, /return <MechanicalToolPropertyManager \/>;/);
  assert.match(component, /const edit = featureEditForDocument\(documentLabel\);/);
  assert.match(component, /discardFeatureEditForDocument\(documentLabel\)/);
});

test('confirm delegates to the shared action, which sends real FEATUREEDIT and never fakes failure', async () => {
  const component = await readModule(COMPONENT);
  const action = await readModule(ACTIONS);
  const store = await readModule(EDIT_STORE);

  assert.match(component, /import \{ cancelFeatureEdit, submitFeatureEdit \} from '\.\/feature-edit-actions\.ts';/);
  assert.match(component, /onClick=\{\(\) => \{ void submitFeatureEdit\(t\); \}\}/);
  assert.equal((component.match(/invoke\(/g) ?? []).length, 0, 'the panel has no direct host path');
  assert.doesNotMatch(component, /featureEditCommand|failFeatureEdit|clearFeatureEdit|setFeatureEditBusy|setFeatureEditError/);
  assert.match(component, /onClick=\{cancelFeatureEdit\}/);
  assert.doesNotMatch(component, /localStorage|sessionStorage|indexedDB|fetch\(/);

  assert.match(action, /if \(target === null \|\| target\.busy\) return;/);
  assert.match(action, /const command = featureEditCommand\(target\.order, target\.value\);/);
  assert.match(action, /if \(command === null\) \{\s*failFeatureEdit\(t\('mechanical\.tree\.edit_invalid'\)\);/);
  assert.match(action, /const answer = await invoke\('cad_command', \{ command \}\);/);
  assert.match(action, /accepted !== true/);
  assert.match(action, /throw new Error\(command\);/);
  assert.match(action, /if \(featureEditStillSubmitting\(target\)\) clearFeatureEdit\(\);/);
  assert.match(action, /if \(featureEditStillSubmitting\(target\)\) failFeatureEdit\(message\);/);
  assert.equal((action.match(/invoke\(/g) ?? []).length, 1, 'one submit path');
  assert.doesNotMatch(action, /localStorage|sessionStorage|indexedDB|fetch\(/);
  assert.match(action, /export \{ cancelFeatureEdit \};/, 'cancel is the store reset, not a second writer');

  assert.match(
    store,
    /latest\.document === target\.document\s*&& latest\.order === target\.order\s*&& latest\.value === target\.value\s*&& latest\.busy;/,
    'a late answer only settles the same in-flight edit',
  );

  // The typed line itself is the existing builder, still tested by workspace.
  const { featureEditCommand } = await import('../src/domains/mechanical/tree.ts');
  assert.equal(featureEditCommand('2', '10.5'), 'FEATUREEDIT 2 10.5');
  assert.equal(featureEditCommand('x', '10'), null);
});

test('the keyboard contract submits only Enter in a number field and cancels on Escape', () => {
  const input = { tagName: 'INPUT', type: 'number' };
  const button = { tagName: 'BUTTON' };
  const container = { tagName: 'DIV' };

  assert.equal(propertyKeyboardAction({ key: 'Enter', target: input }, false), 'submit');
  assert.equal(
    propertyKeyboardAction({ key: 'Enter', target: { tagName: 'input', type: 'NUMBER' } }, false),
    'submit',
    'tag and type matching is case-insensitive',
  );
  assert.equal(
    propertyKeyboardAction({ key: 'Enter', target: button }, false),
    'none',
    'a focused button keeps its own Enter click instead of submitting twice',
  );
  assert.equal(
    propertyKeyboardAction({ key: 'Enter', target: { tagName: 'INPUT', type: 'text' } }, false),
    'none',
    'only a numeric input submits',
  );
  assert.equal(propertyKeyboardAction({ key: 'Enter', target: container }, false), 'none');
  assert.equal(propertyKeyboardAction({ key: 'Enter', target: null }, false), 'none');
  assert.equal(propertyKeyboardAction({ key: 'Enter' }, false), 'none', 'a missing target submits nothing');

  assert.equal(propertyKeyboardAction({ key: 'Escape', target: input }, false), 'cancel');
  assert.equal(propertyKeyboardAction({ key: 'Escape', target: button }, false), 'cancel');
  assert.equal(propertyKeyboardAction({ key: 'Escape', target: container }, false), 'cancel');
  assert.equal(propertyKeyboardAction({ key: 'Escape' }, false), 'cancel');

  for (const key of ['Enter', 'Escape']) {
    assert.equal(propertyKeyboardAction({ key, target: input }, true), 'none', `busy ignores ${key}`);
    assert.equal(
      propertyKeyboardAction({ key, target: input, isComposing: true }, false),
      'none',
      `an IME composition ignores ${key}`,
    );
    assert.equal(
      propertyKeyboardAction({ key, target: input, keyCode: 229 }, false),
      'none',
      `the legacy IME marker ignores ${key}`,
    );
    assert.equal(
      propertyKeyboardAction({ key, target: input, defaultPrevented: true }, false),
      'none',
      `an already-handled ${key} is ignored`,
    );
  }

  assert.equal(propertyKeyboardAction({ key: 'a', target: input }, false), 'none');
  assert.equal(propertyKeyboardAction({ key: 'Tab', target: input }, false), 'none');
  assert.equal(propertyKeyboardAction({ key: ' ', target: input }, false), 'none');
});

test('the PropertyManager root maps Enter/Escape to the shared feature-edit actions', async () => {
  const component = await readModule(COMPONENT);
  const keyboard = await readModule(KEYBOARD);
  const clean = stripComments(component).replace(/\/\/[^\n]*/g, '');
  const cleanKeyboard = stripComments(keyboard).replace(/\/\/[^\n]*/g, '');

  assert.match(clean, /import \{ propertyKeyboardAction \} from '\.\/property-keyboard\.ts';/);
  assert.match(clean, /<div className="mechanical-property" onKeyDown=\{onEditKeyDown\}>/);
  assert.match(clean, /const action = propertyKeyboardAction\(\{/);
  assert.match(clean, /key: event\.key,/);
  assert.match(clean, /isComposing: event\.nativeEvent\.isComposing,/);
  assert.match(clean, /keyCode: event\.keyCode,/);
  assert.match(clean, /defaultPrevented: event\.defaultPrevented,/);
  assert.match(clean, /target: event\.target,/);
  assert.match(clean, /\}, edit\.busy\);/);
  assert.match(clean, /if \(action === 'none'\) return;/);
  assert.match(clean, /event\.preventDefault\(\);/);
  assert.match(
    clean,
    /if \(action === 'cancel'\) \{\s*event\.stopPropagation\(\);\s*cancelFeatureEdit\(\);\s*return;\s*\}/,
    'Escape also stops the shell Escape from acting on other state',
  );
  assert.match(clean, /void submitFeatureEdit\(t\);/);
  assert.equal((clean.match(/onKeyDown=/g) ?? []).length, 1, 'one key handler, on the edit root');
  assert.equal(
    (clean.match(/submitFeatureEdit\(t\)/g) ?? []).length,
    2,
    'the check button and Enter share the one submit call',
  );
  assert.equal(
    (clean.match(/cancelFeatureEdit/g) ?? []).length,
    3,
    'the import, the cross button and Escape share the one cancel path',
  );
  assert.equal((clean.match(/invoke\(/g) ?? []).length, 0, 'no direct host call in the panel');
  assert.doesNotMatch(clean, /featureEditCommand|failFeatureEdit|clearFeatureEdit|setFeatureEditBusy|setFeatureEditError/);
  assert.deepEqual(
    [...new Set([...clean.matchAll(/'cad_[a-z_]+'/g)].map(match => match[0]))],
    [],
    'the panel adds no command name',
  );
  for (const banned of [
    '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest', 'window.', 'document.',
  ]) {
    assert.equal(clean.includes(banned), false, `the panel must not add ${banned}`);
  }

  assert.match(
    cleanKeyboard,
    /export function propertyKeyboardAction\(\s*event: PropertyKeyboardInput,\s*busy: boolean,\s*\): PropertyKeyboardAction \{/,
  );
  assert.match(cleanKeyboard, /if \(event\.defaultPrevented === true\) return 'none';/);
  assert.match(cleanKeyboard, /if \(event\.isComposing === true \|\| event\.keyCode === 229\) return 'none';/);
  assert.match(cleanKeyboard, /if \(busy\) return 'none';/);
  assert.match(cleanKeyboard, /if \(event\.key === 'Escape'\) return 'cancel';/);
  assert.match(cleanKeyboard, /if \(event\.key === 'Enter' && isNumberInput\(event\.target\)\) return 'submit';/);
  assert.equal((cleanKeyboard.match(/invoke\(/g) ?? []).length, 0, 'the helper has no host call');
  assert.doesNotMatch(cleanKeyboard, /featureEditCommand|failFeatureEdit|clearFeatureEdit|setFeatureEditBusy|setFeatureEditError/);
  assert.deepEqual(
    [...new Set([...cleanKeyboard.matchAll(/'cad_[a-z_]+'/g)].map(match => match[0]))],
    [],
    'the helper adds no command name',
  );
  for (const banned of [
    '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest', 'window.', 'document.',
  ]) {
    assert.equal(cleanKeyboard.includes(banned), false, `the helper must not add ${banned}`);
  }
});

test('the tree double-click and Edit feature item begin the store edit, not the old strip', async () => {
  const tree = await readModule(TREE);

  assert.match(tree, /import \{ beginFeatureEdit \} from '\.\/feature-edit-store\.ts';/);
  assert.match(tree, /onDoubleClick=\{\(\) => loadFeatureIntoEdit\(row\)\}/);
  assert.match(
    tree,
    /if \(item\.id === FEATURE_MENU_ITEMS\.edit\) \{\s*loadFeatureIntoEdit\(target\.row\);/,
  );
  const load = tree.slice(tree.indexOf('const loadFeatureIntoEdit'), tree.indexOf('const runFeatureMenu'));
  assert.match(load, /beginFeatureEdit\(\{/);
  assert.doesNotMatch(load, /setToolsOpen\(true\)/);
  assert.doesNotMatch(load, /setEditOrder\(|setEditValue\(/);
  // The manual / weldment strips remain mounted in the tools section.
  assert.match(tree, /<MechanicalTreeToolbars/);
});

test('the mechanical tray routes properties to the PropertyManager body', async () => {
  const tray = await readModule(TRAY);
  const slots = await readModule(SLOTS);
  const body = await readModule(TRAY_BODY);
  const domainTray = await readModule(DOMAIN_TRAY);

  assert.match(
    tray,
    /\{ id: 'mechanical\.properties', titleKey: 'mechanical\.panel\.properties', kind: 'mechanicalProperty' \}/,
  );
  assert.match(slots, /\| 'mechanicalProperty'/);
  assert.match(body, /case 'mechanicalProperty': return <MechanicalPropertyManager \/>;/);
  assert.match(body, /import \{ MechanicalPropertyManager \} from '\.\.\/mechanical\/MechanicalPropertyManager\.tsx';/);
  assert.match(
    domainTray,
    /useSyncExternalStore\(\s*subscribeMechanicalManager,\s*\(\) => mechanicalManagerSnapshot\(\)\.active,/,
  );
  assert.match(domainTray, /setMechanicalManager\(entry\.id\)/);
  assert.doesNotMatch(domainTray, /setManager\(/);
});

test('the PropertyManager reuses existing catalog keys and adds no new strings', async () => {
  const component = await readModule(COMPONENT);
  const action = await readModule(ACTIONS);
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);

  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const keys = [...new Set([...component.matchAll(/t\('([^']+)'\)/g)].map(match => match[1]))].sort();
  assert.deepEqual(keys, [
    'mechanical.tree.edit_apply',
    'mechanical.tree.edit_order',
    'mechanical.tree.edit_value',
    'tool.cancel',
  ]);
  for (const key of keys) {
    assert.ok(zh[key], `zh-CN is missing ${key}`);
    assert.ok(en[key], `en is missing ${key}`);
  }
  assert.match(action, /t\('mechanical\.tree\.edit_invalid'\)/);
  assert.ok(zh['mechanical.tree.edit_invalid'], 'zh-CN keeps the shared invalid-input sentence');
  assert.ok(en['mechanical.tree.edit_invalid'], 'en keeps the shared invalid-input sentence');
  // The component contains no user-visible literal copy (comments are ASCII
  // English and there are no CJK characters anywhere in the file).
  assert.doesNotMatch(component, /[\u4e00-\u9fff]/);
});

test('the PropertyManager stylesheet is mechanical-scoped and self-contained', async () => {
  const css = await readModule(CSS);
  const rules = scopedRules(css);
  assert.ok(rules.length > 0, 'the stylesheet has rules');
  for (const { selector } of rules) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(SCOPE),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  assert.match(blockFor(css, `${SCOPE} .mechanical-property__confirm`), /color:\s*var\(--ok\);/);
  assert.match(blockFor(css, `${SCOPE} .mechanical-property__cancel`), /color:\s*var\(--danger\);/);
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('the touched PropertyManager files stay under the code-file ceiling', async () => {
  const files = [
    ['MechanicalPropertyManager.tsx', await readModule(COMPONENT)],
    ['MechanicalToolPropertyManager.tsx', await readModule('domains/mechanical/MechanicalToolPropertyManager.tsx')],
    ['mechanical-tool-property.css', await readModule('domains/mechanical/mechanical-tool-property.css')],
    ['tool-manager-transition.ts', await readModule('domains/mechanical/tool-manager-transition.ts')],
    ['mechanical-property.css', await readModule(CSS)],
    ['feature-edit-actions.ts', await readModule(ACTIONS)],
    ['property-keyboard.ts', await readModule(KEYBOARD)],
    ['manager-store.ts', await readModule(MANAGER_STORE)],
    ['feature-edit-store.ts', await readModule(EDIT_STORE)],
    ['MechanicalTree.tsx', await readModule(TREE)],
    ['DomainTray.tsx', await readModule(DOMAIN_TRAY)],
    ['tray.ts', await readModule(TRAY)],
    ['slots.ts', await readModule(SLOTS)],
    ['tray-body.tsx', await readModule(TRAY_BODY)],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
