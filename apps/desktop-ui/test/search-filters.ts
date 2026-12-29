// Split out of `concept-components-panel.test.ts` (piece 2) to keep both files within the 500-line gate.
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
  componentRowInsertCommand,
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

test('the row insert selector gates unnamed, unavailable and loading rows', () => {
  const ready = { insertCommandAvailable: true, loading: false };
  assert.equal(componentRowInsertCommand('Widget', ready), 'INSERT Widget');
  assert.equal(componentRowInsertCommand('Cabin Two', ready), 'INSERT Cabin Two');
  assert.equal(componentRowInsertCommand('  door  ', ready), 'INSERT door');
  for (const name of [null, undefined, '', '   ', 'A\nB', 'A\rB']) {
    assert.equal(componentRowInsertCommand(name, ready), null, JSON.stringify(name));
  }
  assert.equal(
    componentRowInsertCommand('Widget', { insertCommandAvailable: false, loading: false }),
    null,
  );
  assert.equal(
    componentRowInsertCommand('Widget', { insertCommandAvailable: true, loading: true }),
    null,
    'a loading drawing never receives a row insert',
  );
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
  assert.match(source, /componentRowInsertCommand\(block\.name/);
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
  // The Insert button, row double-click and Enter/Space share one handler,
  // and that handler is the only place the panel submits the INSERT command.
  assert.match(source, /const insertComponent = \(command: string \| null\) => \{/);
  assert.match(source, /void shell\.submitCommand\(command\)\.catch/);
  assert.equal(
    (source.match(/shell\.submitCommand\(command\)/g) ?? []).length,
    1,
    'one shared Insert submission path',
  );
  assert.equal(
    (source.match(/insertComponent\(insertCommand\)/g) ?? []).length,
    3,
    'the Insert button, double-click and Enter/Space call the same handler',
  );
  assert.match(source, /onClick=\{\(\) => insertComponent\(insertCommand\)\}/);
  assert.match(source, /onDoubleClick=\{event => \{[\s\S]*?insertComponent\(insertCommand\);/);
  assert.match(source, /onKeyDown=\{event => \{[\s\S]*?insertComponent\(insertCommand\);/);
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

test('a real component row inserts on double click and Enter/Space through the one Insert handler', async () => {
  const source = await readModule('domains/concept/ComponentsPanel.tsx');
  // One Insert handler is shared by the row button, double-click and keyboard.
  assert.match(source, /const insertComponent = \(command: string \| null\) => \{/);
  assert.match(source, /if \(command === null \|\| !gates\.canInsert\) return;/);
  assert.match(source, /setInsertError\(''\);/);
  assert.match(source, /void shell\.submitCommand\(command\)\.catch\(\(reason: unknown\) => \{/);
  assert.match(
    source,
    /setInsertError\(reason instanceof Error \? reason\.message : String\(reason\)\)/,
  );
  assert.equal(
    (source.match(/shell\.submitCommand\(command\)/g) ?? []).length,
    1,
    'one shared Insert submission path',
  );
  // The row command exists only for a named row while INSERT is admitted and
  // the drawing is not loading; the no-document branch returns before the list.
  assert.match(
    source,
    /const insertCommand = componentRowInsertCommand\(block\.name, \{\s*insertCommandAvailable: gates\.canInsert,\s*loading: shell\.loading,\s*\}\);/,
  );
  assert.match(source, /insertCommandAvailable: shell\.canCommand\('INSERT'\) && !shell\.loading/);
  assert.match(source, /const insertDisabled = insertCommand === null;/);
  assert.match(source, /disabled=\{insertDisabled\}/);
  assert.match(
    source,
    /if \(documentLabel === null\) \{\s*return <p className="concept-panel__hint">\{t\('concept\.components\.no_document'\)\}<\/p>;\s*\}/,
  );
  // Double-click inserts once through the shared handler; inner buttons stop
  // their own double-click from bubbling to the row.
  assert.match(
    source,
    /onDoubleClick=\{event => \{[\s\S]*?target\.closest\('button'\) !== null[\s\S]*?insertComponent\(insertCommand\);/,
  );
  assert.match(source, /onClick=\{\(\) => insertComponent\(insertCommand\)\}/);
  assert.equal(
    (source.match(/onClick=\{\(\) => insertComponent\(insertCommand\)\}/g) ?? []).length,
    1,
    'the row itself has no single-click insert',
  );
  assert.equal(
    (source.match(/onDoubleClick=\{event => event\.stopPropagation\(\)\}/g) ?? []).length,
    2,
    'the Insert and Replace buttons stop their double-clicks',
  );
  // Keyboard: only the focused row itself, Enter/Space, and no key repeat.
  assert.match(source, /tabIndex=\{insertDisabled \? undefined : 0\}/);
  assert.match(
    source,
    /onKeyDown=\{event => \{[\s\S]*?event\.target !== event\.currentTarget[\s\S]*?event\.key !== 'Enter' && event\.key !== ' '[\s\S]*?event\.repeat[\s\S]*?event\.preventDefault\(\);[\s\S]*?insertComponent\(insertCommand\);/,
  );
  assert.match(
    source,
    /const rowTitle = insertDisabled\s*\? undefined\s*: t\('concept\.components\.double_click_hint'\);/,
  );
  // A rejection keeps the host's sentence and never claims success.
  assert.match(source, /concept\.components\.insert_failed/);
  assert.match(source, /role="alert"/);
  // Only the historical Replace path calls cad_command directly.
  assert.equal((source.match(/invoke\('cad_command'/g) ?? []).length, 1);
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

test('switching documents resets only the local component drafts and errors', async () => {
  const source = await readModule('domains/concept/ComponentsPanel.tsx');

  assert.match(source, /import React, \{ useEffect, useMemo, useRef, useState \} from 'react';/);
  const reset = source.match(
    /useEffect\(\(\) => \{\s*setName\(''\);\s*setQuery\(''\);\s*setInsertError\(''\);\s*setReplaceError\(''\);\s*setExplodeError\(''\);\s*\}, \[documentLabel\]\);/,
  );
  assert.ok(reset !== null, 'document-label effect clears the five local drafts and errors');
  assert.equal((source.match(/\buseEffect\(/g) ?? []).length, 1,
    'the reset is the panel\'s only effect');

  const effect = reset[0];
  for (const setter of ['setName', 'setQuery', 'setInsertError', 'setReplaceError', 'setExplodeError']) {
    assert.equal(effect.split(`${setter}('')`).length - 1, 1, `${setter} cleared once`);
  }
  for (const untouched of [
    'blocks', 'selection', 'shell', 'invoke', 'runCommand', 'submitCommand',
    'canCommand', 'store', 'localStorage', 'sessionStorage', 'useState', 'setState',
  ]) {
    assert.ok(!effect.includes(untouched), `document switch must not touch ${untouched}`);
  }

  // Every reset target starts empty, so the initial mount runs a no-op; the
  // effect is unconditional (no early return) and sits before the no-document
  // branch so hooks keep their order.
  for (const decl of [
    "const [name, setName] = useState('');",
    "const [query, setQuery] = useState('');",
    "const [insertError, setInsertError] = useState('');",
    "const [replaceError, setReplaceError] = useState('');",
    "const [explodeError, setExplodeError] = useState('');",
  ]) {
    assert.ok(source.includes(decl), decl);
  }
  assert.ok(source.indexOf('useEffect(() => {') < source.indexOf('if (documentLabel === null) {'),
    'the reset runs before the no-document early return');
  assert.doesNotMatch(effect, /if \(documentLabel/, 'the reset is not gated on a document');
});

function stripComments(source: string): string {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}
export { BLOCKS, FIXTURE, LOADED, stripComments };
