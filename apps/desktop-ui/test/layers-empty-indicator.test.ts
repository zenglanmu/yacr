// Empty-layer indicator contract: the pure SHOWLAYERUSAGE gate, the LayerRowItem
// name-cell mark when the live value is "1" and the row is unused, the neutral
// bilingual label, the palette CSS hook and the untouched LayersPalette.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { showLayerUsageEnabled } from '../src/layers/layer-settings.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function usageRow(value, extra = {}) {
  return { name: 'SHOWLAYERUSAGE', value, kind: 'integer', absent: null, watched: false, ...extra };
}

test('SHOWLAYERUSAGE gates the indicator only for a live integer "1"', () => {
  assert.equal(showLayerUsageEnabled({ systemVariables: [usageRow('1')] }), true);
  assert.equal(showLayerUsageEnabled({ systemVariables: [usageRow('0')] }), false);
  // Older hosts omit the row: no indicator is shown.
  assert.equal(showLayerUsageEnabled({ systemVariables: [] }), false);
  assert.equal(showLayerUsageEnabled({}), false);
  assert.equal(showLayerUsageEnabled(null), false);
  // Malformed, absent and non-canonical rows do not turn the mark on.
  assert.equal(showLayerUsageEnabled({ systemVariables: [usageRow('01')] }), false);
  assert.equal(
    showLayerUsageEnabled({ systemVariables: [usageRow('1', { absent: 'reason' })] }),
    false,
  );
  assert.equal(
    showLayerUsageEnabled({ systemVariables: [usageRow('1', { kind: 'string' })] }),
    false,
  );
  assert.equal(showLayerUsageEnabled({ systemVariables: [usageRow(null)] }), false);
});

test('LayerRowItem shows the empty-layer mark in the name cell only when enabled and unused', async () => {
  const row = await readModule('components/LayerRowItem.tsx');
  assert.ok(row.includes("import { useI18n, useShell } from '../context.ts';"));
  assert.ok(row.includes("import { showLayerUsageEnabled } from '../layers/layer-settings.ts';"));
  assert.ok(row.includes('const shell = useShell();'));
  assert.ok(row.includes('const showUsage = showLayerUsageEnabled(shell.status);'));
  assert.ok(row.includes('showUsage && !layer.used'));
  assert.ok(row.includes('className="layers__chip is-empty"'));
  assert.ok(row.includes("aria-label={t('layers.empty_layer')}"));
  assert.ok(row.includes("title={t('layers.empty_layer')}"));
  // Existing override mark and the name cell wiring stay in place.
  assert.ok(row.includes('layer.overridden ? ('));
  assert.ok(row.includes("t('layers.overridden_marker')"));
  assert.ok(row.includes('className="layers__name-cell"'));
  // The row reads the shared helper instead of repeating the sysvar token.
  assert.equal(row.includes('SHOWLAYERUSAGE'), false, 'no raw sysvar token in the row');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(row), false, 'no hardcoded CJK in the row');
});

test('the indicator label is bilingual and the CSS hook is neutral', async () => {
  assert.equal(en['layers.empty_layer'], 'Empty layer');
  assert.equal(zh['layers.empty_layer'], '空图层');
  assert.equal(/AutoCAD|2024|reference/i.test(en['layers.empty_layer']), false);
  assert.equal(/AutoCAD|2024|参考|本构建/.test(zh['layers.empty_layer']), false);
  const css = await readModule('layers-palette.css');
  assert.ok(css.includes('.layers__chip.is-empty'));
  assert.ok(css.includes('.layers__chip.is-temp'));
});

test('the palette itself stays untouched and under the file-size ceiling', async () => {
  const palette = await readModule('components/LayersPalette.tsx');
  assert.equal(palette.includes('empty_layer'), false, 'the row owns the indicator');
  assert.ok(palette.split('\n').length <= 1000, 'LayersPalette stays within the size gate');
});
