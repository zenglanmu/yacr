// The concept Components tray panel: the search/filter and action-gating
// helpers, the command wiring that keeps every action on the existing path, the
// measured stylesheet values and the bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

import {
  COMPONENT_LIST_LIMIT,
  componentActionGates,
  componentDefineCommand,
  componentExplodeCommand,
  componentInsertCommand,
  componentMakeUniqueCommand,
  componentMonogram,
  componentNameMatches,
  componentPanelRows,
  componentReplaceCommand,
} from '../src/domains/concept/components.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const FIXTURE = new URL('./fixtures/sketchup-2026-components-panel.json', import.meta.url);

const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 3, empty: false, rows: [], mixedKeys: [] },
};

const BLOCKS = [
  { name: 'Widget', memberCount: 2, basePoint: null },
  { name: 'Cabin Two', memberCount: 4, basePoint: null },
  { name: 'door', memberCount: 1, basePoint: null },
  { name: null, memberCount: 0, basePoint: null },
];

test('the search filters real block names case-insensitively and trims the query', () => {
  const all = componentPanelRows(BLOCKS, '').rows.map(block => block.name);
  assert.deepEqual(all, ['Widget', 'Cabin Two', 'door', null]);
  const blank = componentPanelRows(BLOCKS, '   ').rows.map(block => block.name);
  assert.deepEqual(blank, ['Widget', 'Cabin Two', 'door', null]);
  assert.deepEqual(
    componentPanelRows(BLOCKS, '  wiDgEt ').rows.map(block => block.name),
    ['Widget'],
  );
  assert.deepEqual(
    componentPanelRows(BLOCKS, 'CABIN').rows.map(block => block.name),
    ['Cabin Two'],
  );
  assert.deepEqual(
    componentPanelRows(BLOCKS, 'oo').rows.map(block => block.name),
    ['door'],
  );
  // An unnamed definition has no searchable text, but a blank query shows it.
  assert.equal(componentNameMatches(null, ''), true);
  assert.equal(componentNameMatches(null, 'widget'), false);
  assert.equal(componentNameMatches('Cabin Two', undefined), true);
  assert.equal(componentNameMatches('Cabin Two', ' cabin '), true);
  assert.equal(componentNameMatches('Cabin Two', 'missing'), false);
});

test('the panel reports real totals, empty matches and the 12-row display cap', () => {
  const blocks = Array.from({ length: 15 }, (_, index) => ({
    name: `Part ${index + 1}`,
    memberCount: index,
    basePoint: null,
  }));
  assert.equal(COMPONENT_LIST_LIMIT, 12);
  const all = componentPanelRows(blocks, '');
  assert.equal(all.total, 15);
  assert.equal(all.matched, 15);
  assert.equal(all.rows.length, 12);
  assert.equal(all.truncated, true);
  assert.equal(all.rows[11].name, 'Part 12');

  // The filter runs over the whole status list, so a definition past the first
  // 12 rows stays reachable.
  const late = componentPanelRows(blocks, 'part 15');
  assert.equal(late.total, 15);
  assert.equal(late.matched, 1);
  assert.deepEqual(late.rows.map(block => block.name), ['Part 15']);
  assert.equal(late.truncated, false);

  const none = componentPanelRows(blocks, 'nothing-matches');
  assert.equal(none.total, 15);
  assert.equal(none.matched, 0);
  assert.equal(none.rows.length, 0);
  assert.equal(none.truncated, false);

  assert.deepEqual(componentPanelRows([], ''), {
    rows: [],
    total: 0,
    matched: 0,
    truncated: false,
  });
  assert.deepEqual(componentPanelRows(null, 'x'), {
    rows: [],
    total: 0,
    matched: 0,
    truncated: false,
  });
});

test('selection gates create, make unique and replace while insert stays available', () => {
  const ready = {
    insertCommandAvailable: true,
    defineCommandAvailable: true,
    makeUniqueCommandAvailable: true,
    replaceCommandAvailable: true,
    explodeCommandAvailable: true,
    selected: 3,
    hasName: true,
  };
  assert.deepEqual(componentActionGates(ready), {
    canInsert: true,
    canCreate: true,
    canMakeUnique: true,
    canReplace: true,
    canExplode: true,
  });
  assert.deepEqual(componentActionGates({ ...ready, selected: 0 }), {
    canInsert: true,
    canCreate: false,
    canMakeUnique: false,
    canReplace: false,
    canExplode: false,
  });
  assert.equal(componentActionGates({ ...ready, hasName: false }).canCreate, false);
  assert.equal(componentActionGates({ ...ready, insertCommandAvailable: false }).canInsert, false);
  assert.equal(
    componentActionGates({ ...ready, makeUniqueCommandAvailable: false }).canMakeUnique,
    false,
  );
  assert.equal(
    componentActionGates({ ...ready, replaceCommandAvailable: false }).canReplace,
    false,
  );
  assert.equal(componentActionGates({ ...ready, defineCommandAvailable: false }).canCreate, false);
  assert.equal(componentActionGates({ ...ready, selected: -1 }).canInsert, true);
  assert.equal(componentActionGates({ ...ready, selected: -1 }).canReplace, false);
  assert.equal(componentActionGates({ ...ready, selected: Number.NaN }).canMakeUnique, false);
  assert.equal(
    componentActionGates({ ...ready, explodeCommandAvailable: false }).canExplode,
    false,
  );
  assert.equal(componentActionGates({ ...ready, selected: 0 }).canExplode, false);
  assert.equal(componentActionGates({ ...ready, selected: -1 }).canExplode, false);
  assert.equal(componentActionGates({ ...ready, selected: Number.NaN }).canExplode, false);
});

test('the preview slot uses only a real name initial or a neutral blank', () => {
  assert.equal(componentMonogram('Widget'), 'W');
  assert.equal(componentMonogram('  cabin two '), 'C');
  assert.equal(componentMonogram('échelle'), 'É');
  assert.equal(componentMonogram('组件'), '组');
  assert.equal(componentMonogram(''), '');
  assert.equal(componentMonogram(null), '');
  assert.equal(componentMonogram('   '), '');
});

test('the five component actions still pass chrome admission verbatim', () => {
  for (const line of [
    componentInsertCommand('Widget'),
    componentInsertCommand('Cabin Two'),
    componentDefineCommand('Cabin'),
    componentDefineCommand('My Block'),
    componentMakeUniqueCommand(),
    componentExplodeCommand(),
    componentReplaceCommand('Widget'),
    componentReplaceCommand('Cabin Two'),
  ]) {
    assert.ok(line);
    assert.deepEqual(admitCommandText(line, { status: LOADED, domain: 'concept' }), {
      kind: 'admitted',
      command: line,
      reasonKey: null,
    });
  }
});

test('the panel keeps every component action on the existing command path', async () => {
  const source = await readModule('domains/concept/ComponentsPanel.tsx');
  const tray = await readModule('domains/ui/tray-bodies.tsx');
  // The tray still exposes the thin ComponentsBody wrapper for the dispatcher.
  assert.match(tray, /import \{ ComponentsPanel \} from '\.\.\/concept\/ComponentsPanel\.tsx';/);
  assert.match(tray, /export function ComponentsBody\(\) \{\s*return <ComponentsPanel \/>;\s*\}/);
  assert.equal(tray.includes("invoke('cad_command'"), false, 'the wrapper dispatches nothing itself');

  // Row and create builders.
  assert.match(source, /componentInsertCommand\(block\.name\)/);
  assert.match(source, /componentReplaceCommand\(block\.name\)/);
  assert.match(source, /componentDefineCommand\(name\)/);
  assert.match(source, /componentMakeUniqueCommand\(\)/);
  assert.match(source, /componentExplodeCommand\(\)/);
  assert.match(source, /componentActionGates\(/);
  // Shared admission checks and the one command funnel.
  assert.match(source, /shell\.canCommand\('INSERT'\)/);
  assert.match(source, /shell\.canCommand\('BLOCK'\)/);
  assert.match(source, /shell\.canCommand\('MAKEUNIQUE'\)/);
  assert.match(source, /shell\.canCommand\('REPLACECOMPONENT'\)/);
  assert.match(source, /shell\.canCommand\('EXPLODE'\)/);
  assert.match(source, /shell\.runCommand\(insertCommand\)/);
  assert.match(source, /shell\.runCommand\(defineCommand\)/);
  assert.match(source, /shell\.runCommand\(componentMakeUniqueCommand\(\)\)/);
  assert.match(source, /shell\.submitCommand\(componentExplodeCommand\(\)\)/);
  // A successful create clears the name input after dispatch.
  assert.match(source, /setName\(''\)/);
  // Replace keeps the existing cad_command call and displays the host's own
  // refusal sentence verbatim.
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.match(source, /refusalText\(answer, command\)/);
  assert.match(source, /role="alert"/);
  // No second command gateway is introduced.
  assert.equal(source.includes('queueCadCommand'), false);
});

test('the search box filters only the list and shows honest empty states', async () => {
  const source = await readModule('domains/concept/ComponentsPanel.tsx');
  assert.match(source, /componentPanelRows\(blocks, query\)/);
  assert.match(source, /type="search"/);
  assert.match(source, /placeholder=\{t\('concept\.components\.search'\)\}/);
  assert.match(source, /aria-label=\{t\('concept\.components\.search'\)\}/);
  assert.match(source, /onChange=\{event => setQuery\(event\.currentTarget\.value\)\}/);
  assert.match(source, /concept\.components\.search_clear/);
  assert.match(source, /setQuery\(''\)/);
  // Empty drawing, no match and the honest 12-row notice are all real states.
  assert.match(source, /listing\.total === 0/);
  assert.match(source, /listing\.matched === 0/);
  assert.match(source, /concept\.components\.empty/);
  assert.match(source, /concept\.components\.search_empty/);
  assert.match(source, /listing\.truncated/);
  assert.match(source, /concept\.components\.limit_hint/);
  // Selection-aware hints.
  assert.match(source, /selectionCount\(shell\.status\?\.selection\)/);
  assert.match(source, /concept\.components\.selection_count/);
  assert.match(source, /concept\.components\.replace_no_selection/);
  assert.match(source, /concept\.components\.create_no_selection/);
  assert.match(source, /concept\.components\.make_unique_no_selection/);
  assert.match(source, /concept\.components\.name_required/);
  assert.match(source, /concept\.components\.unavailable/);
  assert.match(source, /title=\{insertTitle\}/);
  assert.match(source, /title=\{replaceTitle\}/);
  assert.match(source, /title=\{createHint\}/);
  assert.match(source, /title=\{makeUniqueHint\}/);
  assert.match(source, /title=\{explodeHint\}/);
  assert.match(source, /disabled=\{insertDisabled\}/);
  assert.match(source, /disabled=\{replaceDisabled\}/);
  assert.match(source, /disabled=\{!gates\.canCreate\}/);
  assert.match(source, /disabled=\{!gates\.canMakeUnique\}/);
  assert.match(source, /disabled=\{!gates\.canExplode\}/);
  assert.match(source, /concept\.components\.explode_no_selection/);
  assert.match(source, /concept\.components\.explode_hint/);
  assert.match(source, /concept\.components\.explode_failed/);
  // No fabricated thumbnail or library artwork.
  assert.equal(/<img\b/.test(source), false, 'no fabricated thumbnail image');
  assert.equal(source.includes('data:image'), false);
  assert.match(source, /componentMonogram\(block\.name\)/);
  assert.match(source, /t\('concept\.components\.unnamed'\)/);
});

test('the Components stylesheet matches the measured reference metrics and colours', async () => {
  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  const css = await readModule('domains/concept/concept-components.css');
  assert.match(css, /\.concept-tray--default \.concept-tray__body \.concept-components \{/);
  assert.ok(css.includes('margin: -12px -16px -8px;'), 'panel pulls back to the 8px inset');
  assert.ok(css.includes(`min-height: ${fixture.collection.minHeight}px;`));
  assert.ok(css.includes(`width: ${fixture.collection.previewSize}px;`));
  assert.ok(css.includes(`height: ${fixture.collection.previewSize}px;`));
  assert.ok(css.includes(`font-size: ${fixture.collection.nameFontSize}px;`));
  assert.ok(css.includes(`font-size: ${fixture.collection.countFontSize}px;`));
  assert.ok(css.includes(`background: ${fixture.collection.background};`));
  assert.ok(css.includes(`border: 1px solid ${fixture.collection.border};`));
  assert.ok(css.includes(`background: ${fixture.collection.previewBackground};`));
  assert.ok(css.includes(`border: 1px solid ${fixture.collection.previewBorder};`));
  assert.ok(css.includes(`min-height: ${fixture.search.toolbarHeight}px;`));
  assert.ok(css.includes(`height: ${fixture.search.height}px;`));
  assert.ok(css.includes(`width: ${fixture.search.clearSize}px;`));
  assert.ok(css.includes(`background: ${fixture.search.background};`));
  assert.ok(css.includes(`background: ${fixture.search.fieldBackground};`));
  assert.ok(css.includes(`border: 1px solid ${fixture.search.fieldBorder};`));
  assert.ok(css.includes(`caret-color: ${fixture.panel.accent};`));
  assert.ok(css.includes(`min-height: ${fixture.row.minHeight}px;`));
  assert.ok(css.includes(`grid-template-columns: ${fixture.row.thumbSize}px minmax(0, 1fr);`));
  assert.ok(css.includes(`border-bottom: 1px solid ${fixture.row.separator};`));
  assert.ok(css.includes(`background: ${fixture.row.background};`));
  assert.ok(css.includes(`background: ${fixture.row.hover};`));
  assert.ok(css.includes(`background: ${fixture.row.thumbBackground};`));
  assert.ok(css.includes(`border: 1px solid ${fixture.row.thumbBorder};`));
  assert.ok(css.includes(`font-size: ${fixture.row.metaFontSize}px;`));
  assert.ok(css.includes(`color: ${fixture.row.text};`));
  assert.ok(css.includes(`color: ${fixture.row.muted};`));
  assert.ok(css.includes(`max-height: ${fixture.list.maxHeight}px;`));
  assert.equal(fixture.list.limit, COMPONENT_LIST_LIMIT);
  assert.ok(css.includes(`min-height: ${fixture.action.minHeight}px;`));
  assert.ok(css.includes(`border: 1px solid ${fixture.action.border};`));
  assert.ok(css.includes(`background: ${fixture.action.background};`));
  assert.ok(css.includes(`background: ${fixture.action.hover};`));
  assert.ok(css.includes(`background: ${fixture.action.active};`));
  assert.ok(css.includes(`background: ${fixture.action.disabledBackground};`));
  assert.ok(css.includes(`color: ${fixture.action.disabledText};`));
  assert.ok(css.includes(`color: ${fixture.action.text};`));
  assert.ok(css.includes(`font-size: ${fixture.action.fontSize}px;`));
  // Comments may name the fixture file; the CSS rules themselves must carry
  // no copied reference image or product name.
  const rules = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.doesNotMatch(rules, /url\(|data:image|SketchUp|Trimble/i, 'no copied reference image');
  // The component loads its own stylesheet instead of editing shared regions.
  const source = await readModule('domains/concept/ComponentsPanel.tsx');
  assert.match(source, /import '\.\/concept-components\.css';/);
  assert.match(source, /<Icon name="search" size=\{14\} \/>/);
});

test('the Components copy is bilingual, neutral and free of development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.components.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.components.')).sort();
  assert.deepEqual(zhKeys, enKeys);
  assert.ok(zhKeys.length >= 20, 'the panel keeps its existing copy and adds the new keys');

  const devCopy = /SketchUp|Trimble|AutoCAD|SolidWorks|Revit|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bpending\b|宿主|\bhost\b/i;
  for (const key of zhKeys) {
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.doesNotMatch(zh[key], devCopy, `zh ${key}`);
    assert.doesNotMatch(en[key], devCopy, `en ${key}`);
  }

  const required = [
    'in_model',
    'search',
    'search_clear',
    'search_empty',
    'count',
    'limit_hint',
    'unnamed',
    'create_group',
    'create_no_selection',
    'make_unique_no_selection',
    'name_required',
    'selection_count',
    'unavailable',
    'explode',
    'explode_hint',
    'explode_no_selection',
    'explode_failed',
  ];
  for (const suffix of required) {
    const key = `concept.components.${suffix}`;
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
  }
  for (const key of [
    'concept.components.members',
    'concept.components.count',
    'concept.components.selection_count',
  ]) {
    assert.match(zh[key], /\{count\}/, `zh ${key} placeholder`);
    assert.match(en[key], /\{count\}/, `en ${key} placeholder`);
  }
  assert.match(zh['concept.components.search_empty'], /\{query\}/);
  assert.match(en['concept.components.search_empty'], /\{query\}/);
  assert.match(zh['concept.components.explode_failed'], /\{reason\}/);
  assert.match(en['concept.components.explode_failed'], /\{reason\}/);
  for (const locale of [zh, en]) {
    assert.match(locale['concept.components.limit_hint'], /\{shown\}/);
    assert.match(locale['concept.components.limit_hint'], /\{total\}/);
  }
  assert.equal(zh['concept.components.in_model'], '模型中');
  assert.equal(en['concept.components.in_model'], 'In Model');
  assert.equal(zh['concept.components.unnamed'], '未命名组件');
  assert.equal(en['concept.components.unnamed'], 'Unnamed component');
  // The old development-tone wording is gone from the panel's own keys.
  assert.doesNotMatch(zh['concept.components.replace_invalid'], /无法发送/);
  assert.doesNotMatch(en['concept.components.replace_invalid'], /cannot be sent/i);
  assert.doesNotMatch(zh['concept.components.empty'], /块定义/);
  // The replace explanation keeps the behavior the shared snapshot test reads.
  assert.match(zh['concept.components.replace_hint'], /替换为列表中的其他组件/);
  assert.match(zh['concept.components.replace_hint'], /原有位置与属性保持不变/);
  assert.match(en['concept.components.replace_hint'], /replace it with another component/i);
  assert.match(en['concept.components.replace_hint'], /attributes are kept/i);
});
