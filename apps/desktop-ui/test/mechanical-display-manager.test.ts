// The mechanical DisplayManager contracts (round 24, extended in round 42,
// display-page persistence in round 45, Cameras in round 97, Lights in round
// 102, Decals in round 115): one left-strip manager with Appearances, Decals,
// Lights, Cameras, Scenes, Shadows and Fog pages that reuse the shipped
// MaterialsBody, ScenesBody, DisplayBody and the real Lights and saved-view
// Cameras bodies, plus the explicit empty Decals body. These tests import the pure tab
// model and the page store (with injected storage fakes) and read the shipped
// source and catalogs; they do not render React or touch a host.
import test, { afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_MANAGER_TABS } from '../src/domains/mechanical/manager-tabs.ts';
import {
  DISPLAY_MANAGER_DEFAULT_TAB,
  DISPLAY_MANAGER_TABS,
  nextDisplayManagerTab,
} from '../src/domains/mechanical/display-manager.ts';
import {
  DISPLAY_MANAGER_PAGE_STORAGE_KEY,
  DISPLAY_MANAGER_PAGE_STORAGE_VERSION,
  displayManagerTabSnapshot,
  hydrateDisplayManagerTab,
  parseDisplayManagerTabStorage,
  reloadDisplayManagerTabForTests,
  resetDisplayManagerTab,
  setDisplayManagerTab,
  setDisplayManagerTabStorageForTests,
  subscribeDisplayManagerTab,
} from '../src/domains/mechanical/display-manager-store.ts';
import {
  MECHANICAL_MANAGER_STORAGE_KEY,
  mechanicalManagerSnapshot,
  resetMechanicalManager,
  setMechanicalManager,
  setMechanicalManagerStorageForTests,
} from '../src/domains/mechanical/manager-store.ts';
import { MECHANICAL_TASKPANE_ENTRIES } from '../src/domains/mechanical/taskpane.ts';
import {
  registerDomainUi,
  registerPluginUi,
  resetDomainUi,
  uiLayoutFor,
} from '../src/domains/ui/registry.ts';
import {
  commandAllowedInDomain,
  commandOwnerDomains,
} from '../src/commands/command-domains.ts';
import { CAMERAS_COMPONENT, COMPONENT, CSS, DECALS_COMPONENT, DOMAIN_TRAY, LIGHTS_COMPONENT, MODEL, SLOTS, STORE, TASKPANE, TASKPANE_VIEW, TRAY, TRAY_BODY, memoryStorage, physicalLines, withoutComments } from "./registers-left.ts";

test('the store hydrates at module load and keeps its snapshot API names', async () => {
  const store = withoutComments(await readModule(STORE));
  assert.match(store, /^hydrateDisplayManagerTab\(\);$/m, 'the module hydrates the stored page at load');
  assert.ok(
    store.lastIndexOf('hydrateDisplayManagerTab();') > store.indexOf('export function reloadDisplayManagerTabForTests('),
    'the module load hydrate is the closing statement',
  );
  assert.match(store, /export function hydrateDisplayManagerTab\(\): void/);
  assert.match(store, /export interface DisplayManagerTabSnapshot \{/);
  assert.ok(store.includes('readonly tab: DisplayManagerTab;'), 'the snapshot shape is unchanged');
  for (const exported of [
    'displayManagerTabSnapshot',
    'subscribeDisplayManagerTab',
    'setDisplayManagerTab',
    'resetDisplayManagerTab',
  ]) {
    assert.match(store, new RegExp(`export function ${exported}\\(`), `${exported} stays exported`);
  }
  const setBody = store.slice(
    store.indexOf('export function setDisplayManagerTab('),
    store.indexOf('export function resetDisplayManagerTab('),
  );
  assert.ok(setBody.length > 0, 'the setter body is present');
  assert.match(
    setBody,
    /if \(!DISPLAY_MANAGER_TABS\.some\(entry => entry\.id === tab\)\) return;\s*if \(tab === snapshot\.tab\) return;\s*persistTab\(tab\);\s*publish\(\{ tab \}\);/,
    'a real change persists, publishes and then notifies',
  );
  assert.equal(
    (setBody.match(/\bpersistTab\(/g) ?? []).length,
    1,
    'the setter has exactly one persist call after the no-op guards',
  );
});

test('the mechanical tray replaces the raw appearance panel with the DisplayManager', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'mechanical.display');
  assert.ok(panel, 'mechanical.display is in the mechanical tray');
  assert.equal(panel.titleKey, 'mechanical.manager.display');
  assert.equal(panel.kind, 'mechanicalDisplay');
  assert.equal(
    MECHANICAL_TRAY.some(entry => entry.id === 'mechanical.appearance'),
    false,
    'the old appearance manager id is gone',
  );
  assert.equal(
    MECHANICAL_TRAY.some(entry => entry.kind === 'materials'),
    false,
    'the raw materials panel is no longer a standalone mechanical tray entry',
  );
  const ids = MECHANICAL_TRAY.map(entry => entry.id);
  assert.equal(ids[ids.indexOf('mechanical.display') + 1], 'mechanical.instructor',
    'the DisplayManager keeps the appearance slot before Instructor');
});

test('the manager strip, slot union and tray dispatcher route mechanicalDisplay', async () => {
  const [tray, slots, body, domainTray] = await Promise.all([
    readModule(TRAY),
    readModule(SLOTS),
    readModule(TRAY_BODY),
    readModule(DOMAIN_TRAY),
  ]);

  assert.match(tray, /\{ id: 'mechanical\.display', titleKey: 'mechanical\.manager\.display', kind: 'mechanicalDisplay' \}/);
  assert.match(slots, /\| 'mechanicalDisplay'/);
  assert.match(body, /import \{ MechanicalDisplayManager \} from '\.\.\/mechanical\/MechanicalDisplayManager\.tsx';/);
  assert.match(body, /case 'mechanicalDisplay': return <MechanicalDisplayManager \/>;/);
  const displayTab = MECHANICAL_MANAGER_TABS.find(tab => tab.id === 'mechanical.display');
  assert.ok(displayTab, 'the DisplayManager is one of the real primary manager tabs');
  assert.equal(displayTab.labelKey, 'mechanical.manager.display');
  assert.equal(displayTab.icon, 'palette');
  assert.match(
    domainTray,
    /visibleManagerTabs\(hiddenManagerTabs\)/,
    'the strip renders the primary managers from the shared tab data',
  );
  assert.doesNotMatch(domainTray, /id: 'mechanical\.appearance'/, 'the old manager tab id is gone');
  assert.equal(
    MECHANICAL_MANAGER_TABS.some(tab => tab.id === 'mechanical.appearance'),
    false,
    'the old appearance manager id is gone from the tab data too',
  );
  assert.match(domainTray, /const activeId = managerEntries\.some\(entry => entry\.id === manager\) \|\| layout\.tray\.some\(panel => panel\.id === manager\) \? manager : primaryManagers\[0\]\?\.id;/);
});

test('the UI registry accepts the mechanicalDisplay tray kind and still rejects unknown kinds', () => {
  resetDomainUi();
  try {
    registerDomainUi('mechanical', { tray: MECHANICAL_TRAY });
    const panel = uiLayoutFor('mechanical').tray?.find(entry => entry.id === 'mechanical.display');
    assert.ok(panel, 'the registered mechanical tray keeps the DisplayManager');
    assert.equal(panel.kind, 'mechanicalDisplay');
    assert.throws(
      () => registerPluginUi({
        id: 'test.unknown-display-kind',
        domain: 'mechanical',
        tray: [{ id: 'test.bad', titleKey: 'mechanical.manager.display', kind: 'not-a-kind' }],
      }),
      /domain\.ui: patch test\.unknown-display-kind/,
      'the allowlist stays strict for unknown kinds',
    );
  } finally {
    resetDomainUi();
  }
});

test('the DisplayManager reads the session store and reuses every shipped body', async () => {
  const component = await readModule(COMPONENT);

  assert.match(component, /import \{ MaterialsBody \} from '\.\.\/concept\/MaterialsPanel\.tsx';/);
  assert.match(component, /import \{ ScenesBody \} from '\.\.\/concept\/ConceptScenesPanel\.tsx';/);
  assert.match(component, /import \{ DisplayBody \} from '\.\.\/ui\/tray-display-bodies\.tsx';/);
  assert.match(component, /import \{ DisplayCamerasBody \} from '\.\/DisplayCamerasBody\.tsx';/);
  assert.match(component, /import \{ DisplayDecalsBody \} from '\.\/DisplayDecalsBody\.tsx';/);
  assert.match(component, /import \{ DisplayLightsBody \} from '\.\/DisplayLightsBody\.tsx';/);
  assert.match(
    component,
    /import\s+(?:[A-Za-z_$][\w$]*\s*,\s*)?\{[^}]*\buseSyncExternalStore\b[^}]*\}\s*from 'react';/,
  );
  assert.match(component, /import\s*\{[^}]*\bdisplayManagerTabSnapshot\b[^}]*\}\s*from '\.\/display-manager-store\.ts';/);
  assert.match(component, /import\s*\{[^}]*\bsetDisplayManagerTab\b[^}]*\}\s*from '\.\/display-manager-store\.ts';/);
  assert.match(component, /import\s*\{[^}]*\bsubscribeDisplayManagerTab\b[^}]*\}\s*from '\.\/display-manager-store\.ts';/);
  assert.match(component, /useSyncExternalStore\(\s*subscribeDisplayManagerTab,/);
  assert.match(component, /displayManagerTabSnapshot\(\)\.tab/);
  assert.match(component, /setDisplayManagerTab\(next\)/);
  assert.match(component, /onClick=\{\(\) => setDisplayManagerTab\(entry\.id\)\}/);
  assert.match(component, /nextDisplayManagerTab\(tab, event\.key\)/, 'keyboard navigation uses the pure model');
  assert.match(component, /event\.preventDefault\(\);/, 'arrow/Home/End keys keep their strip semantics');
  assert.match(component, /tabRefs\.current\[next\]\?\.focus\(\);/, 'keyboard navigation moves focus to the new tab');
  assert.equal(
    component.includes('resetDisplayManagerTab'),
    false,
    'mount, unmount, hiding the manager or switching domain never clears the persisted page',
  );
  assert.equal(component.includes('useState'), false, 'the DisplayManager has no local tab state to reset on remount');
  assert.match(component, /role="tablist"/);
  assert.match(component, /role="tab"/);
  assert.match(component, /role="tabpanel"/);
  assert.match(component, /aria-selected=\{tab === entry\.id\}/);
  assert.match(component, /aria-controls=\{`sw-display-manager-panel-\$\{entry\.id\}`\}/);
  assert.match(component, /aria-labelledby=\{`sw-display-manager-tab-\$\{tab\}`\}/);
  assert.match(component, /tabIndex=\{tab === entry\.id \? 0 : -1\}/);
  assert.match(component, /tab === 'appearance' \? \(/);
  assert.match(component, /tab === 'lights' \? \([\s\S]*?<div className="concept-tray--default sw-display-manager__lights">\s*<div className="concept-tray__body">\s*<DisplayLightsBody \/>\s*<\/div>\s*<\/div>/);
  assert.match(component, /tab === 'decals' \? \(\s*<DisplayDecalsBody \/>/);
  assert.match(component, /tab === 'cameras' \? \(\s*<DisplayCamerasBody \/>/);
  assert.match(component, /tab === 'scenes' \? \(/);
  assert.match(component, /<MaterialsBody \/>/);
  assert.match(component, /<DisplayLightsBody \/>/);
  assert.match(component, /<DisplayDecalsBody \/>/);
  assert.match(component, /<DisplayCamerasBody \/>/);
  assert.match(component, /<ScenesBody \/>/);
  assert.match(component, /<DisplayBody part="shadows" \/>/);
  assert.match(component, /<DisplayBody part="fog" \/>/);
  assert.match(
    component,
    /<div className="concept-tray--default sw-display-manager__display">\s*<div className="concept-tray__body">\s*\{tab === 'shadows' \? <DisplayBody part="shadows" \/> : <DisplayBody part="fog" \/>\}\s*<\/div>\s*<\/div>/,
    'Shadows/Fog keep the concept tray style ancestors without changing global CSS',
  );
  assert.equal(
    component.includes('export function DisplayBody'),
    false,
    'Shadows/Fog are the shipped DisplayBody, not a copied implementation',
  );
  assert.doesNotMatch(component, /invoke\(|cad_command|runCommand\(|submitCommand\(/,
    'the DisplayManager adds no command or IPC call');
  assert.doesNotMatch(component, /localStorage|sessionStorage|indexedDB|fetch\(/,
    'the page selection is never stored or fetched');
  assert.doesNotMatch(component, /runAction\(|dispatchMessage|window\./,
    'the DisplayManager only switches local pages');
  assert.doesNotMatch(component, /[\u4e00-\u9fff]/, 'the component carries no hard-coded Chinese copy');
});

test('the page model adds no command, IPC or persistence', async () => {
  const model = await readModule(MODEL);
  assert.doesNotMatch(model, /invoke\(|cad_[a-z_]+|localStorage|sessionStorage|indexedDB|fetch\(|runCommand/);
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/, 'the model carries no hard-coded Chinese copy');
});

test('the Task Pane appearance entry and its Materials body stay unchanged', async () => {
  const entry = MECHANICAL_TASKPANE_ENTRIES.find(candidate => candidate.id === 'appearance');
  assert.ok(entry, 'the Task Pane still has its appearance entry');
  assert.equal(entry.kind, 'content');
  assert.equal(entry.content, 'appearance');
  assert.equal(entry.labelKey, 'mechanical.manager.appearance');
  const [taskpane, view] = await Promise.all([
    readModule(TASKPANE),
    readModule(TASKPANE_VIEW),
  ]);
  assert.match(taskpane, /labelKey: 'mechanical\.manager\.appearance'/);
  assert.match(view, /openContent === 'appearance' \?/);
  assert.match(view, /<MaterialsBody \/>/);
});

test('SCENE, SHADOWS and FOG are admitted in both concept and mechanical and refused elsewhere', () => {
  assert.deepEqual(commandOwnerDomains('SCENE'), ['concept', 'mechanical']);
  assert.equal(commandAllowedInDomain('SCENE', 'concept'), true);
  assert.equal(commandAllowedInDomain('SCENE', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('SCENE', 'cad2d'), false);
  assert.equal(commandAllowedInDomain('SCENE', 'bim'), false);
  assert.deepEqual(commandOwnerDomains('scene rename demo'), ['concept', 'mechanical']);
  for (const command of ['SHADOWS', 'FOG']) {
    assert.deepEqual(commandOwnerDomains(command), ['concept', 'mechanical'], command);
    assert.equal(commandAllowedInDomain(command, 'concept'), true, command);
    assert.equal(commandAllowedInDomain(command, 'mechanical'), true, command);
    assert.equal(commandAllowedInDomain(command, 'cad2d'), false, `${command} must not run in cad2d`);
    assert.equal(commandAllowedInDomain(command, 'bim'), false, `${command} must not run in bim`);
  }
  assert.deepEqual(commandOwnerDomains('shadows sun 90 45'), ['concept', 'mechanical']);
  assert.deepEqual(commandOwnerDomains('fog range 100 1000'), ['concept', 'mechanical']);
});

test('both catalogs carry the DisplayManager label and the reused page labels', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);

  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.manager.display'], '显示管理器');
  assert.equal(en['mechanical.manager.display'], 'DisplayManager');
  for (const key of [
    'mechanical.manager.appearance',
    'mechanical.manager.decals',
    'mechanical.manager.decals.empty',
    'mechanical.manager.lights',
    'mechanical.manager.cameras',
    'concept.panel.scenes',
    'concept.panel.shadows',
    'concept.panel.fog',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  }
  assert.equal(zh['mechanical.manager.cameras'], '相机');
  assert.equal(en['mechanical.manager.cameras'], 'Cameras');
  assert.equal(zh['mechanical.manager.decals'], '贴花');
  assert.equal(en['mechanical.manager.decals'], 'Decals');
  assert.equal(zh['mechanical.manager.decals.empty'], '尚未提供贴花列表。');
  assert.equal(en['mechanical.manager.decals.empty'], 'The decal list is not available yet.');
  assert.equal(zh['mechanical.manager.lights'], '灯光');
  assert.equal(en['mechanical.manager.lights'], 'Lights');
  for (const value of [zh['mechanical.manager.display'], en['mechanical.manager.display']]) {
    assert.ok(value.length > 0);
    assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    assert.doesNotMatch(value, /未实现|pending|宿主|host|not implemented/i);
  }
});

test('the DisplayManager stylesheet stays mechanical-scoped and self-contained', async () => {
  const css = await readModule(CSS);
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = stripped
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);

  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  for (const token of [
    '.sw-display-manager',
    '.sw-display-manager__tabs',
    '.sw-display-manager__tab',
    '.sw-display-manager__tab[aria-selected="true"]',
    '.sw-display-manager__tab:focus-visible',
    '.sw-display-manager__panel',
    '.sw-display-manager__appearance',
    '.sw-display-manager__display',
    '.sw-display-manager__lights',
    '.sw-display-manager__cameras',
    '.display-decals',
    '.display-decals__empty',
    '.sw-cameras__save',
    '.sw-cameras__list',
    '.sw-cameras__row',
    '.sw-cameras__confirm',
    '.sw-cameras__empty',
    '.concept-tray__body',
    '.concept-scenespanel',
    '.concept-materialsPanel',
    '.concept-displaypanels',
  ]) {
    assert.ok(stripped.includes(token), `${token} is styled`);
  }
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('the DisplayManager files stay under the code-file ceiling', async () => {
  const files = [
    ['MechanicalDisplayManager.tsx', await readModule(COMPONENT)],
    ['DisplayCamerasBody.tsx', await readModule(CAMERAS_COMPONENT)],
    ['DisplayDecalsBody.tsx', await readModule(DECALS_COMPONENT)],
    ['DisplayLightsBody.tsx', await readModule(LIGHTS_COMPONENT)],
    ['display-manager.ts', await readModule(MODEL)],
    ['display-manager-store.ts', await readModule(STORE)],
    ['mechanical-display.css', await readModule(CSS)],
    ['domains/mechanical/tray.ts', await readModule(TRAY)],
    ['domains/ui/DomainTray.tsx', await readModule(DOMAIN_TRAY)],
    ['domains/ui/tray-body.tsx', await readModule(TRAY_BODY)],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
