// BIM View Control Bar crop row: a live panel action, not a pending sentence.
//
// The crop row used to be a disabled pending row carrying
// `bim.viewbar.crop.panel`. It now opens the existing BIM tray View range panel
// (`bim.view_range`, kind `bimViewRange`) through the chrome-local
// `SHELL_ACTIONS.viewRange` action; that panel already owns the four crop fields
// and dispatches the real `VIEWRANGE CROP ...`/`VIEWRANGE CROP OFF` lines. No
// CAD command or IPC is added by this pass, loading the panel is the only
// effect, and the Detail row stays pending. All copy comes from existing keys.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  itemEnabled,
  viewBarDisabledReason,
  viewBarItems,
} from '../src/domains/bim/viewbar-model.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';

const BASE = {
  visualStyle: 'SHADED',
  shadows: { phase: 'ready', enabled: true },
  scale: {
    scales: [{ name: '1:100', paperUnits: 1, drawingUnits: 100, factor: 0.01 }],
    activeScale: { name: '1:100', value: 0.01, named: true },
  },
};

function crop(overrides = {}) {
  const item = viewBarItems({ ...BASE, ...overrides }).find(entry => entry.id === 'crop');
  assert.ok(item, 'missing crop control');
  return item;
}

test('crop is a live shell action while a document is open', () => {
  const item = crop({ documentOpen: true });
  assert.equal(item.labelKey, 'bim.viewbar.crop');
  assert.equal(item.icon, 'selectAll');
  assert.equal(item.command, null);
  assert.equal(item.action, SHELL_ACTIONS.viewRange);
  assert.equal(item.action, 'viewRange');
  assert.equal(item.hintKey, 'bim.viewbar.crop.panel');
  assert.equal(item.pendingKey, null);
  // It is chrome-local, so the CAD command admission does not gate it.
  assert.equal(viewBarDisabledReason(item, () => false), null);
  assert.equal(itemEnabled(item, () => false), true);
});

test('without an open document the crop row stays pending and disabled', () => {
  for (const overrides of [{ documentOpen: false }, { documentOpen: undefined }, {}]) {
    const item = crop(overrides);
    assert.equal(item.command, null);
    assert.equal(item.action, null);
    assert.equal(item.hintKey, null);
    assert.equal(item.pendingKey, 'bim.viewbar.crop.panel');
    assert.equal(viewBarDisabledReason(item, () => true), 'pending');
    assert.equal(itemEnabled(item, () => true), false);
  }
});

test('a live crop action carries no router command and leaves the other rows alone', () => {
  const list = viewBarItems({ ...BASE, documentOpen: true });
  assert.deepEqual(
    list.map(entry => [entry.id, entry.command, entry.action, entry.pendingKey]),
    [
      ['scale', 'CANNOSCALE 1:100', null, null],
      ['detail', null, null, 'bim.viewbar.detail.pending'],
      ['visualStyle', 'VSCURRENT WIREFRAME', null, null],
      ['shadows', 'SHADOWS OFF', null, null],
      ['crop', null, SHELL_ACTIONS.viewRange, null],
      ['hide', 'HIDEOBJECTS', null, null],
      ['isolate', 'ISOLATEOBJECTS', null, null],
      ['unhide', 'UNISOLATEOBJECTS', null, null],
    ],
  );
  // Every row still carries at most one dispatch token or pending sentence.
  for (const entry of list) {
    const tokens = [entry.command, entry.action, entry.pendingKey]
      .filter(value => value !== null);
    assert.ok(tokens.length <= 1, `${entry.id} carried two tokens`);
  }
  // Detail is still pending and the crop row never fires a view-range command
  // directly: the panel owns those typed lines.
  const detail = list.find(entry => entry.id === 'detail');
  assert.equal(detail.pendingKey, 'bim.viewbar.detail.pending');
  assert.equal(list.some(entry => entry.command === 'VIEWRANGE'), false);
});

test('the component passes the document fact and runs the action through shell.runAction', async () => {
  const component = await readModule('domains/bim/ViewControlBar.tsx');
  assert.match(component, /documentOpen: shell\.documentOpen/);
  const renderStart = component.indexOf('const renderButton');
  const renderEnd = component.indexOf('const renderScale');
  assert.ok(renderStart >= 0 && renderEnd > renderStart, 'renderButton block present');
  const renderButton = component.slice(renderStart, renderEnd);
  assert.match(renderButton, /item\.action !== null/);
  assert.match(renderButton, /shell\.runAction\(item\.action\)/);
  assert.match(renderButton, /shell\.runCommand\(item\.command\)/);
  // The click path adds no IPC of its own; presentation text comes from keys.
  assert.doesNotMatch(renderButton, /\binvoke\(/);
  assert.doesNotMatch(component, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(component, /revit|autodesk/i);
});

test('the model stays pure: no IPC, no router command and no raw copy', async () => {
  const model = await readModule('domains/bim/viewbar-model.ts');
  assert.doesNotMatch(model, /\binvoke\(/);
  assert.doesNotMatch(model, /cad_command|@tauri-apps/);
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(model, /revit|autodesk/i);
  assert.match(model, /action: documentOpen \? SHELL_ACTIONS\.viewRange : null/);
  assert.match(model, /pendingKey: documentOpen \? null : 'bim\.viewbar\.crop\.panel'/);
});

test('the action token is wired to the existing view range tray panel', async () => {
  assert.equal(SHELL_ACTIONS.viewRange, 'viewRange');
  assert.equal(typeof PANEL_ACTIONS.viewRange, 'function');
  assert.equal(PANEL_ACTIONS[SHELL_ACTIONS.viewRange], PANEL_ACTIONS.viewRange);

  const panel = BIM_TRAY.find(entry => entry.id === 'bim.view_range');
  assert.ok(panel, 'bim.view_range tray panel exists');
  assert.equal(panel.kind, 'bimViewRange');
  assert.equal(panel.titleKey, 'bim.viewrange.title');
  assert.equal(panel.pendingKey, undefined);

  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(body, /case 'bimViewRange': return <BimViewRangeBody \/>;/);

  const panelActions = await readModule('chrome/panel-actions.ts');
  assert.match(panelActions, /viewRange: \(\) => focusTrayPanel\('bim\.view_range'\)/);
  assert.doesNotMatch(panelActions, /viewRange:[^\n]*runCommand/);
  assert.doesNotMatch(panelActions, /[\u4e00-\u9fff]/);

  const actions = await readModule('ribbon/actions.ts');
  assert.match(actions, /viewRange: 'viewRange'/);
  assert.doesNotMatch(actions, /[\u4e00-\u9fff]/);

  resetDomainStore();
  try {
    PANEL_ACTIONS.viewRange();
    const snapshot = domainStoreSnapshot();
    assert.equal(snapshot.focusedPanel, 'bim.view_range');
    assert.equal(snapshot.trayHidden, false);
  } finally {
    resetDomainStore();
  }
});

test('the reused crop and view-range keys exist in both catalogs', async () => {
  const keys = [
    'bim.viewbar.crop',
    'bim.viewbar.crop.panel',
    'bim.viewrange.title',
    'bim.viewrange.crop',
    'bim.viewrange.apply',
    'bim.viewrange.crop_off',
    'bim.viewrange.pending',
  ];
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key}`);
    }
  }
});
