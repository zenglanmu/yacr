// Quick Properties palette preferences: the strict `uiConfig.quickProperties`
// parser, the folding state machine and the compact view row limit.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  DEFAULT_QUICK_PROPERTIES_CONFIG,
  QUICK_PROPERTIES_QUADRANTS,
  parseQuickPropertiesConfig,
  parseQuickPropertiesDistanceText,
  parseQuickPropertiesMinRowsText,
  parseUiConfigBlock,
  statusQuickPropertiesConfig,
} from '../src/cad/quick-properties-config.ts';
import {
  QUICK_PROPERTY_LIMIT,
  quickPropertiesFolded,
  quickPropertiesRowLimit,
  quickPropertiesView,
} from '../src/properties/quick-properties.ts';

const valid = { quadrant: 'bottom-left', distancePx: 120, autoCollapse: true, minRows: 5 };

test('the default Quick Properties preferences match the documented values', () => {
  assert.deepEqual(DEFAULT_QUICK_PROPERTIES_CONFIG, {
    quadrant: 'top-right',
    distancePx: 50,
    autoCollapse: false,
    minRows: 3,
  });
  assert.deepEqual([...QUICK_PROPERTIES_QUADRANTS], [
    'top-right', 'top-left', 'bottom-right', 'bottom-left',
  ]);
  assert.deepEqual(parseQuickPropertiesConfig({ ...valid }), valid);
});

test('parseQuickPropertiesConfig is strict about tokens, ranges and types', () => {
  for (const bad of [
    null, undefined, 'x', [], {},
    { ...valid, quadrant: 'Top-Right' },
    { ...valid, quadrant: 'above-right' },
    { ...valid, distancePx: -1 },
    { ...valid, distancePx: 401 },
    { ...valid, distancePx: 1.5 },
    { ...valid, distancePx: '50' },
    { ...valid, autoCollapse: 1 },
    { ...valid, minRows: 0 },
    { ...valid, minRows: 31 },
    { ...valid, minRows: 2.5 },
    { ...valid, minRows: '3' },
  ]) {
    assert.equal(parseQuickPropertiesConfig(bad), null, JSON.stringify(bad));
  }
  // Boundary values are accepted.
  assert.deepEqual(parseQuickPropertiesConfig({ ...valid, distancePx: 0 }), { ...valid, distancePx: 0 });
  assert.deepEqual(parseQuickPropertiesConfig({ ...valid, distancePx: 400 }), { ...valid, distancePx: 400 });
  assert.deepEqual(parseQuickPropertiesConfig({ ...valid, minRows: 1 }), { ...valid, minRows: 1 });
  assert.deepEqual(parseQuickPropertiesConfig({ ...valid, minRows: 30 }), { ...valid, minRows: 30 });
});

test('statusQuickPropertiesConfig tolerates an older host and rejects a malformed block', () => {
  assert.equal(statusQuickPropertiesConfig(null), null);
  assert.equal(statusQuickPropertiesConfig(undefined), null);
  assert.equal(statusQuickPropertiesConfig({}), null);
  assert.equal(statusQuickPropertiesConfig({ uiConfig: null }), null);
  assert.equal(statusQuickPropertiesConfig({ uiConfig: {} }), null);
  assert.equal(statusQuickPropertiesConfig({ uiConfig: { quickProperties: { ...valid, minRows: 31 } } }), null);
  assert.deepEqual(statusQuickPropertiesConfig({ uiConfig: { quickProperties: { ...valid } } }), valid);
  // The runtime status validator rejects a present malformed block outright.
  assert.doesNotThrow(() => parseUiConfigBlock({}));
  assert.doesNotThrow(() => parseUiConfigBlock({ uiConfig: { quickProperties: { ...valid } } }));
  for (const uiConfig of [null, 'x', [], {}, { quickProperties: null },
    { quickProperties: { ...valid, distancePx: 401 } }]) {
    assert.throws(() => parseUiConfigBlock({ uiConfig }), /CAD_STATUS_INVALID/);
  }
});

test('distance and min-rows drafts accept only unsigned in-range integers', () => {
  assert.equal(parseQuickPropertiesDistanceText('0'), 0);
  assert.equal(parseQuickPropertiesDistanceText(' 400 '), 400);
  for (const bad of ['', '-1', '401', '1.5', '+5', 'abc', '1e2']) {
    assert.equal(parseQuickPropertiesDistanceText(bad), null, bad);
  }
  assert.equal(parseQuickPropertiesMinRowsText('1'), 1);
  assert.equal(parseQuickPropertiesMinRowsText('30'), 30);
  for (const bad of ['0', '31', '-1', '3.5', '', 'three']) {
    assert.equal(parseQuickPropertiesMinRowsText(bad), null, bad);
  }
});

test('auto-collapse folds to minRows, expands on hover and never exceeds the compact limit', () => {
  const config = { ...DEFAULT_QUICK_PROPERTIES_CONFIG, autoCollapse: true, minRows: 3 };
  assert.equal(quickPropertiesFolded(config, false), true);
  assert.equal(quickPropertiesFolded(config, true), false);
  assert.equal(quickPropertiesRowLimit(config, false), 3);
  assert.equal(quickPropertiesRowLimit(config, true), QUICK_PROPERTY_LIMIT);
  // autoCollapse off or an older host (config null) never folds.
  assert.equal(quickPropertiesFolded({ ...config, autoCollapse: false }, false), false);
  assert.equal(quickPropertiesFolded(null, false), false);
  assert.equal(quickPropertiesRowLimit(null, false), QUICK_PROPERTY_LIMIT);
  // minRows above the compact limit is capped at the limit (20 -> 8).
  assert.equal(quickPropertiesRowLimit({ autoCollapse: true, minRows: 20 }, false), QUICK_PROPERTY_LIMIT);
});

test('quickPropertiesView honours a collapsed row limit across sections', () => {
  const row = key => ({
    key, group: 'entity', label: key, kind: 'text', editable: false, mixed: false,
    rawValue: 'v', value: 'v', mixedText: null, mixedHelp: null, options: [], editor: 'value',
    range: null,
  });
  const view = {
    kind: 'single', count: 1, countLabel: null, mixedHelp: null, contextLabel: 'AcDbLine',
    sections: [
      { group: 'entity', label: 'Entity', rows: [row('layer'), row('color')] },
      { group: 'geometry', label: 'Geometry', rows: [row('start'), row('end'), row('length')] },
    ],
  };
  const folded = quickPropertiesView(view, 3);
  assert.deepEqual(
    folded.sections.flatMap(section => section.rows.map(item => item.key)),
    ['layer', 'color', 'start'],
  );
  const expanded = quickPropertiesView(view, QUICK_PROPERTY_LIMIT);
  assert.equal(expanded.sections.flatMap(section => section.rows).length, 5);
});
