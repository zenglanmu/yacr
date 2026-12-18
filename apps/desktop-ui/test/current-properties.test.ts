// Current-properties (no-selection) section of the Properties palette:
// the additive status projection, the pure helpers and the palette wiring.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus, parseCadViewExtent } from '../src/cad/cad-status.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  currentColorCommand,
  currentColorLabel,
  currentColorValue,
  currentLayerName,
  currentLinetypeCommand,
  currentLinetypeScaleCommand,
  currentLinetypeScaleText,
  currentLineweightCommand,
  currentTransparencyCommand,
  currentUcsIconLabel,
  currentViewExtentText,
  isPositiveDecimalText,
} from '../src/properties/current-properties.ts';
import { activeScaleOf, viewExtentOf } from '../src/cad/cad-status-shape.ts';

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
      linetypeScale: 2.5,
      textStyle: 'Title',
      textStyleOptions: ['Standard', 'Title'],
      textHeight: 2.5,
    },
  });
  assert.equal(full.currentProperties?.linetype, 'DASHED');
  assert.deepEqual(full.currentProperties?.lineweightOptions, ['ByLayer', '0.35']);
  assert.equal(full.currentProperties?.transparency, '40');
  assert.deepEqual(full.currentProperties?.transparencyOptions, ['ByLayer', '40']);
  assert.equal(full.currentProperties?.linetypeScale, 2.5);
  assert.equal(full.currentProperties?.textStyle, 'Title');
  assert.deepEqual(full.currentProperties?.textStyleOptions, ['Standard', 'Title']);
  assert.equal(full.currentProperties?.textHeight, 2.5);
  assert.equal(parsed.currentProperties?.linetypeScale, undefined, 'an older host omits linetypeScale');
  assert.equal(parsed.currentProperties?.textStyle, undefined, 'an older host omits textStyle');
  assert.equal(parsed.currentProperties?.textStyleOptions, undefined, 'an older host omits textStyleOptions');
  assert.equal(parsed.currentProperties?.textHeight, undefined, 'an older host omits textHeight');
  for (const bad of [
    { colorAci: -1 }, { colorAci: 257 }, { colorAci: 1.5 }, { colorAci: '3' }, {},
    { colorAci: 1, linetype: 3 }, { colorAci: 1, linetypeOptions: [1] },
    { colorAci: 1, lineweight: null }, { colorAci: 1, lineweightOptions: 'ByLayer' },
    { colorAci: 1, transparency: 40 }, { colorAci: 1, transparencyOptions: ['ByLayer', 40] },
    { colorAci: 1, linetypeScale: 0 }, { colorAci: 1, linetypeScale: -1 },
    { colorAci: 1, linetypeScale: '1' }, { colorAci: 1, linetypeScale: null },
    { colorAci: 1, linetypeScale: NaN }, { colorAci: 1, linetypeScale: Infinity },
    { colorAci: 1, textStyle: 7 }, { colorAci: 1, textStyle: null },
    { colorAci: 1, textStyleOptions: 'Standard' },
    { colorAci: 1, textStyleOptions: ['Standard', 7] },
    { colorAci: 1, textHeight: 0 }, { colorAci: 1, textHeight: -1 },
    { colorAci: 1, textHeight: '2.5' }, { colorAci: 1, textHeight: null },
    { colorAci: 1, textHeight: NaN }, { colorAci: 1, textHeight: Infinity },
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
  assert.equal(currentLinetypeScaleCommand('1'), 'SETVAR LTSCALE 1');
  assert.equal(currentLinetypeScaleCommand(' 2.5 '), 'SETVAR LTSCALE 2.5');
  assert.equal(currentLinetypeScaleCommand('0.5'), 'SETVAR LTSCALE 0.5');
  assert.equal(currentLinetypeScaleCommand('10'), 'SETVAR LTSCALE 10');
  for (const refused of [
    '', '  ', '0', '0.0', '-1', '+1', '1e3', 'NaN', 'Infinity',
    '.5', '1.', '1 2', '1\n2', 'abc', '0.000',
  ]) {
    assert.equal(currentLinetypeScaleCommand(refused), null, refused);
  }
  assert.equal(isPositiveDecimalText('2.5'), true);
  assert.equal(isPositiveDecimalText('0'), false);
  assert.equal(currentLinetypeScaleText(2.5), '2.5');
  assert.equal(currentLinetypeScaleText(1), '1');
  assert.equal(currentLinetypeScaleText(undefined), '');
  assert.equal(currentLinetypeScaleText(0), '');
  assert.equal(currentLinetypeScaleText(-1), '');
  assert.equal(currentLinetypeScaleText(NaN), '');
  assert.equal(currentUcsIconLabel(tEn, { iconVisible: true }), en['properties.value.yes']);
  assert.equal(currentUcsIconLabel(tEn, { iconVisible: false }), en['properties.value.no']);
  assert.equal(currentUcsIconLabel(tZh, { iconVisible: true }), zh['properties.value.yes']);
  assert.equal(currentUcsIconLabel(tEn, null), en['properties.current.unknown']);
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

test('misc rows read the existing host activeScale and ucs projections without inventing data', () => {
  const status = parseCadStatus({
    ...baseStatus,
    currentProperties: { colorAci: 7, linetypeScale: 1 },
    activeScale: { name: '1:1', value: 1, named: true },
    ucs: {
      name: 'WORLD',
      origin: [0, 0, 0],
      xAxis: [1, 0, 0],
      yAxis: [0, 1, 0],
      zAxis: [0, 0, 1],
      iconVisible: true,
    },
  });
  assert.equal(activeScaleOf(status)?.name, '1:1');
  assert.equal(status.ucs?.iconVisible, true);
  assert.equal(status.ucs?.name, 'WORLD');
  const bare = parseCadStatus({ ...baseStatus });
  assert.equal(activeScaleOf(bare), null, 'no activeScale projects null, rendered as not reported');
  assert.equal(bare.ucs, undefined, 'an older host omits the ucs block, rendered as not reported');
});

test('the optional viewExtent block is strictly validated and omitted by older hosts', () => {
  const bare = parseCadStatus({ ...baseStatus, currentProperties: { colorAci: 256 } });
  assert.equal(
    bare.currentProperties?.viewExtent,
    undefined,
    'an older host omits viewExtent and the block stays absent',
  );
  assert.equal(viewExtentOf(bare), null, 'an absent extent reads as null, not zeros');

  const extent = { centerX: 10.5, centerY: -2, centerZ: 0, height: 600, width: 800 };
  const parsed = parseCadStatus({
    ...baseStatus,
    currentProperties: { colorAci: 256, viewExtent: extent },
  });
  assert.deepEqual(parsed.currentProperties?.viewExtent, extent);
  assert.equal(viewExtentOf(parsed)?.width, 800);
  assert.equal(viewExtentOf(parsed)?.centerZ, 0);
  assert.equal(viewExtentOf({ ...parsed, currentProperties: null }), null);
  assert.equal(parseCadViewExtent(extent).height, 600);

  for (const bad of [
    null, [], '800', 42,
    { centerX: 1, centerY: 2, centerZ: 0, height: 600 },
    { centerX: 1, centerY: 2, centerZ: 0, width: 800 },
    { centerX: '1', centerY: 2, centerZ: 0, height: 600, width: 800 },
    { centerX: 1, centerY: 2, centerZ: null, height: 600, width: 800 },
    { centerX: Number.NaN, centerY: 2, centerZ: 0, height: 600, width: 800 },
    { centerX: 1, centerY: 2, centerZ: 0, height: 0, width: 800 },
    { centerX: 1, centerY: 2, centerZ: 0, height: 600, width: -1 },
    { centerX: 1, centerY: 2, centerZ: 0, height: Number.POSITIVE_INFINITY, width: 800 },
  ]) {
    assert.throws(
      () => parseCadStatus({ ...baseStatus, currentProperties: { colorAci: 256, viewExtent: bad } }),
      /CAD_STATUS_INVALID/,
      JSON.stringify(bad),
    );
  }
});

test('view extent numbers format to at most four decimals without inventing values', () => {
  assert.equal(currentViewExtentText(0), '0');
  assert.equal(currentViewExtentText(-0), '0');
  assert.equal(currentViewExtentText(2630.0488), '2630.0488');
  assert.equal(currentViewExtentText(1666.1766), '1666.1766');
  assert.equal(currentViewExtentText(2996.944), '2996.944');
  assert.equal(currentViewExtentText(4685.3632), '4685.3632');
  assert.equal(currentViewExtentText(1), '1');
  assert.equal(currentViewExtentText(1.23456), '1.2346');
  assert.equal(currentViewExtentText(1000), '1000');
  assert.equal(currentViewExtentText(-0.00001), '0');
  assert.equal(currentViewExtentText(undefined), '');
  assert.equal(currentViewExtentText(null), '');
  assert.equal(currentViewExtentText(Number.NaN), '');
  assert.equal(currentViewExtentText(Number.POSITIVE_INFINITY), '');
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
  assert.ok(source.includes('currentLinetypeScaleCommand'));
  assert.ok(source.includes('currentLinetypeScaleText'));
  assert.ok(source.includes('linetypeScale'));
  assert.ok(source.includes('id="properties-current-linetype-scale"'));
  assert.ok(source.includes('aria-invalid={scaleInvalid}'));
  assert.ok(source.includes("t('properties.row.linetype_scale')"));
  assert.ok(source.includes("t('properties.current.linetype_scale_invalid')"));
  assert.ok(source.includes('activeScaleOf(shell.status)'));
  assert.ok(source.includes('shell.status?.ucs'));
  assert.ok(source.includes('currentUcsIconLabel(t, ucs)'));
  assert.ok(source.includes("t('properties.group.misc')"));
  assert.ok(source.includes("t('properties.row.annotation_scale')"));
  assert.ok(source.includes("t('properties.row.ucs_icon')"));
  assert.ok(source.includes("t('properties.row.ucs_name')"));
  assert.ok(source.includes("t('properties.current.misc_hint')"));
  assert.ok(source.includes('viewExtentOf(shell.status)'));
  assert.ok(source.includes('currentViewExtentText'));
  assert.ok(source.includes("t('properties.group.view')"));
  assert.ok(source.includes("t('properties.row.view_center_x')"));
  assert.ok(source.includes("t('properties.row.view_center_y')"));
  assert.ok(source.includes("t('properties.row.view_center_z')"));
  assert.ok(source.includes("t('properties.row.view_height')"));
  assert.ok(source.includes("t('properties.row.view_width')"));
  assert.ok(source.includes("t('properties.current.view_hint')"));
  assert.ok(!source.includes('properties.row.thickness'), 'Thickness is not a rendered row');
  assert.ok(!source.includes('properties.group.plot_style'), 'Plot style is not a rendered group');
  assert.ok(!source.includes('3D Visualization'), '3D Visualization is not a rendered group');
  assert.ok(!source.includes('Plot style'), 'Plot style is not rendered as a fake group');
  assert.ok(!source.includes('properties.row.ucs_icon_at_origin'));
  assert.ok(!source.includes('UCS per viewport'));
  assert.ok(!source.includes('UCS icon at origin'), 'unmodelled rows are not rendered as fake rows');
  assert.ok(!source.includes('properties.row.ucs_icon_at_origin'));
  // General rows follow AutoCAD 2024: Color, Layer, Linetype, Linetype scale,
  // Lineweight, Transparency; then View (Center X/Y/Z, Height, Width) and Misc.
  const order = [
    'properties.row.color',
    'properties.row.layer',
    'properties.row.linetype',
    'properties.row.linetype_scale',
    'properties.row.lineweight',
    'properties.row.transparency',
    'properties.group.view',
    'properties.row.view_center_x',
    'properties.row.view_center_y',
    'properties.row.view_center_z',
    'properties.row.view_height',
    'properties.row.view_width',
    'properties.group.misc',
  ].map(key => source.indexOf(`t('${key}')`));
  for (let i = 1; i < order.length; i += 1) {
    assert.ok(order[i - 1] >= 0 && order[i] > order[i - 1], `row order at index ${i}: ${order}`);
  }
  assert.ok(
    source.indexOf("t('properties.group.misc')") > source.indexOf("t('properties.group.general')"),
    'Misc follows General in the no-selection body',
  );
  assert.ok(
    source.indexOf("t('properties.group.view')") > source.indexOf("t('properties.group.general')")
      && source.indexOf("t('properties.group.view')") < source.indexOf("t('properties.group.misc')"),
    'View sits between General and Misc',
  );
  for (const [locale, key] of [
    [zh, 'properties.current.hint'], [en, 'properties.current.hint'],
    [zh, 'properties.group.general'], [en, 'properties.group.general'],
    [zh, 'properties.group.misc'], [en, 'properties.group.misc'],
    [zh, 'properties.row.linetype_scale'], [en, 'properties.row.linetype_scale'],
    [zh, 'properties.row.annotation_scale'], [en, 'properties.row.annotation_scale'],
    [zh, 'properties.row.ucs_icon'], [en, 'properties.row.ucs_icon'],
    [zh, 'properties.row.ucs_name'], [en, 'properties.row.ucs_name'],
    [zh, 'properties.value.yes'], [en, 'properties.value.yes'],
    [zh, 'properties.value.no'], [en, 'properties.value.no'],
    [zh, 'properties.current.misc_hint'], [en, 'properties.current.misc_hint'],
    [zh, 'properties.current.linetype_scale_invalid'], [en, 'properties.current.linetype_scale_invalid'],
    [zh, 'properties.group.view'], [en, 'properties.group.view'],
    [zh, 'properties.row.view_center_x'], [en, 'properties.row.view_center_x'],
    [zh, 'properties.row.view_center_y'], [en, 'properties.row.view_center_y'],
    [zh, 'properties.row.view_center_z'], [en, 'properties.row.view_center_z'],
    [zh, 'properties.row.view_height'], [en, 'properties.row.view_height'],
    [zh, 'properties.row.view_width'], [en, 'properties.row.view_width'],
    [zh, 'properties.current.view_hint'], [en, 'properties.current.view_hint'],
  ]) {
    assert.equal(typeof locale[key], 'string', key);
    assert.ok(locale[key].trim().length > 0, key);
  }
  assert.equal(en['properties.group.view'], 'View');
  assert.equal(en['properties.row.view_center_x'], 'Center X');
  assert.equal(en['properties.row.view_center_y'], 'Center Y');
  assert.equal(en['properties.row.view_center_z'], 'Center Z');
  assert.equal(en['properties.row.view_height'], 'Height');
  assert.equal(en['properties.row.view_width'], 'Width');
  // The omitted groups/rows are named honestly in the misc hint of both catalogs.
  for (const omitted of ['3D Visualization', 'Plot style', 'Thickness', 'UCS icon at origin', 'UCS per viewport']) {
    assert.ok(en['properties.current.misc_hint'].includes(omitted), omitted);
  }
  for (const omitted of ['三维可视化', '打印样式', '厚度', 'UCS 图标位于原点', 'UCS 每个视口']) {
    assert.ok(zh['properties.current.misc_hint'].includes(omitted), omitted);
  }
});
