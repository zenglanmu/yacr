// The BIM status bar exposes the selection-filter entry: it is a real router
// command (`FILTER`) rendered by the shared `DomainStatusBar`, not a new shell
// action or IPC path. The label/tooltip reuse the existing selection-filter
// catalog rows, and the circular `filter` glyph is in the shared icon map.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { BIM_STATUS_BAR } from '../src/domains/bim/statusbar.ts';

const FILTER_ID = 'bim.status.filter';

function filterItem() {
  return (BIM_STATUS_BAR.items ?? []).find(item => item.id === FILTER_ID);
}

function iconMapBody(source) {
  const map = source.match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  return map[1];
}

test('the BIM status bar carries the selection-filter command entry', () => {
  const item = filterItem();
  assert.ok(item, `${FILTER_ID} must be in BIM_STATUS_BAR.items`);
  assert.equal(item.command, 'FILTER', 'the entry dispatches the bare FILTER command');
  assert.equal(item.action, undefined, 'the filter entry uses a router command, not a shell action');
  assert.equal(item.pendingKey, undefined, 'the filter entry is not pending');
  assert.equal(item.icon, 'filter', 'the entry uses the shared filter glyph');
  assert.equal(item.labelKey, 'selection_filter.group.select');
  assert.equal(item.hintKey, 'selection_filter.title');
});

test('the filter entry reuses catalog keys that exist in both languages', async () => {
  const item = filterItem();
  assert.ok(item, `${FILTER_ID} must exist`);
  const keys = [item.labelKey];
  if (item.hintKey !== undefined) keys.push(item.hintKey);
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
    }
  }
});

test('the filter glyph is a real icon-map entry', async () => {
  const source = await readModule('icons.tsx');
  const entries = iconMapBody(source);
  assert.match(entries, /^ {2}filter:/m, 'filter must be a key of the Icon map');
});

test('the shared status bar renders command items and dispatches them through runCommand', async () => {
  const source = await readModule('components/DomainStatusBar.tsx');
  // The item is enabled through the shared command admission and its click
  // handler forwards `item.command` to `shell.runCommand`.
  assert.ok(source.includes('item.command !== undefined ? shell.canCommand(item.command)'));
  assert.ok(source.includes('if (item.command !== undefined) shell.runCommand(item.command);'));
  assert.ok(source.includes('disabled={!enabled}'));
  assert.ok(source.includes('<Icon name={item.icon as IconName} size={13} />'));
  // No second action path for the filter entry: it lives on the same Item
  // component that renders the existing status-bar commands.
  const region = await readModule('components/StatusBarRegion.tsx');
  assert.ok(region.includes('<DomainStatusBar spec={layout.statusBar} />'));
});
