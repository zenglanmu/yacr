// BIM status bar contract: a Revit-style strip registered through the domain
// slot registry and replaceable by a plugin patch.
//
// The bar is data, not a second component branch: these tests assert the spec
// the renderer reads (readouts, items, dispatch tokens) and the registry merge
// rule that makes a plugin rewrite (later spec wins) actually happen.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';
import { BIM_STATUS_BAR } from '../src/domains/bim/statusbar.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  registerDomainUi,
  registerPluginUi,
  resetDomainUi,
  uiLayoutFor,
  unregisterPluginUi,
} from '../src/domains/ui/registry.ts';

const READOUTS = ['toolStep', 'selection', 'viewMode', 'space', 'workset', 'designOption'];

test('the BIM bar is a quiet Revit-style strip with live readouts and real actions', () => {
  assert.equal(BIM_STATUS_BAR.id, 'bim.statusbar');
  assert.equal(BIM_STATUS_BAR.ariaLabelKey, 'bim.status.aria');
  assert.deepEqual([...(BIM_STATUS_BAR.readouts ?? [])], READOUTS);
  const items = BIM_STATUS_BAR.items ?? [];
  assert.ok(items.length >= 4, 'the bar keeps its view/chrome commands');
  const ids = new Set<string>();
  for (const item of items) {
    assert.ok(!ids.has(item.id), `${item.id} is unique`);
    ids.add(item.id);
    const tokens = [item.command, item.action, item.pendingKey].filter(value => value !== undefined);
    assert.equal(tokens.length, 1, `${item.id} carries exactly one dispatch token`);
    assert.equal(item.pendingKey, undefined, `${item.id} is a real action`);
    if (item.action !== undefined) {
      assert.ok((Object.values(SHELL_ACTIONS) as string[]).includes(item.action), `${item.id}: unknown action`);
    }
  }
  const actions = items.map(item => item.action);
  for (const expected of [SHELL_ACTIONS.cleanScreen, SHELL_ACTIONS.properties, SHELL_ACTIONS.fileinfo]) {
    assert.ok(actions.includes(expected), `the bar keeps ${expected}`);
  }
  // The drafting aids are deliberately absent: this is a Revit-style bar.
  assert.equal(items.some(item => item.command === 'GRID'), false);
  assert.equal(items.some(item => item.command === 'SNAP'), false);
});

test('every BIM status label resolves in both catalogs', async () => {
  const keys = [BIM_STATUS_BAR.ariaLabelKey];
  for (const item of BIM_STATUS_BAR.items ?? []) {
    keys.push(item.labelKey);
    if (item.hintKey !== undefined) keys.push(item.hintKey);
    if (item.pendingKey !== undefined) keys.push(item.pendingKey);
  }
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) assert.ok(catalog[key], `${locale} is missing ${key}`);
  }
});

test('a plugin patch replaces the whole bar and unregistering restores it', () => {
  resetDomainUi();
  registerDomainUi('bim', {
    ribbon: BIM_RIBBON_TABS,
    tray: BIM_TRAY,
    statusBar: BIM_STATUS_BAR,
  });
  const before = uiLayoutFor('bim');
  assert.equal(before.statusBar?.id, 'bim.statusbar');
  // A domain that registers no bar keeps the drafting StatusBar (the region
  // chooses on `statusBar === undefined`).
  assert.equal(uiLayoutFor('cad2d').statusBar, undefined);
  assert.equal(Object.isFrozen(before.statusBar), true);
  assert.equal(Object.isFrozen(before.statusBar?.items), true);

  registerPluginUi({
    id: 'test.statusbar-rewrite',
    domain: 'bim',
    statusBar: {
      id: 'test.rewrite',
      ariaLabelKey: 'plugin.statusbar.aria',
      items: [{
        id: 'TEST',
        labelKey: 'test.patch.label',
        label: 'Test patch',
        command: 'LINE',
      }],
    },
  });
  const rewritten = uiLayoutFor('bim').statusBar;
  assert.equal(rewritten?.id, 'test.rewrite');
  assert.equal(rewritten?.items?.[0]?.label, 'Test patch');
  assert.equal(rewritten?.readouts, undefined, 'the patch is the whole bar, not an item append');

  assert.equal(unregisterPluginUi('test.statusbar-rewrite'), true);
  assert.equal(uiLayoutFor('bim').statusBar?.id, 'bim.statusbar');
  resetDomainUi();
});

test('the registry refuses a bar with no readouts, no items, or two dispatch tokens', () => {
  resetDomainUi();
  assert.throws(() => registerDomainUi('bim', {
    statusBar: { id: 'x', ariaLabelKey: 'bim.status.aria' },
  }), /bim\.statusBar/);
  assert.throws(() => registerDomainUi('bim', {
    statusBar: { id: 'x', ariaLabelKey: 'bim.status.aria', items: [] },
  }), /bim\.statusBar/);
  assert.throws(() => registerDomainUi('bim', {
    statusBar: {
      id: 'x',
      ariaLabelKey: 'bim.status.aria',
      items: [{ id: 'a', labelKey: 'x', command: 'LINE', pendingKey: 'x.pending' }],
    },
  }), /bim\.statusBar/);
  assert.throws(() => registerDomainUi('bim', {
    statusBar: {
      id: 'x',
      ariaLabelKey: 'bim.status.aria',
      readouts: ['nope'],
    },
  }), /bim\.statusBar/);
  resetDomainUi();
});
