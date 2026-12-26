// The mechanical DisplayManager's Cameras page (round 97).
//
// The page lists the document's real saved named views from `cad_status.views`
// and reuses the shipped View Manager command builders and action controller.
// These tests import the pure helpers, read the shipped source and assert on
// the catalogs/stylesheets; they do not render React or touch a host.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  namedViewActionCommand,
  namedViewDeleteCommand,
  namedViewNameErrorKey,
  namedViewRestoreCommand,
  namedViewSaveCommand,
  namedViewSuccessKey,
} from '../src/cad/named-views.ts';
import { DISPLAY_MANAGER_TABS } from '../src/domains/mechanical/display-manager.ts';

const COMPONENT = 'domains/mechanical/DisplayCamerasBody.tsx';
const MANAGER = 'domains/mechanical/MechanicalDisplayManager.tsx';
const MODEL = 'domains/mechanical/display-manager.ts';
const STORE = 'domains/mechanical/display-manager-store.ts';
const CSS = 'domains/mechanical/mechanical-display.css';

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('the Cameras page reuses the exact quoted VIEW SAVE/RESTORE/DELETE grammar', () => {
  assert.equal(namedViewSaveCommand('  Plan View  '), 'VIEW SAVE "Plan View"');
  assert.equal(namedViewSaveCommand('My Camera'), 'VIEW SAVE "My Camera"');
  assert.equal(namedViewRestoreCommand('Level 1'), 'VIEW RESTORE "Level 1"');
  assert.equal(namedViewDeleteCommand('Sheet A'), 'VIEW DELETE "Sheet A"');
  assert.equal(namedViewActionCommand('save', 'Front View'), 'VIEW SAVE "Front View"');
  assert.equal(namedViewActionCommand('restore', 'Front View'), 'VIEW RESTORE "Front View"');
  assert.equal(namedViewActionCommand('delete', 'Front View'), 'VIEW DELETE "Front View"');
  assert.equal(namedViewSaveCommand('Plan "A"'), null);
  assert.equal(namedViewRestoreCommand('a\nb'), null);
  assert.equal(namedViewDeleteCommand(''), null);
  assert.equal(namedViewSuccessKey('save'), 'named_views.notice.saved');
  assert.equal(namedViewSuccessKey('restore'), 'named_views.notice.restored');
  assert.equal(namedViewSuccessKey('delete'), 'named_views.notice.deleted');
});

test('namedViewNameErrorKey rejects empty, control-character and quoted names', () => {
  assert.equal(namedViewNameErrorKey(''), 'named_views.error.name_required');
  assert.equal(namedViewNameErrorKey('   '), 'named_views.error.name_required');
  assert.equal(namedViewNameErrorKey('a\nb'), 'named_views.error.name_invalid');
  assert.equal(namedViewNameErrorKey('a\u007fb'), 'named_views.error.name_invalid');
  assert.equal(namedViewNameErrorKey('Plan "A"'), 'named_views.error.name_quote');
  assert.equal(namedViewNameErrorKey('  My Camera  '), null);
  assert.equal(namedViewNameErrorKey('Level 1'), null);
});

test('the Cameras page is one DisplayManager tab rendered with the reused body', async () => {
  assert.deepEqual(
    DISPLAY_MANAGER_TABS.map(tab => tab.id),
    ['appearance', 'decals', 'lights', 'cameras', 'scenes', 'shadows', 'fog'],
  );
  assert.equal(
    DISPLAY_MANAGER_TABS.find(tab => tab.id === 'cameras')?.labelKey,
    'mechanical.manager.cameras',
  );
  const [manager, model, store] = await Promise.all([
    readModule(MANAGER),
    readModule(MODEL),
    readModule(STORE),
  ]);
  assert.match(manager, /tab === 'cameras' \? \(\s*<DisplayCamerasBody \/>/);
  assert.match(manager, /import \{ DisplayCamerasBody \} from '\.\/DisplayCamerasBody\.tsx';/);
  assert.ok(model.includes("id: 'cameras'"), 'the pure tab model declares Cameras');
  assert.ok(
    store.includes('DISPLAY_MANAGER_TABS.find(entry => entry.id === tab)'),
    'hydration derives the legal tabs from the shared strip model',
  );
});

test('the Cameras body reads real views and reuses the named-view controller', async () => {
  const component = await readModule(COMPONENT);
  assert.match(component, /const views: readonly CadViewStatus\[\] = shell\.status\?\.views \?\? \[\];/);
  assert.ok(component.includes("import type { CadViewStatus } from '../../cad/cad-status.ts';"));
  assert.match(
    component,
    /import \{ useNamedViewActionController \} from '\.\.\/\.\.\/cad\/use-named-view-actions\.ts';/,
  );
  assert.match(component, /from '\.\.\/\.\.\/cad\/named-views\.ts';/);
  for (const helper of [
    'namedViewNameErrorKey',
    'namedViewPointText',
    'namedViewSpaceKey',
    'namedViewSuccessKey',
  ]) {
    assert.ok(component.includes(helper), `${helper} is reused from named-views.ts`);
  }
  assert.match(component, /controller\.submit\('save', name\)/);
  assert.match(component, /controller\.submit\('restore', viewName\)/);
  assert.match(component, /controller\.submit\('delete', target\)/);
  assert.match(component, /views\.map\(view => \{/);
  assert.match(component, /view\.camera \?\? null/);
  assert.match(component, /namedViewPointText\(camera\.eye\)/);
  assert.match(component, /namedViewPointText\(camera\.target\)/);
  assert.match(component, /namedViewSpaceKey\(view\.space\)/);
  assert.match(component, /named_views\.kind\.3d/);
  assert.match(component, /named_views\.kind\.2d/);
  assert.match(component, /namedViewSuccessKey\(outcome\.action\)/);
});

test('the page adds no IPC, storage or command token and no hard-coded copy', async () => {
  const component = await readModule(COMPONENT);
  for (const banned of [
    'invoke(',
    'cad_command',
    'runCommand(',
    'submitCommand(',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'fetch(',
    "'yacr.",
  ]) {
    assert.equal(component.includes(banned), false, `the Cameras body must not add ${banned}`);
  }
  assert.equal(component.includes('useNamedViewActionController()'), true);
  assert.doesNotMatch(component, /[\u4e00-\u9fff]/, 'the component carries no hard-coded Chinese copy');
});

test('failures show host words verbatim, busy disables actions and empty states are explicit', async () => {
  const component = await readModule(COMPONENT);
  assert.match(component, /t\('named_views\.error\.failed', \{ reason: failure\.detail \}\)/);
  assert.ok(component.includes('role="alert"'), 'failures use the alert role');
  assert.ok(component.includes('role="status"'), 'success notices use the status role');
  assert.match(component, /disabled=\{busy \|\| !hasDocument\}/);
  assert.match(component, /disabled=\{busy \|\| !hasDocument \|\| nameErrorKey !== null\}/);
  assert.match(component, /const rowDisabled = busy \|\| !hasDocument \|\| rowNameError !== null;/);
  assert.match(component, /disabled=\{rowDisabled\}/);
  assert.match(component, /disabled=\{busy\}/);
  assert.match(component, /data-empty="no-document">\{t\('named_views\.no_document'\)\}/);
  assert.match(component, /data-empty="no-views">\{t\('mechanical\.cameras\.empty'\)\}/);
  assert.match(component, /aria-label=\{t\('mechanical\.cameras\.list_label'\)\}/);
  assert.match(component, /named_views\.delete_confirm/);
  assert.match(component, /named_views\.set_current/);
  assert.match(component, /named_views\.delete/);
});

test('both catalogs carry every Cameras key and keep the same key set', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const key of [
    'mechanical.manager.cameras',
    'mechanical.cameras.list_label',
    'mechanical.cameras.empty',
    'mechanical.cameras.name_label',
    'mechanical.cameras.name_placeholder',
    'mechanical.cameras.save',
    'mechanical.cameras.camera_summary',
    'mechanical.cameras.no_camera',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, `${key} is non-empty in both catalogs`);
  }
  assert.equal(zh['mechanical.manager.cameras'], '相机');
  assert.equal(en['mechanical.manager.cameras'], 'Cameras');
  const component = await readModule(COMPONENT);
  for (const match of component.matchAll(/\bt\('([^']+)'/g)) {
    const key = match[1];
    assert.equal(typeof zh[key], 'string', `zh-CN is missing literal key ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing literal key ${key}`);
  }
  for (const key of [
    'named_views.kind.2d',
    'named_views.kind.3d',
    'named_views.space.model',
    'named_views.space.paper',
    'named_views.space.block',
    'named_views.projection.orthographic',
    'named_views.projection.perspective',
    'named_views.notice.saved',
    'named_views.notice.restored',
    'named_views.notice.deleted',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  }
});

test('the Cameras styles stay mechanical-scoped and cover every page class', async () => {
  const [css, component] = await Promise.all([readModule(CSS), readModule(COMPONENT)]);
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
  const classes = new Set([...component.matchAll(/className="([^"]+)"/g)]
    .flatMap(match => match[1].split(/\s+/))
    .filter(token => token.startsWith('sw-')));
  assert.ok(classes.has('sw-display-manager__cameras'), 'the page root class is used');
  assert.ok(classes.has('sw-cameras__list'), 'the list class is used');
  for (const token of classes) {
    assert.ok(stripped.includes(`.${token}`), `.${token} is styled`);
  }
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
});

test('every changed Cameras code file stays under the 1000-line ceiling', async () => {
  const files = [
    ['DisplayCamerasBody.tsx', await readModule(COMPONENT)],
    ['MechanicalDisplayManager.tsx', await readModule(MANAGER)],
    ['display-manager.ts', await readModule(MODEL)],
    ['display-manager-store.ts', await readModule(STORE)],
    ['mechanical-display.css', await readModule(CSS)],
    ['mechanical-display-cameras.test.ts', await readFile(
      new URL('./mechanical-display-cameras.test.ts', import.meta.url),
      'utf8',
    )],
    ['mechanical-display-manager.test.ts', await readFile(
      new URL('./mechanical-display-manager.test.ts', import.meta.url),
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
