// The FeatureManager component/body row shortcut menu contract.
//
// Component and body rows reuse the three real selection commands the
// selection context toolbar already offers (`MATERIALS`, `HIDEOBJECTS`,
// `ZOOM OBJECT`) plus its chrome-local properties palette action. The model is
// pure; the component wiring reads the shipped source text. No React, DOM or
// host is needed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  ROW_CONTEXT_MENU_ITEMS,
  ROW_CONTEXT_MENU_SECTION,
  buildRowContextMenu,
  isRowContextMenuProperties,
  isRowContextMenuTarget,
  rowContextMenuCommand,
} from '../src/domains/mechanical/row-context-menu.ts';
import { SELECTION_CONTEXT_TOOLBAR_ENTRIES } from '../src/domains/mechanical/selection-context-toolbar.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';

const TREE = 'domains/mechanical/MechanicalTree.tsx';
const HELPER = 'domains/mechanical/row-context-menu.ts';

/** Build one component row; the body variant overrides the kind. */
function row(overrides = {}) {
  return {
    kind: 'component',
    id: 7,
    token: 'component',
    status: 'ready',
    order: null,
    inputs: 0,
    parameters: 0,
    value: null,
    members: [],
    mirrored: false,
    ...overrides,
  };
}

function itemsOf(model) {
  return model.sections.flatMap(section => section.items);
}

function between(source, start, end) {
  const from = source.indexOf(start);
  const to = source.indexOf(end, from + start.length);
  assert.ok(from >= 0, `${start} is present`);
  assert.ok(to > from, `${end} follows ${start}`);
  return source.slice(from, to);
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

const EXPECTED = [
  [ROW_CONTEXT_MENU_ITEMS.appearance, 'mechanical.item.appearance', 'MATERIALS', 'palette'],
  [ROW_CONTEXT_MENU_ITEMS.hide, 'draw.kind.hideobjects', 'HIDEOBJECTS', 'eyeOff'],
  [ROW_CONTEXT_MENU_ITEMS.zoom, 'toolbar.zoom_object', 'ZOOM OBJECT', 'fit'],
  [ROW_CONTEXT_MENU_ITEMS.properties, 'properties.panel', null, 'properties'],
];

test('component and body rows get the four real actions in order', () => {
  for (const kind of ['component', 'body']) {
    const rowValue = row({ kind });
    assert.equal(isRowContextMenuTarget(rowValue), true);
    const menu = buildRowContextMenu(rowValue, () => true);
    assert.ok(menu !== null, `${kind} has a row menu`);
    assert.equal(ROW_CONTEXT_MENU_SECTION, 'row');
    assert.deepEqual(menu.sections.map(section => section.id), [ROW_CONTEXT_MENU_SECTION]);
    assert.deepEqual(
      itemsOf(menu).map(item => [item.id, item.key, item.command, item.icon, item.enabled]),
      EXPECTED.map(([id, key, command, icon]) => [id, key, command, icon, true]),
    );
  }
});

test('canCommand drives enabled and a disabled row keeps its command', () => {
  const calls = [];
  const menu = buildRowContextMenu(row(), command => {
    calls.push(command);
    return command !== 'HIDEOBJECTS';
  });
  assert.deepEqual(calls, ['MATERIALS', 'HIDEOBJECTS', 'ZOOM OBJECT']);
  assert.deepEqual(
    itemsOf(menu).map(item => [item.id, item.enabled, item.command]),
    [
      [ROW_CONTEXT_MENU_ITEMS.appearance, true, 'MATERIALS'],
      [ROW_CONTEXT_MENU_ITEMS.hide, false, 'HIDEOBJECTS'],
      [ROW_CONTEXT_MENU_ITEMS.zoom, true, 'ZOOM OBJECT'],
      [ROW_CONTEXT_MENU_ITEMS.properties, true, null],
    ],
    'a refused action stays visible and disabled with its command intact',
  );

  const refused = buildRowContextMenu(row(), () => false);
  for (const item of itemsOf(refused)) {
    if (isRowContextMenuProperties(item.id)) {
      assert.equal(item.enabled, true, 'the chrome-local palette entry needs no command admission');
      assert.equal(item.command, null, 'the palette entry never carries a router command');
      continue;
    }
    assert.equal(item.enabled, false, `${item.id} follows canCommand`);
    assert.notEqual(item.command, null, `${item.id} keeps its real command`);
  }

  const rowValue = row();
  assert.equal(rowContextMenuCommand(ROW_CONTEXT_MENU_ITEMS.appearance, rowValue, () => true), 'MATERIALS');
  assert.equal(rowContextMenuCommand(ROW_CONTEXT_MENU_ITEMS.zoom, rowValue, () => true), 'ZOOM OBJECT');
  assert.equal(
    rowContextMenuCommand(ROW_CONTEXT_MENU_ITEMS.properties, rowValue, () => true),
    null,
    'the palette entry is never routed through the command funnel',
  );
  assert.equal(
    rowContextMenuCommand(ROW_CONTEXT_MENU_ITEMS.hide, rowValue, () => false),
    null,
    'a disabled item never yields a command',
  );
  assert.equal(rowContextMenuCommand('row.rename', rowValue, () => true), null);
});

test('only component and body rows admit the row menu', () => {
  for (const kind of ['feature', 'mate', 'sketch', 'weldment', 'cutlist', 'unknown', '']) {
    const other = row({ kind });
    assert.equal(isRowContextMenuTarget(other), false, `${JSON.stringify(kind)} is not a row-menu target`);
    assert.equal(buildRowContextMenu(other, () => true), null);
    assert.equal(rowContextMenuCommand(ROW_CONTEXT_MENU_ITEMS.appearance, other, () => true), null);
  }
});

test('the row menu reuses the selection toolbar commands, keys and icons', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);
  const toolbar = SELECTION_CONTEXT_TOOLBAR_ENTRIES.slice(0, 4);
  assert.deepEqual(
    toolbar.slice(0, 3).map(entry => [entry.labelKey, entry.command, entry.icon]),
    EXPECTED.slice(0, 3).map(([, key, command, icon]) => [key, command, icon]),
    'the row menu is the same three real commands, in the same order',
  );
  assert.deepEqual(
    [toolbar[3].labelKey, toolbar[3].icon, toolbar[3].action, toolbar[3].command],
    ['properties.panel', 'properties', SHELL_ACTIONS.properties, undefined],
    'the fourth toolbar entry is the same chrome-local properties action',
  );
  assert.equal(
    EXPECTED[3][2],
    null,
    'the row menu properties entry carries no router command',
  );
  for (const [, key] of EXPECTED) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing the existing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing the existing ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, `${key} is not empty`);
  }
});

test('the helper adds no command, IPC, storage or catalog lookup', async () => {
  const helper = await readModule(HELPER);
  assert.match(helper, /const ROW_CONTEXT_MENU_SECTION = 'row';/);
  assert.match(helper, /properties: 'mechanical\.row_menu\.properties',/);
  assert.doesNotMatch(helper, /invoke\(|@tauri-apps|\bcad_[a-z_]+/);
  assert.doesNotMatch(helper, /localStorage|sessionStorage|indexedDB|fetch\(/);
  assert.doesNotMatch(helper, /\bt\(/, 'labels stay catalog keys; the helper never resolves text');
  assert.doesNotMatch(
    helper,
    /import\s+[^;]*actions\.ts|shell\.(?:runAction|runCommand)\(/,
    'the helper imports no action catalog and owns no dispatch',
  );
});

test('MechanicalTree right-clicks select the row before opening the shared row menu', async () => {
  const tree = await readModule(TREE);

  assert.ok(tree.includes(
    "import { buildRowContextMenu, isRowContextMenuProperties, rowContextMenuCommand } from './row-context-menu.ts';",
  ));
  assert.ok(tree.includes("import { SHELL_ACTIONS } from '../../ribbon/actions.ts';"));
  assert.equal(
    (tree.match(/onContextMenu=\{event => rowContextMenu\(event, row\)\}/g) ?? []).length,
    2,
    'exactly the component and body rows get the row-menu handler',
  );
  const components = between(tree, '{components.map(row => (', '{mates.length > 0 ? (');
  const bodies = between(tree, '{bodies.map(row => {', '</ul>');
  assert.ok(components.includes('onContextMenu={event => rowContextMenu(event, row)}'));
  assert.ok(bodies.includes('onContextMenu={event => rowContextMenu(event, row)}'));

  const handler = between(tree, 'const rowContextMenu =', 'const runFeatureToolbarItem');
  assert.ok(handler.includes('event.preventDefault();'));
  assert.ok(handler.includes('event.stopPropagation();'));
  assert.ok(handler.includes('void openRowMenu(row, event.clientX, event.clientY);'));

  const open = between(tree, 'const openRowMenu =', 'const runRowMenu');
  assert.ok(open.includes('rowMenuRequestRef.current += 1;'));
  assert.ok(open.includes('const request = rowMenuRequestRef.current;'));
  assert.ok(open.includes('const document = documentLabel;'));
  assert.ok(open.includes('setMenu(null);'));
  assert.ok(open.includes('setBarMenu(null);'));
  assert.ok(open.includes('if (!await selectRow([row.id])) return;'));
  assert.ok(open.includes('if (rowMenuRequestRef.current !== request) return;'));
  assert.ok(open.includes('if (document === null || labelRef.current !== document) return;'));
  assert.ok(open.includes('setMenu({ row, x, y, rowMenu: true });'));
  assert.doesNotMatch(open, /invoke\(|cad_command|runCommand|setLocalSelectedKey/);

  const select = between(tree, 'const selectRow = async', 'const loadFeatureIntoEdit');
  assert.ok(select.includes('Promise<boolean>'), 'selection reports whether it completed');
  assert.ok(select.includes('return true;'));
  assert.ok(select.includes('return false;'));
});

test('a row-menu click closes the menu and dispatches only the admitted command', async () => {
  const tree = await readModule(TREE);
  const run = between(tree, 'const runRowMenu =', 'const rowContextMenu =');
  assert.ok(run.includes('const target = menu;'));
  assert.ok(run.includes('closeRowMenu();'));
  assert.ok(run.includes('if (target === null || target.rowMenu !== true) return;'));
  const propertiesAt = run.indexOf('if (isRowContextMenuProperties(item.id))');
  assert.ok(propertiesAt >= 0, 'the properties entry has its own action branch');
  const actionAt = run.indexOf('shell.runAction(SHELL_ACTIONS.properties);', propertiesAt);
  assert.ok(actionAt > propertiesAt, 'properties runs the chrome action');
  const actionReturnAt = run.indexOf('return;', actionAt);
  assert.ok(actionReturnAt > actionAt, 'properties returns before the command path');
  const commandAt = run.indexOf('const command = rowContextMenuCommand(item.id, target.row, shell.canCommand);');
  assert.ok(commandAt > actionReturnAt, 'command items still use the admitted-command helper');
  assert.ok(run.includes('const command = rowContextMenuCommand(item.id, target.row, shell.canCommand);'));
  assert.ok(run.includes('if (command === null) return;'));
  assert.ok(run.includes('shell.runCommand(command);'));
  assert.doesNotMatch(run, /invoke\(|cad_command|setLocalSelectedKey|setSelectError|setNonce|setEditError/);
  assert.doesNotMatch(run, /runCommand\([^)]*properties/, 'properties is never sent through runCommand');
  assert.equal(
    (run.match(/shell\.runAction\(SHELL_ACTIONS\.properties\)/g) ?? []).length,
    1,
    'only the properties entry takes the action lane',
  );

  const close = between(tree, 'const closeRowMenu =', 'const openRowMenu =');
  assert.ok(close.includes('rowMenuRequestRef.current += 1;'));
  assert.ok(close.includes('setMenu(null);'));

  // The command literals stay in the pure helper; the tree never invents one.
  for (const literal of ['MATERIALS', 'HIDEOBJECTS', 'ZOOM OBJECT']) {
    assert.equal(tree.includes(literal), false, `${literal} is not hardcoded in the tree`);
  }
  const commands = [...new Set([...tree.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(commands, ['cad_command', 'cad_select_entities'], 'no new IPC command');
  assert.doesNotMatch(tree, /localStorage|sessionStorage|indexedDB|fetch\(|@tauri-apps/);
});

test('the properties row-menu entry is chrome-local and stays enabled without a command', () => {
  const menu = buildRowContextMenu(row(), () => false);
  const properties = itemsOf(menu).find(item => item.id === ROW_CONTEXT_MENU_ITEMS.properties);
  assert.ok(properties !== undefined, 'the properties entry is present');
  assert.equal(properties.key, 'properties.panel');
  assert.equal(properties.icon, 'properties');
  assert.equal(properties.command, null);
  assert.equal(properties.enabled, true);
  assert.equal(isRowContextMenuProperties(ROW_CONTEXT_MENU_ITEMS.properties), true);
  assert.equal(isRowContextMenuProperties(ROW_CONTEXT_MENU_ITEMS.zoom), false);
  assert.equal(rowContextMenuCommand(ROW_CONTEXT_MENU_ITEMS.properties, row(), () => true), null);
  for (const kind of ['feature', 'mate', 'sketch']) {
    const other = row({ kind });
    assert.equal(buildRowContextMenu(other, () => true), null);
    assert.equal(rowContextMenuCommand(ROW_CONTEXT_MENU_ITEMS.properties, other, () => true), null);
  }
});

test('palettesAvailable gates only the properties entry and keeps its four-item shape', () => {
  for (const kind of ['component', 'body']) {
    const rowValue = row({ kind });
    const unavailable = buildRowContextMenu(rowValue, () => true, false);
    assert.ok(unavailable !== null, `${kind} keeps its menu when palettes are unavailable`);
    const off = itemsOf(unavailable);
    assert.deepEqual(off.map(item => item.id), EXPECTED.map(([id]) => id), 'order is unchanged');
    assert.deepEqual(
      off.slice(0, 3).map(item => [item.id, item.key, item.command, item.icon, item.enabled]),
      EXPECTED.slice(0, 3).map(([id, key, command, icon]) => [id, key, command, icon, true]),
      'the three command items do not read palettesAvailable',
    );
    const properties = off.find(item => item.id === ROW_CONTEXT_MENU_ITEMS.properties);
    assert.ok(properties !== undefined, 'the properties entry is still present');
    assert.deepEqual(
      [properties.key, properties.command, properties.icon, properties.enabled],
      ['properties.panel', null, 'properties', false],
      'an unavailable carrier keeps the entry in place but disabled',
    );
    assert.equal(
      rowContextMenuCommand(ROW_CONTEXT_MENU_ITEMS.properties, rowValue, () => true),
      null,
      'the disabled properties entry still never yields a command',
    );

    for (const available of [true, undefined]) {
      const menu = available === undefined
        ? buildRowContextMenu(rowValue, () => true)
        : buildRowContextMenu(rowValue, () => true, available);
      const entry = itemsOf(menu).find(item => item.id === ROW_CONTEXT_MENU_ITEMS.properties);
      assert.ok(entry !== undefined, 'the properties entry is present when palettes are available');
      assert.equal(entry.enabled, true, `${kind} defaults to the real-host palette availability`);
      assert.equal(entry.key, 'properties.panel');
      assert.equal(entry.command, null);
      assert.equal(entry.icon, 'properties');
    }
  }
});

test('row-menu properties checks item.enabled before closing or running the action', async () => {
  const tree = await readModule(TREE);
  const run = between(tree, 'const runRowMenu =', 'const rowContextMenu =');
  const propertiesAt = run.indexOf('if (isRowContextMenuProperties(item.id))');
  assert.ok(propertiesAt >= 0, 'the properties entry has its own action branch');
  const guardAt = run.indexOf('if (item.enabled !== true) return;', propertiesAt);
  assert.ok(guardAt > propertiesAt, 'the properties branch checks the rendered enabled flag');
  const guardReturnAt = run.indexOf('return;', guardAt);
  const closeAt = run.indexOf('closeRowMenu();', guardAt);
  const actionAt = run.indexOf('shell.runAction(SHELL_ACTIONS.properties);', guardAt);
  assert.ok(guardReturnAt > guardAt, 'the disabled branch returns');
  assert.ok(closeAt > guardReturnAt, 'a disabled properties entry leaves the menu open');
  assert.ok(actionAt > closeAt, 'an enabled properties entry closes before opening the palette');
  assert.ok(run.indexOf('return;', actionAt) > actionAt, 'properties returns before the command path');
  assert.ok(run.includes('const command = rowContextMenuCommand(item.id, target.row, shell.canCommand);'));
  assert.ok(run.includes('if (command === null) return;'));
  assert.ok(run.includes('shell.runCommand(command);'));
  assert.doesNotMatch(run, /runCommand\([^)]*properties/);
});

test('row, feature and rollback menus are mutually exclusive and the toolbar stays hidden', async () => {
  const tree = await readModule(TREE);

  // One shortcut-menu state; the row flag is set only by the async row opener.
  assert.match(
    tree,
    /const \[menu, setMenu\] = useState<\{ row: MechanicalRow; x: number; y: number; rowMenu\?: boolean \} \| null>\(null\);/,
  );
  assert.equal((tree.match(/const \[menu, setMenu\]/g) ?? []).length, 1);
  assert.equal((tree.match(/const \[barMenu, setBarMenu\]/g) ?? []).length, 1);

  // The right-click feature handler still opens the six-item feature menu and
  // never marks the state as a row menu.
  assert.match(
    tree,
    /onContextMenu=\{event => \{\s*event\.preventDefault\(\);\s*setBarMenu\(null\);\s*setMenu\(\{ row, x: event\.clientX, y: event\.clientY \}\);/,
  );
  // The rollback bar still opens its own menu and closes the row/feature one.
  assert.match(
    tree,
    /setMenu\(null\);\s*setBarMenu\(\{ x: event\.clientX, y: event\.clientY \}\);/,
  );
  // The row opener closes both existing menus before awaiting selection.
  const open = between(tree, 'const openRowMenu =', 'const runRowMenu');
  assert.ok(open.indexOf('setMenu(null);') < open.indexOf('await selectRow'));
  assert.ok(open.indexOf('setBarMenu(null);') < open.indexOf('await selectRow'));

  // One shared ContextMenu renders the row model under the same `menu` state,
  // so a row menu and a feature/rollback menu can never be on screen together.
  assert.ok(tree.includes('menu.rowMenu === true ?'));
  assert.equal(
    (tree.match(/buildRowContextMenu\(menu\.row, shell\.canCommand, shell\.palettesAvailable\)/g) ?? []).length,
    1,
    'the open row menu reads the same carrier palette flag as the selection toolbar',
  );
  assert.doesNotMatch(
    tree,
    /buildRowContextMenu\(menu\.row, shell\.canCommand\)/,
    'the row menu never omits the real palettesAvailable flag',
  );
  assert.equal((tree.match(/buildFeatureMenu\(menu\.row\)/g) ?? []).length, 1);
  assert.ok(tree.includes('menu={buildRowContextMenu(menu.row, shell.canCommand, shell.palettesAvailable) ?? { sections: [] }}'));
  assert.ok(tree.includes('onRun={item => { runRowMenu(item); }}'));
  assert.ok(tree.includes('onDismiss={closeRowMenu}'));
  // Existing feature menu behaviour is untouched.
  assert.ok(tree.includes('menu={buildFeatureMenu(menu.row)}'));
  assert.ok(tree.includes('onRun={item => { void runFeatureMenu(item); }}'));
  assert.ok(tree.includes('onDismiss={() => setMenu(null)}'));
  assert.ok(tree.includes('onDoubleClick={() => loadFeatureIntoEdit(row)}'));
  // The floating feature toolbar hides for any open shortcut menu, row included.
  assert.ok(tree.includes('hidden={menu !== null || barMenu !== null || pendingDelete !== null}'));

  // Closing the row menu invalidates a pending selection answer; a document
  // switch drops both the pending request and any live menu.
  const close = between(tree, 'const closeRowMenu =', 'const openRowMenu =');
  assert.ok(close.includes('rowMenuRequestRef.current += 1;'));
  const reset = between(tree, "// The filter is a view of the open document's tree", '}, [documentLabel]);');
  assert.ok(reset.includes('rowMenuRequestRef.current += 1;'));
  assert.ok(reset.includes('setMenu(null);'));
  assert.ok(reset.includes('setBarMenu(null);'));
});

test('the touched row-menu files stay under the code-file ceiling', async () => {
  for (const [name, text] of [['MechanicalTree.tsx', await readModule(TREE)], ['row-context-menu.ts', await readModule(HELPER)]]) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
