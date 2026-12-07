// Concept Make2D contracts: the panel command line, the tray entry and the menu
// row. The host owns geometry and refusals; these tests pin the chrome half.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  MAKE2D_DIRECTIONS,
  make2dCommand,
  make2dDirection,
} from '../src/domains/concept/make2d.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  clearFocusedTrayPanel,
  domainStoreSnapshot,
  focusTrayPanel,
  resetDomainStore,
} from '../src/domains/store.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { HOST_NAMES, readModule } from './helpers.ts';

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

test('MAKE2D exposes the six orthographic directions', () => {
  assert.deepEqual([...MAKE2D_DIRECTIONS], ['TOP', 'BOTTOM', 'FRONT', 'BACK', 'RIGHT', 'LEFT']);
  assert.equal(make2dDirection(' front '), 'FRONT');
  assert.equal(make2dDirection('ISOMETRIC'), null);
});

test('the panel writes the documented command line', () => {
  assert.equal(
    make2dCommand({ direction: 'TOP', cut: '', hidden: false }),
    'MAKE2D TOP VISIBLE',
  );
  assert.equal(
    make2dCommand({ direction: 'FRONT', cut: '2.5', hidden: true }),
    'MAKE2D FRONT CUT 2.5 HIDDEN',
  );
  assert.equal(
    make2dCommand({ direction: 'RIGHT', cut: '', hidden: true }),
    'MAKE2D RIGHT HIDDEN',
  );
  assert.equal(make2dCommand({ direction: 'SIDE', cut: '', hidden: false }), null);
  assert.equal(make2dCommand({ direction: 'TOP', cut: 'nope', hidden: false }), null);
});

test('the concept profile carries the Make2D tray panel and opens it from the menu', () => {
  assert.ok(CONCEPT_TRAY.some(panel => panel.kind === 'make2d'));
  const item = CONCEPT_MENUS.flatMap(tab => tab.panels)
    .flatMap(panel => [...panel.items])
    .find(entry => entry.id === 'MAKE2D');
  assert.equal(item?.action, SHELL_ACTIONS.make2d);
  assert.equal(item?.command, undefined, 'the menu must not fire the bare command');
});

test('the menu action shows the tray and focuses the Make2D panel', () => {
  resetDomainStore();
  focusTrayPanel('concept.make2d');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  assert.equal(domainStoreSnapshot().focusedPanel, 'concept.make2d');
  clearFocusedTrayPanel();
  assert.equal(domainStoreSnapshot().focusedPanel, null);
  resetDomainStore();
});

test('the Make2D body builds through make2dCommand and reports only admission', async () => {
  const source = await readModule('domains/concept/Make2dPanel.tsx');
  // The one command builder gets the three panel fields, nothing invented.
  assert.match(source, /make2dCommand\(\{ direction, cut, hidden \}\)/);
  // Dispatch goes through the shell's one command funnel (`submitCommand`),
  // never a second direct `cad_command` call from a panel.
  assert.match(source, /shell\.runCommand\(command\)/);
  assert.doesNotMatch(source, /invoke\(/, 'the panel must not call the host directly');
  assert.doesNotMatch(source, /cad_command/, 'the funnel owns the only cad_command site');
  assert.doesNotMatch(source, /accepted !== true/);
  // The action is gated by the shared admission and needs an open document.
  assert.match(source, /shell\.canCommand\('MAKE2D'\)/);
  assert.match(source, /documentLabel === null/);
  assert.match(source, /t\('concept\.panels\.no_document'\)/);
  assert.match(source, /disabled=\{!available\}/);
  // Live progress comes from the shared view; the panel never claims completion.
  assert.match(source, /make2dProgressView\(shell\.status\?\.make2dProgress, t\)/);
  assert.match(source, /t\('concept\.make2d\.started'\)/);
  assert.doesNotMatch(source, /concept\.make2d\.(complete|completed|done|finished|success|succeeded)/);
  // Every documented direction is offered by mapping the shared table.
  assert.match(source, /MAKE2D_DIRECTIONS\.map\(/);
  assert.match(source, /<option key=\{entry\} value=\{entry\}>/);
  assert.match(source, /setDirection\(event\.currentTarget\.value\)/);
});

test('the Make2D menu action opens the tray panel through the shared action table', () => {
  resetDomainStore();
  PANEL_ACTIONS.make2d();
  assert.equal(domainStoreSnapshot().trayHidden, false);
  assert.equal(domainStoreSnapshot().focusedPanel, 'concept.make2d');
  resetDomainStore();
});

test('the Make2D panel dispatches only admitted lines verbatim', () => {
  for (const line of [
    make2dCommand({ direction: 'TOP', cut: '', hidden: false }),
    make2dCommand({ direction: 'BOTTOM', cut: '', hidden: true }),
    make2dCommand({ direction: 'FRONT', cut: '2.5', hidden: false }),
    make2dCommand({ direction: 'BACK', cut: '-3', hidden: true }),
    make2dCommand({ direction: 'RIGHT', cut: '0', hidden: false }),
    make2dCommand({ direction: 'LEFT', cut: '', hidden: true }),
  ]) {
    assert.ok(line);
    const admission = admitCommandText(line, { status: LOADED });
    assert.equal(admission.kind, 'admitted', line);
    assert.equal(admission.command, line, line);
  }
  for (const malformed of ['MAKE2D SIDE VISIBLE', 'MAKE2D TOP CUT nope VISIBLE', 'MAKE2D TOP CUT']) {
    const admission = admitCommandText(malformed, { status: LOADED });
    assert.equal(admission.kind, 'unsupported', malformed);
    assert.equal(admission.reasonKey, 'command.unsupported', malformed);
  }
});
