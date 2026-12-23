// The concept domain's *chrome* command surface: every menubar row, every tool
// column cell and every default single-key shortcut, checked against the one
// admission funnel the click actually goes through.
//
// The bug class is commit 0473a4a6: a row was transcribed into the layout data,
// the host parser already understood the token, but the chrome's argument/gating
// table had no entry for it — so `admitCommandText` answered
// `command.unsupported` and the visible button silently never reached the host.
// The per-panel tests cover the tray builders; this suite covers the rows the
// menubar, the tool column and the keyboard install, because those are the three
// surfaces a concept user meets first and they all share the same admission.
import test from 'node:test';
import assert from 'node:assert/strict';

import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES } from './helpers.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { CONCEPT_TOOLBAR } from '../src/domains/concept/toolbar.ts';
import { VIEW_ZOOM_WINDOW_ITEM } from '../src/ribbon/panel-items.ts';
import {
  SECTION_PLANE_ITEM,
  SECTION_PLANE_VARIANTS,
} from '../src/domains/concept/section-menu.ts';
import { CONCEPT_SHORTCUTS, conceptShortcut } from '../src/domains/concept/shortcuts.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { STANDARD_VIEW_KEYS } from '../src/cad/view3d.ts';

// The loaded-host fixture used by the tray admission suite: a document is open,
// the host can frame/save/plot, and the selection is non-empty. Commands that are
// refused here are refused by the *command table*, not by document state, which
// is exactly the 0473a4a6 failure the assertions below must catch.
setCommandCatalog(HOST_NAMES);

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

// Every row the two layouts expose, menu tabs first then the tool column, so a
// reader sees the same order the surfaces render.
function withVariants(items) {
  const rows = [];
  const visit = item => {
    rows.push(item);
    for (const variant of item.variants ?? []) visit(variant);
  };
  for (const item of items) visit(item);
  return rows;
}

function menuItems() {
  return withVariants(CONCEPT_MENUS.flatMap(tab => tab.panels.flatMap(panel => panel.items)));
}

function toolbarItems() {
  return withVariants(CONCEPT_TOOLBAR.flatMap(group => group.items));
}

function allItems() {
  return [...menuItems(), ...toolbarItems()];
}

function commandSet(items) {
  const commands = new Set();
  for (const item of items) {
    if (typeof item.command === 'string') commands.add(item.command);
  }
  return commands;
}

// ORBIT is not a command in this build: the host reframes it as the 3D primary
// drag gesture, so the row stays visible (SketchUp has it in Camera and the tool
// column) but admission words the gesture instead of pretending a click can send
// a payload-free `ORBIT` line. Every other row must be admitted verbatim.
const ORBIT_REFUSAL = Object.freeze({
  kind: 'unsupported',
  command: 'ORBIT',
  reasonKey: 'view.orbit.gesture',
});

test('every concept menu command passes chrome admission', () => {
  const commands = commandSet(menuItems());
  // A guard against a silently empty flatten: the transcribed menubar is far
  // larger than this floor, but an accidental refactor to `[]` must not turn the
  // whole loop into a vacuous pass.
  assert.ok(commands.size >= 30, `only ${commands.size} unique menu commands were checked`);

  for (const command of commands) {
    if (command === 'ORBIT') {
      // The row is visible on purpose; the host owns orbit as a gesture. This is
      // a modelled refusal, not a row to delete or force-admit.
      assert.deepEqual(admitCommandText('ORBIT', { status: LOADED }), ORBIT_REFUSAL);
      continue;
    }
    assert.deepEqual(
      admitCommandText(command, { status: LOADED }),
      { kind: 'admitted', command, reasonKey: null },
      `${command} is visible in the menubar but chrome admission refuses it`,
    );
  }
});

test('every concept toolbar command passes chrome admission', () => {
  const commands = commandSet(toolbarItems());
  assert.ok(commands.size >= 30, `only ${commands.size} unique toolbar commands were checked`);

  for (const command of commands) {
    if (command === 'ORBIT') {
      assert.deepEqual(admitCommandText('ORBIT', { status: LOADED }), ORBIT_REFUSAL);
      continue;
    }
    assert.deepEqual(
      admitCommandText(command, { status: LOADED }),
      { kind: 'admitted', command, reasonKey: null },
      `${command} is visible in the tool column but chrome admission refuses it`,
    );
  }

  // The column is a shortcut surface, never a second vocabulary: a toolbar
  // command normally needs a menubar row too, so the two transcriptions cannot
  // drift apart. The two documented exceptions below are explicit UI roles,
  // not silent omissions (TOOLBAR opens the dialog; UCS stays a construction
  // tool while its former View row toggles the UCS icon with `UCSICON`).
  const menuCommands = commandSet(menuItems());
  for (const command of commands) {
    if (command === 'TOOLBAR') {
      // The Standard group keeps the global quick-access-toolbar toggle, and
      // the admission check above still proves it is dispatchable. Its View
      // menu entry is deliberately a shell action now: View > Interface >
      // Toolbars opens the Toolbars dialog instead of firing the toggle.
      assert.equal(
        menuCommands.has('TOOLBAR'),
        false,
        'View > Interface > Toolbars opens the dialog; it is not the toggle command',
      );
      continue;
    }
    if (command === 'UCS') {
      // The Construction column's UCS work-plane tool is still admitted (the
      // loop above proves it). Its former View row now toggles the UCS icon
      // with the real bare `UCSICON` command, so the report/selector has no
      // second menubar copy and is reached from the column or the command line.
      assert.equal(
        menuCommands.has('UCS'),
        false,
        'View > Interface > UCS icon must not fire the UCS work-plane report',
      );
      assert.equal(
        menuCommands.has('UCSICON'),
        true,
        'View > Interface > UCS icon must expose the real UCSICON toggle',
      );
      continue;
    }
    assert.ok(menuCommands.has(command), `toolbar command ${command} has no menubar row`);
  }
});

test('View > Interface > Toolbars is the shell action that opens the dialog', () => {
  const view = CONCEPT_MENUS.find(tab => tab.id === 'view');
  const panel = view?.panels.find(entry => entry.id === 'concept.view.interface');
  const row = panel?.items.find(entry => entry.id === 'TOOLBAR');
  assert.equal(row?.action, SHELL_ACTIONS.conceptToolbars);
  assert.equal(row?.command, undefined, 'the menubar entry must not fire the toggle command');
  assert.equal(row?.pendingKey, undefined);
});

test('the View Navigate submenu and the Large Tool Set share the real Zoom Window item', () => {
  const cameraMenu = CONCEPT_MENUS.find(tab => tab.id === 'camera');
  const navigate = cameraMenu?.panels.find(panel => panel.id === 'concept.camera.navigate');
  assert.ok(navigate, 'the View/Camera Navigate submenu exists');
  assert.deepEqual(navigate.items.map(entry => entry.id), [
    'ORBIT', 'PAN', 'ZOOMIN', 'ZOOMOUT', 'ZOOM WINDOW', 'FIT', 'VIEWBACK',
  ]);

  const camera = CONCEPT_TOOLBAR.find(group => group.id === 'concept.camera');
  assert.ok(camera, 'the Large Tool Set camera group exists');
  assert.deepEqual(camera.items.map(entry => entry.id), [
    'ORBIT', 'PAN', 'ZOOMIN', 'ZOOMOUT', 'ZOOM WINDOW', 'FIT', 'VIEWBACK',
    'CAMERA', 'WALK', 'LOOKAROUND', 'SECTIONPLANES',
  ]);
  assert.equal(camera.items.at(-1)?.id, 'SECTIONPLANES', 'Section Plane stays the last camera row');

  const menuRow = navigate.items.find(entry => entry.id === 'ZOOM WINDOW');
  const toolRow = camera.items.find(entry => entry.id === 'ZOOM WINDOW');
  assert.equal(menuRow, VIEW_ZOOM_WINDOW_ITEM, 'the menu reuses the shared item');
  assert.equal(toolRow, menuRow, 'the tool column reuses the menu item itself');
  assert.equal(menuRow?.command, 'ZOOM WINDOW');
  assert.equal(menuRow?.labelKey, 'toolbar.zoom_window');
  assert.equal(menuRow?.icon, 'zoomWindow');
  assert.equal(menuRow?.hintKey, 'toolbar.zoom_window.hint');
  assert.equal(menuRow?.variants, undefined, 'a single command, not a dropdown');
  assert.equal(menuRow?.action, undefined);
  assert.equal(menuRow?.pendingKey, undefined);
  assert.equal(menuRow?.standardView, undefined);
  assert.equal(menuRow?.viewPreset, undefined);
  assert.deepEqual(
    admitCommandText(menuRow?.command ?? '', { status: LOADED }),
    { kind: 'admitted', command: 'ZOOM WINDOW', reasonKey: null },
    'both surfaces ride the shared ZOOM selector admission',
  );
});

test('the Section Plane toolbar row reuses the View submenu commands and Set dialog action', () => {
  const camera = CONCEPT_TOOLBAR.find(group => group.id === 'concept.camera');
  const item = camera?.items.find(entry => entry.id === 'SECTIONPLANES');
  assert.ok(item, 'the Large Tool Set exposes Section Plane');
  assert.equal(item, SECTION_PLANE_ITEM);
  assert.equal(item.command, 'SECTIONPLANE');
  assert.equal(item.labelKey, 'concept.tool.section_plane');
  assert.equal(item.action, undefined);
  assert.equal(item.pendingKey, undefined);
  assert.equal(item.standardView, undefined);
  assert.equal(item.variants, SECTION_PLANE_VARIANTS);

  const view = CONCEPT_MENUS.find(tab => tab.id === 'view');
  const display = view?.panels.find(panel => panel.id === 'concept.view.display');
  const menuRow = display?.items.find(entry => entry.id === 'SECTIONPLANES');
  assert.equal(menuRow, item, 'the menu and tool column share one definition');

  assert.deepEqual(
    item.variants.map(variant => variant.command ?? variant.action ?? null),
    [
      'SECTIONPLANE ON',
      'SECTIONPLANE OFF',
      'SECTIONPLANE TOGGLE',
      'SECTIONPLANE LIST',
      'SECTIONPLANE CLEAR',
      SHELL_ACTIONS.conceptSectionPlane,
    ],
  );
  assert.deepEqual(
    admitCommandText('SECTIONPLANE', { status: LOADED }),
    { kind: 'admitted', command: 'SECTIONPLANE', reasonKey: null },
    'the parent button still dispatches the bare toggle',
  );
  const menuCommands = commandSet(menuItems());
  for (const variant of item.variants) {
    assert.equal(variant.pendingKey, undefined, `${variant.id} must not be pending`);
    if (typeof variant.command === 'string') {
      assert.deepEqual(
        admitCommandText(variant.command, { status: LOADED }),
        { kind: 'admitted', command: variant.command, reasonKey: null },
        variant.command,
      );
      assert.ok(menuCommands.has(variant.command), `${variant.command} has a View menu row`);
    }
  }
  const set = item.variants.find(variant => variant.id === 'SECTIONPLANE SET');
  assert.equal(set?.action, SHELL_ACTIONS.conceptSectionPlane);
  assert.equal(set?.command, undefined, 'Set opens the dialog instead of carrying made-up coordinates');
  assert.equal(typeof PANEL_ACTIONS.conceptSectionPlane, 'function');
});

test('every standard-view row names a shared view key', () => {
  // Standard views travel on the typed `cad_standard_view` IPC, so the token is
  // the host's machine key — never a command name. A typo here would be a dead
  // button on the one view family that cannot use `cad_command`.
  for (const item of allItems()) {
    if (typeof item.standardView === 'string') {
      assert.ok(
        STANDARD_VIEW_KEYS.includes(item.standardView),
        `${item.id}: ${item.standardView} is not one of the shared standard-view keys`,
      );
    }
  }
});

test('every concept action row is a real shell action', () => {
  // Action rows never touch the CAD protocol; they must resolve in the one shell
  // vocabulary `runItem`/`runAction` dispatch from. An invented action string is
  // a row that renders live but does nothing when clicked.
  const actions = new Set(Object.values(SHELL_ACTIONS));
  for (const item of allItems()) {
    if (typeof item.action === 'string') {
      assert.ok(
        actions.has(item.action) || Object.prototype.hasOwnProperty.call(PANEL_ACTIONS, item.action),
        `${item.id}: unknown shell action ${item.action}`,
      );
    }
  }

  // The concept menu's chrome-local panel/launcher actions, in the table that
  // actually opens them. They have no router command, so this is the only place
  // they can be proven wired.
  for (const key of ['make2d', 'outliner', 'matchPhoto', 'domainTray', 'domainSwitcher', 'conceptToolbars', 'conceptManageTrays']) {
    assert.equal(typeof PANEL_ACTIONS[key], 'function', `PANEL_ACTIONS.${key} is not wired`);
  }
});

test('pending concept rows never pretend to dispatch', () => {
  // A pending row is the honest "this build cannot run it" state. Carrying a
  // dispatch token as well would make it ambiguous which one wins; the model and
  // the renderer both treat the row as disabled, so the data must say so.
  for (const item of allItems()) {
    if (typeof item.pendingKey !== 'string') continue;
    assert.equal(item.command, undefined, `${item.id}: pending row carries a command`);
    assert.equal(item.standardView, undefined, `${item.id}: pending row carries a standard view`);
    assert.equal(item.action, undefined, `${item.id}: pending row carries an action`);
  }
});

test('every concept shortcut resolves to an admitted command', () => {
  // The keyboard table is a third entry point into the same funnel: the resolved
  // name still goes through `shell.canCommand` + `shell.submitCommand`. A table
  // entry whose command admission refuses is a key that looks documented but can
  // never fire.
  for (const [key, command] of Object.entries(CONCEPT_SHORTCUTS)) {
    assert.deepEqual(conceptShortcut({ key }), { kind: 'command', command }, `key ${key}`);
    if (command === 'ORBIT') {
      // Same gesture-only refusal as the Camera menu and the tool column.
      assert.deepEqual(admitCommandText(command, { status: LOADED }), ORBIT_REFUSAL);
      continue;
    }
    assert.deepEqual(
      admitCommandText(command, { status: LOADED }),
      { kind: 'admitted', command, reasonKey: null },
      `shortcut ${key} resolves to ${command}, which chrome admission refuses`,
    );
  }

  // Shift+Z is the one chord in the table; it names FIT, which must itself be
  // admitted on a loaded host (the fixture opens a document and sets `canFit`).
  assert.deepEqual(conceptShortcut({ key: 'Z', shiftKey: true }), { kind: 'command', command: 'FIT' });
  assert.deepEqual(admitCommandText('FIT', { status: LOADED }), { kind: 'admitted', command: 'FIT', reasonKey: null });
});
