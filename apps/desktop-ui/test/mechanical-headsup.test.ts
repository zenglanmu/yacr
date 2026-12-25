// The mechanical heads-up view toolbar: official group order, one real token
// per row, explicit group separators and the scoped separator style. Round 29
// adds the official View (Heads-Up) overall switch; round 30 persists that
// choice in one versioned localStorage key that the View menu, the menu
// checkmark and the floating toolbar share.
//
// Pure data and source checks only; no DOM and no browser.
import test from 'node:test';
import assert from 'node:assert/strict';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import {
  MECHANICAL_HEADSUP_GROUPS,
  MECHANICAL_HEADSUP_HIDE_SHOW_ID,
  MECHANICAL_HEADSUP_ITEMS,
  MECHANICAL_HEADSUP_VIEW_SETTINGS_ID,
  headsupEntries,
} from '../src/domains/mechanical/headsup.ts';
import {
  HEADSUP_VISIBLE_STORAGE_KEY,
  HEADSUP_VISIBLE_STORAGE_VERSION,
  headsupToolbarVisible,
  headsupVisibleSnapshot,
  hydrateHeadsUpVisible,
  resetHeadsUpVisibleState,
  setHeadsUpVisible,
  subscribeHeadsUpVisible,
  toggleHeadsUpVisible,
} from '../src/domains/mechanical/headsup-visible-store.ts';
import {
  HEADSUP_HIDE_OBJECTS_ID,
  HEADSUP_HIDE_SHOW_SECTION_ID,
  HEADSUP_ISOLATE_OBJECTS_ID,
  HEADSUP_SHOW_OBJECTS_ID,
  HEADSUP_UNISOLATE_OBJECTS_ID,
  headsupHideShowCommandForMenuId,
  headsupHideShowMenu,
} from '../src/domains/mechanical/headsup-hide-show.ts';
import {
  HEADSUP_FOG_ID,
  HEADSUP_GRID_ID,
  HEADSUP_SHADOWS_ID,
  HEADSUP_UCSICON_ID,
  HEADSUP_VIEW_SETTINGS_SECTION_ID,
  headsupViewSettingsCommandForMenuId,
  headsupViewSettingsMenu,
} from '../src/domains/mechanical/headsup-view-settings.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { splitCommandText } from '../src/commands/command-text.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import { STANDARD_VIEW_KEYS } from '../src/cad/view3d.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const CSS = 'domains/mechanical/mechanical-chrome.css';
const TOOLBAR = 'domains/mechanical/HeadsUpToolbar.tsx';
const DATA = 'domains/mechanical/headsup.ts';
const HIDE_SHOW = 'domains/mechanical/headsup-hide-show.ts';
const VIEW_SETTINGS = 'domains/mechanical/headsup-view-settings.ts';
const VISIBLE_STORE = 'domains/mechanical/headsup-visible-store.ts';
const SCOPE = ':root[data-domain="mechanical"]';

const EXPECTED = [
  ['mechanical.headsup.fit', 'zoom', 'command', 'FIT'],
  ['mechanical.headsup.previous', 'zoom', 'command', 'VIEWBACK'],
  ['mechanical.headsup.section', 'section', 'command', 'SECTIONPLANE'],
  ['mechanical.headsup.isometric', 'orientation', 'standardView', 'isometric'],
  ['mechanical.headsup.style', 'orientation', 'command', 'VSCURRENT'],
  ['mechanical.headsup.hide_show', 'hideShow', 'menu', 'hideShow'],
  ['mechanical.headsup.appearance', 'appearance', 'command', 'MATERIALS'],
  ['mechanical.headsup.scene', 'scene', 'action', 'sceneManager'],
  ['mechanical.headsup.view_settings', 'viewSettings', 'menu', 'viewSettings'],
  ['mechanical.headsup.orbit', 'navigation', 'command', 'ORBIT'],
  ['mechanical.headsup.pan', 'navigation', 'command', 'PAN'],
  ['mechanical.headsup.zoomin', 'navigation', 'command', 'ZOOMIN'],
  ['mechanical.headsup.zoomout', 'navigation', 'command', 'ZOOMOUT'],
];

const EXPANDED = [
  'fit', 'previous', '|', 'section', '|', 'isometric', 'style', '|',
  'hide_show', '|', 'appearance', '|', 'scene', '|', 'view_settings', '|',
  'orbit', 'pan', 'zoomin', 'zoomout',
];

// `SHOWOBJECTS` is a real session command (ADR-0091) in the host vocabulary
// that has no display catalog row yet; it is not a new command for this row.
const HOST_ONLY_COMMANDS = ['SHOWOBJECTS'];

const DOC_WITHOUT_SELECTION = {
  documentLabel: 'untitled',
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: null,
};

function rules(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

function blockFor(css, selector) {
  const found = rules(css).find(rule => rule.selector === selector);
  assert.ok(found, `missing rule: ${selector}`);
  return found.body;
}

test('the rows follow the official group order and keep each group contiguous', () => {
  assert.deepEqual(
    MECHANICAL_HEADSUP_GROUPS,
    ['zoom', 'section', 'orientation', 'hideShow', 'appearance', 'scene', 'viewSettings', 'navigation'],
  );
  assert.deepEqual(
    MECHANICAL_HEADSUP_ITEMS.map(item => [
      item.id,
      item.group,
      item.command !== undefined
        ? 'command'
        : item.standardView !== undefined
        ? 'standardView'
        : item.menu !== undefined
        ? 'menu'
        : 'action',
      item.command ?? item.standardView ?? item.menu ?? item.action,
    ]),
    EXPECTED,
  );

  const seen = [];
  for (const item of MECHANICAL_HEADSUP_ITEMS) {
    if (seen[seen.length - 1] === item.group) continue;
    assert.equal(seen.includes(item.group), false, `${item.group} must stay contiguous`);
    seen.push(item.group);
  }
  assert.deepEqual(seen, [...MECHANICAL_HEADSUP_GROUPS]);
});

test('the appearance row is the real MATERIALS entry before view settings and navigation', () => {
  const appearance = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.appearance');
  assert.ok(appearance, 'the appearance row exists');
  assert.deepEqual(
    { labelKey: appearance.labelKey, icon: appearance.icon, group: appearance.group, command: appearance.command, standardView: appearance.standardView },
    {
      labelKey: 'mechanical.item.appearance',
      icon: 'palette',
      group: 'appearance',
      command: 'MATERIALS',
      standardView: undefined,
    },
  );
  const ids = MECHANICAL_HEADSUP_ITEMS.map(item => item.id);
  assert.equal(ids.indexOf(MECHANICAL_HEADSUP_HIDE_SHOW_ID), ids.indexOf('mechanical.headsup.style') + 1);
  assert.equal(ids.indexOf('mechanical.headsup.appearance'), ids.indexOf(MECHANICAL_HEADSUP_HIDE_SHOW_ID) + 1);
  assert.equal(ids.indexOf('mechanical.headsup.scene'), ids.indexOf('mechanical.headsup.appearance') + 1);
  assert.equal(ids.indexOf(MECHANICAL_HEADSUP_VIEW_SETTINGS_ID), ids.indexOf('mechanical.headsup.scene') + 1);
  assert.equal(ids.indexOf('mechanical.headsup.orbit'), ids.indexOf(MECHANICAL_HEADSUP_VIEW_SETTINGS_ID) + 1);
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13);
});

test('the scene row opens the left DisplayManager as a chrome-local shell action', () => {
  const scene = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.scene');
  assert.ok(scene, 'the scenes row exists after appearance and before view settings');
  assert.deepEqual(
    {
      labelKey: scene.labelKey,
      icon: scene.icon,
      group: scene.group,
      command: scene.command,
      standardView: scene.standardView,
      menu: scene.menu,
      action: scene.action,
    },
    {
      labelKey: 'concept.panel.scenes',
      icon: 'image',
      group: 'scene',
      command: undefined,
      standardView: undefined,
      menu: undefined,
      action: SHELL_ACTIONS.sceneManager,
    },
  );
  assert.equal(SHELL_ACTIONS.sceneManager, 'sceneManager');
  assert.equal(scene.action, 'sceneManager', 'the row reuses the shared shell action token');
});

test('the view-settings group is one gear menu entry with the existing GRID, UCSICON TOGGLE, SHADOWS and FOG rows', () => {
  const viewSettings = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === MECHANICAL_HEADSUP_VIEW_SETTINGS_ID);
  assert.ok(viewSettings, 'the view-settings gear entry exists');
  assert.deepEqual(
    {
      labelKey: viewSettings.labelKey,
      icon: viewSettings.icon,
      group: viewSettings.group,
      command: viewSettings.command,
      standardView: viewSettings.standardView,
      menu: viewSettings.menu,
    },
    {
      labelKey: 'mechanical.headsup.view_settings',
      icon: 'settings',
      group: 'viewSettings',
      command: undefined,
      standardView: undefined,
      menu: 'viewSettings',
    },
  );

  const menu = headsupViewSettingsMenu(() => true);
  assert.deepEqual(menu.sections.map(section => section.id), [HEADSUP_VIEW_SETTINGS_SECTION_ID]);
  const rows = menu.sections.flatMap(section => section.items);
  assert.deepEqual(
    rows.map(row => [row.id, row.key, row.command, row.enabled]),
    [
      [HEADSUP_GRID_ID, 'overlay.grid', 'GRID', true],
      [HEADSUP_UCSICON_ID, 'draw.kind.ucsicon', 'UCSICON TOGGLE', true],
      [HEADSUP_SHADOWS_ID, 'concept.panel.shadows', null, false],
      [HEADSUP_FOG_ID, 'concept.panel.fog', null, false],
    ],
  );
  assert.equal(headsupViewSettingsCommandForMenuId(HEADSUP_GRID_ID), 'GRID');
  assert.equal(headsupViewSettingsCommandForMenuId(HEADSUP_UCSICON_ID), 'UCSICON TOGGLE');
  assert.equal(headsupViewSettingsCommandForMenuId(HEADSUP_SHADOWS_ID), null);
  assert.equal(headsupViewSettingsCommandForMenuId(HEADSUP_FOG_ID), null);
  assert.equal(headsupViewSettingsCommandForMenuId('headsup.unknown'), null);
  assert.equal(headsupViewSettingsCommandForMenuId(MECHANICAL_HEADSUP_VIEW_SETTINGS_ID), null);
});

test('the hide/show group is one eye menu entry with the four real visibility rows', () => {
  const hideShow = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === MECHANICAL_HEADSUP_HIDE_SHOW_ID);
  assert.ok(hideShow, 'the hide/show eye entry exists');
  assert.deepEqual(
    {
      labelKey: hideShow.labelKey,
      icon: hideShow.icon,
      group: hideShow.group,
      command: hideShow.command,
      standardView: hideShow.standardView,
      menu: hideShow.menu,
    },
    {
      labelKey: 'toolbar.hide_show',
      icon: 'eye',
      group: 'hideShow',
      command: undefined,
      standardView: undefined,
      menu: 'hideShow',
    },
  );

  const menu = headsupHideShowMenu(() => true);
  assert.deepEqual(menu.sections.map(section => section.id), [HEADSUP_HIDE_SHOW_SECTION_ID]);
  const rows = menu.sections.flatMap(section => section.items);
  assert.deepEqual(
    rows.map(row => [row.id, row.key, row.command, row.enabled]),
    [
      [HEADSUP_HIDE_OBJECTS_ID, 'draw.kind.hideobjects', 'HIDEOBJECTS', true],
      [HEADSUP_SHOW_OBJECTS_ID, 'draw.kind.showobjects', 'SHOWOBJECTS', true],
      [HEADSUP_ISOLATE_OBJECTS_ID, 'draw.kind.isolateobjects', 'ISOLATEOBJECTS', true],
      [HEADSUP_UNISOLATE_OBJECTS_ID, 'draw.kind.unisolateobjects', 'UNISOLATEOBJECTS', true],
    ],
  );
  assert.equal(headsupHideShowCommandForMenuId(HEADSUP_HIDE_OBJECTS_ID), 'HIDEOBJECTS');
  assert.equal(headsupHideShowCommandForMenuId(HEADSUP_SHOW_OBJECTS_ID), 'SHOWOBJECTS');
  assert.equal(headsupHideShowCommandForMenuId(HEADSUP_ISOLATE_OBJECTS_ID), 'ISOLATEOBJECTS');
  assert.equal(headsupHideShowCommandForMenuId(HEADSUP_UNISOLATE_OBJECTS_ID), 'UNISOLATEOBJECTS');
  assert.equal(headsupHideShowCommandForMenuId('headsup.unknown'), null);
  for (const command of ['HIDEOBJECTS', 'SHOWOBJECTS', 'ISOLATEOBJECTS', 'UNISOLATEOBJECTS']) {
    const owners = commandOwnerDomains(command);
    assert.ok(owners.length === 0 || owners.includes('mechanical'), `${command} is admitted in mechanical`);
  }
});

test('hide, show and isolate/un-isolate are admitted through the shared command path in mechanical', () => {
  assert.deepEqual(admitCommandText('HIDEOBJECTS', { status: { ...DOC_WITHOUT_SELECTION, selection: { count: 1 } }, domain: 'mechanical' }), {
    kind: 'admitted',
    command: 'HIDEOBJECTS',
    reasonKey: null,
  });
  assert.deepEqual(admitCommandText('HIDEOBJECTS', { status: DOC_WITHOUT_SELECTION, domain: 'mechanical' }), {
    kind: 'unavailable',
    command: 'HIDEOBJECTS',
    reasonKey: 'draw.kind.hideobjects.hint',
  });
  assert.deepEqual(admitCommandText('SHOWOBJECTS', { status: { ...DOC_WITHOUT_SELECTION, selection: { count: 1 } }, domain: 'mechanical' }), {
    kind: 'admitted',
    command: 'SHOWOBJECTS',
    reasonKey: null,
  });
  assert.deepEqual(admitCommandText('ISOLATEOBJECTS', { status: { ...DOC_WITHOUT_SELECTION, selection: { count: 1 } }, domain: 'mechanical' }), {
    kind: 'admitted',
    command: 'ISOLATEOBJECTS',
    reasonKey: null,
  });
  assert.deepEqual(admitCommandText('ISOLATEOBJECTS', { status: DOC_WITHOUT_SELECTION, domain: 'mechanical' }), {
    kind: 'unavailable',
    command: 'ISOLATEOBJECTS',
    reasonKey: 'draw.kind.isolateobjects.hint',
  });
  assert.deepEqual(admitCommandText('UNISOLATEOBJECTS', { status: DOC_WITHOUT_SELECTION, domain: 'mechanical' }), {
    kind: 'admitted',
    command: 'UNISOLATEOBJECTS',
    reasonKey: null,
  });
});

test('the orientation row is labelled as the standard-view menu, not as isometric alone', () => {
  const orientation = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.isometric');
  assert.ok(orientation, 'the orientation row exists');
  assert.equal(orientation.labelKey, 'view.standard_label');
  assert.equal(orientation.standardView, 'isometric');
  assert.equal(orientation.command, undefined);
});

test('the appearance, visibility, view-settings and standard-view labels resolve in both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const catalog of [zh, en]) {
    for (const key of [
      'mechanical.item.appearance',
      'concept.panel.scenes',
      'mechanical.headsup.view_settings',
      'view.standard_label',
      'toolbar.hide_show',
      'draw.kind.hideobjects',
      'draw.kind.showobjects',
      'draw.kind.isolateobjects',
      'draw.kind.unisolateobjects',
      'overlay.grid',
      'draw.kind.ucsicon',
    ]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.equal(zh['view.standard_label'], '标准视图');
  assert.equal(zh['mechanical.item.appearance'], '外观');
  assert.equal(zh['concept.panel.scenes'], '场景');
  assert.equal(en['concept.panel.scenes'], 'Scenes');
  assert.equal(zh['mechanical.headsup.view_settings'], '视图设置');
  assert.equal(en['mechanical.headsup.view_settings'], 'View Settings');
  assert.equal(zh['overlay.grid'], '网格');
  assert.equal(en['overlay.grid'], 'Grid');
  assert.equal(zh['draw.kind.ucsicon'], 'UCS 图标（UCSICON）');
  assert.equal(en['draw.kind.ucsicon'], 'UCS icon (UCSICON)');
  assert.equal(zh['toolbar.hide_show'], '隐藏/显示');
  assert.equal(en['toolbar.hide_show'], 'Hide/Show');
  assert.equal(zh['draw.kind.hideobjects'], '隐藏对象');
  assert.equal(zh['draw.kind.showobjects'], '显示对象');
  assert.equal(en['draw.kind.hideobjects'], 'Hide Objects');
  assert.equal(en['draw.kind.showobjects'], 'Show Objects');
  assert.equal(zh['draw.kind.isolateobjects'], '隔离对象');
  assert.equal(zh['draw.kind.unisolateobjects'], '取消对象隔离');
  assert.equal(en['draw.kind.isolateobjects'], 'Isolate Objects');
  assert.equal(en['draw.kind.unisolateobjects'], 'Unhide All Objects');
});

test('every row has a unique id and exactly one real activation', () => {
  const ids = MECHANICAL_HEADSUP_ITEMS.map(item => item.id);
  assert.equal(new Set(ids).size, ids.length, 'ids must be unique');

  const knownCommands = new Set(COMMAND_CATALOG.map(command => command.id));
  for (const name of HOST_ONLY_COMMANDS) {
    assert.ok(HOST_NAMES.includes(name), `${name} is in the host vocabulary mirror`);
  }
  for (const item of MECHANICAL_HEADSUP_ITEMS) {
    const tokens = [item.command ?? null, item.standardView ?? null, item.menu ?? null, item.action ?? null]
      .filter(value => value !== null);
    assert.equal(tokens.length, 1, `${item.id} must carry exactly one activation`);
    assert.ok(item.labelKey, `${item.id} needs a label key`);
    assert.ok(item.group, `${item.id} needs a group`);
    if (item.menu) {
      if (item.menu === 'hideShow') {
        assert.equal(item.id, MECHANICAL_HEADSUP_HIDE_SHOW_ID, `${item.id}: hide/show menu id`);
      } else {
        assert.equal(item.menu, 'viewSettings');
        assert.equal(item.id, MECHANICAL_HEADSUP_VIEW_SETTINGS_ID, `${item.id}: view-settings menu id`);
      }
      assert.equal(item.command, undefined, `${item.id}: a menu entry runs no command directly`);
      assert.equal(item.standardView, undefined, `${item.id}: a menu entry runs no standard view`);
    }
    if (item.command) {
      const split = splitCommandText(item.command);
      const known = knownCommands.has(split.text)
        || knownCommands.has(split.name)
        || HOST_ONLY_COMMANDS.includes(split.name)
        || (split.argument !== null && ARGUMENT_COMMANDS[split.name] !== undefined);
      assert.ok(known, `${item.id}: unknown command ${item.command}`);
      const owners = commandOwnerDomains(item.command);
      assert.ok(
        owners.length === 0 || owners.includes('mechanical'),
        `${item.id}: ${item.command} is owned by ${owners.join(', ')}`,
      );
    }
    if (item.standardView) {
      assert.ok(STANDARD_VIEW_KEYS.includes(item.standardView), `${item.id}: unknown view ${item.standardView}`);
    }
    if (item.action) {
      assert.ok(
        Object.values(SHELL_ACTIONS).includes(item.action),
        `${item.id}: unknown shell action ${item.action}`,
      );
      assert.equal(item.command, undefined, `${item.id}: a shell action runs no CAD command`);
      assert.equal(item.standardView, undefined, `${item.id}: a shell action runs no standard view`);
    }
  }
});

test('the rendered rows put one separator on every group boundary and nowhere else', () => {
  const entries = headsupEntries(MECHANICAL_HEADSUP_ITEMS);
  assert.deepEqual(
    entries.map(entry => (entry.kind === 'separator'
      ? '|'
      : entry.item.id.replace('mechanical.headsup.', ''))),
    EXPANDED,
  );

  const keys = entries.map(entry => entry.key);
  assert.equal(new Set(keys).size, keys.length, 'rendered keys must be unique');

  const buttons = entries.filter(entry => entry.kind === 'button');
  assert.deepEqual(buttons.map(entry => entry.item), [...MECHANICAL_HEADSUP_ITEMS]);
  for (const entry of buttons) assert.equal(entry.key, entry.item.id, 'buttons keep their id as key');

  const separators = entries.filter(entry => entry.kind === 'separator');
  assert.equal(separators.length, MECHANICAL_HEADSUP_GROUPS.length - 1);
});

test('the heads-up visibility store is persisted, immutable and defaults visible', async () => {
  resetHeadsUpVisibleState();
  const first = headsupVisibleSnapshot();
  assert.deepEqual(first, { visible: true });
  assert.equal(Object.isFrozen(first), true, 'the published snapshot is frozen');
  assert.equal(headsupVisibleSnapshot(), first, 'an unchanged store keeps its snapshot');
  assert.equal(typeof headsupToolbarVisible(), 'boolean', 'the gate selector returns a boolean');
  assert.equal(headsupToolbarVisible(), true);

  let calls = 0;
  const unsubscribe = subscribeHeadsUpVisible(() => { calls += 1; });
  setHeadsUpVisible(true);
  assert.equal(calls, 0, 'repeating the current state publishes nothing');
  setHeadsUpVisible(false);
  assert.equal(calls, 1, 'hiding publishes one notification');
  const hidden = headsupVisibleSnapshot();
  assert.deepEqual(hidden, { visible: false });
  assert.equal(Object.isFrozen(hidden), true, 'the new snapshot is frozen too');
  assert.notEqual(hidden, first, 'a change publishes a fresh snapshot');
  assert.deepEqual(first, { visible: true }, 'the old snapshot is never mutated');
  assert.equal(Boolean(hidden), true, 'the hidden snapshot object is still truthy');
  assert.equal(headsupToolbarVisible(), false, 'the boolean selector reports hidden');
  setHeadsUpVisible(false);
  assert.equal(calls, 1, 'repeating hidden publishes nothing');

  toggleHeadsUpVisible();
  assert.equal(calls, 2, 'showing publishes one notification');
  assert.deepEqual(headsupVisibleSnapshot(), { visible: true });
  assert.equal(headsupToolbarVisible(), true);
  toggleHeadsUpVisible();
  assert.equal(calls, 3, 'the next toggle hides again');
  assert.deepEqual(headsupVisibleSnapshot(), { visible: false });
  assert.equal(headsupToolbarVisible(), false);

  unsubscribe();
  setHeadsUpVisible(true);
  assert.equal(calls, 3, 'unsubscribed listeners stay silent');
  assert.deepEqual(headsupVisibleSnapshot(), { visible: true });

  resetHeadsUpVisibleState();
  assert.deepEqual(headsupVisibleSnapshot(), { visible: true }, 'reset restores the visible default');
  assert.equal(Object.isFrozen(headsupVisibleSnapshot()), true);
  assert.equal(headsupToolbarVisible(), true);

  const source = await readModule(VISIBLE_STORE);
  for (const name of [
    'headsupVisibleSnapshot',
    'headsupToolbarVisible',
    'subscribeHeadsUpVisible',
    'setHeadsUpVisible',
    'toggleHeadsUpVisible',
    'resetHeadsUpVisibleState',
    'hydrateHeadsUpVisible',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the store exports ${name}`);
  }
  assert.equal(HEADSUP_VISIBLE_STORAGE_KEY, 'yacr.mechanical.headsupToolbar');
  assert.equal(HEADSUP_VISIBLE_STORAGE_VERSION, 1);
  assert.equal(typeof hydrateHeadsUpVisible, 'function', 'hydrate is a callable export');
  assert.ok(source.includes("yacr.mechanical.headsupToolbar"), 'the versioned storage key is present');
  assert.ok(source.includes('version: HEADSUP_VISIBLE_STORAGE_VERSION'), 'the payload carries the version');
  assert.ok(source.includes('typeof record.visible !== \'boolean\''), 'non-boolean visible is rejected');
  for (const banned of ["from 'react'", 'document.', 'window.', 'fetch(']) {
    assert.equal(source.includes(banned), false, `the store must not reference ${banned}`);
  }
});

test('the floating toolbar reads the persisted visibility store and hides only itself while hidden', async () => {
  const source = await readModule(TOOLBAR);
  assert.match(source, /import React, \{[^}]*\buseSyncExternalStore\b[^}]*\} from 'react';/);
  assert.match(
    source,
    /import \{[\s\S]*?\bheadsupToolbarVisible\b[\s\S]*?\bsubscribeHeadsUpVisible\b[\s\S]*?\} from '\.\/headsup-visible-store\.ts';/,
  );
  assert.ok(source.includes('const headsUpVisible = useSyncExternalStore('), 'the toolbar subscribes to the store');
  assert.ok(source.includes('subscribeHeadsUpVisible,'), 'it subscribes to the heads-up visibility changes');
  assert.ok(source.includes('headsupToolbarVisible,'), 'the getSnapshot selector returns a boolean');
  assert.equal(
    source.includes('headsupVisibleSnapshot,'),
    false,
    'the snapshot object is never passed as the truthy toolbar gate',
  );
  assert.ok(
    source.includes("const shellVisible = renderedDomain(shell.status) === 'mechanical' && shell.documentVisible;"),
    'the existing domain/document visibility gate stays',
  );
  assert.ok(
    source.includes('const toolbarVisible = headsUpVisible && shellVisible;'),
    'the visibility store switches only the toolbar gate',
  );
  assert.ok(source.includes('if (!shellVisible) return null;'), 'the shell gate still returns null');
  assert.equal(
    source.includes('if (!toolbarVisible) return null;'),
    false,
    'hiding the toolbar never unmounts the whole component',
  );
  const gateStart = source.indexOf('{toolbarVisible ? (');
  const gateEnd = source.indexOf(') : null}', gateStart);
  const render = source.indexOf('headsupEntries(renderedItems)');
  const corner = source.indexOf('<MechanicalConfirmationCorner />');
  assert.ok(
    gateStart > 0 && render > gateStart && gateEnd > render,
    'the 13 rows live inside the toolbar-only gate and disappear with it',
  );
  assert.ok(corner > gateEnd, 'the Confirmation Corner stays mounted outside the toolbar gate');
  assert.ok(
    source.includes('!toolbarVisible || orientationAnchor === null'),
    'the dropdown portals close with the toolbar',
  );
  assert.ok(
    source.indexOf('useSyncExternalStore(') < source.indexOf('if (!shellVisible) return null;'),
    'the subscription hook runs before the shell gate, so hook order never depends on it',
  );
  assert.ok(
    source.includes('const visibleItems = orderedItems.filter(item => !hiddenIds.has(item.id));'),
    'only the hidden-row store filters individual buttons',
  );
  assert.equal(
    /\.filter\([^\n]*headsUpVisible/.test(source),
    false,
    'the overall visibility switch never filters individual rows',
  );
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13, 'the toolbar model keeps all 13 rows');

  resetHeadsUpVisibleState();
  toggleHeadsUpVisible();
  assert.deepEqual(headsupVisibleSnapshot(), { visible: false });
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13, 'hiding changes no row');
  toggleHeadsUpVisible();
  assert.deepEqual(headsupVisibleSnapshot(), { visible: true });
  assert.deepEqual(
    MECHANICAL_HEADSUP_ITEMS.map(item => item.id),
    EXPECTED.map(row => row[0]),
    'showing restores the same 13 rows in the same order',
  );
  resetHeadsUpVisibleState();
});

test('the View menu row reuses the existing heads-up label and adds no i18n key', async () => {
  const view = MECHANICAL_MENU.find(tab => tab.id === 'mechanical.menu.view');
  assert.ok(view, 'the mechanical View menu exists');
  const workspace = view.panels.find(panel => panel.id === 'mechanical.menu.view_workspace');
  assert.ok(workspace, 'the View workspace panel exists');
  const item = workspace.items.find(entry => entry.id === 'mechanical.menu.headsup_toolbar');
  assert.ok(item, 'the heads-up toolbar visibility row exists');
  assert.equal(item.labelKey, 'mechanical.headsup.label', 'the row reuses the existing toolbar label');
  assert.equal(item.icon, 'view');
  assert.equal(item.action, SHELL_ACTIONS.headsupToolbar);
  assert.equal(SHELL_ACTIONS.headsupToolbar, 'headsupToolbar');
  assert.equal(item.command, undefined, 'the row adds no CAD command');
  assert.equal(item.pendingKey, undefined);
  assert.equal(
    workspace.items[workspace.items.indexOf(item) - 1].id,
    'mechanical.menu.task_pane',
    'the row appends after the Task Pane row',
  );

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['mechanical.headsup.label'], '视图工具栏');
  assert.equal(en['mechanical.headsup.label'], 'View toolbar');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
});

test('the layout helper separates any group change', () => {
  const rows = headsupEntries([
    { id: 'a', labelKey: 'x', icon: 'fit', group: 'zoom', command: 'FIT' },
    { id: 'b', labelKey: 'x', icon: 'fit', group: 'zoom', command: 'FIT' },
    { id: 'c', labelKey: 'x', icon: 'fit', group: 'section', command: 'SECTIONPLANE' },
    { id: 'd', labelKey: 'x', icon: 'fit', group: 'zoom', command: 'FIT' },
  ]);
  assert.deepEqual(
    rows.map(entry => (entry.kind === 'separator' ? '|' : entry.key)),
    ['a', 'b', '|', 'c', '|', 'd'],
  );
});

test('the toolbar renders real separators and keeps the shared dispatch path', async () => {
  const source = await readModule(TOOLBAR);
  assert.ok(source.includes('headsupEntries(renderedItems)'));
  assert.ok(source.includes('role="toolbar"'));
  assert.ok(source.includes("aria-label={t('mechanical.headsup.label')}"));
  assert.ok(source.includes('className="sw-headsup__separator"'));
  assert.ok(source.includes('role="separator"'));
  assert.ok(source.includes('aria-hidden="true"'));
  assert.ok(source.includes('key={button.id}'));
  assert.ok(source.includes('title={t(button.labelKey)}'));
  assert.ok(source.includes('disabled={!enabled}'));
  assert.ok(source.includes('aria-haspopup={isMenu ? \'menu\' : undefined}'));
  assert.ok(source.includes('aria-expanded={isMenu ? menuOpen : undefined}'));
  assert.ok(source.includes('standardViewAvailable(shell, button.standardView)'));
  assert.ok(source.includes('shell.canCommand(button.command)'));
  assert.ok(source.includes('shell.runStandardView(button.standardView)'));
  assert.ok(source.includes('shell.runCommand(button.command)'));
  assert.ok(source.includes('shell.runAction(button.action)'));
  assert.ok(source.includes('button.action !== undefined'), 'shell actions bypass command admission');
  assert.ok(source.includes('const isHideShow = button.id === MECHANICAL_HEADSUP_HIDE_SHOW_ID;'));
  assert.ok(source.includes('const isViewSettings = button.id === MECHANICAL_HEADSUP_VIEW_SETTINGS_ID;'));
  assert.ok(source.includes('const isMenu = isOrientation || isHideShow || isViewSettings;'));
  assert.ok(source.includes('headsupHideShowEnabled(command => shell.canCommand(command))'));
  assert.ok(source.includes('headsupHideShowMenu(command => shell.canCommand(command))'));
  assert.ok(source.includes('headsupHideShowCommandForMenuId(item.id)'));
  assert.ok(source.includes('headsupViewSettingsEnabled(command => shell.canCommand(command), display)'));
  assert.ok(source.includes('headsupViewSettingsMenu(command => shell.canCommand(command), shell.status, display)'));
  assert.ok(source.includes('headsupViewSettingsCommandForMenuId(item.id, display)'));
  assert.ok(source.includes('readDisplay(invoke)'), 'the view-settings menu reads the real display record');
  assert.ok(source.includes('shell.runCommand(command)'));
  assert.equal(source.includes("'HIDEOBJECTS'"), false, 'hide uses the generic command branch, with no special case');
  assert.equal(source.includes('"HIDEOBJECTS"'), false, 'hide uses the generic command branch, with no special case');
  assert.equal(source.includes("'SHOWOBJECTS'"), false, 'show uses the generic command branch, with no special case');
  assert.equal(source.includes('"SHOWOBJECTS"'), false, 'show uses the generic command branch, with no special case');
  assert.equal(source.includes("'ISOLATEOBJECTS'"), false, 'isolate uses the generic command branch, with no special case');
  assert.equal(source.includes('"ISOLATEOBJECTS"'), false, 'isolate uses the generic command branch, with no special case');
  assert.equal(source.includes("'UNISOLATEOBJECTS'"), false, 'un-isolate uses the generic command branch, with no special case');
  assert.equal(source.includes('"UNISOLATEOBJECTS"'), false, 'un-isolate uses the generic command branch, with no special case');
  assert.equal(source.includes("'MATERIALS'"), false, 'appearance uses the generic command branch, with no special case');
  assert.equal(source.includes('"MATERIALS"'), false, 'appearance uses the generic command branch, with no special case');
  assert.equal(source.includes("'sceneManager'"), false, 'scene uses the generic action branch, with no hardcoded token');
  assert.equal(source.includes('"sceneManager"'), false, 'scene uses the generic action branch, with no hardcoded token');
  assert.equal(source.includes("'GRID'"), false, 'grid uses the mapped command, with no hardcoded token');
  assert.equal(source.includes('"GRID"'), false, 'grid uses the mapped command, with no hardcoded token');
  assert.equal(source.includes("'UCSICON"), false, 'UCS icon uses the mapped command, with no hardcoded token');
  assert.equal(source.includes('"UCSICON'), false, 'UCS icon uses the mapped command, with no hardcoded token');
  assert.equal(source.includes("'SHADOWS"), false, 'Shadows uses the mapped command, with no hardcoded token');
  assert.equal(source.includes('"SHADOWS'), false, 'Shadows uses the mapped command, with no hardcoded token');
  assert.equal(source.includes("'FOG"), false, 'Fog uses the mapped command, with no hardcoded token');
  assert.equal(source.includes('"FOG'), false, 'Fog uses the mapped command, with no hardcoded token');
  for (const banned of ['invoke(', '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', "'cad_command'", '"cad_command"']) {
    assert.equal(source.includes(banned), false, `the toolbar must not add ${banned}`);
  }
});

test('the separator is styled inside the mechanical scope with no positional hack', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.equal(clean.includes('nth-child(4)'), false, 'the child-position divider hack is gone');
  assert.ok(!clean.includes('--ribbon-h'), 'shared band geometry stays with the shell');
  assert.ok(!/https?:|@import|url\(/.test(clean), 'no external resource');

  for (const { selector } of rules(css)) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
    }
  }

  const separator = blockFor(css, `${SCOPE} .sw-headsup__separator`);
  assert.ok(separator.includes('width: 1px;'));
  assert.ok(separator.includes('height: 16px;'));
  assert.ok(separator.includes('background: var(--mech-divider);'));
  assert.ok(separator.includes('pointer-events: none;'));
  assert.ok(!/display:\s*none/.test(separator));

  const button = blockFor(css, `${SCOPE} .sw-headsup__button`);
  assert.ok(button.includes('width: 24px;'));
  assert.ok(button.includes('height: 24px;'));
  assert.ok(button.includes('margin-left: 0;'));
  assert.ok(button.includes('box-shadow: none;'));
});

test('the data and toolbar modules add no command, IPC or storage surface', async () => {
  for (const path of [DATA, HIDE_SHOW, VIEW_SETTINGS, TOOLBAR]) {
    const source = await readModule(path);
    for (const banned of ['invoke(', '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', "'cad_command'", '"cad_command"', 'fetch(']) {
      assert.equal(source.includes(banned), false, `${path} must not add ${banned}`);
    }
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${path}: no hardcoded CJK`);
    const lines = source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
    assert.ok(lines > 0 && lines <= 1000, `${path} is ${lines} lines`);
  }

  const store = await readModule(VISIBLE_STORE);
  for (const banned of ['invoke(', '@tauri-apps', 'sessionStorage', 'indexedDB', "'cad_command'", '"cad_command"', 'fetch(', 'queueCadCommand', 'storage.clear(', 'storage.key(']) {
    assert.equal(store.includes(banned), false, `the visibility store must not add ${banned}`);
  }
  assert.ok(store.includes('localStorage'), 'the visibility store uses its one localStorage key');
  assert.deepEqual(
    [...new Set(store.match(/yacr\.[A-Za-z0-9._-]+/g) ?? [])],
    [HEADSUP_VISIBLE_STORAGE_KEY],
    'the visibility store names no other key',
  );
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(store), false, 'the visibility store: no hardcoded CJK');
  const storeLines = store.endsWith('\n') ? store.slice(0, -1).split('\n').length : store.split('\n').length;
  assert.ok(storeLines > 0 && storeLines <= 1000, `the visibility store is ${storeLines} lines`);
});
