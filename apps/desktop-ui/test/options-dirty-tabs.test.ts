// Options dirty-tab marker contract: the staged draft maps fields to their tab
// rail entry; the rail exposes an accessible "modified" label and marker dot.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { dirtyTabs } from '../src/options/options.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('dirtyTabs maps staged field ids to unique rail tabs', () => {
  assert.deepEqual(dirtyTabs([]), []);
  assert.deepEqual(dirtyTabs(['backgroundModel']), ['display']);
  assert.deepEqual(dirtyTabs(['backgroundModel', 'grid', 'snapEnabled', 'snapSpacing']), ['display', 'drafting']);
  // Declaration order of the dirty ids, not the global tab table order.
  assert.deepEqual(dirtyTabs(['drawingUnit', 'backgroundModel']), ['user', 'display']);
  // The split drafting/selection and files/openSave pages map through the same
  // field table: a staged row marks the official page it now lives on.
  assert.deepEqual(dirtyTabs(['pickboxSize']), ['selection']);
  assert.deepEqual(dirtyTabs(['recoveryInterval']), ['openSave']);
  assert.deepEqual(dirtyTabs(['dxfVersion']), ['openSave']);
  // Unknown ids and the locale row (user tab) are handled by the same table.
  assert.deepEqual(dirtyTabs(['nope']), []);
  assert.deepEqual(dirtyTabs(['language']), ['user']);
});

test('the rail labels a modified tab and draws the marker from the shared accent', async () => {
  const dialog = await readModule('components/OptionsDialog.tsx');
  assert.ok(dialog.includes('dirtyTabs,'));
  assert.ok(dialog.includes('const modifiedTabs = useMemo(() => new Set(dirtyTabs(dirty)), [dirty]);'));
  assert.ok(dialog.includes("t('options.tab.modified_aria', { tab: t(entry.labelKey) })"));
  assert.ok(dialog.includes("t('options.tab.modified')"));
  assert.ok(dialog.includes('className="options-tab__dirty"'));
  for (const key of ['options.tab.modified', 'options.tab.modified_aria']) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
  const css = await readCss();
  assert.match(css, /\.options-tab__dirty\s*\{[^}]*background:\s*var\(--accent\)/);
  assert.match(css, /\.options-tab__dirty\s*\{[^}]*border-radius:\s*50%/);
});
