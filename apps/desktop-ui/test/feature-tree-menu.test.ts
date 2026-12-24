// The FeatureManager feature row shortcut menu contract.
//
// The menu is the five commands this build already owns (suppress, unsuppress,
// rollback, roll-forward, delete) plus the chrome-local `feature.edit` item.
// Every item is always present with a stable id; a row without a usable order
// disables all six and carries no command. This suite is pure: no DOM, no React,
// no host.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  FEATURE_MENU_ITEMS,
  FEATURE_MENU_SECTION,
  buildFeatureMenu,
  featureMenuCommand,
} from '../src/domains/mechanical/feature-menu.ts';
import { featureToolbarItems } from '../src/domains/mechanical/feature-toolbar.ts';
import { readCatalog, readModule } from './helpers.ts';

const ICONS = Object.freeze({
  [FEATURE_MENU_ITEMS.suppress]: 'eyeOff',
  [FEATURE_MENU_ITEMS.unsuppress]: 'eye',
  [FEATURE_MENU_ITEMS.rollback]: 'undo',
  [FEATURE_MENU_ITEMS.rollforward]: 'redo',
  [FEATURE_MENU_ITEMS.edit]: 'pencil',
  [FEATURE_MENU_ITEMS.delete]: 'trash',
});

/** Build one mechanical row, defaulting to an applied EXTRUDE at order 2. */
function row(overrides = {}) {
  return {
    kind: 'feature',
    id: 7,
    token: 'extrude',
    status: 'applied',
    order: 2,
    inputs: 1,
    parameters: 2,
    value: 10,
    members: [],
    ...overrides,
  };
}

function itemsOf(model) {
  return model.sections.flatMap(section => section.items);
}

function itemById(model, id) {
  const found = itemsOf(model).find(item => item.id === id);
  assert.ok(found, `menu is missing ${id}`);
  return found;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

test('an applied feature offers suppress, rollback, roll-forward and delete', () => {
  const menu = buildFeatureMenu(row({ status: 'applied', order: 2 }));

  const suppress = itemById(menu, FEATURE_MENU_ITEMS.suppress);
  assert.equal(suppress.enabled, true);
  assert.equal(suppress.command, 'FEATURESUPPRESS 2');

  const unsuppress = itemById(menu, FEATURE_MENU_ITEMS.unsuppress);
  assert.equal(unsuppress.enabled, false);

  const rollback = itemById(menu, FEATURE_MENU_ITEMS.rollback);
  assert.equal(rollback.enabled, true);
  assert.equal(rollback.command, 'ROLLBACK 2');

  const rollforward = itemById(menu, FEATURE_MENU_ITEMS.rollforward);
  assert.equal(rollforward.enabled, true);
  assert.equal(rollforward.command, 'ROLLFORWARD');

  const remove = itemById(menu, FEATURE_MENU_ITEMS.delete);
  assert.equal(remove.enabled, true);
  assert.equal(remove.command, 'FEATUREDELETE 2');
});

test('a suppressed feature offers unsuppress and disables suppress', () => {
  const menu = buildFeatureMenu(row({ status: 'suppressed', order: 2 }));

  const suppress = itemById(menu, FEATURE_MENU_ITEMS.suppress);
  assert.equal(suppress.enabled, false);

  const unsuppress = itemById(menu, FEATURE_MENU_ITEMS.unsuppress);
  assert.equal(unsuppress.enabled, true);
  assert.equal(unsuppress.command, 'FEATUREUNSUPPRESS 2');

  const remove = itemById(menu, FEATURE_MENU_ITEMS.delete);
  assert.equal(remove.enabled, true);
  assert.equal(remove.command, 'FEATUREDELETE 2');
});

test('a row without a usable order disables every item and carries no command', () => {
  const menu = buildFeatureMenu(row({ kind: 'body', order: null, status: 'ready' }));

  for (const id of Object.values(FEATURE_MENU_ITEMS)) {
    const item = itemById(menu, id);
    assert.equal(item.enabled, false, `${id} must be disabled`);
    assert.equal(item.command, null, `${id} must not coerce a null command`);
  }
});

test('every item id is stable and the section id is feature', () => {
  const menu = buildFeatureMenu(row());

  assert.deepEqual(menu.sections.map(section => section.id), [FEATURE_MENU_SECTION]);
  assert.equal(FEATURE_MENU_SECTION, 'feature');
  assert.deepEqual(
    itemsOf(menu).map(item => item.id),
    [
      'feature.suppress',
      'feature.unsuppress',
      'feature.rollback',
      'feature.rollforward',
      'feature.edit',
      'feature.delete',
    ],
  );
  assert.deepEqual(FEATURE_MENU_ITEMS, {
    suppress: 'feature.suppress',
    unsuppress: 'feature.unsuppress',
    rollback: 'feature.rollback',
    rollforward: 'feature.rollforward',
    edit: 'feature.edit',
    delete: 'feature.delete',
  });
});

test('edit is enabled only for a usable order and never carries a command', () => {
  const applied = itemById(buildFeatureMenu(row({ order: 2 })), FEATURE_MENU_ITEMS.edit);
  assert.equal(applied.id, 'feature.edit');
  assert.equal(applied.enabled, true);
  assert.equal(applied.command, null);

  const noOrder = itemById(
    buildFeatureMenu(row({ kind: 'body', order: null, status: 'ready' })),
    FEATURE_MENU_ITEMS.edit,
  );
  assert.equal(noOrder.enabled, false);
  assert.equal(noOrder.command, null);

  // A usability rule that mirrors the command items: non-integers and negative
  // orders are not addressable either.
  assert.equal(itemById(buildFeatureMenu(row({ order: -1 })), FEATURE_MENU_ITEMS.edit).enabled, false);
  assert.equal(itemById(buildFeatureMenu(row({ order: 2.5 })), FEATURE_MENU_ITEMS.edit).enabled, false);
});

test('delete is enabled only for a usable order and builds the exact command', () => {
  const applied = itemById(buildFeatureMenu(row({ order: 2 })), FEATURE_MENU_ITEMS.delete);
  assert.equal(applied.id, 'feature.delete');
  assert.equal(applied.enabled, true);
  assert.equal(applied.command, 'FEATUREDELETE 2');
  assert.equal(applied.icon, 'trash');

  const zero = itemById(buildFeatureMenu(row({ order: 0 })), FEATURE_MENU_ITEMS.delete);
  assert.equal(zero.enabled, true);
  assert.equal(zero.command, 'FEATUREDELETE 0');

  for (const order of [null, -1, 2.5, Number.NaN, Number.POSITIVE_INFINITY]) {
    const item = itemById(buildFeatureMenu(row({ order })), FEATURE_MENU_ITEMS.delete);
    assert.equal(item.enabled, false, `order ${String(order)} is not addressable`);
    assert.equal(item.command, null, `order ${String(order)} never coerces a command`);
    assert.equal(item.icon, 'trash');
  }
});

test('featureMenuCommand returns the command only for an enabled item', () => {
  const applied = row({ status: 'applied', order: 2 });
  assert.equal(featureMenuCommand(FEATURE_MENU_ITEMS.suppress, applied), 'FEATURESUPPRESS 2');
  assert.equal(featureMenuCommand(FEATURE_MENU_ITEMS.unsuppress, applied), null);
  assert.equal(featureMenuCommand(FEATURE_MENU_ITEMS.rollback, applied), 'ROLLBACK 2');
  assert.equal(featureMenuCommand(FEATURE_MENU_ITEMS.rollforward, applied), 'ROLLFORWARD');
  assert.equal(featureMenuCommand(FEATURE_MENU_ITEMS.edit, applied), null);
  assert.equal(featureMenuCommand(FEATURE_MENU_ITEMS.delete, applied), 'FEATUREDELETE 2');
  assert.equal(
    featureMenuCommand(FEATURE_MENU_ITEMS.delete, row({ status: 'suppressed', order: 2 })),
    'FEATUREDELETE 2',
    'suppressing a feature does not suppress deleting it',
  );

  const body = row({ kind: 'body', order: null, status: 'ready' });
  for (const id of Object.values(FEATURE_MENU_ITEMS)) {
    assert.equal(featureMenuCommand(id, body), null);
  }
  assert.equal(featureMenuCommand('feature.rename', applied), null);
});

test('every row carries its fixed icon and keeps its id, key, command and enabled facts', () => {
  const menu = buildFeatureMenu(row({ status: 'applied', order: 2 }));

  assert.deepEqual(itemsOf(menu).map(item => [item.id, item.icon]), [
    ['feature.suppress', 'eyeOff'],
    ['feature.unsuppress', 'eye'],
    ['feature.rollback', 'undo'],
    ['feature.rollforward', 'redo'],
    ['feature.edit', 'pencil'],
    ['feature.delete', 'trash'],
  ]);
  assert.deepEqual(itemsOf(menu).map(item => [item.id, item.key, item.command, item.enabled]), [
    ['feature.suppress', 'mechanical.tree.suppress', 'FEATURESUPPRESS 2', true],
    ['feature.unsuppress', 'mechanical.tree.unsuppress', 'FEATUREUNSUPPRESS 2', false],
    ['feature.rollback', 'mechanical.tree.rollback', 'ROLLBACK 2', true],
    ['feature.rollforward', 'mechanical.tree.rollforward', 'ROLLFORWARD', true],
    ['feature.edit', 'mechanical.tree.menu.edit_feature', null, true],
    ['feature.delete', 'feature.ops.delete', 'FEATUREDELETE 2', true],
  ]);
});

test('disabled rows keep their icon and the suppressed state still swaps suppress/unsuppress', () => {
  const suppressed = buildFeatureMenu(row({ status: 'suppressed', order: 2 }));
  assert.equal(itemById(suppressed, FEATURE_MENU_ITEMS.suppress).enabled, false);
  assert.equal(itemById(suppressed, FEATURE_MENU_ITEMS.suppress).icon, 'eyeOff');
  assert.equal(itemById(suppressed, FEATURE_MENU_ITEMS.unsuppress).enabled, true);
  assert.equal(itemById(suppressed, FEATURE_MENU_ITEMS.unsuppress).icon, 'eye');

  const body = buildFeatureMenu(row({ kind: 'body', order: null, status: 'ready' }));
  for (const item of itemsOf(body)) {
    assert.equal(item.enabled, false, `${item.id} must stay disabled`);
    assert.equal(item.command, null, `${item.id} must not carry a command`);
    assert.equal(item.icon, ICONS[item.id], `${item.id} keeps its glyph while disabled`);
  }
});

test('the menu adds icons only: no new keys, commands, IPC, storage or class surface', async () => {
  const source = await readModule('domains/mechanical/feature-menu.ts');
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);

  assert.deepEqual(
    itemsOf(buildFeatureMenu(row())).map(item => item.key),
    [
      'mechanical.tree.suppress',
      'mechanical.tree.unsuppress',
      'mechanical.tree.rollback',
      'mechanical.tree.rollforward',
      'mechanical.tree.menu.edit_feature',
      'feature.ops.delete',
    ],
  );
  // Delete reuses the existing Feature Ops label, not a new catalog entry.
  assert.equal(zh['feature.ops.delete'], '删除特征');
  assert.equal(en['feature.ops.delete'], 'Delete feature');
  // The six names are the established shared icon ids, nothing else.
  assert.deepEqual(
    itemsOf(buildFeatureMenu(row())).map(item => item.icon).sort(),
    ['eye', 'eyeOff', 'pencil', 'redo', 'trash', 'undo'],
  );
  // Commands still come from the tree helpers; no literal command was added.
  assert.equal(/command:\s*['"`]/.test(source), false, 'no literal command on any row');
  // The model stays pure presentation: no IPC, storage, fetch or DOM class use.
  assert.equal(/invoke|@tauri-apps|localStorage|sessionStorage|fetch\(|className|classList/.test(source), false);
});

test('the floating feature toolbar reuses the menu six items unchanged', async () => {
  const applied = row({ status: 'applied', order: 2 });
  const items = featureToolbarItems(applied);

  assert.equal(items.length, 6, 'More is not a seventh action');
  assert.deepEqual(items, itemsOf(buildFeatureMenu(applied)), 'same ids, keys, icons, commands and order');
  assert.deepEqual(
    items.map(item => [item.id, item.icon, item.key, item.enabled]),
    [
      ['feature.suppress', 'eyeOff', 'mechanical.tree.suppress', true],
      ['feature.unsuppress', 'eye', 'mechanical.tree.unsuppress', false],
      ['feature.rollback', 'undo', 'mechanical.tree.rollback', true],
      ['feature.rollforward', 'redo', 'mechanical.tree.rollforward', true],
      ['feature.edit', 'pencil', 'mechanical.tree.menu.edit_feature', true],
      ['feature.delete', 'trash', 'feature.ops.delete', true],
    ],
  );

  const toolbar = await readModule('domains/mechanical/FeatureContextToolbar.tsx');
  assert.ok(toolbar.includes('const items = featureToolbarItems(row);'));
  assert.ok(toolbar.includes('{item.icon ? <Icon name={item.icon} size={14} /> : null}'));
  assert.equal(/command:\s*['"`]/.test(toolbar), false, 'the toolbar declares no literal command');
  assert.ok(toolbar.includes('data-feature-toolbar-more=""'), 'the toolbar has its More actions entry');
  assert.ok(toolbar.includes("title={t('mechanical.context_toolbar.more')}"));
  assert.ok(toolbar.includes("aria-label={t('mechanical.context_toolbar.more')}"));
  assert.ok(toolbar.includes('<Icon name="chevronDown" size={14} />'));
});

test('the More entry opens the same six-item menu without a second dispatch path', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');
  const toolbar = await readModule('domains/mechanical/FeatureContextToolbar.tsx');

  // More renders the existing feature menu (six items, one builder) through
  // the tree's existing menu state and dispatch; it adds no item or command.
  assert.equal(itemsOf(buildFeatureMenu(row())).length, 6);
  assert.ok(tree.includes('const openFeatureMenuFromToolbar = (row: MechanicalRow, anchor: FeatureToolbarMenuAnchor) => {'));
  assert.ok(tree.includes('setMenu({ row, x: anchor.x, y: anchor.y });'));
  assert.ok(tree.includes('onMore={openFeatureMenuFromToolbar}'));
  assert.ok(tree.includes('menu={buildFeatureMenu(menu.row)}'));
  assert.ok(tree.includes('onRun={item => { void runFeatureMenu(item); }}'));
  assert.ok(tree.includes('onDismiss={() => setMenu(null)}'));
  assert.ok(tree.includes('hidden={menu !== null || barMenu !== null || pendingDelete !== null}'));

  // The more handler opens state only; dispatching still goes through the one
  // shared runFeatureMenu/runFeatureCommand path and the selection is untouched.
  const handlerAt = tree.indexOf('const openFeatureMenuFromToolbar');
  const handler = tree.slice(handlerAt, tree.indexOf('};', handlerAt));
  assert.ok(handler.includes('setBarMenu(null);'));
  assert.doesNotMatch(
    handler,
    /invoke\(|cad_command|runFeatureMenu|runFeatureCommand|runFeatureToolbarItem|dispatchRollbackCommand|selectRow|setLocalSelectedKey/,
  );
  const cleanToolbar = stripComments(toolbar);
  assert.doesNotMatch(
    cleanToolbar,
    /\bContextMenu\b(?!Item)/,
    'the toolbar never renders its own menu component',
  );
  assert.doesNotMatch(
    cleanToolbar,
    /buildFeatureMenu\s*\(/,
    'the toolbar never builds its own menu model',
  );
  assert.equal(/invoke\(|cad_command/.test(cleanToolbar), false, 'the toolbar adds no host call');
  assert.equal(/command:\s*['"`]/.test(cleanToolbar), false, 'the toolbar adds no literal command');
});

test('delete opens the confirmation modal instead of dispatching FEATUREDELETE directly', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');
  const menu = await readModule('domains/mechanical/feature-menu.ts');
  const dialog = await readModule('domains/mechanical/FeatureDeleteConfirmDialog.tsx');

  // The menu exports the delete id and builds its command with the existing
  // `FEATUREDELETE` builder; the tree-side confirmation is a gate in front of
  // the one shared dispatch, not a second command source.
  const applied = row({ status: 'applied', order: 2 });
  assert.equal(featureMenuCommand(FEATURE_MENU_ITEMS.delete, applied), 'FEATUREDELETE 2');
  assert.equal(
    featureMenuCommand(FEATURE_MENU_ITEMS.delete, row({ status: 'applied', order: null })),
    null,
    'a disabled delete item cannot be coerced into a command',
  );
  assert.ok(menu.includes("import { featureDeleteCommand } from './feature-ops.ts';"));
  assert.ok(menu.includes('const deleteCommand = order === null ? null : featureDeleteCommand(order);'));

  // Both the right-click menu and the context toolbar intercept delete before
  // `runFeatureCommand`: the click opens the confirmation and sends no command.
  assert.ok(tree.includes('if (item.id === FEATURE_MENU_ITEMS.delete) {'));
  assert.ok(tree.includes('requestFeatureDelete(target.row);'));
  assert.ok(tree.includes('requestFeatureDelete(row);'));
  const menuAt = tree.indexOf('const runFeatureMenu');
  const menuEnd = tree.indexOf('const runFeatureCommand', menuAt);
  const menuSource = tree.slice(menuAt, menuEnd);
  const menuDeleteAt = menuSource.indexOf('if (item.id === FEATURE_MENU_ITEMS.delete)');
  assert.ok(menuDeleteAt > 0, 'the right-click delete branch is present');
  assert.ok(
    menuSource.indexOf('requestFeatureDelete(target.row);') > menuDeleteAt,
    'the right-click delete branch opens the confirmation',
  );
  assert.ok(
    menuSource.indexOf('requestFeatureDelete(target.row);')
      < menuSource.indexOf('await runFeatureCommand(item, target.row);'),
    'the right-click delete branch returns before the direct dispatch',
  );

  const toolbarAt = tree.indexOf('const runFeatureToolbarItem');
  const rollbackAt = tree.indexOf('const dispatchRollbackCommand', toolbarAt);
  const toolbar = tree.slice(toolbarAt, rollbackAt);
  assert.ok(toolbar.includes('if (item.id === FEATURE_MENU_ITEMS.delete) {'));
  assert.ok(toolbar.includes('requestFeatureDelete(row);'));
  assert.ok(
    toolbar.indexOf('requestFeatureDelete(row);')
      < toolbar.indexOf('await runFeatureCommand(item, row);'),
    'the toolbar delete branch returns before the direct dispatch',
  );

  // The confirmation runs the existing builder and the one shared cad_command
  // funnel only on confirm; the tree writes no literal FEATUREDELETE line.
  assert.equal(tree.includes('FEATUREDELETE'), false, 'no literal delete command in the tree');
  assert.ok(tree.includes('const command = featureDeleteCommand(target.order);'));
  assert.ok(tree.includes("const answer = await invoke('cad_command', { command });"));
  assert.ok(tree.includes('setPendingDelete(target);'));
  assert.ok(tree.includes('<FeatureDeleteConfirmDialog'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));

  const commands = [...new Set([...tree.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(commands, ['cad_command', 'cad_select_entities'], 'no new IPC command');
});

test('the feature menu stays under the code-file ceiling', async () => {
  const text = await readModule('domains/mechanical/feature-menu.ts');
  const lines = text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
  assert.ok(lines > 0 && lines <= 1000, `feature-menu.ts is ${lines} lines`);
});
