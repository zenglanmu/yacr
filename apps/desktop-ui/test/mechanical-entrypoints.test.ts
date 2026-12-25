// The mechanical domain's usable-entrypoint budget.
//
// A mechanical row is usable only when it carries a real dispatch token
// (command / shell action / standard view) and no `pendingKey`. This test pins
// the user-facing target of at least 100 distinct real command entrypoints and
// checks that every command the band/menu/heads-up surface exposes is admitted
// in the mechanical application domain (or belongs to the shared base).
//
// It intentionally counts **distinct commands**, not rows: the same command can
// appear in the ribbon, the menu and the contextual toolbar without becoming
// three capabilities. Pending placeholders are excluded by construction.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  MECHANICAL_RIBBON_TABS,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND,
} from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { MECHANICAL_HEADSUP_ITEMS } from '../src/domains/mechanical/headsup.ts';
import { headsupHideShowMenu } from '../src/domains/mechanical/headsup-hide-show.ts';
import { headsupViewSettingsMenu } from '../src/domains/mechanical/headsup-view-settings.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { STANDARD_VIEW_KEYS } from '../src/cad/view3d.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import type { RibbonItem } from '../src/ribbon/ribbon-model.ts';

/** The user-facing target: at least this many distinct real commands. */
const MINIMUM_REAL_COMMANDS = 100;

/**
 * Commands the assembly/drawing/weldment/heads-up surfaces dispatch that have
 * no display catalog row (mirrored in `mechanical-domain.test.ts`). They are
 * real host commands, not display-only rows; the catalog is a presentation
 * table.
 */
const PRE_CATALOG_COMMANDS = [
  'CUTCLIP', 'COPYCLIP', 'PASTECLIP',
  'MAKEDRAWING', 'NEWSHEET', 'DRAWVIEW', 'DRAWBOM', 'BOMROLLUP',
  'DRAWMODELITEMS', 'DRAWSMARTDIM', 'WELDSYMBOL', 'DATUMPLANE', 'DATUMAXIS',
  'SECTIONPROPS', 'INTERFERENCECHECK', 'DRAFTCHECK', 'THICKEN', 'LOFT',
  'SHOWOBJECTS',
] as const;

/** Every command name the mechanical surfaces may legally dispatch. */
function knownCommandNames(): ReadonlySet<string> {
  const known = new Set<string>(COMMAND_CATALOG.map(command => command.id));
  for (const name of PRE_CATALOG_COMMANDS) known.add(name);
  for (const name of LOCAL_CHROME_COMMANDS) known.add(name);
  return known;
}

function usableItems(): readonly RibbonItem[] {
  return [
    ...MECHANICAL_RIBBON_TABS.flatMap(tab => tab.panels.flatMap(panel => [...panel.items])),
    ...(['part', 'assembly', 'drawing'] as const).flatMap(kind =>
      MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[kind]
        .flatMap(tab => tab.panels.flatMap(panel => [...panel.items]))),
    ...MECHANICAL_MENU.flatMap(tab => tab.panels.flatMap(panel => [...panel.items])),
    ...MECHANICAL_HEADSUP_ITEMS,
  ].filter(item => item.pendingKey === undefined);
}

test('mechanical exposes at least 100 distinct real command entrypoints', () => {
  const known = knownCommandNames();
  const commands = new Set<string>();
  const unknown: string[] = [];
  for (const item of usableItems()) {
    if (typeof item.command !== 'string' || item.command === '') continue;
    commands.add(item.command);
    const base = item.command.split(/\s+/)[0];
    if (!known.has(item.command) && !known.has(base)) unknown.push(item.command);
  }
  assert.deepEqual(unknown, [], 'every surfaced command must be a real known command');
  assert.ok(
    commands.size >= MINIMUM_REAL_COMMANDS,
    `only ${commands.size} distinct real commands; the target is ${MINIMUM_REAL_COMMANDS}`,
  );
});

test('every surfaced command is admitted in the mechanical domain', () => {
  for (const item of usableItems()) {
    if (typeof item.command !== 'string' || item.command === '') continue;
    const owners = commandOwnerDomains(item.command);
    assert.ok(
      owners.length === 0 || owners.includes('mechanical'),
      `${item.id}: ${item.command} is owned by ${owners.join(', ')} and refused in mechanical`,
    );
  }
});

test('the seven Primitive rows are surfaced and admitted through the shared base', () => {
  const primitives = ['BOX', 'CONE', 'CYLINDER', 'SPHERE', 'TORUS', 'WEDGE', 'PYRAMID'] as const;
  const commands = new Set(
    usableItems()
      .map(item => (typeof item.command === 'string' ? item.command : null))
      .filter((command): command is string => command !== null),
  );
  for (const command of primitives) {
    assert.ok(commands.has(command), `${command} is a usable ribbon entrypoint`);
    assert.deepEqual(
      [...commandOwnerDomains(command)],
      [],
      `${command} is shared base, so the mechanical domain admits it`,
    );
  }
});

test('every surfaced action and standard view is a known token', () => {
  const actions = new Set<string>(Object.values(SHELL_ACTIONS));
  for (const item of usableItems()) {
    if (typeof item.action === 'string') {
      assert.ok(actions.has(item.action), `${item.id}: unknown shell action ${item.action}`);
    }
    if (typeof item.standardView === 'string') {
      assert.ok(
        STANDARD_VIEW_KEYS.includes(item.standardView),
        `${item.id}: unknown standard view ${item.standardView}`,
      );
    }
  }
});

test('the heads-up appearance entry dispatches MATERIALS in the mechanical domain', () => {
  const appearance = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.appearance');
  assert.ok(appearance, 'the heads-up appearance row exists');
  assert.equal(appearance.command, 'MATERIALS');
  assert.equal(appearance.standardView, undefined);
  const owners = commandOwnerDomains(appearance.command);
  assert.ok(owners.length === 0 || owners.includes('mechanical'), 'MATERIALS is admitted in mechanical');
});

test('the heads-up scene entry is a chrome-local shell action that opens the DisplayManager', () => {
  const scene = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.scene');
  assert.ok(scene, 'the heads-up scene row exists');
  assert.equal(scene.labelKey, 'concept.panel.scenes');
  assert.equal(scene.icon, 'image');
  assert.equal(scene.group, 'scene');
  assert.equal(scene.action, SHELL_ACTIONS.sceneManager);
  assert.equal(SHELL_ACTIONS.sceneManager, 'sceneManager');
  assert.equal(scene.command, undefined, 'the scene row sends no CAD command');
  assert.equal(scene.standardView, undefined);
  assert.equal(scene.menu, undefined, 'the scene row opens no dropdown menu');
  assert.ok(Object.values(SHELL_ACTIONS).includes(scene.action), 'the action is in the shared shell-action table');
});

test('the heads-up hide/show menu dispatches the four visibility commands in the mechanical domain', () => {
  const rows = headsupHideShowMenu(() => true).sections.flatMap(section => section.items);
  for (const [id, command, labelKey] of [
    ['headsup.hideobjects', 'HIDEOBJECTS', 'draw.kind.hideobjects'],
    ['headsup.showobjects', 'SHOWOBJECTS', 'draw.kind.showobjects'],
    ['headsup.isolateobjects', 'ISOLATEOBJECTS', 'draw.kind.isolateobjects'],
    ['headsup.unisolateobjects', 'UNISOLATEOBJECTS', 'draw.kind.unisolateobjects'],
  ] as const) {
    const row = rows.find(entry => entry.id === id);
    assert.ok(row, `${id} exists`);
    assert.equal(row.command, command);
    assert.equal(row.key, labelKey);
    assert.equal(row.enabled, true);
    assert.equal(row.pendingKey, undefined, `${id} is a real row, not pending`);
    const owners = commandOwnerDomains(command);
    assert.ok(owners.length === 0 || owners.includes('mechanical'), `${command} is admitted in mechanical`);
    assert.ok(knownCommandNames().has(command), `${command} is a real known command`);
  }
  const item = MECHANICAL_HEADSUP_ITEMS.find(entry => entry.id === 'mechanical.headsup.hide_show');
  assert.ok(item, 'the single hide/show menu entry exists');
  assert.equal(item.labelKey, 'toolbar.hide_show');
  assert.equal(item.icon, 'eye');
  assert.equal(item.group, 'hideShow');
  assert.equal(item.menu, 'hideShow');
  assert.equal(item.command, undefined);
  assert.equal(item.standardView, undefined);
  assert.equal(item.pendingKey, undefined);
  assert.equal(MECHANICAL_HEADSUP_ITEMS.find(entry => entry.id === 'mechanical.headsup.hide'), undefined);
  assert.equal(MECHANICAL_HEADSUP_ITEMS.find(entry => entry.id === 'mechanical.headsup.show'), undefined);
});

test('the heads-up view-settings menu dispatches GRID, UCSICON TOGGLE, SHADOWS and FOG in the mechanical domain', () => {
  const rows = headsupViewSettingsMenu(() => true, null, {
    shadows: { enabled: true, cast: false, azimuth: 135, elevation: 45 },
    fog: { enabled: false, start: 100, end: 1000, color: [200, 210, 220] },
  }).sections.flatMap(section => section.items);
  for (const [id, command, labelKey] of [
    ['headsup.grid', 'GRID', 'overlay.grid'],
    ['headsup.ucsicon', 'UCSICON TOGGLE', 'draw.kind.ucsicon'],
    ['headsup.shadows', 'SHADOWS OFF', 'concept.panel.shadows'],
    ['headsup.fog', 'FOG ON', 'concept.panel.fog'],
  ] as const) {
    const row = rows.find(entry => entry.id === id);
    assert.ok(row, `${id} exists`);
    assert.equal(row.command, command);
    assert.equal(row.key, labelKey);
    assert.equal(row.enabled, true);
    assert.equal(row.pendingKey, undefined, `${id} is a real row, not pending`);
    const owners = commandOwnerDomains(command);
    assert.ok(owners.length === 0 || owners.includes('mechanical'), `${command} is admitted in mechanical`);
    const base = command.split(/\s+/)[0];
    const known = knownCommandNames();
    assert.ok(known.has(command) || known.has(base), `${command} is a real known command`);
  }
  const item = MECHANICAL_HEADSUP_ITEMS.find(entry => entry.id === 'mechanical.headsup.view_settings');
  assert.ok(item, 'the single view-settings menu entry exists');
  assert.equal(item.labelKey, 'mechanical.headsup.view_settings');
  assert.equal(item.icon, 'settings');
  assert.equal(item.group, 'viewSettings');
  assert.equal(item.menu, 'viewSettings');
  assert.equal(item.command, undefined);
  assert.equal(item.standardView, undefined);
  assert.equal(item.pendingKey, undefined);
});

test('the View menu heads-up toolbar row is a known chrome-local shell action', () => {
  const view = MECHANICAL_MENU.find(tab => tab.id === 'mechanical.menu.view');
  assert.ok(view, 'the mechanical View menu exists');
  const workspace = view.panels.find(panel => panel.id === 'mechanical.menu.view_workspace');
  const item = workspace?.items.find(entry => entry.id === 'mechanical.menu.headsup_toolbar');
  assert.ok(item, 'the heads-up toolbar visibility row exists in the View workspace panel');
  assert.equal(item.labelKey, 'mechanical.headsup.label', 'the label key is the existing toolbar label');
  assert.equal(item.icon, 'view');
  assert.equal(item.action, SHELL_ACTIONS.headsupToolbar);
  assert.equal(SHELL_ACTIONS.headsupToolbar, 'headsupToolbar');
  assert.equal(item.command, undefined, 'the row adds no CAD command');
  assert.equal(item.pendingKey, undefined, 'the row is a real entrypoint, not pending');
  assert.ok(
    Object.values(SHELL_ACTIONS).includes(item.action),
    'the action is in the shared shell-action table',
  );
});
