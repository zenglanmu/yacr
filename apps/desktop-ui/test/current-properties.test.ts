// Current-properties (no-selection) section of the Properties palette:
// the additive status projection, the pure helpers and the palette wiring.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  currentColorCommand,
  currentColorLabel,
  currentColorValue,
  currentLayerName,
  currentLinetypeCommand,
  currentLineweightCommand,
  currentTransparencyCommand,
} from '../src/properties/current-properties.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tZh = createTranslator({ 'zh-CN': zh, en }, 'zh-CN');
const tEn = createTranslator({ 'zh-CN': zh, en }, 'en');

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('the additive currentProperties block is validated when present and tolerated when absent', () => {
  assert.equal(parseCadStatus({ ...baseStatus }).currentProperties, undefined);
  const parsed = parseCadStatus({ ...baseStatus, currentProperties: { colorAci: 256 } });
  assert.equal(parsed.currentProperties?.colorAci, 256);
  const full = parseCadStatus({
    ...baseStatus,
    currentProperties: {
      colorAci: 1,
      linetype: 'DASHED',
      linetypeOptions: ['ByLayer', 'DASHED'],
      lineweight: '0.35',
      lineweightOptions: ['ByLayer', '0.35'],
      transparency: '40',
      transparencyOptions: ['ByLayer', '40'],
    },
  });
  assert.equal(full.currentProperties?.linetype, 'DASHED');
  assert.deepEqual(full.currentProperties?.lineweightOptions, ['ByLayer', '0.35']);
  assert.equal(full.currentProperties?.transparency, '40');
  assert.deepEqual(full.currentProperties?.transparencyOptions, ['ByLayer', '40']);
  for (const bad of [
    { colorAci: -1 }, { colorAci: 257 }, { colorAci: 1.5 }, { colorAci: '3' }, {},
    { colorAci: 1, linetype: 3 }, { colorAci: 1, linetypeOptions: [1] },
    { colorAci: 1, lineweight: null }, { colorAci: 1, lineweightOptions: 'ByLayer' },
    { colorAci: 1, transparency: 40 }, { colorAci: 1, transparencyOptions: ['ByLayer', 40] },
  ]) {
    assert.throws(
      () => parseCadStatus({ ...baseStatus, currentProperties: bad }),
      /CAD_STATUS_INVALID/,
      JSON.stringify(bad),
    );
  }
});

test('color/layer helpers are honest about the session token and the active layer', () => {
  assert.equal(currentColorValue(3), 'aci:3');
  assert.equal(currentColorValue(256), 'aci:256');
  assert.equal(currentColorLabel(tEn, 256), en['color.symbol.bylayer']);
  assert.equal(currentColorLabel(tEn, 0), en['color.symbol.byblock']);
  assert.equal(currentColorLabel(tEn, 3), tEn('color.index', { index: 3 }));
  assert.equal(currentColorLabel(tZh, 999), zh['properties.current.unknown']);
  assert.equal(currentColorCommand('aci:3'), 'COLOR 3');
  assert.equal(currentColorCommand('aci:256'), 'COLOR 256');
  assert.equal(currentColorCommand('ByLayer'), 'COLOR ByLayer');
  assert.equal(currentColorCommand('ByBlock'), 'COLOR ByBlock');
  for (const refused of ['aci:257', 'aci:-1', 'aci:1.5', '#ff0000', 'RED', '', 'aci:1000']) {
    assert.equal(currentColorCommand(refused), null, refused);
  }
  assert.equal(currentLinetypeCommand('DASHED'), 'SETVAR CELTYPE DASHED');
  assert.equal(currentLinetypeCommand('Long Dash'), 'SETVAR CELTYPE Long Dash');
  assert.equal(currentLinetypeCommand(''), null);
  assert.equal(currentLinetypeCommand('DASHED\nX'), null);
  assert.equal(currentLineweightCommand('0.35'), 'SETVAR CELWEIGHT 0.35');
  assert.equal(currentLineweightCommand('ByLayer'), 'SETVAR CELWEIGHT ByLayer');
  assert.equal(currentLineweightCommand('  '), null);
  assert.equal(currentTransparencyCommand('40'), 'SETVAR CETRANSPARENCY 40');
  assert.equal(currentTransparencyCommand('ByBlock'), 'SETVAR CETRANSPARENCY ByBlock');
  assert.equal(currentTransparencyCommand(''), null);
  assert.equal(currentTransparencyCommand('40\r\nX'), null);
  const state = {
    phase: 'ready', active: 'WALLS', overridden: 0, busy: false, error: null,
    layers: [
      { name: '0', current: false },
      { name: 'WALLS', current: true },
    ],
  };
  assert.equal(currentLayerName(state), 'WALLS');
  assert.equal(currentLayerName({ ...state, active: '0', layers: [{ name: '0', current: false }] }), '0');
  assert.equal(currentLayerName(null), '');
});

test('the palette renders the no-selection section from real host status and layers', async () => {
  const source = await readModule('components/PropertiesPalette.tsx');
  assert.ok(source.includes('shell.status?.currentProperties'));
  assert.ok(source.includes("view.kind === 'empty' && !quick && currentProps"));
  assert.ok(source.includes("t('properties.group.general')"));
  assert.ok(source.includes('<ColorField'));
  assert.ok(source.includes('currentColorCommand(picked)'));
  assert.ok(source.includes("shell.submitCommand(command)"));
  assert.ok(source.includes('layersStore.setActive(name)'));
  assert.ok(source.includes('currentLinetypeCommand(event.target.value)'));
  assert.ok(source.includes('currentLineweightCommand(event.target.value)'));
  assert.ok(source.includes('id="properties-current-linetype"'));
  assert.ok(source.includes('id="properties-current-lineweight"'));
  assert.ok(source.includes('currentTransparencyCommand(event.target.value)'));
  assert.ok(source.includes('id="properties-current-transparency"'));
  assert.ok(source.includes("t('properties.current.hint')"));
  for (const [locale, key] of [[zh, 'properties.current.hint'], [en, 'properties.current.hint'], [zh, 'properties.group.general'], [en, 'properties.group.general']]) {
    assert.equal(typeof locale[key], 'string', key);
    assert.ok(locale[key].trim().length > 0, key);
  }
});
