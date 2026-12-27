// Mechanical View Orientation dialog (round 44).
//
// The View menu appends one real chrome-local action row after the seven
// standard views. The row opens a session-store dialog that lists the same
// seven `STANDARD_VIEWS` tiles in the same order, disables each through the
// real `standardViewAvailable(shell, view)` rule, and dispatches a click
// through `shell.runStandardView(view)`. The store, menu, shell action and
// module sources are pinned here; the component is source-checked because this
// suite runs plain Node with no DOM.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readAppSource, readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { SHELL_ACTIONS, PALETTE_ACTIONS } from '../src/ribbon/actions.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  STANDARD_VIEWS,
  STANDARD_VIEW_KEYS,
  standardViewAvailable,
  standardViewName,
} from '../src/cad/view3d.ts';
import {
  closeViewOrientation,
  openViewOrientation,
  resetViewOrientation,
  subscribeViewOrientation,
  toggleViewOrientation,
  viewOrientationSnapshot,
} from '../src/domains/mechanical/view-orientation-store.ts';

const STORE = 'domains/mechanical/view-orientation-store.ts';
const DIALOG = 'domains/mechanical/ViewOrientationDialog.tsx';
const CSS = 'domains/mechanical/mechanical-view-orientation.css';
const MENU = 'domains/mechanical/menu.ts';
const ACTIONS = 'ribbon/actions.ts';
const SHELL_VALUE = 'shell/shell-value.ts';
const WORKSPACE = 'components/Workspace.tsx';

beforeEach(() => resetViewOrientation());
afterEach(() => resetViewOrientation());

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(text) {
  return text
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

function viewPanel() {
  const view = MECHANICAL_MENU.find(tab => tab.id === 'mechanical.menu.view');
  assert.ok(view, 'the mechanical View menu exists');
  return view.panels.find(panel => panel.id === 'mechanical.menu.view_standard');
}

test('the View Orientation store defaults closed and publishes immutable open/close/toggle/reset', () => {
  assert.deepEqual(viewOrientationSnapshot(), { open: false });
  const initial = viewOrientationSnapshot();
  assert.ok(Object.isFrozen(initial), 'the published snapshot is frozen');

  const calls = [];
  const off = subscribeViewOrientation(() => { calls.push(viewOrientationSnapshot()); });
  try {
    openViewOrientation();
    assert.deepEqual(viewOrientationSnapshot(), { open: true });
    assert.equal(calls.length, 1);
    assert.notEqual(viewOrientationSnapshot(), initial, 'a real change publishes a fresh object');
    assert.ok(Object.isFrozen(viewOrientationSnapshot()), 'the new snapshot is frozen');
    openViewOrientation();
    assert.equal(calls.length, 1, 'opening an open dialog is a no-op');
    toggleViewOrientation();
    assert.deepEqual(viewOrientationSnapshot(), { open: false });
    assert.equal(calls.length, 2);
    toggleViewOrientation();
    assert.equal(viewOrientationSnapshot().open, true);
    assert.equal(calls.length, 3);
    closeViewOrientation();
    assert.deepEqual(viewOrientationSnapshot(), { open: false });
    assert.equal(calls.length, 4);
    closeViewOrientation();
    assert.equal(calls.length, 4, 'closing a closed dialog is a no-op');
    off();
    openViewOrientation();
    assert.equal(calls.length, 4, 'unsubscribed listeners stop receiving notifications');
  } finally {
    off();
    resetViewOrientation();
  }
  assert.deepEqual(viewOrientationSnapshot(), { open: false });

  openViewOrientation();
  let resetCalls = 0;
  const listenReset = subscribeViewOrientation(() => { resetCalls += 1; });
  resetViewOrientation();
  assert.deepEqual(viewOrientationSnapshot(), { open: false });
  assert.equal(resetCalls, 1, 'reset publishes the default state');
  resetViewOrientation();
  assert.equal(resetCalls, 1, 'reset on the default is a no-op');
  listenReset();
});

test('the store source names no storage, DOM, IPC, command or React', async () => {
  const source = stripComments(await readModule(STORE));
  for (const forbidden of [
    'localStorage', 'sessionStorage', 'indexedDB', 'window.', 'document.',
    'invoke(', 'cad_command', 'queueCadCommand', 'fetch(', '@tauri-apps',
    "from 'react'", "from 'react-dom'", 'useState', 'useReducer',
  ]) {
    assert.equal(source.includes(forbidden), false, `the store must not reference ${forbidden}`);
  }
  for (const exported of [
    'export function viewOrientationSnapshot',
    'export function subscribeViewOrientation',
    'export function openViewOrientation',
    'export function closeViewOrientation',
    'export function toggleViewOrientation',
    'export function resetViewOrientation',
  ]) {
    assert.ok(source.includes(exported), `the store exports ${exported}`);
  }
  assert.ok(source.includes('Object.freeze({ open: false })'), 'the default is a frozen closed snapshot');
});

test('SHELL_ACTIONS gains the chrome-local viewOrientation token and no CAD command', async () => {
  assert.equal(SHELL_ACTIONS.viewOrientation, 'viewOrientation');
  const actions = await readModule(ACTIONS);
  assert.ok(actions.includes("viewOrientation: 'viewOrientation'"));
  assert.equal(PALETTE_ACTIONS.includes(SHELL_ACTIONS.viewOrientation), false, 'not a palette toggle');
  assert.equal(
    Object.values(SHELL_ACTIONS).filter(value => value === 'viewOrientation').length,
    1,
    'the token has one declaration',
  );
  assert.equal(
    COMMAND_CATALOG.some(command => /^VIEWORIENTATION$/i.test(command.id) || command.id === 'viewOrientation'),
    false,
    'the action is chrome-local, not a router command',
  );
});

test('the View standard panel keeps its seven real views and appends the orientation dialog row', async () => {
  const view = MECHANICAL_MENU.find(tab => tab.id === 'mechanical.menu.view');
  assert.ok(view, 'the mechanical View menu exists');
  assert.deepEqual(
    view.panels.map(panel => panel.id),
    [
      'mechanical.menu.view_display',
      'mechanical.menu.view_workspace',
      'mechanical.menu.view_standard',
      'mechanical.menu.view_zoom',
    ],
    'the Workspace panel follows Display and leads the remaining View sections',
  );
  const panel = viewPanel();
  assert.ok(panel, 'the View standard panel exists');
  assert.equal(panel.items.length, STANDARD_VIEWS.length + 1, 'seven real views plus one dialog entry');

  const views = panel.items.slice(0, STANDARD_VIEWS.length);
  assert.deepEqual(views.map(item => item.id), STANDARD_VIEWS.map(entry => entry.id));
  assert.deepEqual(views.map(item => item.standardView), STANDARD_VIEW_KEYS);
  assert.deepEqual(views.map(item => item.labelKey), STANDARD_VIEWS.map(entry => entry.labelKey));
  assert.deepEqual(views.map(item => item.icon), STANDARD_VIEWS.map(entry => entry.icon));
  for (const item of views) {
    assert.equal(item.command, undefined, `${item.id} keeps the typed standard-view channel`);
    assert.equal(item.action, undefined, `${item.id} adds no shell action`);
    assert.equal(item.pendingKey, undefined);
  }

  const entry = panel.items[STANDARD_VIEWS.length];
  assert.equal(entry.id, 'mechanical.menu.view_orientation');
  assert.equal(entry.labelKey, 'mechanical.item.view_orientation');
  assert.equal(entry.icon, 'view');
  assert.equal(entry.action, SHELL_ACTIONS.viewOrientation);
  assert.equal(entry.command, undefined, 'the row adds no CAD command');
  assert.equal(entry.standardView, undefined, 'the row is not a standard-view payload');
  assert.equal(entry.viewPreset, undefined);
  assert.equal(entry.pendingKey, undefined, 'the row is real, not pending');

  const menuSource = await readModule(MENU);
  assert.match(
    menuSource,
    /id: 'mechanical\.menu\.view_orientation',\s+labelKey: 'mechanical\.item\.view_orientation',\s+icon: 'view',\s+action: SHELL_ACTIONS\.viewOrientation,/,
    'the appended menu row is declared with the new label key and shared action',
  );
});

test('runAction routes viewOrientation to the dialog store and adds no CAD command or IPC', async () => {
  const shell = await readModule(SHELL_VALUE);
  assert.match(
    shell,
    /import\s*\{\s*toggleViewOrientation\s*\}\s*from '\.\.\/domains\/mechanical\/view-orientation-store\.ts';/,
  );
  const run = between(shell, 'runAction: action => {', '// Suspend the CAD pointer lane');
  assert.ok(
    run.includes("else if (action === 'viewOrientation') toggleViewOrientation();"),
    'the shell action toggles the session store the dialog reads',
  );
  assert.ok(
    run.indexOf("action === 'simplifiedInterface'") < run.indexOf("action === 'viewOrientation'"),
    'the orientation row follows the other mechanical View toggles',
  );
  for (const forbidden of [
    'invoke(', 'cad_command', 'queueCadCommand', 'submitCommand',
    'localStorage', 'sessionStorage', 'indexedDB',
  ]) {
    assert.equal(run.includes(forbidden), false, `runAction must not reference ${forbidden}`);
  }
  const store = await readModule(STORE);
  assert.ok(store.includes('export function toggleViewOrientation'), 'the imported toggle is the store export');
});

test('the dialog lists the real views with real availability and dispatches through runStandardView', async () => {
  const dialog = await readModule(DIALOG);
  for (const marker of [
    "import { STANDARD_VIEWS, standardViewAvailable } from '../../cad/view3d.ts';",
    "import type { IconName } from '../../icons.tsx';",
    'STANDARD_VIEWS.map(entry => {',
    'const available = standardViewAvailable(shell, entry.standardView);',
    'disabled={!available}',
    'shell.runStandardView(entry.standardView)',
    "t('mechanical.item.view_orientation')",
    't(entry.labelKey)',
    '<Icon name={entry.icon as IconName}',
    "t('layers.close')",
    'role="dialog"',
    'aria-modal="true"',
    'aria-labelledby="view-orientation-title"',
    'id="view-orientation-title"',
    'tabIndex={-1}',
    'createPortal(',
    'document.body',
    'sw-view-orientation__backdrop',
    'event.target === event.currentTarget',
    'closeViewOrientation',
    "event.key === 'Escape'",
    "window.addEventListener('keydown', onKeyDown, true)",
    "window.removeEventListener('keydown', onKeyDown, true)",
    'dialogRef.current?.focus({ preventScroll: true })',
    'document.activeElement',
    'previous instanceof HTMLElement',
    'previous.focus({ preventScroll: true })',
    'event.shiftKey',
    'node.contains(active)',
  ]) {
    assert.ok(dialog.includes(marker), `the dialog carries ${marker}`);
  }

  const tileStart = dialog.indexOf('STANDARD_VIEWS.map(entry => {');
  const tileEnd = dialog.indexOf('</ul>', tileStart);
  assert.ok(tileStart > 0 && tileEnd > tileStart, 'the tile list renders inside the dialog');
  const tiles = dialog.slice(tileStart, tileEnd);
  assert.ok(tiles.includes('standardViewAvailable(shell, entry.standardView)'), 'availability reads the real shell rule');
  assert.ok(tiles.includes('disabled={!available}'), 'unavailable views are disabled but stay listed');
  assert.ok(tiles.includes('shell.runStandardView(entry.standardView)'), 'a click uses the one typed view path');
  assert.ok(tiles.includes('entry.icon'), 'each tile reuses the view icon');
  assert.ok(tiles.includes('t(entry.labelKey)'), 'each tile reuses the standard-view label');
  for (const literal of ["'top'", "'bottom'", "'front'", "'back'", "'left'", "'right'", "'isometric'"]) {
    assert.equal(dialog.includes(literal), false, `the dialog hard-codes no standard-view data (${literal})`);
  }
  assert.equal(dialog.includes('runCommand'), false, 'the dialog never enters the command funnel');
  assert.equal(dialog.includes('cad_command'), false, 'the dialog sends no router command');
  assert.equal(dialog.includes('invoke('), false, 'the dialog adds no IPC call');
  assert.equal(dialog.includes('WebSocket'), false, 'the dialog adds no network call');

  // The real admission helper still gates the tiles on a live drawing and the
  // carrier's declared standard-view list.
  const loaded = { status: { loading: false, hostProfile: {} }, documentOpen: true };
  assert.equal(standardViewAvailable(loaded, 'top'), true);
  assert.equal(standardViewAvailable({ ...loaded, documentOpen: false }, 'top'), false);
  const restricted = {
    status: { loading: false, hostProfile: { standardViews: ['front'] } },
    documentOpen: true,
  };
  assert.equal(standardViewAvailable(restricted, 'front'), true);
  assert.equal(standardViewAvailable(restricted, 'top'), false);
  assert.equal(standardViewName('ISOMETRIC'), 'isometric');
});

test('the dialog gates itself on domain, desktop, viewer and visible document and closes on gate loss', async () => {
  const dialog = await readModule(DIALOG);
  for (const marker of [
    "import { renderedDomain } from '../store.ts';",
    "renderedDomain(shell.status) === 'mechanical'",
    '&& !shell.viewerMode',
    '&& !shell.mobile',
    '&& shell.documentVisible',
    'if (!enabled) closeViewOrientation();',
    '}, [enabled, open]);',
    'useSyncExternalStore(',
    'subscribeViewOrientation',
    'viewOrientationSnapshot',
    'if (!open || !enabled) return null;',
    'return <ViewOrientationDialogWindow />;',
  ]) {
    assert.ok(dialog.includes(marker), `the outer dialog carries ${marker}`);
  }
  const gateStart = dialog.indexOf('const enabled = renderedDomain');
  const gateEnd = dialog.indexOf('if (!open || !enabled)', gateStart);
  assert.ok(gateStart > 0 && gateEnd > gateStart, 'the gate precedes the render decision');
  const gate = dialog.slice(gateStart, gateEnd);
  assert.ok(gate.includes('if (!enabled) closeViewOrientation();'), 'losing the gate closes the session store');
});

test('the dialog is mounted once by Workspace and nowhere else in the shipped tree', async () => {
  const workspace = await readModule(WORKSPACE);
  assert.ok(workspace.includes(
    "import { ViewOrientationDialog } from '../domains/mechanical/ViewOrientationDialog.tsx';",
  ));
  assert.equal((workspace.match(/<ViewOrientationDialog\s*\/>/g) ?? []).length, 1);
  const app = await readAppSource();
  assert.equal(
    (app.match(/<ViewOrientationDialog\s*\/>/g) ?? []).length,
    1,
    'the dialog is mounted at exactly one point in the shipped tree',
  );
  // The existing one-point mounts are untouched.
  assert.equal((workspace.match(/<MechanicalHelpCenter\s*\/>/g) ?? []).length, 1);
  assert.equal((workspace.match(/<MechanicalTaskPane\s*\/>/g) ?? []).length, 1);
});

test('the orientation dialog copy is bilingual, catalog-backed and reuses standard-view labels', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.equal(en['mechanical.item.view_orientation'], 'View Orientation…');
  assert.equal(zh['mechanical.item.view_orientation'], '视图定向…');
  assert.equal(Object.hasOwn(en, 'mechanical.item.view_orientation.hint'), false,
    'the row adds only the label key, not an invented hint');
  assert.equal(Object.hasOwn(zh, 'mechanical.item.view_orientation.hint'), false);
  // The drawing View Palette shares the `view.standard.*` namespace and adds
  // the two axonometric labels (dimetric/trimetric) the 3D orientation dialog
  // does not offer.
  const paletteOnly = ['view.standard.dimetric', 'view.standard.trimetric'];
  assert.deepEqual(
    Object.keys(en)
      .filter(key => key.startsWith('view.standard.') && !paletteOnly.includes(key))
      .sort(),
    [...STANDARD_VIEWS.map(entry => entry.labelKey)].sort(),
    'no new standard-view label key is introduced for the orientation dialog',
  );
  for (const key of paletteOnly) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0);
    assert.ok(zh[key].trim().length > 0);
    assert.notEqual(en[key], zh[key], `${key} is translated`);
  }
  for (const entry of STANDARD_VIEWS) {
    assert.equal(typeof en[entry.labelKey], 'string', `en missing ${entry.labelKey}`);
    assert.equal(typeof zh[entry.labelKey], 'string', `zh-CN missing ${entry.labelKey}`);
    assert.ok(en[entry.labelKey].trim().length > 0);
    assert.ok(zh[entry.labelKey].trim().length > 0);
  }
  assert.deepEqual(Object.keys(en).sort(), Object.keys(zh).sort(), 'both catalogs carry the same keys');
});

test('the orientation stylesheet is mechanical-scoped, laid out as tiles and keyboard-visible', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.match(clean, /\.sw-view-orientation__backdrop\s*\{[\s\S]*?position:\s*fixed;/);
  assert.match(clean, /\.sw-view-orientation__backdrop\s*\{[\s\S]*?z-index:\s*74;/);
  assert.match(clean, /\.sw-view-orientation__views\s*\{[\s\S]*?display:\s*grid;/);
  assert.match(
    clean,
    /\.sw-view-orientation__views\s*\{[\s\S]*?grid-template-columns:\s*repeat\(4,\s*minmax\(0,\s*1fr\)\);/,
  );
  assert.match(clean, /\.sw-view-orientation__view:disabled\s*\{[\s\S]*?opacity:\s*\.55;/);
  assert.match(clean, /\.sw-view-orientation__view:focus-visible\s*\{[\s\S]*?outline:\s*1px solid var\(--focus\);/);
  assert.match(clean, /\.sw-view-orientation\s*\{[\s\S]*?overflow:\s*hidden;/);
  assert.doesNotMatch(clean, /https?:|@import|url\(|data:image/);
  for (const match of clean.matchAll(/([^{}]+)\{/g)) {
    for (const part of match[1].split(',')) {
      const selector = part.trim();
      if (selector === '') continue;
      assert.ok(
        selector.startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${selector}`,
      );
    }
  }
});

test('the new dialogs, store and menu add no IPC, storage or router command and stay under 1000 lines', async () => {
  for (const [label, file] of [
    ['view-orientation-store.ts', STORE],
    ['ViewOrientationDialog.tsx', DIALOG],
    ['mechanical/menu.ts', MENU],
  ]) {
    const source = await readModule(file);
    for (const forbidden of [
      'invoke(', 'cad_command', 'localStorage', 'sessionStorage', 'indexedDB',
      'fetch(', 'WebSocket', '@tauri-apps',
    ]) {
      assert.equal(source.includes(forbidden), false, `${label} must not reference ${forbidden}`);
    }
  }
  for (const [label, source] of [
    ['view-orientation-store.ts', await readModule(STORE)],
    ['ViewOrientationDialog.tsx', await readModule(DIALOG)],
    ['mechanical-view-orientation.css', await readModule(CSS)],
    ['mechanical/menu.ts', await readModule(MENU)],
    ['ribbon/actions.ts', await readModule(ACTIONS)],
    ['shell/shell-value.ts', await readModule(SHELL_VALUE)],
    ['components/Workspace.tsx', await readModule(WORKSPACE)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ]) {
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
