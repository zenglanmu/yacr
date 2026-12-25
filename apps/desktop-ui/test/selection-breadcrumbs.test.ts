// Selection breadcrumbs: the pure trail built only from one real selection, the
// document label and the already-read mechanical tree, plus the overlay's
// source contract (gating, live guard, existing select seam, scoped stylesheet,
// bilingual copy). The suite reads modules as text where the subject is the
// component/stylesheet; the pure projection is imported and executed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createTranslator } from '../src/i18n.ts';
import {
  ANNOTATION_DIMENSION_TYPES,
  breadcrumbSelectionIdentity,
  buildSelectionBreadcrumbs,
  documentBasename,
  isAnnotationDimensionSelection,
  isAnnotationDimensionType,
} from '../src/domains/mechanical/selection-breadcrumb.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tZh = createTranslator({ en, 'zh-CN': zh }, 'zh-CN');
const tEn = createTranslator({ en, 'zh-CN': zh }, 'en');
const GATE = 'domains/mechanical/selection-toolbar-gate.ts';

const ANNOTATION_TYPES = [
  'AcDbDimension',
  'AcDbText',
  'AcDbMText',
  'AcDbLeader',
  'AcDbMultiLeader',
  'AcDbTable',
  'AcDbHatch',
];

const NORMAL_TYPES = [
  'AcDbLine',
  'AcDbCircle',
  'AcDbArc',
  'AcDbPolyline',
  'AcDbSpline',
  'AcDbEllipse',
  'AcDbPoint',
  'AcDb3dSolid',
  'AcDbSubDMesh',
  'AcDbBlockReference',
];

function row(overrides = {}) {
  return {
    kind: 'feature',
    id: 1,
    token: 'extrude',
    status: 'applied',
    order: 0,
    inputs: 1,
    parameters: 1,
    value: 10,
    members: [],
    ...overrides,
  };
}

function tree(rows) {
  return { revision: 1, rows, total: rows.length, truncated: false };
}

function single(id, type) {
  const rows = [];
  if (id !== undefined) rows.push({ key: 'id', value: String(id) });
  if (type !== undefined) rows.push({ key: 'type', value: type });
  return {
    count: 1,
    empty: false,
    rows: rows.map(entry => ({
      ...entry,
      value: entry.value,
      group: 'identity',
      mixed: false,
      editable: false,
      kind: 'text',
      options: [],
    })),
    mixedKeys: [],
  };
}

function labels(trail) {
  return trail?.segments.map(segment => segment.label);
}

function placeholders(text) {
  return [...text.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(match => match[1]).sort();
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function scopedRules(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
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

test('an empty or multi selection has no trail', () => {
  assert.equal(buildSelectionBreadcrumbs(null, 'doc.dwg', null, tZh), null);
  assert.equal(buildSelectionBreadcrumbs(undefined, 'doc.dwg', null, tZh), null);
  assert.equal(
    buildSelectionBreadcrumbs({ count: 0, empty: true, rows: [], mixedKeys: [] }, 'doc.dwg', null, tZh),
    null,
  );
  assert.equal(
    buildSelectionBreadcrumbs({ count: 2, empty: false, rows: [], mixedKeys: [] }, 'doc.dwg', null, tZh),
    null,
  );
  assert.equal(breadcrumbSelectionIdentity({ count: 2, rows: [] }), null);
});

test('the root crumb is the real document basename, never a fixed label', () => {
  assert.equal(documentBasename('/home/user/projects/blade.dwg'), 'blade.dwg');
  assert.equal(documentBasename('C:\\work\\parts\\blade.sldprt'), 'blade.sldprt');
  assert.equal(documentBasename('  single.dwg  '), '  single.dwg  ');
  assert.equal(documentBasename(null), null);
  assert.equal(documentBasename(''), null);
  assert.equal(documentBasename('   '), null);
  assert.equal(documentBasename('/'), null);
  assert.deepEqual(
    labels(buildSelectionBreadcrumbs(single(123, 'AcDbLine'), '/tmp/project/blade.dwg', null, tZh)),
    ['blade.dwg', '直线 #123'],
  );
  assert.equal(buildSelectionBreadcrumbs(single(123, 'AcDbLine'), null, null, tZh), null);
});

test('id and type are read from the real selection rows and translation stays honest', () => {
  assert.deepEqual(breadcrumbSelectionIdentity(single('42', 'AcDbCircle')), { id: 42, type: 'AcDbCircle' });
  assert.deepEqual(breadcrumbSelectionIdentity(single(undefined, 'AcDbCircle')), { id: null, type: 'AcDbCircle' });
  assert.deepEqual(breadcrumbSelectionIdentity(single(7, undefined)), { id: 7, type: null });
  // A non-numeric id is not coerced into a fabricated number.
  assert.deepEqual(breadcrumbSelectionIdentity(single('not-a-number', 'AcDbLine')), { id: null, type: 'AcDbLine' });

  // Known type label through the existing Quick Properties catalog mapping.
  assert.deepEqual(
    labels(buildSelectionBreadcrumbs(single(123, 'AcDbLine'), 'doc.dwg', null, tZh)),
    ['doc.dwg', '直线 #123'],
  );
  // Unknown token is kept raw; no invented friendly name.
  assert.deepEqual(
    labels(buildSelectionBreadcrumbs(single(9, 'AcDbWidget'), 'doc.dwg', null, tEn)),
    ['doc.dwg', 'AcDbWidget #9'],
  );
});

test('annotation and dimension selections are recognised from the real selection type', () => {
  assert.deepEqual([...ANNOTATION_DIMENSION_TYPES], ANNOTATION_TYPES);
  for (const type of ANNOTATION_TYPES) {
    assert.equal(isAnnotationDimensionType(type), true, `${type} is an annotation/dimension type`);
    assert.equal(
      isAnnotationDimensionSelection(single(7, type)),
      true,
      `${type} hides the trail`,
    );
  }
  for (const type of NORMAL_TYPES) {
    assert.equal(isAnnotationDimensionType(type), false, `${type} is not an annotation/dimension type`);
    assert.equal(isAnnotationDimensionSelection(single(7, type)), false, `${type} keeps the trail`);
  }
  // Missing, unknown or out-of-family type tokens are never hidden by this gate.
  assert.equal(isAnnotationDimensionType(null), false);
  assert.equal(isAnnotationDimensionType(undefined), false);
  assert.equal(isAnnotationDimensionType(''), false);
  assert.equal(isAnnotationDimensionType('AcDbWidget'), false);
  assert.equal(isAnnotationDimensionType('AcDbAttributeDefinition'), false);
  assert.equal(isAnnotationDimensionSelection(single(7, undefined)), false);
  assert.equal(isAnnotationDimensionSelection(single(7, 'AcDbWidget')), false);
  assert.equal(isAnnotationDimensionSelection(null), false);
  assert.equal(isAnnotationDimensionSelection({ count: 0, rows: [] }), false);
  assert.equal(isAnnotationDimensionSelection({ count: 2, rows: [] }), false);
  // Ordinary and unknown selections keep the existing no-tree fallback.
  assert.deepEqual(
    labels(buildSelectionBreadcrumbs(single(123, 'AcDbLine'), 'doc.dwg', null, tZh)),
    ['doc.dwg', '直线 #123'],
  );
  assert.deepEqual(
    labels(buildSelectionBreadcrumbs(single(9, 'AcDbWidget'), 'doc.dwg', null, tEn)),
    ['doc.dwg', 'AcDbWidget #9'],
  );
});

test('a sketch row matched through members adds the real sketch parent', () => {
  const sketchRow = row({
    kind: 'sketch',
    id: 123,
    token: 'sketch',
    status: 'ready',
    order: null,
    inputs: 1,
    parameters: 0,
    value: null,
    members: [123, 124],
  });
  const trail = buildSelectionBreadcrumbs(
    single(124, 'AcDbLine'),
    'doc.dwg',
    tree([sketchRow]),
    tZh,
  );
  assert.deepEqual(labels(trail), ['doc.dwg', '草图1', '直线 #124']);
  assert.deepEqual(trail.segments.map(segment => segment.key), [
    'document',
    'row:sketch:123:sketch',
    'selection:124',
  ]);
  assert.equal(trail.segments[0].selectId, undefined, 'the root is not clickable');
  assert.equal(trail.segments[1].selectId, 123, 'the sketch row carries its real entity id');
  assert.equal(trail.segments[2].selectId, 124, 'the leaf is the real selected entity');
});

test('feature and body rows with the selected id form document -> feature -> body', () => {
  const rows = [
    row({ kind: 'feature', id: 100, token: 'extrude', order: 0 }),
    row({ kind: 'body', id: 100, token: 'solid', status: 'ready', order: null, value: null }),
  ];
  const trail = buildSelectionBreadcrumbs(single(100, 'AcDb3dSolid'), 'doc.dwg', tree(rows), tZh);
  assert.deepEqual(labels(trail), ['doc.dwg', '拉伸', '实体 #100']);
  assert.deepEqual(trail.segments.map(segment => segment.selectId), [undefined, 100, 100]);
});

test('matched rows keep the host order and only real entity ids are selectable', () => {
  const rows = [
    row({ kind: 'component', id: 5, token: 'Bolt', status: 'ready', order: null, value: null }),
    row({ kind: 'mate', id: 0, token: 'coincident', status: 'ready', order: null, value: null, members: [5] }),
  ];
  const trail = buildSelectionBreadcrumbs(
    single(5, 'AcDbBlockReference'),
    'assembly.dwg',
    tree(rows),
    tZh,
  );
  assert.deepEqual(labels(trail), ['assembly.dwg', 'Bolt', '重合配合', '块参照 #5']);
  // Mate rows use positional indices, not entity ids, so they are not clickable.
  assert.deepEqual(trail.segments.map(segment => segment.selectId), [undefined, 5, undefined, 5]);
});

test('no matching row adds no invented intermediate node', () => {
  const rows = [row({ kind: 'body', id: 999, token: 'solid', status: 'ready', order: null, value: null })];
  const trail = buildSelectionBreadcrumbs(single(123, 'AcDbLine'), 'doc.dwg', tree(rows), tZh);
  assert.deepEqual(labels(trail), ['doc.dwg', '直线 #123']);
  assert.equal(trail.segments.length, 2);
});

test('the pure module uses no global, DOM, storage or IPC', async () => {
  const source = await readModule('domains/mechanical/selection-breadcrumb.ts');
  const clean = source.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/[^\n]*/g, '');
  assert.doesNotMatch(clean, /\b(invoke|fetch|navigator|globalThis)\b/);
  assert.doesNotMatch(clean, /\b(window|document|localStorage|sessionStorage)\s*[.[]/);
  assert.doesNotMatch(clean, /'cad_[a-z_]+'/);
  assert.ok(!clean.includes('XMLHttpRequest'));
});

test('the overlay gates on mechanical desktop viewer document and single selection', async () => {
  const component = await readModule('domains/mechanical/SelectionBreadcrumbs.tsx');
  const gate = await readModule(GATE);
  assert.ok(component.includes("import { readMechanicalTree } from './tree.ts'"));
  assert.ok(component.includes("import { invoke } from '../../host/invoke.ts'"));
  assert.ok(
    component.includes("import { selectionContextToolbarActive } from './selection-toolbar-gate.ts'"),
    'the overlay uses the shared selection toolbar gate',
  );
  assert.ok(component.includes('selectionContextToolbarActive(shell, manager.active)'));
  assert.ok(gate.includes("renderedDomain(shell.status) === 'mechanical'"));
  assert.ok(gate.includes('!shell.mobile'));
  assert.ok(gate.includes('!shell.viewerMode'));
  assert.ok(gate.includes('shell.documentVisible'));
  assert.ok(gate.includes('selectionCount(selection) === 1'));
  assert.ok(gate.includes('documentLabel !== null'));
  assert.ok(component.includes("import './selection-breadcrumbs.css';"));
  // One selection read per live key; late answers are guarded by the key check.
  assert.ok(component.includes('let live = true'));
  assert.ok(component.includes('return () => { live = false; };'));
  assert.ok(component.includes('loaded.key === requestKey'));
  assert.ok(component.includes('readMechanicalTree(invoke)'));
  // Clicking uses the existing selection seam and never fakes acceptance.
  assert.ok(component.includes("invoke('cad_select_entities', { entityIds: [selectId] })"));
  assert.ok(component.includes('accepted !== true'));
  assert.ok(component.includes("shell.reportError(t('mechanical.tree.select_failed'))"));
  assert.ok(component.includes('index > 0 ? segment.selectId : undefined'));
  // No new command vocabulary, focusable real buttons, no keyboard theft.
  assert.deepEqual(component.match(/'cad_[a-z_]+'/g), ["'cad_select_entities'"]);
  assert.ok(component.includes('<button'));
  assert.ok(component.includes('<span'));
  assert.ok(component.includes('aria-label={t(\'mechanical.breadcrumbs.label\')}'));
  assert.ok(component.includes("aria-current={current ? 'true' : undefined}"));
  assert.ok(!component.includes('tabIndex={-1}'));
  assert.ok(!component.includes('autoFocus'));
  assert.doesNotMatch(component, /[\u3400-\u4dbf\u4e00-\u9fff]/);
});

test('the overlay hides while the PropertyManager is active and for annotation selections', async () => {
  const component = await readModule('domains/mechanical/SelectionBreadcrumbs.tsx');
  const gate = await readModule(GATE);
  assert.ok(
    component.includes(
      "import { mechanicalManagerSnapshot, subscribeMechanicalManager } from './manager-store.ts';",
    ),
  );
  assert.match(
    component,
    /useSyncExternalStore\(\s*subscribeMechanicalManager,\s*mechanicalManagerSnapshot,\s*mechanicalManagerSnapshot,?\s*\)/,
  );
  assert.ok(
    component.includes('selectionContextToolbarActive(shell, manager.active)'),
    'the overlay delegates the manager/annotation gate to the shared helper',
  );
  assert.ok(
    gate.includes("const PROPERTIES_MANAGER = 'mechanical.properties';"),
    'the shared gate names the PropertyManager',
  );
  assert.ok(
    gate.includes('managerActive !== PROPERTIES_MANAGER'),
    'the PropertyManager hides both toolbar surfaces',
  );
  assert.ok(gate.includes('isAnnotationDimensionSelection'));
  assert.ok(gate.includes('!isAnnotationDimensionSelection(selection)'));

  // The manager subscription and tree effect both run before the early return.
  const managerHook = component.indexOf('useSyncExternalStore(');
  const treeEffect = component.indexOf('useEffect(() =>');
  const earlyReturn = component.indexOf('if (!active || trail === null) return null;');
  assert.ok(managerHook > 0 && managerHook < earlyReturn, 'the manager hook is before the early return');
  assert.ok(treeEffect > 0 && treeEffect < earlyReturn, 'the effect is before the early return');
  assert.ok(
    component.includes("import { usePointerPlacement } from './pointer-placement.ts';"),
    'the trail shares the D-key pointer placement helper',
  );
  const placementHook = component.indexOf('usePointerPlacement<HTMLElement>(');
  assert.ok(placementHook > 0 && placementHook < earlyReturn,
    'the placement hook is unconditional and before the early return');
  assert.match(
    component,
    /const placement = usePointerPlacement<HTMLElement>\(\{\s*enabled: active && trail !== null,\s*blocked: shell\.popupOpen,\s*\}\);/,
    'no trail or a live popup disables the D-key placement',
  );
  assert.match(
    component,
    /<nav\s+ref=\{placement\.ref\}\s+style=\{placement\.style\}\s+className="sw-breadcrumbs"/,
    'the nav measures itself for the pointer clamp and receives the fixed style',
  );
  // An inactive gate leaves `requestKey` null, so no tree is requested.
  assert.ok(component.includes('const requestKey = active && identity !== null'));

  // The overlay only reads the manager store; the PM lane owns the writes.
  assert.ok(!component.includes('setMechanicalManager'));
  assert.doesNotMatch(component, /localStorage|sessionStorage|indexedDB/);
  assert.equal((component.match(/\binvoke\(/g) ?? []).length, 1);
  assert.deepEqual(component.match(/'cad_[a-z_]+'/g), ["'cad_select_entities'"]);

  // No new translation key is introduced by the two added gates.
  const keys = [...component.matchAll(/\bt\('([^']+)'\)/g)].map(match => match[1]).sort();
  assert.deepEqual(keys, ['mechanical.breadcrumbs.label', 'mechanical.tree.select_failed']);
});

test('the manager store subscription reports changes and falls back when unsubscribed', async (t) => {
  const storeUrl = new URL('../src/domains/mechanical/manager-store.ts', import.meta.url);
  try {
    await readFile(storeUrl, 'utf8');
  } catch (error) {
    if (error && error.code === 'ENOENT') {
      // The parallel PM lane owns this module and the main merge lands it
      // first; until then only the component's source contract is asserted.
      t.skip('manager-store.ts is delivered by the parallel PM lane; source contract covers the gate');
      return;
    }
    throw error;
  }
  const store = await import(storeUrl.href);
  const initial = store.mechanicalManagerSnapshot();
  assert.equal(typeof initial.active, 'string');
  assert.equal(typeof store.setMechanicalManager, 'function');
  store.setMechanicalManager('mechanical.properties');
  assert.equal(store.mechanicalManagerSnapshot().active, 'mechanical.properties');

  let notified = 0;
  const unsubscribe = store.subscribeMechanicalManager(() => { notified += 1; });
  store.setMechanicalManager('mechanical.tree');
  assert.equal(store.mechanicalManagerSnapshot().active, 'mechanical.tree');
  assert.ok(notified >= 1, 'an active manager change notifies subscribers');
  unsubscribe();
  const afterUnsubscribe = notified;
  store.setMechanicalManager('mechanical.properties');
  assert.equal(notified, afterUnsubscribe, 'an unsubscribed listener is not called');
  assert.equal(store.mechanicalManagerSnapshot().active, 'mechanical.properties');
  // Leave the shared store where this test found it.
  store.setMechanicalManager(initial.active);
});

test('Workspace mounts the overlay inside the drawing area below the palettes', async () => {
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes("import { SelectionBreadcrumbs } from '../domains/mechanical/SelectionBreadcrumbs.tsx';"));
  const first = workspace.indexOf('<SelectionBreadcrumbs />');
  const last = workspace.lastIndexOf('<SelectionBreadcrumbs />');
  assert.ok(first > 0 && first === last, 'exactly one mount point');
  assert.ok(workspace.indexOf('<div className="workspace__canvas">') < first);
  assert.ok(workspace.indexOf('<MechanicalHeadsUpToolbar />') < first);
  assert.ok(first < workspace.indexOf('<SelectionCycleList />'));
  assert.ok(first < workspace.indexOf('<div className="palette-layer">'));
});

test('the breadcrumb stylesheet is scoped, compact and self-contained', async () => {
  const css = await readModule('domains/mechanical/selection-breadcrumbs.css');
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const rules = scopedRules(css);
  assert.ok(rules.length >= 8);
  for (const { selector } of rules) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${part.trim()}`,
      );
      assert.ok(part.includes('.sw-breadcrumbs'), `not a breadcrumb selector: ${part.trim()}`);
    }
  }
  const rootRule = rules.find(rule => rule.selector === ':root[data-domain="mechanical"] .sw-breadcrumbs');
  assert.ok(rootRule, 'the overlay root rule exists');
  assert.ok(rootRule.body.includes('position: absolute;'));
  assert.ok(rootRule.body.includes('pointer-events: none;'));
  assert.ok(rootRule.body.includes('left: 12px;'));
  assert.ok(rootRule.body.includes('top: 8px;'));
  assert.ok(clean.includes('background: #b7cede;'), 'selected crumb colour from the reference');
  assert.ok(clean.includes('background: #e9e9e9;'), 'prior crumb colour from the reference');
  assert.ok(clean.includes('pointer-events: auto;'), 'only the buttons re-enable input');
  assert.ok(clean.includes('[data-layout="mobile"]'));
  assert.ok(/display:\s*none/.test(clean), 'the compact layout hides the overlay');
  assert.doesNotMatch(
    clean,
    /SolidWorks|SOLIDWORKS|Dassault|3DS|help\.solidworks\.com|url\(|data:image|@import|未实现|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|\bTODO\b|\bplaceholder\b|2026|2027/i,
  );
  assert.doesNotMatch(clean, /https?:|@media|@font-face|@keyframes|\b(cad_|runCommand|addEventListener|onclick)\b/);
});

test('both catalogs carry the aria label with matching keys and placeholders', async () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const key = 'mechanical.breadcrumbs.label';
  assert.equal(typeof zh[key], 'string');
  assert.equal(typeof en[key], 'string');
  assert.ok(zh[key].length > 0 && en[key].length > 0);
  assert.deepEqual(placeholders(zh[key]), placeholders(en[key]));
});

test('the breadcrumb catalog keys are unchanged', () => {
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(key => key.startsWith('mechanical.breadcrumbs.')).sort(),
      ['mechanical.breadcrumbs.label'],
    );
  }
});

test('the new files stay within the code-file size gate', async () => {
  for (const name of [
    'domains/mechanical/selection-breadcrumb.ts',
    'domains/mechanical/SelectionBreadcrumbs.tsx',
    'domains/mechanical/selection-breadcrumbs.css',
  ]) {
    const source = await readModule(name);
    assert.ok(physicalLines(source) <= 1000, `${name} exceeds 1000 lines`);
  }
});
