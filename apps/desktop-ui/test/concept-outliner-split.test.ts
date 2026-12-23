// Outliner pure logic split structure (round 165).
//
// The row model lives in outliner-rows.ts, the command builders and admission
// gates live in outliner-commands.ts, and the row name keyboard navigation
// lives in outliner-navigation.ts; outliner.ts keeps the wire reader, the row
// visibility/filter/menu logic and re-exports every previous named export so
// the panel and the existing behaviour suites keep one import surface. This
// suite pins the complete export set, the one-way imports, purity and the
// file-size bands.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import * as wire from '../src/domains/concept/outliner.ts';
import * as rowsModule from '../src/domains/concept/outliner-rows.ts';
import * as commandsModule from '../src/domains/concept/outliner-commands.ts';
import * as navigationModule from '../src/domains/concept/outliner-navigation.ts';

const LOGIC_FILES = [
  'domains/concept/outliner.ts',
  'domains/concept/outliner-rows.ts',
  'domains/concept/outliner-commands.ts',
  'domains/concept/outliner-navigation.ts',
];

const ROW_EXPORTS = ['OutlinerRow', 'OutlinerAnswer', 'outlinerRowKey'];

const COMMAND_EXPORTS = [
  'groupRenameCommand',
  'outlinerRowRenamable',
  'selectedOutlinerIds',
  'groupCreateCommand',
  'groupEditCommand',
  'ungroupCommands',
  'OUTLINER_ZOOM_COMMAND',
  'outlinerZoomSelectionCommand',
  'OUTLINER_ERASE_COMMAND',
  'outlinerEraseSelectionCommand',
  'outlinerRowDeletable',
];

const NAVIGATION_EXPORTS = [
  'OutlinerRowNameKeyModifiers',
  'OutlinerRowNameKeyGuards',
  'OUTLINER_ROW_NAME_NAVIGATION_KEYS',
  'OutlinerRowNameNavigationKey',
  'isOutlinerRowNameNavigationKey',
  'OutlinerRowNameNavigation',
  'outlinerRowNameNavigation',
];

const WIRE_EXPORTS = [
  'OUTLINER_COMMAND',
  'parseOutlinerAnswer',
  'visibleOutlinerRows',
  'outlinerCollapsibleKeys',
  'collapseAllOutlinerRows',
  'expandAllOutlinerRows',
  'ReorderPlan',
  'reorderPlan',
  'OUTLINER_MENU_ITEMS',
  'OUTLINER_MENU_SECTIONS',
  'OutlinerMenuItem',
  'OutlinerMenuSection',
  'OutlinerMenuModel',
  'OutlinerRowMenuInput',
  'OutlinerRowMenuKeyModifiers',
  'OutlinerRowMenuKeyGuards',
  'isOutlinerRowMenuKey',
  'buildOutlinerRowMenu',
  'outlinerMenuItems',
  'outlinerRowIcon',
  'OutlinerFilter',
  'filterOutlinerRows',
  'OutlinerPanelView',
  'outlinerPanelRows',
  'readOutliner',
];

const ALL_EXPORTS = [
  ...WIRE_EXPORTS,
  ...ROW_EXPORTS,
  ...COMMAND_EXPORTS,
  ...NAVIGATION_EXPORTS,
];

const COMMAND_VALUE_EXPORTS = [
  'groupRenameCommand',
  'outlinerRowRenamable',
  'selectedOutlinerIds',
  'groupCreateCommand',
  'groupEditCommand',
  'ungroupCommands',
  'OUTLINER_ZOOM_COMMAND',
  'outlinerZoomSelectionCommand',
  'OUTLINER_ERASE_COMMAND',
  'outlinerEraseSelectionCommand',
  'outlinerRowDeletable',
];

const NAVIGATION_VALUE_EXPORTS = [
  'OUTLINER_ROW_NAME_NAVIGATION_KEYS',
  'isOutlinerRowNameNavigationKey',
  'outlinerRowNameNavigation',
];

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function declaredExports(source) {
  return [...source.matchAll(
    /^export\s+(?:async\s+)?(?:function|const|interface|type|class)\s+([A-Za-z0-9_]+)/gm,
  )].map(match => match[1]);
}

function reexportedNames(source) {
  const names = [];
  for (const match of source.matchAll(
    /^export\s+(?:type\s+)?\{([^}]*)\}\s+from\s+'[^']+';/gm,
  )) {
    for (const entry of match[1].split(',')) {
      const trimmed = entry.trim();
      if (!trimmed) continue;
      names.push(trimmed.split(/\s+as\s+/).pop().trim());
    }
  }
  return names;
}

function importsOf(source) {
  return [...source.matchAll(/from '([^']+)';/g)].map(match => match[1]);
}

test('the split keeps every previous Outliner named export on the wire module', async () => {
  const main = await readModule('domains/concept/outliner.ts');
  const rows = await readModule('domains/concept/outliner-rows.ts');
  const commands = await readModule('domains/concept/outliner-commands.ts');
  const navigation = await readModule('domains/concept/outliner-navigation.ts');

  // Every export the original module exposed is still a named export of the
  // wire module, with no duplicate declaration.
  const names = [...declaredExports(main), ...reexportedNames(main)];
  assert.deepEqual([...new Set(names)].sort(), [...ALL_EXPORTS].sort());
  assert.equal(names.length, ALL_EXPORTS.length, 'no export is declared twice');

  // The wire module defines only the wire, row view, menu and read surface; the
  // moved vocabulary is owned by the helpers and re-exported from there.
  assert.deepEqual(declaredExports(main).sort(), [...WIRE_EXPORTS].sort());
  assert.deepEqual([...new Set(reexportedNames(main))].sort(), [
    ...ROW_EXPORTS,
    ...COMMAND_EXPORTS,
    ...NAVIGATION_EXPORTS,
  ].sort());

  for (const [file, source, owned] of [
    ['outliner-rows.ts', rows, ROW_EXPORTS],
    ['outliner-commands.ts', commands, COMMAND_EXPORTS],
    ['outliner-navigation.ts', navigation, NAVIGATION_EXPORTS],
  ]) {
    assert.deepEqual(declaredExports(source).sort(), [...owned].sort(), `${file} exports its vocabulary`);
    for (const name of owned) {
      assert.doesNotMatch(main, new RegExp(`^export\\s+(?:async\\s+)?(?:function|const|interface|type|class)\\s+${name}\\b`, 'm'),
        `${name} is not redeclared by outliner.ts`);
    }
  }

  // The wire module imports the helpers it still uses internally and re-exports
  // from all three; no unrelated module appears in its import set.
  assert.deepEqual([...new Set(importsOf(main))].sort(), [
    '../../host/invoke.ts',
    '../../icons.tsx',
    './outliner-commands.ts',
    './outliner-navigation.ts',
    './outliner-rows.ts',
  ].sort());
  assert.match(main, /import \{[\s\S]*?\} from '\.\/outliner-commands\.ts';/);
  assert.match(main, /import \{ outlinerRowKey \} from '\.\/outliner-rows\.ts';/);
  assert.match(main, /import type \{ OutlinerAnswer, OutlinerRow \} from '\.\/outliner-rows\.ts';/);
});

test('the wire module re-exports the helper functions and constants as the same values', () => {
  assert.equal(wire.outlinerRowKey, rowsModule.outlinerRowKey);
  for (const name of COMMAND_VALUE_EXPORTS) {
    assert.notEqual(commandsModule[name], undefined, `${name} stays a command export`);
    assert.equal(wire[name], commandsModule[name], `${name} stays the same value on the wire module`);
  }
  for (const name of NAVIGATION_VALUE_EXPORTS) {
    assert.ok(commandsModule[name] === undefined, `${name} is not owned by the command module`);
    assert.equal(wire[name], navigationModule[name], `${name} stays the same value on the wire module`);
  }
});

test('the helper modules are pure, one-way and import-cycle free', async () => {
  const [main, rows, commands, navigation] = await Promise.all(LOGIC_FILES.map(readModule));

  assert.deepEqual(importsOf(rows), []);
  assert.deepEqual(importsOf(navigation), []);
  assert.deepEqual([...new Set(importsOf(commands))], ['./outliner-rows.ts']);

  // The dependency direction is one-way: the helpers never reach back to the
  // wire module or to a sibling that imports them.
  const graph = {
    'outliner.ts': [...new Set(importsOf(main).filter(spec => spec.startsWith('./outliner-')))].sort(),
    'outliner-rows.ts': [...new Set(importsOf(rows).filter(spec => spec.startsWith('./outliner-')))],
    'outliner-commands.ts': [...new Set(importsOf(commands).filter(spec => spec.startsWith('./outliner-')))],
    'outliner-navigation.ts': [...new Set(importsOf(navigation).filter(spec => spec.startsWith('./outliner-')))],
  };
  assert.deepEqual(graph['outliner.ts'], [
    './outliner-commands.ts',
    './outliner-navigation.ts',
    './outliner-rows.ts',
  ].sort());
  assert.deepEqual(graph['outliner-rows.ts'], []);
  assert.deepEqual(graph['outliner-commands.ts'], ['./outliner-rows.ts']);
  assert.deepEqual(graph['outliner-navigation.ts'], []);
  assert.ok(!graph['outliner-rows.ts'].includes('./outliner.ts'));
  assert.ok(!graph['outliner-commands.ts'].includes('./outliner.ts'));
  assert.ok(!graph['outliner-navigation.ts'].includes('./outliner.ts'));
  assert.ok(!graph['outliner-commands.ts'].includes('./outliner-navigation.ts'));
  assert.ok(!graph['outliner-rows.ts'].includes('./outliner-commands.ts'));

  // The helpers stay pure: no React/hooks, shell, IPC, command dispatch, state,
  // storage, browser globals or event wiring. Comments are stripped first so
  // the module prose can still explain that boundary.
  for (const [file, source] of [
    ['outliner-rows.ts', rows],
    ['outliner-commands.ts', commands],
    ['outliner-navigation.ts', navigation],
  ]) {
    const code = stripComments(source);
    for (const forbidden of [
      'react', 'useState', 'useEffect', 'useRef', 'useMemo', 'useReducer',
      'useCallback', 'useSyncExternalStore', 'useShell', 'useI18n',
      'invoke(', 'submitCommand', 'runCommand', 'cad_command', 'shell.',
      'localStorage', 'sessionStorage', 'createPortal', 'addEventListener',
      'document.', 'window.', 'readOutliner', 'buildOutlinerRowMenu',
    ]) {
      assert.ok(!code.includes(forbidden), `${file} must not contain ${forbidden}`);
    }
  }
});

test('the wire module shrinks into its target band and every module stays under the ceiling', async () => {
  const sources = await Promise.all(LOGIC_FILES.map(readModule));
  const [main, rows, commands, navigation] = sources;

  const mainLines = main.split('\n').length;
  assert.ok(mainLines >= 450 && mainLines <= 700, `outliner.ts is ${mainLines} lines`);
  for (const [file, source] of [
    ['outliner-rows.ts', rows],
    ['outliner-commands.ts', commands],
    ['outliner-navigation.ts', navigation],
  ]) {
    const lines = source.split('\n').length;
    assert.ok(lines > 0 && lines < 1000, `${file} is ${lines} lines`);
  }
});
