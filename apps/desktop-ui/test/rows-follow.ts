// Split out of `mechanical-headsup.test.ts` (piece 2) to keep both files within the 500-line gate.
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
export { CSS, DATA, DOC_WITHOUT_SELECTION, EXPANDED, EXPECTED, HIDE_SHOW, HOST_ONLY_COMMANDS, SCOPE, TOOLBAR, VIEW_SETTINGS, VISIBLE_STORE, blockFor, rules };
