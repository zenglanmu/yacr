import { readSplitSource } from './helpers.ts';
// The plugin list must reflect the plugins that actually exist under plugins/.
// Each plugin declares `plugin.json`; `scripts/sync-bundled-plugins.py` writes
// the manifest embedded in `cad-ui-core`. This test fails when the generated
// manifest is stale or a plugin metadata file is malformed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readdir, readFile } from 'node:fs/promises';

const PLUGINS_DIR = new URL('../../../plugins/', import.meta.url);
const GENERATED = new URL('../../../crates/cad-ui-core/src/session/plugins/bundled.json', import.meta.url);

test('the embedded bundled plugin manifest matches every plugins/*/plugin.json', async () => {
  const entries = await readdir(PLUGINS_DIR, { withFileTypes: true });
  const plugins = [];
  for (const entry of entries) {
    if (!entry.isDirectory()) continue;
    let raw;
    try {
      raw = await readFile(new URL(`${entry.name}/plugin.json`, PLUGINS_DIR), 'utf8');
    } catch {
      continue;
    }
    const metadata = JSON.parse(raw);
    assert.match(metadata.id, /^[a-z0-9][a-z0-9_-]{0,63}$/);
    assert.ok(metadata.name.trim().length > 0);
    assert.ok(metadata.version.trim().length > 0);
    assert.ok(Number.isInteger(metadata.abi) && metadata.abi > 0);
    assert.ok(metadata.kind === 'decoder' || metadata.kind === 'ui');
    assert.ok(typeof metadata.entry === 'string' && metadata.entry.endsWith('.js'));
    const plugin = {
      id: metadata.id,
      name: metadata.name,
      version: metadata.version,
      abi: metadata.abi,
      kind: metadata.kind,
      entry: metadata.entry,
      ...(metadata.style !== undefined ? { style: metadata.style } : {}),
    };
    plugins.push(plugin);
  }
  plugins.sort((left, right) => left.id.localeCompare(right.id));
  assert.ok(plugins.some(plugin => plugin.kind === 'decoder'), 'at least one decoder');
  const ids = new Set(plugins.map(plugin => plugin.id));
  assert.equal(ids.size, plugins.length, 'plugin ids must be unique');
  const generated = JSON.parse(await readFile(GENERATED, 'utf8'));
  assert.equal(generated.version, 1);
  assert.deepEqual(generated.plugins, plugins);
});

test('bundled plugin metadata is not hardcoded in the Rust plugin manager', async () => {
  const core = await readSplitSource(new URL('../../../crates/cad-ui-core/src/session/plugins/plugin_policy_version.rs', import.meta.url));
  const status = await readSplitSource(new URL('../../../crates/cad-desktop-shell/src/plugins/status.rs', import.meta.url));
  const bundled = await readSplitSource(new URL('../../../crates/cad-ui-core/src/session/plugins/bundled.rs', import.meta.url));
  for (const source of [core, status]) {
    assert.equal(source.includes('Tianzheng TCH'), false, 'no hardcoded tch metadata');
    assert.equal(source.includes('"ai-agent"'), false, 'no hardcoded ai-agent metadata');
    assert.equal(source.includes('"tch"'), false, 'no hardcoded tch id');
  }
  assert.ok(bundled.includes('include_str!("bundled.json")'));
});
