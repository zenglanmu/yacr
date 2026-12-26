// The mechanical DisplayManager's Lights page (round 102).
//
// The page shows the document's two real light sources from `cad_display`:
// the directional light (the sun, `shadows.enabled/azimuth/elevation`) and the
// read-only camera headlight. Writes reuse the shipped `SHADOWS ON|OFF` and
// `SHADOWS SUN <azimuth> <elevation>` builders through the one command funnel.
// These tests import the pure helpers, read the shipped source and assert on
// the catalogs/stylesheets; they do not render React or touch a host.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  shadowsSunCommand,
  shadowsSunValues,
  shadowsToggleCommand,
} from '../src/domains/concept/display-panels.ts';
import { DISPLAY_COMMAND } from '../src/domains/concept/display.ts';
import {
  DISPLAY_MANAGER_DEFAULT_TAB,
  DISPLAY_MANAGER_TABS,
  nextDisplayManagerTab,
} from '../src/domains/mechanical/display-manager.ts';

const COMPONENT = 'domains/mechanical/DisplayLightsBody.tsx';
const MANAGER = 'domains/mechanical/MechanicalDisplayManager.tsx';
const MODEL = 'domains/mechanical/display-manager.ts';
const STORE = 'domains/mechanical/display-manager-store.ts';
const CSS = 'domains/mechanical/mechanical-display.css';
const DISPLAY_WIRE = 'domains/concept/display.ts';

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function withoutComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

test('Lights is a DisplayManager tab between Appearances and Cameras', () => {
  assert.equal(DISPLAY_MANAGER_DEFAULT_TAB, 'appearance');
  assert.deepEqual(
    DISPLAY_MANAGER_TABS.map(tab => tab.id),
    ['appearance', 'decals', 'lights', 'cameras', 'scenes', 'shadows', 'fog'],
  );
  const lightsIndex = DISPLAY_MANAGER_TABS.findIndex(tab => tab.id === 'lights');
  const camerasIndex = DISPLAY_MANAGER_TABS.findIndex(tab => tab.id === 'cameras');
  assert.ok(lightsIndex > 0, 'Lights follows Appearances');
  assert.ok(lightsIndex < camerasIndex, 'Lights precedes Cameras');
  assert.equal(
    DISPLAY_MANAGER_TABS.find(tab => tab.id === 'lights')?.labelKey,
    'mechanical.manager.lights',
  );
});

test('the keyboard model includes Lights in the wrap and Home/End cycle', () => {
  assert.equal(nextDisplayManagerTab('appearance', 'ArrowRight'), 'decals');
  assert.equal(nextDisplayManagerTab('decals', 'ArrowRight'), 'lights');
  assert.equal(nextDisplayManagerTab('lights', 'ArrowRight'), 'cameras');
  assert.equal(nextDisplayManagerTab('lights', 'ArrowLeft'), 'decals');
  assert.equal(nextDisplayManagerTab('decals', 'ArrowLeft'), 'appearance');
  assert.equal(nextDisplayManagerTab('cameras', 'ArrowLeft'), 'lights');
  assert.equal(nextDisplayManagerTab('fog', 'ArrowRight'), 'appearance');
  assert.equal(nextDisplayManagerTab('appearance', 'ArrowLeft'), 'fog');
  assert.equal(nextDisplayManagerTab('lights', 'Home'), 'appearance');
  assert.equal(nextDisplayManagerTab('lights', 'End'), 'fog');
});

test('the manager renders the dedicated Lights body under the shared style ancestors', async () => {
  const [manager, model, store] = await Promise.all([
    readModule(MANAGER),
    readModule(MODEL),
    readModule(STORE),
  ]);
  assert.match(manager, /import \{ DisplayLightsBody \} from '\.\/DisplayLightsBody\.tsx';/);
  assert.match(
    manager,
    /tab === 'lights' \? \([\s\S]*?<div className="concept-tray--default sw-display-manager__lights">\s*<div className="concept-tray__body">\s*<DisplayLightsBody \/>\s*<\/div>\s*<\/div>/,
  );
  assert.match(manager, /<DisplayLightsBody \/>/);
  assert.ok(model.includes("id: 'lights'"), 'the pure tab model declares Lights');
  assert.ok(
    store.includes('DISPLAY_MANAGER_TABS.find(entry => entry.id === tab)'),
    'hydration derives the legal tabs from the shared strip model',
  );
});

test('the Lights body reads the real cad_display record with the same refresh deps', async () => {
  const [component, wire] = await Promise.all([readModule(COMPONENT), readModule(DISPLAY_WIRE)]);
  assert.equal(DISPLAY_COMMAND, 'cad_display');
  assert.ok(wire.includes("export const DISPLAY_COMMAND = 'cad_display';"));
  assert.match(component, /import \{ invoke \} from '\.\.\/\.\.\/host\/invoke\.ts';/);
  assert.match(component, /import \{ readDisplay \} from '\.\.\/concept\/display\.ts';/);
  assert.match(component, /readDisplay\(invoke\)/);
  assert.match(component, /const documentLabel = shell\.status\?\.documentLabel \?\? null;/);
  assert.match(component, /const entityCount = shell\.status\?\.entityCount \?\? null;/);
  assert.match(component, /const commandCount = shell\.status\?\.commandLog\?\.length \?\? 0;/);
  assert.match(component, /const \[nonce, setNonce\] = useState\(0\);/);
  assert.match(component, /\[documentLabel, entityCount, commandCount, nonce\]/);
  assert.match(component, /readDisplay\(invoke\)\s*\.then\(answer => \{/);
  assert.match(component, /const reason = error instanceof Error \? error\.message : String\(error\);/);
  assert.match(component, /if \(documentLabel === null\)/);
});

test('the Lights body reuses the exact sun builders through the one command funnel', async () => {
  assert.equal(shadowsToggleCommand(true), 'SHADOWS ON');
  assert.equal(shadowsToggleCommand(false), 'SHADOWS OFF');
  assert.equal(shadowsSunCommand('90', '45'), 'SHADOWS SUN 90 45');
  assert.equal(shadowsSunCommand('359.9', '22.5'), 'SHADOWS SUN 359.9 22.5');
  assert.equal(shadowsSunCommand('360', '45'), null);
  assert.equal(shadowsSunCommand('90', '90.5'), null);
  assert.deepEqual(shadowsSunValues(' 90 ', ' 45 '), { azimuth: 90, elevation: 45 });
  assert.equal(shadowsSunValues('90', ''), null);

  const component = await readModule(COMPONENT);
  const code = withoutComments(component);
  for (const helper of ['shadowsToggleCommand', 'shadowsSunCommand', 'shadowsSunValues']) {
    assert.ok(code.includes(helper), `${helper} is reused from display-panels.ts`);
  }
  assert.match(code, /from '\.\.\/concept\/display-panels\.ts';/);
  assert.match(code, /shell\.runCommand\(shadowsToggleCommand\(event\.currentTarget\.checked\)\)/);
  assert.match(code, /const line = shadowsSunCommand\(azimuthText, elevationText\);/);
  assert.match(code, /shell\.runCommand\(line\);/);
  assert.match(code, /const valid = shadowsSunValues\(azimuthText, elevationText\) !== null;/);
  assert.equal(
    (code.match(/readDisplay\(invoke\)/g) ?? []).length,
    1,
    'the only host read is the shared cad_display read',
  );
  assert.doesNotMatch(code, /\binvoke\(/, 'no direct invoke call is added');
  assert.equal(code.includes('cad_command'), false, 'writes use shell.runCommand, not a second IPC');
  assert.equal(code.includes('SHADOWS '), false, 'command text comes from the shared helpers');
  assert.equal(code.includes('FOG '), false, 'the Lights page adds no Fog command');
  assert.equal((code.match(/runCommand\(/g) ?? []).length, 2, 'toggle and sun apply are the only writes');
  assert.equal(code.includes("runCommand('"), false, 'no literal command text is embedded');
});

test('the Lights body lists only the two real sources and keeps the headlight read-only', async () => {
  const component = await readModule(COMPONENT);
  const code = withoutComments(component);
  assert.match(code, /t\('mechanical\.lights\.directional'\)/);
  assert.match(code, /t\('mechanical\.lights\.headlight'\)/);
  assert.match(code, /t\('mechanical\.lights\.headlight_note'\)/);
  assert.match(code, /t\('mechanical\.lights\.always_on'\)/);
  assert.match(code, /const enabled = answer\?\.shadows\.enabled === true;/);
  assert.match(code, /const cast = answer\?\.shadows\.cast === true;/);
  assert.match(code, /const currentAzimuth = answer\?\.shadows\.azimuth \?\? 135;/);
  assert.match(code, /const currentElevation = answer\?\.shadows\.elevation \?\? 45;/);
  assert.match(code, /t\('concept\.shadows\.cast'\)/);
  assert.equal(
    (code.match(/className="concept-displaypanels__sectionTitle"/g) ?? []).length,
    2,
    'exactly two light sections: the sun and the camera headlight',
  );
  assert.equal(
    (code.match(/type="checkbox"/g) ?? []).length,
    1,
    'only the sun on/off control is a checkbox; the headlight has no control',
  );
  assert.equal(
    (code.match(/type="number"/g) ?? []).length,
    2,
    'only the sun azimuth and elevation fields exist',
  );
  assert.equal(code.includes('type="color"'), false, 'no colour field is invented');
  assert.equal(code.includes('shadowsCastCommand'), false, 'cast stays a read-only summary on Lights');
  assert.equal(code.includes('FOG'), false, 'no fog control is added');
  assert.doesNotMatch(code, /intensity|temperature/i, 'no intensity or colour temperature is invented');
});

test('the Lights body has explicit empty, invalid and host-refusal states', async () => {
  const component = await readModule(COMPONENT);
  const code = withoutComments(component);
  assert.match(code, /t\('mechanical\.lights\.no_document'\)/);
  assert.match(code, /t\('concept\.shadows\.invalid'\)/);
  assert.match(code, /t\('concept\.display\.error', \{ reason: state\.reason \}\)/);
  assert.ok(code.includes('role="alert"'), 'invalid input and read failures use the alert role');
  assert.match(code, /const refresh = \(\) => setNonce\(value => value \+ 1\);/);
  assert.match(code, /const available = shell\.canCommand\('SHADOWS'\);/);
  assert.match(code, /disabled=\{!available\}/);
  assert.match(code, /disabled=\{!valid \|\| !available\}/);
  assert.ok(code.includes('aria-live="polite"'), 'the status row announces updates');
});

test('the Lights body adds no storage, fetch or hard-coded copy', async () => {
  const component = await readModule(COMPONENT);
  const code = withoutComments(component);
  for (const banned of [
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'fetch(',
    '@tauri-apps',
    "'yacr.",
    'cad_command',
    'submitCommand(',
  ]) {
    assert.equal(code.includes(banned), false, `the Lights body must not add ${banned}`);
  }
  assert.doesNotMatch(code, /[\u4e00-\u9fff]/, 'the component carries no hard-coded Chinese copy');
});

test('both catalogs carry every Lights key and keep the same key set', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const keys = [
    'mechanical.manager.lights',
    'mechanical.lights.title',
    'mechanical.lights.hint',
    'mechanical.lights.directional',
    'mechanical.lights.headlight',
    'mechanical.lights.status',
    'mechanical.lights.on',
    'mechanical.lights.off',
    'mechanical.lights.use_sun',
    'mechanical.lights.always_on',
    'mechanical.lights.headlight_note',
    'mechanical.lights.no_document',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, `${key} is non-empty in both catalogs`);
  }
  assert.equal(zh['mechanical.manager.lights'], '灯光');
  assert.equal(en['mechanical.manager.lights'], 'Lights');
  assert.equal(zh['mechanical.lights.directional'], '方向光（太阳）');
  assert.equal(en['mechanical.lights.directional'], 'Directional Light (Sun)');
  assert.equal(zh['mechanical.lights.headlight'], '相机头灯');
  assert.equal(en['mechanical.lights.headlight'], 'Camera Headlight');
  assert.equal(zh['mechanical.lights.on'], '开启');
  assert.equal(en['mechanical.lights.on'], 'On');
  assert.equal(zh['mechanical.lights.off'], '关闭');
  assert.equal(en['mechanical.lights.off'], 'Off');
  for (const key of keys) {
    for (const value of [zh[key], en[key]]) {
      assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    }
  }
  for (const key of [
    'concept.shadows.azimuth',
    'concept.shadows.azimuth_label',
    'concept.shadows.elevation',
    'concept.shadows.elevation_label',
    'concept.shadows.apply',
    'concept.shadows.invalid',
    'concept.shadows.cast',
    'concept.display.error',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing reused key ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing reused key ${key}`);
  }
  const component = await readModule(COMPONENT);
  for (const match of withoutComments(component).matchAll(/\bt\('([^']+)'/g)) {
    const key = match[1];
    assert.equal(typeof zh[key], 'string', `zh-CN is missing literal key ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing literal key ${key}`);
  }
});

test('the Lights styles stay mechanical-scoped and cover the page wrapper', async () => {
  const css = await readModule(CSS);
  assert.ok(css.includes('.sw-display-manager__lights'), 'the Lights page wrapper is styled');
  assert.ok(
    /:root\[data-domain="mechanical"\] \.sw-display-manager__lights\b/.test(css),
    'the Lights rule is scoped to the mechanical domain',
  );
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = stripped
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
});

test('every changed Lights code file stays under the 1000-line ceiling', async () => {
  const files = [
    ['DisplayLightsBody.tsx', await readModule(COMPONENT)],
    ['MechanicalDisplayManager.tsx', await readModule(MANAGER)],
    ['display-manager.ts', await readModule(MODEL)],
    ['display-manager-store.ts', await readModule(STORE)],
    ['mechanical-display.css', await readModule(CSS)],
    ['mechanical-display-lights.test.ts', await readFile(
      new URL('./mechanical-display-lights.test.ts', import.meta.url),
      'utf8',
    )],
    ['mechanical-display-manager.test.ts', await readFile(
      new URL('./mechanical-display-manager.test.ts', import.meta.url),
      'utf8',
    )],
    ['mechanical-display-cameras.test.ts', await readFile(
      new URL('./mechanical-display-cameras.test.ts', import.meta.url),
      'utf8',
    )],
    ['mechanical-manager-drag.test.ts', await readFile(
      new URL('./mechanical-manager-drag.test.ts', import.meta.url),
      'utf8',
    )],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
