// The mechanical heads-up view-settings menu: one gear dropdown with the four
// existing command-line capabilities GRID, UCSICON TOGGLE, SHADOWS and FOG,
// opened through the shared ContextMenu. Each row also carries the host's real
// checked state (grid switch, UCS-icon flag, `cad_display` Shadows/Fog switch)
// when the status/display reports it, while admission still independently
// decides enabled/disabled and the command/icon stay.
//
// Pure model tests and source checks only; no DOM and no browser.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  HEADSUP_FOG_ID,
  HEADSUP_GRID_ID,
  HEADSUP_SHADOWS_ID,
  HEADSUP_UCSICON_ID,
  HEADSUP_VIEW_SETTINGS_COMMANDS,
  HEADSUP_VIEW_SETTINGS_SECTION_ID,
  headsupViewSettingsCommandForMenuId,
  headsupViewSettingsEnabled,
  headsupViewSettingsMenu,
} from '../src/domains/mechanical/headsup-view-settings.ts';
import {
  MECHANICAL_HEADSUP_ITEMS,
  MECHANICAL_HEADSUP_VIEW_SETTINGS_ID,
} from '../src/domains/mechanical/headsup.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const TOOLBAR = 'domains/mechanical/HeadsUpToolbar.tsx';
const MODEL = 'domains/mechanical/headsup-view-settings.ts';
const DATA = 'domains/mechanical/headsup.ts';
const SHARED_MENU = 'components/ContextMenu.tsx';

const DOC = {
  documentLabel: 'untitled',
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: null,
};

function items(menu) {
  return menu.sections.flatMap(section => section.items);
}

function status(gridEnabled, iconVisible) {
  return {
    gridEnabled,
    ucs: {
      name: 'World',
      origin: [0, 0, 0],
      xAxis: [1, 0, 0],
      yAxis: [0, 1, 0],
      zAxis: [0, 0, 1],
      iconVisible,
    },
  };
}

function display(shadowsEnabled, fogEnabled) {
  return {
    shadows: { enabled: shadowsEnabled, cast: false, azimuth: 135, elevation: 45 },
    fog: { enabled: fogEnabled, start: 100, end: 1000, color: [200, 210, 220] },
  };
}

function physicalLines(source) {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

test('the view-settings menu lists GRID, UCSICON TOGGLE, SHADOWS then FOG with stable ids and keys', () => {
  const menu = headsupViewSettingsMenu(() => false);
  assert.deepEqual(menu.sections.map(section => section.id), [HEADSUP_VIEW_SETTINGS_SECTION_ID]);
  assert.equal(HEADSUP_VIEW_SETTINGS_SECTION_ID, 'headsup.view_settings');
  assert.equal(HEADSUP_GRID_ID, 'headsup.grid');
  assert.equal(HEADSUP_UCSICON_ID, 'headsup.ucsicon');
  assert.equal(HEADSUP_SHADOWS_ID, 'headsup.shadows');
  assert.equal(HEADSUP_FOG_ID, 'headsup.fog');
  assert.deepEqual(
    [...HEADSUP_VIEW_SETTINGS_COMMANDS],
    ['GRID', 'UCSICON TOGGLE', 'SHADOWS ON', 'SHADOWS OFF', 'FOG ON', 'FOG OFF'],
  );
  const rows = items(menu);
  assert.deepEqual(rows.map(row => [row.id, row.key, row.command, row.enabled]), [
    ['headsup.grid', 'overlay.grid', 'GRID', false],
    ['headsup.ucsicon', 'draw.kind.ucsicon', 'UCSICON TOGGLE', false],
    ['headsup.shadows', 'concept.panel.shadows', null, false],
    ['headsup.fog', 'concept.panel.fog', null, false],
  ]);
  assert.ok(rows.every(row => row.pendingKey === undefined), 'all four commands are real, not pending');
  assert.ok(
    rows.every(row => row.checked === undefined),
    'without host status/display all rows stay plain menuitems instead of a guessed check',
  );
  assert.ok(
    rows.slice(2).every(row => row.command === null && row.enabled === false),
    'without a display answer Shadows/Fog name no toggle direction and stay disabled',
  );
});

test('per-command availability drives enabled and disabled rows stay visible', () => {
  const asked = [];
  const menu = headsupViewSettingsMenu(command => {
    asked.push(command);
    return command === 'UCSICON TOGGLE';
  });
  assert.deepEqual(asked, ['GRID', 'UCSICON TOGGLE']);
  const rows = items(menu);
  assert.equal(rows.length, 4);
  assert.deepEqual(rows.map(row => [row.id, row.enabled]), [
    ['headsup.grid', false],
    ['headsup.ucsicon', true],
    ['headsup.shadows', false],
    ['headsup.fog', false],
  ]);
  const askedKnown = [];
  const known = headsupViewSettingsMenu(command => {
    askedKnown.push(command);
    return true;
  }, null, display(true, false));
  assert.deepEqual(
    askedKnown,
    ['GRID', 'UCSICON TOGGLE', 'SHADOWS OFF', 'FOG ON'],
    'a known display state asks admission for the real toggle direction',
  );
  assert.ok(items(known).every(row => row.enabled === true));
  const all = headsupViewSettingsMenu(() => true, null, display(true, false));
  assert.ok(items(all).every(row => row.enabled === true));
  const none = headsupViewSettingsMenu(() => false, null, display(true, false));
  assert.ok(items(none).every(row => row.enabled === false));
  assert.deepEqual(
    items(headsupViewSettingsMenu(() => true)).map(row => row.enabled),
    [true, true, false, false],
    'available commands without a display answer do not enable a guessed Shadow/Fog toggle',
  );
});

test('the rows use the existing grid, axes, sun and view glyphs, even when disabled', () => {
  assert.deepEqual(
    items(headsupViewSettingsMenu(() => false)).map(row => row.icon),
    ['grid', 'axes', 'sun', 'view'],
  );
  assert.deepEqual(
    items(headsupViewSettingsMenu(() => true)).map(row => row.icon),
    ['grid', 'axes', 'sun', 'view'],
  );
});

test('the rows carry live grid, UCS-icon, Shadows and Fog check state', () => {
  const on = items(headsupViewSettingsMenu(() => true, status(true, true), display(true, true)));
  assert.deepEqual(
    on.map(row => [row.id, row.checked]),
    [
      ['headsup.grid', true],
      ['headsup.ucsicon', true],
      ['headsup.shadows', true],
      ['headsup.fog', true],
    ],
    'all four host switches on check all four rows',
  );
  const off = items(headsupViewSettingsMenu(() => true, status(false, false), display(false, false)));
  assert.deepEqual(
    off.map(row => [row.id, row.checked]),
    [
      ['headsup.grid', false],
      ['headsup.ucsicon', false],
      ['headsup.shadows', false],
      ['headsup.fog', false],
    ],
    'a known false is a real unchecked box, not unknown',
  );
  const mixed = items(headsupViewSettingsMenu(() => true, status(true, false), display(false, true)));
  assert.deepEqual(
    mixed.map(row => row.checked),
    [true, false, false, true],
    'each row reads its own independent fact',
  );
  assert.deepEqual(
    items(headsupViewSettingsMenu(() => true, status(false, true), display(true, false))).map(row => row.checked),
    [false, true, true, false],
  );
});

test('a missing status/display or missing host field keeps the affected row checked-unknown', () => {
  for (const missing of [undefined, null, {}]) {
    const rows = items(headsupViewSettingsMenu(() => true, missing));
    assert.deepEqual(
      rows.map(row => row.checked),
      [undefined, undefined, undefined, undefined],
      'no status/display means no fabricated check for any row',
    );
  }
  assert.deepEqual(
    items(headsupViewSettingsMenu(() => true, { gridEnabled: true })).map(row => row.checked),
    [true, undefined, undefined, undefined],
    'a status without the UCS block leaves only the Grid row known',
  );
  assert.deepEqual(
    items(headsupViewSettingsMenu(() => true, status(undefined, false))).map(row => row.checked),
    [undefined, false, undefined, undefined],
    'a missing gridEnabled leaves only the UCS row known',
  );
  assert.deepEqual(
    items(headsupViewSettingsMenu(() => true, status('yes', 'yes'), display('yes', 'yes'))).map(row => row.checked),
    [undefined, undefined, undefined, undefined],
    'non-boolean host facts are never guessed',
  );
  const unknown = items(headsupViewSettingsMenu(() => true, null, { shadows: {}, fog: {} }));
  assert.deepEqual(
    unknown.slice(2).map(row => [row.command, row.enabled, row.checked]),
    [[null, false, undefined], [null, false, undefined]],
    'a display answer without usable booleans leaves Shadows/Fog disabled and unknown',
  );
});

test('checked and disabled stay independent: a disabled row keeps its command, icon and real check', () => {
  const rows = items(headsupViewSettingsMenu(
    command => command === 'GRID' || command === 'FOG ON',
    status(false, true),
    display(true, false),
  ));
  assert.deepEqual(
    rows.map(row => [row.id, row.key, row.command, row.enabled, row.checked, row.icon]),
    [
      ['headsup.grid', 'overlay.grid', 'GRID', true, false, 'grid'],
      ['headsup.ucsicon', 'draw.kind.ucsicon', 'UCSICON TOGGLE', false, true, 'axes'],
      ['headsup.shadows', 'concept.panel.shadows', 'SHADOWS OFF', false, true, 'sun'],
      ['headsup.fog', 'concept.panel.fog', 'FOG ON', true, false, 'view'],
    ],
    'disabled keeps the command/icon and does not erase the check',
  );
  assert.ok(rows.every(row => row.pendingKey === undefined), 'checked rows stay real commands, not pending');
});

test('the gear button is enabled when at least one view-settings command is admitted', () => {
  assert.equal(headsupViewSettingsEnabled(() => false), false);
  assert.equal(headsupViewSettingsEnabled(command => command === 'GRID'), true);
  assert.equal(headsupViewSettingsEnabled(command => command === 'UCSICON TOGGLE'), true);
  assert.equal(headsupViewSettingsEnabled(() => true), true);
  assert.equal(headsupViewSettingsEnabled(command => command === 'SHADOWS ON'), false);
  assert.equal(
    headsupViewSettingsEnabled(command => command === 'SHADOWS OFF', display(true, false)),
    true,
  );
  assert.equal(
    headsupViewSettingsEnabled(command => command === 'FOG OFF', display(false, true)),
    true,
  );
});

test('each menu item id maps to its view-settings command and nothing else', () => {
  assert.equal(headsupViewSettingsCommandForMenuId('headsup.grid'), 'GRID');
  assert.equal(headsupViewSettingsCommandForMenuId('headsup.ucsicon'), 'UCSICON TOGGLE');
  assert.equal(headsupViewSettingsCommandForMenuId('headsup.shadows'), null);
  assert.equal(headsupViewSettingsCommandForMenuId('headsup.fog'), null);
  assert.equal(headsupViewSettingsCommandForMenuId('headsup.shadows', display(true, false)), 'SHADOWS OFF');
  assert.equal(headsupViewSettingsCommandForMenuId('headsup.shadows', display(false, true)), 'SHADOWS ON');
  assert.equal(headsupViewSettingsCommandForMenuId('headsup.fog', display(false, true)), 'FOG OFF');
  assert.equal(headsupViewSettingsCommandForMenuId('headsup.fog', display(true, false)), 'FOG ON');
  assert.equal(headsupViewSettingsCommandForMenuId('headsup.hideobjects'), null);
  assert.equal(headsupViewSettingsCommandForMenuId('mechanical.headsup.view_settings'), null);
  assert.equal(headsupViewSettingsCommandForMenuId(''), null);
});

test('the gear button is the only view-settings menu entry and scene is its own shell-action group', () => {
  assert.equal(MECHANICAL_HEADSUP_VIEW_SETTINGS_ID, 'mechanical.headsup.view_settings');
  const gear = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === MECHANICAL_HEADSUP_VIEW_SETTINGS_ID);
  assert.ok(gear, 'the view-settings gear entry exists');
  assert.deepEqual(
    {
      labelKey: gear.labelKey,
      icon: gear.icon,
      group: gear.group,
      command: gear.command,
      standardView: gear.standardView,
      menu: gear.menu,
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
  assert.deepEqual(
    MECHANICAL_HEADSUP_ITEMS.filter(item => item.menu !== undefined).map(item => [item.id, item.menu]),
    [
      ['mechanical.headsup.hide_show', 'hideShow'],
      ['mechanical.headsup.view_settings', 'viewSettings'],
    ],
  );
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13);
  const scene = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.scene');
  assert.ok(scene, 'the scenes row exists');
  assert.equal(scene.labelKey, 'concept.panel.scenes');
  assert.equal(scene.icon, 'image');
  assert.equal(scene.group, 'scene');
  assert.equal(scene.action, SHELL_ACTIONS.sceneManager);
  assert.equal(scene.command, undefined);
  assert.equal(scene.standardView, undefined);
  assert.equal(scene.menu, undefined, 'the scenes row is not a dropdown menu');
});

test('the four rows are existing command-line capabilities admitted in mechanical', () => {
  const catalog = new Set(COMMAND_CATALOG.map(command => command.id));
  assert.ok(catalog.has('GRID'), 'GRID has a catalog row');
  assert.ok(catalog.has('UCSICON'), 'UCSICON has a catalog row');
  assert.ok(catalog.has('SHADOWS'), 'SHADOWS has a catalog row');
  assert.ok(catalog.has('FOG'), 'FOG has a catalog row');
  for (const base of ['SHADOWS', 'FOG']) {
    assert.ok(
      commandOwnerDomains(base).includes('mechanical'),
      `${base} is explicitly allowed in mechanical`,
    );
  }
  for (const command of HEADSUP_VIEW_SETTINGS_COMMANDS) {
    const owners = commandOwnerDomains(command);
    assert.ok(owners.length === 0 || owners.includes('mechanical'), `${command} is admitted in mechanical`);
    assert.deepEqual(admitCommandText(command, { status: DOC, domain: 'mechanical' }), {
      kind: 'admitted',
      command,
      reasonKey: null,
    });
  }
});

test('the gear button opens the portalled shared menu and reads real admission', async () => {
  const source = await readModule(TOOLBAR);
  assert.ok(source.includes("import { createPortal } from 'react-dom'"));
  assert.ok(source.includes("import { ContextMenu } from '../../components/ContextMenu.tsx'"));
  assert.ok(source.includes("import { invoke } from '../../host/invoke.ts';"));
  assert.ok(source.includes("import { readDisplay } from '../concept/display.ts';"));
  assert.ok(source.includes('readDisplay(invoke)'), 'the toolbar reads the real display record');
  assert.ok(source.includes('readDisplay(invoke)\n      .then(answer => {'));
  assert.ok(
    source.includes('}, [documentLabel, entityCount, commandCount]);'),
    'the display read refreshes on the same document projection changes, not a timer',
  );
  assert.equal(source.includes('setInterval'), false, 'the display read never polls');
  assert.ok(source.includes('headsupViewSettingsEnabled(command => shell.canCommand(command), display)'));
  assert.ok(source.includes('headsupViewSettingsMenu(command => shell.canCommand(command), shell.status, display)'));
  assert.ok(source.includes('const display = displayState.documentLabel === documentLabel ? displayState.answer : null;'));
  assert.ok(source.includes('const isViewSettings = button.id === MECHANICAL_HEADSUP_VIEW_SETTINGS_ID;'));
  assert.ok(source.includes('const isMenu = isOrientation || isHideShow || isViewSettings;'));
  assert.ok(source.includes("aria-haspopup={isMenu ? 'menu' : undefined}"));
  assert.ok(source.includes('aria-expanded={isMenu ? menuOpen : undefined}'));
  assert.ok(source.includes('setViewSettingsAnchor({ x: rect.left, y: rect.bottom })'));
  assert.ok(source.includes('anchor={viewSettingsAnchor}'));
  assert.ok(source.includes('document.body'));
  assert.equal(source.includes("'GRID'"), false, 'the toolbar carries no hardcoded command');
  assert.equal(source.includes('"GRID"'), false, 'the toolbar carries no hardcoded command');
  assert.equal(source.includes("'UCSICON"), false, 'the toolbar carries no hardcoded command');
  assert.equal(source.includes('"UCSICON'), false, 'the toolbar carries no hardcoded command');
  assert.equal(source.includes("'SHADOWS"), false, 'the toolbar carries no hardcoded command');
  assert.equal(source.includes('"SHADOWS'), false, 'the toolbar carries no hardcoded command');
  assert.equal(source.includes("'FOG"), false, 'the toolbar carries no hardcoded command');
  assert.equal(source.includes('"FOG'), false, 'the toolbar carries no hardcoded command');
});

test('chosen rows close the menu and run the mapped command through runCommand', async () => {
  const source = await readModule(TOOLBAR);
  const menuStart = source.indexOf('menu={headsupViewSettingsMenu(');
  assert.ok(menuStart >= 0, 'the view-settings menu is wired');
  const start = source.indexOf('onRun={item => {', menuStart);
  const end = source.indexOf('onDismiss=', start);
  assert.ok(start > menuStart && end > start, 'the view-settings onRun is distinct');
  const onRun = source.slice(start, end);
  assert.ok(onRun.includes('setViewSettingsAnchor(null)'));
  assert.ok(onRun.includes('const command = headsupViewSettingsCommandForMenuId(item.id, display);'));
  assert.ok(onRun.includes('if (command !== null) shell.runCommand(command);'));
  assert.equal(onRun.includes("'GRID'"), false);
  assert.equal(onRun.includes('"GRID"'), false);
  assert.equal(onRun.includes("'UCSICON TOGGLE'"), false);
  assert.equal(onRun.includes('"UCSICON TOGGLE"'), false);
  assert.equal(onRun.includes("'SHADOWS"), false);
  assert.equal(onRun.includes('"SHADOWS'), false);
  assert.equal(onRun.includes("'FOG"), false);
  assert.equal(onRun.includes('"FOG'), false);
  assert.ok(source.includes('onDismiss={() => setViewSettingsAnchor(null)}'));
});

test('a disabled row cannot run: the shared ContextMenu is the only dispatcher', async () => {
  const shared = await readModule(SHARED_MENU);
  assert.ok(shared.includes('onClick={() => { if (!disabled) onRun(item); }}'));
  assert.ok(shared.includes('if (item?.enabled === true) onRun(item);'));
  const model = await readModule(MODEL);
  assert.equal(/runCommand|onRun|invoke|fetch/.test(model), false, 'the model never dispatches');
});

test('re-clicking the gear button while open does not immediately reopen it', async () => {
  const source = await readModule(TOOLBAR);
  assert.ok(source.includes('const viewSettingsOpenRef = useRef(false);'));
  assert.ok(source.includes('const suppressViewSettingsClickRef = useRef(false);'));
  assert.ok(source.includes('viewSettingsOpenRef.current = viewSettingsAnchor !== null;'));
  assert.ok(source.includes('suppressViewSettingsClickRef.current = viewSettingsOpenRef.current;'));
  const branchStart = source.indexOf('if (isViewSettings) {');
  const branchEnd = source.indexOf('if (button.standardView)', branchStart);
  assert.ok(branchStart >= 0 && branchEnd > branchStart);
  const branch = source.slice(branchStart, branchEnd);
  const suppress = branch.indexOf('if (suppressViewSettingsClickRef.current && event.detail !== 0) {');
  const open = branch.indexOf('setViewSettingsAnchor({ x: rect.left, y: rect.bottom });');
  assert.ok(suppress >= 0, 'the pointer press is suppressed');
  assert.ok(open > suppress, 'the suppression guard precedes the reopen');
  assert.ok(branch.slice(suppress, open).includes('return;'), 'a suppressed click returns before reopening');
  assert.equal(branch.includes('runCommand'), false, 'the menu button opens instead of running');
});

test('Escape, outside presses, keyboard and focus stay with the shared ContextMenu', async () => {
  const source = await readModule(TOOLBAR);
  assert.ok(source.includes('<ContextMenu'));
  assert.ok(source.includes('anchor={viewSettingsAnchor}'));
  assert.ok(source.includes('onDismiss={() => setViewSettingsAnchor(null)}'));
  // The shared ContextMenu stays the only menu dismissal path. The toolbar's
  // one allowed listener is the drag-out Escape cancellation; it installs no
  // outside-press/pointer/click listener and handles no menu keys itself.
  const listeners = [...source.matchAll(/addEventListener\('([^']+)'/g)].map(match => match[1]);
  assert.deepEqual(listeners, ['keydown'], 'only the drag-out keydown cancel listener is installed');
  assert.ok(
    source.includes("window.addEventListener('keydown', onKeyDown, true);"),
    'the drag-out Escape cancel listener is on window keydown',
  );
  assert.equal(/addEventListener\('(?:pointerdown|mousedown|click|contextmenu)/.test(source), false, 'no outside-press or click dismissal listener');
  assert.equal(source.includes('document.addEventListener('), false, 'the toolbar installs no document dismissal listeners');
  assert.equal(source.includes('onKeyDown={'), false, 'the toolbar handles no menu keys through a JSX handler');
  assert.ok(
    source.includes("if (event.key === 'Escape') dragCancelledRef.current = true;"),
    'the drag-out Escape cancel listener exists',
  );
  assert.equal(
    source.split("'Escape'").length - 1,
    1,
    'Escape is only the drag-out cancel check, not menu dismissal',
  );
  const shared = await readModule(SHARED_MENU);
  assert.ok(shared.includes("key === 'Escape'"));
  assert.ok(shared.includes("document.addEventListener('pointerdown', onPointerDown, true)"));
  assert.ok(shared.includes("rootRef.current?.focus?.({ preventScroll: true })"));
  assert.ok(shared.includes("window.addEventListener('keydown', onKeyDown, true)"));
});

test('the view-settings model is DOM-free, pure and adds no command, IPC or storage', async () => {
  const model = await readModule(MODEL);
  assert.ok(
    model.includes("import { ucsIconVisible } from '../../cad/ucs-manager.ts';"),
    'the UCS row reuses the existing ucs-manager helper',
  );
  assert.ok(model.includes('ucsIconVisible(status)'), 'the helper reads the status handed in by the caller');
  assert.ok(
    model.includes("import { fogToggleCommand, shadowsToggleCommand } from '../concept/display-panels.ts';"),
    'the Shadows/Fog commands reuse the existing toggle builders',
  );
  assert.ok(model.includes('shadowsToggleCommand(!enabled)'));
  assert.ok(model.includes('fogToggleCommand(!enabled)'));
  assert.equal(model.includes('readDisplay'), false, 'the pure model never performs the host read itself');
  assert.equal(model.includes('cad_display'), false, 'the pure model carries no display IPC name');
  assert.equal(/\b(window|document)\b/.test(model), false, 'menu model is DOM-free');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(model), false, 'no hardcoded CJK');
  assert.equal(/@tauri-apps/.test(model), false, 'no Tauri import');
  assert.equal(
    /\b(localStorage|sessionStorage|indexedDB|fetch|invoke|XMLHttpRequest|WebSocket)\b/.test(model),
    false,
    'no IPC or storage',
  );
  const toolbar = await readModule(TOOLBAR);
  assert.equal(toolbar.includes('invoke('), false, 'the toolbar only passes the shared invoke into readDisplay');
  for (const banned of ['@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', "'cad_command'", '"cad_command"', 'fetch(', "'cad_display'", '"cad_display"']) {
    assert.equal(toolbar.includes(banned), false, `the toolbar must not add ${banned}`);
  }
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(toolbar), false, 'no hardcoded CJK');
});

test('the view-settings labels resolve in both catalogs without changing other prefixes', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const catalog of [zh, en]) {
    for (const key of [
      'mechanical.headsup.view_settings',
      'overlay.grid',
      'draw.kind.ucsicon',
      'concept.panel.shadows',
      'concept.panel.fog',
    ]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.equal(zh['mechanical.headsup.view_settings'], '视图设置');
  assert.equal(en['mechanical.headsup.view_settings'], 'View Settings');
  assert.equal(zh['overlay.grid'], '网格');
  assert.equal(en['overlay.grid'], 'Grid');
  assert.equal(zh['draw.kind.ucsicon'], 'UCS 图标（UCSICON）');
  assert.equal(en['draw.kind.ucsicon'], 'UCS icon (UCSICON)');
  assert.equal(zh['concept.panel.shadows'], '阴影');
  assert.equal(en['concept.panel.shadows'], 'Shadows');
  assert.equal(zh['concept.panel.fog'], '雾');
  assert.equal(en['concept.panel.fog'], 'Fog');
});

test('the heads-up view-settings files stay within the 1000-line code ceiling', async () => {
  for (const name of [MODEL, TOOLBAR, DATA]) {
    const source = await readModule(name);
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
