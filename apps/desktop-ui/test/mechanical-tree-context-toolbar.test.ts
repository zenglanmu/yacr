// The FeatureManager selected-row floating context toolbar.
//
// The toolbar is a compact presentation of the feature row's existing shortcut
// menu: six real actions, same icons, keys, enabled rules and commands. These
// tests pin the pure placement/selection helpers, the component's portal and
// positioning contract, the tree wiring and the no-new-command/IPC/storage/i18n
// boundary. They read shipped source text and import the pure helpers only; no
// React, DOM or host is needed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  FEATURE_TOOLBAR_GAP,
  FEATURE_TOOLBAR_MARGIN,
  featureRowForSelection,
  featureToolbarLabelKey,
  featureToolbarItems,
  featureToolbarVisible,
  placeFeatureToolbar,
} from '../src/domains/mechanical/feature-toolbar.ts';
import { featureOperationKey } from '../src/domains/mechanical/tree.ts';
import {
  FEATURE_MENU_ITEMS,
  FEATURE_MENU_SECTION,
  buildFeatureMenu,
} from '../src/domains/mechanical/feature-menu.ts';

const TREE = 'domains/mechanical/MechanicalTree.tsx';
const TOOLBAR = 'domains/mechanical/FeatureContextToolbar.tsx';
const HELPER = 'domains/mechanical/feature-toolbar.ts';
const CSS = 'domains/mechanical/mechanical-manager.css';

// Every feature token the wire and `featureOperationKey` actually know.
const FEATURE_TOKENS = [
  'extrude',
  'revolve',
  'loft',
  'sweep',
  'boolean_union',
  'boolean_subtract',
  'boolean_intersect',
  'fillet',
  'shell',
  'hole',
  'pattern',
];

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
    mirrored: false,
    ...overrides,
  };
}

function body(overrides = {}) {
  return row({
    kind: 'body',
    id: 7,
    token: 'solid',
    status: 'ready',
    order: null,
    ...overrides,
  });
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

test('the toolbar offers the feature menu six actions in menu order with the same facts', () => {
  const applied = row({ status: 'applied', order: 2 });
  const items = featureToolbarItems(applied);

  assert.deepEqual(
    items.map(item => [item.id, item.key, item.icon, item.command, item.enabled]),
    [
      ['feature.suppress', 'mechanical.tree.suppress', 'eyeOff', 'FEATURESUPPRESS 2', true],
      ['feature.unsuppress', 'mechanical.tree.unsuppress', 'eye', 'FEATUREUNSUPPRESS 2', false],
      ['feature.rollback', 'mechanical.tree.rollback', 'undo', 'ROLLBACK 2', true],
      ['feature.rollforward', 'mechanical.tree.rollforward', 'redo', 'ROLLFORWARD', true],
      ['feature.edit', 'mechanical.tree.menu.edit_feature', 'pencil', null, true],
      ['feature.delete', 'feature.ops.delete', 'trash', 'FEATUREDELETE 2', true],
    ],
  );
  assert.deepEqual(items, buildFeatureMenu(applied).sections.flatMap(section => section.items));
  assert.equal(featureToolbarItems(row({ status: 'suppressed' }))[0].enabled, false);
  assert.equal(featureToolbarItems(row({ status: 'suppressed' }))[1].enabled, true);
  assert.equal(
    featureToolbarItems(row({ status: 'suppressed' }))[5].command,
    'FEATUREDELETE 2',
    'delete remains available on a suppressed feature',
  );

  const noOrder = featureToolbarItems(row({ order: null }));
  for (const item of noOrder) {
    assert.equal(item.enabled, false, `${item.id} is disabled without an order`);
    assert.equal(item.command, null, `${item.id} carries no command without an order`);
  }
  const malformed = featureToolbarItems(row({ order: -1 }));
  assert.deepEqual(
    malformed.map(item => item.enabled),
    [false, false, false, false, false, false],
    'a malformed order disables every action, including delete',
  );
  assert.deepEqual(
    featureToolbarItems(row({ order: 2 })).map(item => item.id),
    Object.values(FEATURE_MENU_ITEMS),
  );
  assert.equal(buildFeatureMenu(applied).sections[0].id, FEATURE_MENU_SECTION);
});

test('the toolbar label names each known feature operation and invents none', () => {
  assert.equal(FEATURE_TOKENS.length, 11);
  const keys = [];
  for (const token of FEATURE_TOKENS) {
    const key = featureToolbarLabelKey(row({ token }));
    assert.ok(key !== null, `${token} has a label key`);
    assert.equal(key, featureOperationKey(token), `${token} reuses the tree's operation key`);
    keys.push(key);
  }
  assert.equal(new Set(keys).size, FEATURE_TOKENS.length, 'each known token has its own label');

  for (const unknown of ['unknown', '', 'Extrude', 'solid', 'bogus_feature']) {
    assert.equal(
      featureToolbarLabelKey(row({ token: unknown })),
      null,
      `${JSON.stringify(unknown)} is not given a guessed label`,
    );
  }
});

test('only a selected feature row qualifies for the toolbar', () => {
  const feature = row({ id: 7, order: 2 });
  const target = body({ id: 7 });
  const rows = [target, feature];

  assert.equal(featureRowForSelection(rows, 'feature:7:2'), feature);
  assert.equal(featureRowForSelection(rows, 'body:7'), null);
  assert.equal(featureRowForSelection(rows, null), null);
  assert.equal(featureRowForSelection(rows, ''), null);
  assert.equal(featureRowForSelection(rows, 'feature:7:99'), null);
  assert.equal(
    featureRowForSelection([body({ id: 7 })], 'feature:7:2'),
    null,
    'a filtered rows list that hides the feature yields no toolbar row',
  );
});

test('the toolbar prefers the row right, then below, then above, then clamps', () => {
  const size = { width: 120, height: 24 };
  const viewport = { width: 800, height: 600 };

  assert.deepEqual(
    placeFeatureToolbar({ left: 100, top: 50, right: 220, bottom: 70 }, size, viewport),
    { left: 220 + FEATURE_TOOLBAR_GAP, top: 50 },
    'a row with room to its right gets the toolbar beside it (never covering the next tree row)',
  );
  assert.deepEqual(
    placeFeatureToolbar({ left: 650, top: 50, right: 790, bottom: 70 }, size, viewport),
    { left: 650, top: 70 + FEATURE_TOOLBAR_GAP },
    'a row without room to its right gets the toolbar underneath',
  );
  assert.deepEqual(
    placeFeatureToolbar({ left: 650, top: 560, right: 790, bottom: 590 }, size, viewport),
    {
      left: 650,
      top: 560 - FEATURE_TOOLBAR_GAP - size.height,
    },
    'without room to the right or below the toolbar flips above',
  );
  assert.deepEqual(
    placeFeatureToolbar({ left: 700, top: 0, right: 790, bottom: 600 }, size, viewport),
    {
      left: 800 - size.width - FEATURE_TOOLBAR_MARGIN,
      top: 600 - size.height - FEATURE_TOOLBAR_MARGIN,
    },
    'when no side has room the toolbar is clamped inside the viewport',
  );

  assert.equal(featureToolbarVisible({ left: 10, top: 10, right: 100, bottom: 30 }, viewport), true);
  assert.equal(featureToolbarVisible({ left: 10, top: -60, right: 100, bottom: -10 }, viewport), false);
  assert.equal(featureToolbarVisible({ left: 10, top: 10, right: 10, bottom: 30 }, viewport), false);
  assert.equal(
    featureToolbarVisible({ left: 10, top: 10, right: 100, bottom: 30 }, { width: 800, height: 20 }),
    true,
    'a row partially inside the viewport still anchors the toolbar',
  );
});

test('the toolbar component is a fixed body portal with real menu items and a cleanup', async () => {
  const source = await readModule(TOOLBAR);

  assert.ok(source.includes("import { createPortal } from 'react-dom';"));
  assert.match(source, /createPortal\(\s*<div/, 'the toolbar is portalled');
  assert.ok(source.includes('document.body'), 'the portal target is the document body');
  assert.ok(source.includes('role="toolbar"'));
  assert.ok(source.includes('aria-label={t(\'mechanical.tree.menu.label\')}'));
  assert.ok(source.includes('const items = featureToolbarItems(row);'));
  assert.ok(source.includes('{item.icon ? <Icon name={item.icon} size={14} /> : null}'));
  assert.ok(source.includes('title={label}'));
  assert.ok(source.includes('aria-label={label}'));
  assert.ok(source.includes('disabled={!enabled}'));
  assert.ok(source.includes('aria-disabled={enabled ? undefined : \'true\'}'));
  assert.ok(source.includes('data-feature-menu-item={item.id}'));
  assert.ok(source.includes('if (!enabled) return;'), 'a disabled item never reaches the dispatcher');
  assert.match(source, /if \(hidden \|\| anchor === null \|\| typeof document === 'undefined'\) return null;/);

  // The read-only feature name precedes the six buttons; it is plain text,
  // never a button, handler or focus target, and its title mirrors the text.
  assert.ok(source.includes('featureToolbarLabelKey'));
  assert.ok(source.includes("} from './feature-toolbar.ts';"));
  assert.ok(source.includes('const labelKey = featureToolbarLabelKey(row);'));
  assert.ok(source.includes('const labelText = labelKey === null ? row.token : t(labelKey);'));
  assert.ok(source.includes('className="sw-feature-toolbar__label"'));
  assert.ok(source.includes('data-feature-toolbar-label=""'));
  assert.ok(source.includes('title={labelText}'));
  assert.ok(source.includes('aria-label={labelText}'));
  assert.ok(source.includes('{labelText}'));
  assert.ok(
    source.indexOf('data-feature-toolbar-label=""') < source.indexOf('{items.map(item => {'),
    'the feature name is rendered before the action buttons',
  );
  const spanStart = source.indexOf('<span');
  const spanEnd = source.indexOf('</span>', spanStart);
  assert.ok(spanStart > 0 && spanEnd > spanStart, 'the toolbar renders one label span');
  const span = source.slice(spanStart, spanEnd);
  assert.doesNotMatch(span, /onClick|tabIndex|autoFocus|\.focus\(|<button|role="button"|contentEditable/);
  assert.doesNotMatch(source, /tabIndex|autoFocus|\.focus\(/);

  // Positioning is recomputed on scroll/resize, the listeners are removed on
  // cleanup, and an off-screen row hides the toolbar instead of painting it.
  assert.ok(source.includes("window.addEventListener('resize', onViewportChange);"));
  assert.ok(source.includes("window.addEventListener('scroll', onViewportChange, true);"));
  assert.ok(source.includes("window.removeEventListener('resize', onViewportChange);"));
  assert.ok(source.includes("window.removeEventListener('scroll', onViewportChange, true);"));
  assert.match(source, /return \(\) => \{\s*window\.removeEventListener\('resize'/);
  assert.ok(source.includes('if (!featureToolbarVisible(anchor, viewport)) {'));
  assert.ok(source.includes('setPlaced(null);'));

  // Appearance never focuses anything and never touches selection, storage,
  // a command or a menu of its own.
  assert.doesNotMatch(source, /\.focus\(|autoFocus/);
  assert.doesNotMatch(source, /invoke\(|cad_command|@tauri-apps|localStorage|sessionStorage|indexedDB|fetch\(/);
  assert.doesNotMatch(source, /setLocalSelectedKey|selectRow|setMenu|setBarMenu/);
});

test('the toolbar More action hands row and screen anchor to the shared feature menu', async () => {
  const [toolbar, tree] = await Promise.all([readModule(TOOLBAR), readModule(TREE)]);

  // The More button exists after the six menu items, uses its own catalog
  // label for title and aria, and carries the shared chevron glyph.
  const itemsAt = toolbar.indexOf('{items.map(item => {');
  const moreAt = toolbar.indexOf('data-feature-toolbar-more=""');
  assert.ok(itemsAt > 0 && moreAt > itemsAt, 'More is rendered after the six action buttons');
  assert.equal(
    (toolbar.match(/data-feature-toolbar-more=/g) ?? []).length,
    1,
    'exactly one More button',
  );
  const moreStart = toolbar.lastIndexOf('<button', moreAt);
  const moreEnd = toolbar.indexOf('</button>', moreAt);
  assert.ok(moreStart > 0 && moreEnd > moreStart, 'the More hook lives on one button');
  const more = toolbar.slice(moreStart, moreEnd + '</button>'.length);
  assert.ok(more.includes('className="sw-feature-toolbar__button sw-feature-toolbar__more"'));
  assert.ok(more.includes("title={t('mechanical.context_toolbar.more')}"));
  assert.ok(more.includes("aria-label={t('mechanical.context_toolbar.more')}"));
  assert.ok(more.includes('aria-haspopup="menu"'));
  assert.ok(more.includes('<Icon name="chevronDown" size={14} />'));
  assert.ok(more.includes('onMouseDown={event => event.preventDefault()}'), 'a press never grabs focus');
  assert.ok(more.includes('getBoundingClientRect()'));
  assert.ok(more.includes('onMore(row, { x: rect.left, y: rect.bottom })'));
  // Clicking More never dispatches an action, selects a row or builds a menu.
  assert.doesNotMatch(
    more,
    /onRun|featureToolbarItems|buildFeatureMenu|ContextMenu|invoke\(|setMenu|setBarMenu|selectRow/,
  );

  // The component owns no menu model and opens no menu itself: only the new
  // callback prop, and no second dispatch path.
  assert.doesNotMatch(
    stripComments(toolbar),
    /\bContextMenu\b(?!Item)/,
    'the toolbar never renders its own menu component',
  );
  assert.doesNotMatch(
    stripComments(toolbar),
    /buildFeatureMenu\s*\(/,
    'the toolbar never builds its own menu model',
  );
  assert.ok(
    toolbar.includes('readonly onMore: (row: MechanicalRow, anchor: FeatureToolbarMenuAnchor) => void;'),
  );
  assert.ok(toolbar.includes('onMore(row, { x: rect.left, y: rect.bottom });'));

  // The tree places the existing shared `ContextMenu` (same builder, same
  // `runFeatureMenu`) at that anchor and keeps the toolbar hidden while open;
  // dismissing the menu restores it when the feature row is still selected.
  assert.ok(tree.includes("import type { FeatureToolbarMenuAnchor } from './feature-toolbar.ts';"));
  assert.ok(tree.includes('onMore={openFeatureMenuFromToolbar}'));
  const handlerAt = tree.indexOf('const openFeatureMenuFromToolbar');
  const handlerEnd = tree.indexOf('};', handlerAt);
  assert.ok(handlerAt > 0 && handlerEnd > handlerAt, 'the More handler is present');
  const handler = tree.slice(handlerAt, handlerEnd);
  assert.ok(handler.includes('setBarMenu(null);'));
  assert.ok(handler.includes('setMenu({ row, x: anchor.x, y: anchor.y });'));
  assert.ok(handler.includes('const openFeatureMenuFromToolbar = (row: MechanicalRow, anchor: FeatureToolbarMenuAnchor) => {'));
  assert.doesNotMatch(
    handler,
    /invoke\(|cad_command|runFeatureCommand|runFeatureToolbarItem|dispatchRollbackCommand|selectRow|setLocalSelectedKey/,
    'More opens the menu but adds no dispatch or selection path',
  );
  assert.ok(tree.includes('const selectedFeatureRow = featureRowForSelection(features, selectedKey);'));
  assert.ok(tree.includes('{selectedFeatureRow !== null && selectedKey !== null ? ('));
  assert.ok(tree.includes('hidden={menu !== null || barMenu !== null || pendingDelete !== null}'));
  assert.ok(tree.includes('menu={buildFeatureMenu(menu.row)}'));
  assert.ok(tree.includes('onRun={item => { void runFeatureMenu(item); }}'));
  assert.ok(tree.includes('onDismiss={() => setMenu(null)}'));
});

test('MechanicalTree renders the toolbar only for the selected visible feature row', async () => {
  const tree = await readModule(TREE);

  assert.ok(tree.includes("import { FeatureContextToolbar } from './FeatureContextToolbar.tsx';"));
  assert.ok(tree.includes("import { featureRowForSelection } from './feature-toolbar.ts';"));
  assert.ok(tree.includes('const selectedKey = selectedTreeRowKey(rows, selection, localSelectedKey);'));
  assert.ok(tree.includes('const selectedFeatureRow = featureRowForSelection(features, selectedKey);'));
  assert.ok(tree.includes('{selectedFeatureRow !== null && selectedKey !== null ? ('));
  assert.ok(tree.includes('<FeatureContextToolbar'));
  for (const prop of [
    'key={selectedKey}',
    'row={selectedFeatureRow}',
    'rowKey={selectedKey}',
    'listRef={treeListRef}',
    'layoutKey={query}',
    'hidden={menu !== null || barMenu !== null || pendingDelete !== null}',
    'onRun={(item, row) => { void runFeatureToolbarItem(item, row); }}',
    'onMore={openFeatureMenuFromToolbar}',
  ]) {
    assert.ok(tree.includes(prop), `the toolbar receives ${prop}`);
  }

  // The right-click menu and double-click paths remain untouched.
  assert.ok(tree.includes('onDoubleClick={() => loadFeatureIntoEdit(row)}'));
  assert.ok(tree.includes('onContextMenu={event => {'));
  assert.ok(tree.includes('menu={buildFeatureMenu(menu.row)}'));
  assert.ok(tree.includes('onRun={item => { void runFeatureMenu(item); }}'));
  assert.ok(tree.includes('onDismiss={() => setMenu(null)}'));

  // The toolbar dispatch shares the command funnel and the PropertyManager
  // edit load, but never closes or opens the context menu itself.
  const toolbarAt = tree.indexOf('const runFeatureToolbarItem');
  const rollbackAt = tree.indexOf('const dispatchRollbackCommand', toolbarAt);
  assert.ok(toolbarAt > 0 && rollbackAt > toolbarAt, 'the toolbar handler is present');
  const toolbar = tree.slice(toolbarAt, rollbackAt);
  assert.match(
    toolbar,
    /if \(item\.id === FEATURE_MENU_ITEMS\.edit\) \{\s*loadFeatureIntoEdit\(row\);\s*return;/,
  );
  assert.ok(toolbar.includes('await runFeatureCommand(item, row);'));
  assert.doesNotMatch(toolbar, /setMenu|setBarMenu|setLocalSelectedKey|selectRow/);

  const commandAt = tree.indexOf('const runFeatureCommand');
  const menuAt = tree.indexOf('const runFeatureMenu');
  assert.ok(commandAt > 0 && menuAt > 0);
  const command = tree.slice(commandAt, toolbarAt);
  assert.ok(command.includes('const command = featureMenuCommand(item.id, row);'));
  assert.ok(command.includes("invoke('cad_command', { command })"));
  assert.ok(command.includes('setEditError('));
  assert.ok(command.includes('setNonce(current => current + 1);'));

  const menuAtNow = tree.indexOf('const runFeatureMenu');
  const commandAtNow = tree.indexOf('const runFeatureCommand', menuAtNow);
  const menu = tree.slice(menuAtNow, commandAtNow);
  assert.match(
    menu,
    /setMenu\(null\);\s*if \(target === null\) return;/,
    'the menu still closes before any dispatch',
  );
  assert.match(
    menu,
    /if \(item\.id === FEATURE_MENU_ITEMS\.edit\) \{\s*loadFeatureIntoEdit\(target\.row\);/,
    'the right-click Edit feature item begins the same edit',
  );
  assert.ok(menu.includes('await runFeatureCommand(item, target.row);'));
});

test('the toolbar and tree add no new command, IPC or storage; the More key exists in both catalogs', async () => {
  const [tree, toolbar, helper, zh, en] = await Promise.all([
    readModule(TREE),
    readModule(TOOLBAR),
    readModule(HELPER),
    readCatalog('zh-CN'),
    readCatalog('en'),
  ]);

  const commands = [...new Set([...tree.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(commands, ['cad_command', 'cad_select_entities']);
  for (const [name, text] of [['MechanicalTree', tree], ['FeatureContextToolbar', toolbar], ['feature-toolbar', helper]]) {
    assert.doesNotMatch(text, /localStorage|sessionStorage|indexedDB|fetch\(|@tauri-apps/, `${name} adds no storage or host import`);
  }
  assert.doesNotMatch(toolbar, /invoke\(|'cad_[a-z_]+'/);
  assert.doesNotMatch(helper, /invoke\(|\bt\('/);

  const keys = [...toolbar.matchAll(/t\('([^']+)'\)/g)].map(match => match[1]);
  assert.deepEqual(
    [...new Set(keys)].sort(),
    ['mechanical.context_toolbar.more', 'mechanical.tree.menu.label'],
  );
  assert.equal(zh['mechanical.context_toolbar.more'], '更多操作');
  assert.equal(en['mechanical.context_toolbar.more'], 'More actions');
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  }
  for (const item of featureToolbarItems(row())) {
    assert.equal(typeof zh[item.key], 'string', `zh-CN is missing the existing ${item.key}`);
    assert.equal(typeof en[item.key], 'string', `en is missing the existing ${item.key}`);
  }
  // The label reuses the existing operation keys; it adds no catalog entry.
  for (const token of FEATURE_TOKENS) {
    const key = featureToolbarLabelKey(row({ token }));
    assert.ok(key !== null, `${token} has a label key`);
    assert.equal(typeof zh[key], 'string', `zh-CN is missing the existing label key ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing the existing label key ${key}`);
  }
});

test('the toolbar stylesheet is fixed, mechanical-scoped and self-contained', async () => {
  const css = await readModule(CSS);
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = stripped
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);

  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  assert.match(stripped, /\.sw-feature-toolbar\s*\{[^}]*position:\s*fixed;/);
  assert.match(stripped, /\.sw-feature-toolbar\s*\{[^}]*z-index:\s*\d+/);
  assert.match(stripped, /\.sw-feature-toolbar\.is-unplaced\s*\{[^}]*visibility:\s*hidden;/);
  assert.match(stripped, /\.sw-feature-toolbar\.is-unplaced\s*\{[^}]*pointer-events:\s*none;/);
  assert.match(stripped, /\.sw-feature-toolbar\s*\{[^}]*pointer-events:\s*none;/);
  assert.match(stripped, /\.sw-feature-toolbar__label\s*\{[^}]*max-width:\s*\d+px;/);
  assert.match(stripped, /\.sw-feature-toolbar__label\s*\{[^}]*overflow:\s*hidden;/);
  assert.match(stripped, /\.sw-feature-toolbar__label\s*\{[^}]*text-overflow:\s*ellipsis;/);
  assert.match(stripped, /\.sw-feature-toolbar__label\s*\{[^}]*white-space:\s*nowrap;/);
  assert.match(stripped, /\.sw-feature-toolbar__label\s*\{[^}]*user-select:\s*none;/);
  assert.match(stripped, /\.sw-feature-toolbar__label\s*\{[^}]*pointer-events:\s*none;/);
  assert.match(stripped, /\.sw-feature-toolbar__label\s*\{[^}]*border-right:/);
  assert.match(stripped, /\.sw-feature-toolbar__button\s*\{[^}]*pointer-events:\s*auto;/);
  assert.match(stripped, /\.sw-feature-toolbar__button:disabled\s*\{/);
  assert.match(stripped, /\.sw-feature-toolbar__button:focus-visible\s*\{/);
  assert.match(stripped, /\.sw-feature-toolbar__more\s*\{[^}]*margin-left:\s*\d+px;/);
  assert.match(stripped, /\.sw-feature-toolbar__more\s*\{[^}]*border-left:/);
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|dassault|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('the touched toolbar files stay under the code-file ceiling', async () => {
  const files = [
    ['MechanicalTree.tsx', await readModule(TREE)],
    ['FeatureContextToolbar.tsx', await readModule(TOOLBAR)],
    ['feature-toolbar.ts', await readModule(HELPER)],
    ['feature-menu.ts', await readModule('domains/mechanical/feature-menu.ts')],
    ['mechanical-manager.css', await readModule(CSS)],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
