// Shadows / Fog / Soften Edges panels: the pure command builders, the real
// wiring in the tray bodies, the honest disabled official controls, the
// stylesheet metrics and the bilingual copy. Node tests have no DOM, so the
// component assertions are structural scans of the source text.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

import {
  fogColorCommand,
  fogColorHex,
  fogRangeCommand,
  fogRangeValues,
  fogToggleCommand,
  parsePanelNumber,
  shadowsCastCommand,
  shadowsSunCommand,
  shadowsSunValues,
  shadowsToggleCommand,
  softenAngleValue,
  softenEdgesCommand,
} from '../src/domains/concept/display-panels.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);
const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 3, empty: false, rows: [], mixedKeys: [] },
};

test('the Shadows builders cover the real ON/OFF, CAST and SUN grammar', () => {
  assert.equal(shadowsToggleCommand(true), 'SHADOWS ON');
  assert.equal(shadowsToggleCommand(false), 'SHADOWS OFF');
  assert.equal(shadowsCastCommand(true), 'SHADOWS CAST ON');
  assert.equal(shadowsCastCommand(false), 'SHADOWS CAST OFF');
  assert.equal(shadowsSunCommand('135', '45'), 'SHADOWS SUN 135 45');
  assert.equal(shadowsSunCommand('359.9', '22.5'), 'SHADOWS SUN 359.9 22.5');
  assert.equal(shadowsSunCommand('0', '90'), 'SHADOWS SUN 0 90');
  assert.equal(shadowsSunCommand('360', '45'), null);
  assert.equal(shadowsSunCommand('-1', '45'), null);
  assert.equal(shadowsSunCommand('90', '-1'), null);
  assert.equal(shadowsSunCommand('90', '90.5'), null);
  assert.equal(shadowsSunCommand('', '45'), null);
  assert.equal(shadowsSunCommand('abc', '45'), null);
  assert.deepEqual(shadowsSunValues(' 90 ', ' 45 '), { azimuth: 90, elevation: 45 });
  assert.equal(shadowsSunValues('90', ''), null);
});

test('the Fog builders validate the range and parse the colour picker value', () => {
  assert.equal(fogToggleCommand(true), 'FOG ON');
  assert.equal(fogToggleCommand(false), 'FOG OFF');
  assert.equal(fogRangeCommand('100', '1000'), 'FOG RANGE 100 1000');
  assert.equal(fogRangeCommand('0', '0.5'), 'FOG RANGE 0 0.5');
  assert.equal(fogRangeCommand('-1', '10'), null);
  assert.equal(fogRangeCommand('100', '100'), null);
  assert.equal(fogRangeCommand('100', '50'), null);
  assert.equal(fogRangeCommand('', '50'), null);
  assert.equal(fogRangeCommand('abc', '50'), null);
  assert.deepEqual(fogRangeValues(' 5 ', ' 50 '), { start: 5, end: 50 });
  assert.equal(fogColorHex([9, 8, 7]), '#090807');
  assert.equal(fogColorHex([200, 210, 220]), '#c8d2dc');
  assert.equal(fogColorCommand('#ff8000'), 'FOG COLOR 255 128 0');
  assert.equal(fogColorCommand('#000000'), 'FOG COLOR 0 0 0');
  assert.equal(fogColorCommand('#fff'), null);
  assert.equal(fogColorCommand('ff8000'), null);
  assert.equal(fogColorCommand('#gggggg'), null);
});

test('the Soften builder keeps 0..180 and dispatches the typed angle', () => {
  assert.equal(softenEdgesCommand('20'), 'SOFTENEDGES 20');
  assert.equal(softenEdgesCommand('0'), 'SOFTENEDGES 0');
  assert.equal(softenEdgesCommand('22.5'), 'SOFTENEDGES 22.5');
  assert.equal(softenEdgesCommand('180'), 'SOFTENEDGES 180');
  assert.equal(softenEdgesCommand('181'), null);
  assert.equal(softenEdgesCommand('-1'), null);
  assert.equal(softenEdgesCommand('abc'), null);
  assert.equal(softenEdgesCommand(''), null);
  assert.equal(softenAngleValue(' 20 '), 20);
  assert.equal(parsePanelNumber('   '), null);
  assert.equal(parsePanelNumber('12.5'), 12.5);
});

test('every built line is admitted by the shared front-end gate', () => {
  for (const line of [
    shadowsToggleCommand(true),
    shadowsCastCommand(false),
    shadowsSunCommand('90', '45') ?? '',
    fogToggleCommand(true),
    fogRangeCommand('100', '1000') ?? '',
    fogColorCommand('#c8d2dc') ?? '',
    softenEdgesCommand('20') ?? '',
  ]) {
    assert.notEqual(line, '');
    assert.deepEqual(admitCommandText(line, { status: LOADED }), {
      kind: 'admitted',
      command: line,
      reasonKey: null,
    });
  }
});

test('the panels commit drafts on blur, Enter or Apply, never on every slider step', async () => {
  const source = await readModule('domains/ui/tray-display-bodies.tsx');
  // Slider/field changes only move local draft text.
  assert.match(source, /onChange=\{event => setAzimuth\(event\.currentTarget\.value\)\}/);
  assert.match(source, /onChange=\{event => setElevation\(event\.currentTarget\.value\)\}/);
  assert.match(source, /onChange=\{event => setStart\(event\.currentTarget\.value\)\}/);
  assert.match(source, /onChange=\{event => setEnd\(event\.currentTarget\.value\)\}/);
  assert.match(source, /onChange=\{event => setAngle\(event\.currentTarget\.value\)\}/);
  // One commit path each, reached by blur, Enter and the Apply button.
  assert.match(source, /onBlur=\{commitSun\}/);
  assert.match(source, /onBlur=\{commitRange\}/);
  assert.match(source, /onBlur=\{commitAngle\}/);
  assert.match(source, /onKeyDown=\{commitOnEnter\}/);
  assert.match(source, /onClick=\{commitSun\}/);
  assert.match(source, /onClick=\{commitRange\}/);
  assert.match(source, /onClick=\{commitAngle\}/);
  assert.match(source, /event\.key === 'Enter'/);
  // Committing the unchanged draft is a no-op instead of a redundant write.
  assert.match(source, /values\.azimuth === currentAzimuth && values\.elevation === currentElevation/);
  assert.match(source, /values\.start === currentStart && values\.end === currentEnd/);
  // No component-side command templates bypass the pure builders.
  assert.doesNotMatch(source, /SHADOWS SUN \$\{/);
  assert.doesNotMatch(source, /FOG RANGE \$\{/);
  assert.doesNotMatch(source, /SOFTENEDGES \$\{/);
  // The colour picker is a real dispatch through the builder.
  assert.match(source, /const line = fogColorCommand\(event\.currentTarget\.value\)/);
  assert.match(source, /if \(line !== null && available\)/);
});

test('official-only controls are disabled with a neutral title and no fake values', async () => {
  const source = await readModule('domains/ui/tray-display-bodies.tsx');
  // The disabled helpers never carry a checked/value claim.
  assert.match(source, /defaultChecked=\{false\} disabled/);
  assert.match(source, /defaultValue=""[\s\S]*placeholder="—"/);
  assert.match(source, /title=\{title\}[\s\S]*aria-disabled="true"/);
  // Shadows: time/date/light/dark rows and the four official checkboxes.
  assert.equal((source.match(/<DisabledSliderRow /g) ?? []).length, 4);
  for (const key of [
    'concept.shadows.time',
    'concept.shadows.date',
    'concept.shadows.light',
    'concept.shadows.dark',
    'concept.shadows.use_sun',
    'concept.shadows.on_faces',
    'concept.shadows.on_ground',
    'concept.shadows.from_edges',
  ]) {
    assert.ok(source.includes(`t('${key}')`), key);
  }
  // Fog: the percentage slider is disabled; the background-colour checkbox too.
  assert.ok(source.includes("t('concept.fog.percent')"));
  assert.ok(source.includes("t('concept.fog.use_background')"));
  // Soften: Smooth normals / Soften coplanar have no command behind them.
  assert.ok(source.includes("t('concept.soften.smooth_normals')"));
  assert.ok(source.includes("t('concept.soften.soften_coplanar')"));
  // Neutral titles come from the concept catalog, not a dev sentence.
  assert.match(source, /t\('concept\.shadows\.unavailable'\)/);
  assert.match(source, /t\('concept\.fog\.unavailable'\)/);
  assert.match(source, /t\('concept\.soften\.unavailable'\)/);
  // Real controls stay wired to the existing command gates.
  assert.match(source, /shell\.canCommand\('SOFTENEDGES'\)/);
  assert.match(source, /hasSelection/);
});

test('existing loading/failure/no-document copy and roles remain', async () => {
  const source = await readModule('domains/ui/tray-display-bodies.tsx');
  assert.match(source, /role="alert"/);
  assert.match(source, /t\('concept\.display\.error', \{ reason: state\.reason \}\)/);
  assert.match(source, /concept\.shadows\.no_document/);
  assert.match(source, /concept\.fog\.no_document/);
  assert.match(source, /t\('concept\.soften\.no_document'\)/);
  assert.match(source, /t\('concept\.soften\.no_selection'\)/);
  assert.match(source, /role="status"/);
  // The panel still only asks the one read; no new IPC name is invented.
  assert.match(source, /readDisplay\(invoke\)/);
  assert.doesNotMatch(source, /invoke\(\s*['"]/);
});

test('the panel stylesheet keeps the reference metrics and scopes to the tray body', async () => {
  const fixture = JSON.parse(await readFile(
    new URL('./fixtures/concept-display-panels.json', import.meta.url),
    'utf8',
  ));
  const css = await readModule('domains/concept/concept-display-panels.css');
  const scope = '.concept-tray--default .concept-tray__body .concept-displaypanels';
  assert.ok(css.includes(scope));
  assert.ok(css.includes(`gap: ${fixture.panel.gap}px;`));
  assert.ok(css.includes(`font-size: ${fixture.panel.fontSize}px;`));
  assert.ok(css.includes(`color: ${fixture.panel.textColor};`));
  assert.ok(css.includes(`gap: ${fixture.row.gap}px;`));
  assert.ok(css.includes(`flex: 0 0 ${fixture.row.labelWidth}px;`));
  assert.ok(css.includes(`border-top: 1px solid ${fixture.section.border};`));
  assert.ok(css.includes(`flex: 0 0 ${fixture.field.width}px;`));
  assert.ok(css.includes(`width: ${fixture.field.width}px;`));
  assert.ok(css.includes(`height: ${fixture.field.height}px;`));
  assert.ok(css.includes(`background: ${fixture.field.background};`));
  assert.ok(css.includes(`border: 1px solid ${fixture.field.border};`));
  assert.ok(css.includes(`accent-color: ${fixture.slider.accent};`));
  assert.ok(css.includes(`height: ${fixture.slider.height}px;`));
  assert.ok(css.includes(`width: ${fixture.checkbox.size}px;`));
  assert.ok(css.includes(`opacity: ${fixture.disabledOpacity};`));
  assert.ok(css.includes(`background: ${fixture.disabledFieldBackground};`));
  assert.ok(css.includes(`color: ${fixture.disabledFieldColor};`));
  assert.ok(css.includes(`width: ${fixture.colorSwatch.width}px;`));
  assert.ok(css.includes(`height: ${fixture.colorSwatch.height}px;`));
  assert.ok(css.includes(`min-height: ${fixture.applyMinHeight}px;`));
  assert.doesNotMatch(css, /url\(|data:image|SketchUp|Trimble/i, 'no copied reference image');
  // Loaded from the display bodies module, not the shared stylesheet entry.
  const source = await readModule('domains/ui/tray-display-bodies.tsx');
  assert.match(source, /import '\.\.\/concept\/concept-display-panels\.css';/);
});

test('the new panel copy is bilingual, neutral and free of development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'concept.shadows.azimuth_label',
    'concept.shadows.elevation_label',
    'concept.shadows.sun_group',
    'concept.shadows.lighting_group',
    'concept.shadows.time',
    'concept.shadows.date',
    'concept.shadows.light',
    'concept.shadows.dark',
    'concept.shadows.use_sun',
    'concept.shadows.display_group',
    'concept.shadows.on_faces',
    'concept.shadows.on_ground',
    'concept.shadows.from_edges',
    'concept.shadows.unavailable',
    'concept.fog.distance_group',
    'concept.fog.percent',
    'concept.fog.color_group',
    'concept.fog.use_background',
    'concept.fog.unavailable',
    'concept.soften.unavailable',
    'concept.soften.degrees',
    'concept.soften.smooth_normals',
    'concept.soften.soften_coplanar',
    'concept.soften.no_selection',
  ];
  const devCopy = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bpending\b|宿主|\bhost\b/i;
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].length > 0, `zh empty ${key}`);
    assert.ok(en[key].length > 0, `en empty ${key}`);
    assert.doesNotMatch(zh[key], devCopy, `zh ${key}`);
    assert.doesNotMatch(en[key], devCopy, `en ${key}`);
  }
  assert.match(zh['concept.soften.degrees'], /\{value\}/);
  assert.match(en['concept.soften.degrees'], /\{value\}/);
  // The existing read-failure, invalid-input and no-document sentences survive.
  assert.equal(zh['concept.display.error'], '显示设置读取失败：{reason}');
  assert.equal(en['concept.display.error'], 'The display settings read failed: {reason}');
  assert.equal(zh['concept.shadows.invalid'], '方位角须为 0-360，高度角须为 0-90');
  assert.equal(en['concept.fog.invalid'], 'Start must be 0 or more and less than the end distance');
  assert.equal(zh['concept.soften.no_document'], '打开图纸后才能柔化边线');
  assert.equal(en['concept.soften.no_document'], 'Open a drawing to soften edges');
  // Every shadows/fog/soften key that already exists stays bilingual too.
  for (const prefix of ['concept.shadows.', 'concept.fog.', 'concept.soften.']) {
    for (const key of Object.keys(zh).filter(name => name.startsWith(prefix))) {
      assert.equal(typeof en[key], 'string', `en missing ${key}`);
      assert.doesNotMatch(zh[key], devCopy, `zh ${key}`);
      assert.doesNotMatch(en[key], devCopy, `en ${key}`);
    }
  }
});
