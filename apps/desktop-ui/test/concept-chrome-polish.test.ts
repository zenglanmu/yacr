// Round 131 chrome polish: Shift+S focuses the title-bar search box and a
// pending coalesced tray-position save is flushed on page hide/unload/teardown.
//
// Plain Node: no DOM library. The shortcut resolver and tray flush host are
// exercised directly; the React wiring is pinned by source assertions.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import { conceptShortcut, isConceptSearchShortcut } from '../src/domains/concept/shortcuts.ts';
import {
  CONCEPT_DEFAULT_SHORTCUTS,
  CONCEPT_SHIFTED_SHORTCUTS,
  CONCEPT_SHORTCUTS,
  defaultCommandForKey,
} from '../src/domains/concept/shortcut-defaults.ts';
import {
  resetConceptShortcutStoreForTests,
  setConceptShortcutStorageForTests,
  shortcutCommandForKey,
} from '../src/domains/concept/shortcut-overrides.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import {
  conceptTrayLayoutSnapshot,
  createConceptTray,
  floatingConceptTrayPanelPosition,
  floatConceptTrayPanel,
  installConceptTrayPersistenceFlush,
  reloadConceptTrayLayoutFromStorage,
  resetConceptTrayPanels,
  setConceptTrayFloatingPanelPosition,
  setConceptTrayPosition,
} from '../src/domains/concept/tray-layout.ts';
import {
  CONCEPT_TRAY_LAYOUT_STORAGE_KEY,
  resetConceptTrayStorageForTests,
  setConceptTrayStorageForTests,
} from '../src/domains/concept/tray-storage.ts';

const KEY = CONCEPT_TRAY_LAYOUT_STORAGE_KEY;
const IDS = CONCEPT_TRAY.map(panel => panel.id);
const MODIFIED_FILES = [
  'domains/concept/ConceptShortcuts.tsx',
  'domains/concept/ConceptShortcutsPage.tsx',
  'domains/concept/ShortcutsCommandList.tsx',
  'domains/concept/ShortcutsSidePanel.tsx',
  'domains/concept/shortcuts.ts',
  'components/InfoCenter.tsx',
  'domains/concept/tray-layout.ts',
  'domains/concept/ConceptToolbarsDialog.tsx',
  'domains/concept/useToolbarsDialogState.ts',
  'domains/concept/ToolbarsDialogList.tsx',
  'domains/concept/ToolbarsDialogEditor.tsx',
  'domains/concept/EntityInfoPanel.tsx',
  'domains/concept/useEntityInfoData.ts',
  'domains/concept/EntityInfoFields.tsx',
  'domains/concept/EntityInfoControls.tsx',
  'domains/concept/TagsPanelToolbar.tsx',
  'domains/concept/TagsPanelNotice.tsx',
  'domains/concept/TagsPanelHeader.tsx',
  'domains/concept/TagsPanelList.tsx',
  'domains/concept/ManageTraysDialog.tsx',
  'domains/concept/useManageTraysState.ts',
  'domains/concept/ManageTraysChrome.tsx',
  'domains/concept/ManageTraysList.tsx',
  'domains/concept/ManageTraysDock.tsx',
  'domains/concept/ManageTraysPanels.tsx',
  'domains/concept/ConceptSceneTabs.tsx',
  'domains/concept/useSceneTabsData.ts',
  'domains/concept/SceneTabStrip.tsx',
  'domains/concept/ConceptCustomTrays.tsx',
  'domains/concept/useCustomTrayMenu.ts',
  'domains/concept/ConceptDockedTrays.tsx',
  'domains/concept/useDockedTrayMenu.ts',
  'domains/concept/CustomTrayPanel.tsx',
  'domains/concept/CustomTrayMenu.tsx',
  'domains/concept/ConceptModelInfoUnitsPage.tsx',
  'domains/concept/ConceptPreferencesDialog.tsx',
  'domains/concept/useConceptPreferencesDialog.ts',
  'domains/concept/ConceptPreferencesPageContent.tsx',
  'domains/concept/ConceptPreferencesDrawingPage.tsx',
  'domains/concept/DrawingPreferencesGrid.tsx',
  'domains/concept/DrawingPreferencesHelpers.tsx',
  'domains/concept/DrawingPreferencesSelection.tsx',
  'domains/concept/DrawingPreferencesPointer.tsx',
  'domains/concept/DefaultTrayPanelList.tsx',
  'domains/concept/DefaultTrayShell.tsx',
  'domains/concept/useDefaultTrayMenu.ts',
  'domains/concept/useScenesPlayback.ts',
  'domains/concept/useScenePanelMenu.ts',
  'domains/concept/useScenePanelRename.ts',
  'domains/concept/useScenesPanelData.ts',
  'domains/concept/useSceneTabMenu.ts',
  'domains/concept/ConceptScenesPanel.tsx',
  'domains/concept/useFloatingTrayMenu.ts',
];
const BRAND = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bstub\b/i;

function cleanup() {
  setConceptShortcutStorageForTests(undefined);
  resetConceptShortcutStoreForTests();
  resetConceptTrayStorageForTests();
  resetConceptTrayPanels();
}

beforeEach(cleanup);
afterEach(cleanup);

function createStorage() {
  const data = new Map();
  const calls = { get: [], set: [], remove: [] };
  return {
    data,
    calls,
    getItem(key) {
      calls.get.push(key);
      return data.has(key) ? data.get(key) : null;
    },
    setItem(key, value) {
      calls.set.push([key, value]);
      data.set(key, String(value));
    },
    removeItem(key) {
      calls.remove.push(key);
      data.delete(key);
    },
  };
}

function createEventHost() {
  const listeners = new Map();
  const calls = { added: [], removed: [] };
  return {
    listeners,
    calls,
    addEventListener(type, listener) {
      calls.added.push(type);
      const set = listeners.get(type) ?? new Set();
      set.add(listener);
      listeners.set(type, set);
    },
    removeEventListener(type, listener) {
      calls.removed.push(type);
      const set = listeners.get(type);
      if (set) set.delete(listener);
    },
    dispatch(type) {
      const set = listeners.get(type);
      if (!set) return;
      for (const listener of [...set]) listener();
    },
    count(type) {
      const set = listeners.get(type);
      return set ? set.size : 0;
    },
  };
}

test('Shift+S resolves to search focus without joining the default command table', () => {
  setConceptShortcutStorageForTests(null);
  resetConceptShortcutStoreForTests();

  assert.equal(defaultCommandForKey('Shift+S'), null);
  assert.equal(Object.prototype.hasOwnProperty.call(CONCEPT_DEFAULT_SHORTCUTS, 'Shift+S'), false);
  assert.equal(shortcutCommandForKey('Shift+S'), null);
  assert.equal(CONCEPT_SHORTCUTS.s, 'SCALE');
  assert.equal(Object.prototype.hasOwnProperty.call(CONCEPT_SHIFTED_SHORTCUTS, 's'), false);

  assert.deepEqual(conceptShortcut({ key: 'S', shiftKey: true }), { kind: 'search' });
  assert.deepEqual(conceptShortcut({ key: 's', shiftKey: true }), { kind: 'search' });
  assert.equal(isConceptSearchShortcut({ key: 'S', shiftKey: true }), true);
  assert.equal(isConceptSearchShortcut({ key: 's', shiftKey: true }), true);

  // Plain S (including Caps Lock's uppercase key without Shift) still scales,
  // and Shift+Z keeps its FIT mapping.
  assert.deepEqual(conceptShortcut({ key: 's' }), { kind: 'command', command: 'SCALE' });
  assert.deepEqual(conceptShortcut({ key: 'S' }), { kind: 'command', command: 'SCALE' });
  assert.deepEqual(conceptShortcut({ key: 's', shiftKey: false }), { kind: 'command', command: 'SCALE' });
  assert.deepEqual(conceptShortcut({ key: 'Z', shiftKey: true }), { kind: 'command', command: 'FIT' });

  // A tool stays active while the search chord is pressed.
  assert.deepEqual(conceptShortcut({ key: 'S', shiftKey: true }, { toolActive: true }), { kind: 'search' });
});

test('Shift+S declines modifiers, IME and keyboard-owning contexts', () => {
  setConceptShortcutStorageForTests(null);
  resetConceptShortcutStoreForTests();
  const chord = { key: 'S', shiftKey: true };

  assert.equal(isConceptSearchShortcut({ ...chord, ctrlKey: true }), false);
  assert.equal(isConceptSearchShortcut({ ...chord, metaKey: true }), false);
  assert.equal(isConceptSearchShortcut({ ...chord, altKey: true }), false);
  assert.equal(isConceptSearchShortcut({ ...chord, isComposing: true }), false);
  assert.equal(isConceptSearchShortcut({ ...chord, keyCode: 229 }), false);
  assert.equal(isConceptSearchShortcut({ key: 'S', shiftKey: false }), false);
  assert.equal(isConceptSearchShortcut({ key: 'A', shiftKey: true }), false);

  assert.deepEqual(conceptShortcut({ ...chord, ctrlKey: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ ...chord, metaKey: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ ...chord, altKey: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ ...chord, isComposing: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ ...chord, keyCode: 229 }), { kind: 'none' });
  assert.deepEqual(conceptShortcut(chord, { typing: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut(chord, { popupOpen: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut(chord, { textStep: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut(chord, { gripDragActive: true }), { kind: 'none' });

  // Resolving the chrome chord never mutates the editable shortcut table.
  assert.deepEqual(conceptShortcut({ key: 'S', shiftKey: true }), { kind: 'search' });
  assert.equal(shortcutCommandForKey('Shift+S'), null);
});

test('ConceptShortcuts focuses the shared InfoCenter only on the search outcome', async () => {
  const source = await readModule('domains/concept/ConceptShortcuts.tsx');
  assert.ok(source.includes("import { focusInfoCenterSearch } from '../../components/InfoCenter.tsx';"));
  assert.match(source, /currentDomain\(shell\.status\) === 'concept'/);
  assert.ok(source.includes("result.kind === 'search'"));
  assert.ok(source.includes('event.preventDefault()'));
  assert.ok(source.includes('focusInfoCenterSearch();'));
  assert.equal(source.includes('INFO_CENTER_SEARCH_INPUT_ID'), false);
  assert.ok(source.includes("document.querySelector('[aria-modal=\"true\"]')"));

  const branch = source.slice(
    source.indexOf("result.kind === 'search'"),
    source.indexOf('if (!canCommand'),
  );
  assert.ok(branch.length > 0, 'the search branch sits before the command branch');
  assert.ok(branch.includes('event.preventDefault()'));
  assert.ok(branch.includes('focusInfoCenterSearch()'));
  assert.equal(branch.includes('submitCommand'), false, 'no fake command is dispatched');
  assert.equal(branch.includes('canCommand'), false, 'the search chord never asks command admission');

  // The existing single keydown listener stays cleaned up on unmount.
  assert.ok(source.includes("window.addEventListener('keydown', onKeyDownCapture, true)"));
  assert.ok(source.includes("window.removeEventListener('keydown', onKeyDownCapture, true)"));
  assert.ok(source.includes("window.addEventListener('keydown', onKeyDown)"));
  assert.ok(source.includes("window.removeEventListener('keydown', onKeyDown)"));
  const capture = source.slice(
    source.indexOf('const onKeyDownCapture'),
    source.indexOf('const onKeyDown ='),
  );
  assert.ok(capture.includes('event.stopPropagation()'), 'the printable chord is claimed before type-ahead');
  assert.ok(capture.includes('focusInfoCenterSearch()'));
  assert.ok(capture.includes("result.kind !== 'search'"));
});

test('InfoCenter owns a stable input id and a guarded visible-only focus helper', async () => {
  const source = await readModule('components/InfoCenter.tsx');
  assert.ok(source.includes("export const INFO_CENTER_SEARCH_INPUT_ID = 'infocenter-search-input';"));
  assert.ok(source.includes('id={INFO_CENTER_SEARCH_INPUT_ID}'));
  assert.ok(source.includes('export function focusInfoCenterSearch(): boolean'));
  assert.ok(source.includes("if (typeof document === 'undefined') return false;"));
  assert.ok(source.includes('document.getElementById(INFO_CENTER_SEARCH_INPUT_ID)'));
  assert.ok(source.includes("typeof input.focus !== 'function'"));
  assert.ok(source.includes("input.getClientRects().length === 0"));
  assert.ok(source.includes('input.focus();'));
  assert.ok(source.includes("typeof input.select === 'function'"));
  assert.ok(source.includes('input.select();'));
  assert.ok(source.includes('catch {'));
  assert.ok(source.includes('return false;'));

  // The existing search semantics stay in place.
  assert.ok(source.includes("t('infocenter.search_label')"));
  assert.ok(source.includes("t('infocenter.search_placeholder')"));
  assert.ok(source.includes('role="combobox"'));
  assert.ok(source.includes("import './infocenter.css';"));
});

test('pagehide and beforeunload flush the latest coalesced tray positions', () => {
  const storage = createStorage();
  setConceptTrayStorageForTests(storage);
  reloadConceptTrayLayoutFromStorage();
  floatConceptTrayPanel(IDS[0], { x: 1, y: 2 });
  const host = createEventHost();
  const dispose = installConceptTrayPersistenceFlush(host);
  assert.equal(host.count('pagehide'), 1);
  assert.equal(host.count('beforeunload'), 1);
  assert.deepEqual(host.calls.added.sort(), ['beforeunload', 'pagehide']);

  const before = storage.calls.set.length;
  assert.equal(setConceptTrayFloatingPanelPosition(IDS[0], { x: 5, y: 6 }), true);
  assert.equal(setConceptTrayFloatingPanelPosition(IDS[0], { x: 7, y: 8 }), true);
  assert.equal(storage.calls.set.length, before, 'pointer moves stay coalesced until flush');

  host.dispatch('pagehide');
  assert.equal(storage.calls.set.length, before + 1);
  assert.deepEqual(JSON.parse(storage.data.get(KEY)).positions[IDS[0]], { x: 7, y: 8 });
  assert.deepEqual(conceptTrayLayoutSnapshot().positions[IDS[0]], { x: 7, y: 8 });

  assert.equal(setConceptTrayFloatingPanelPosition(IDS[0], { x: 9, y: 10 }), true);
  assert.equal(storage.calls.set.length, before + 1);
  host.dispatch('beforeunload');
  assert.equal(storage.calls.set.length, before + 2);
  assert.deepEqual(JSON.parse(storage.data.get(KEY)).positions[IDS[0]], { x: 9, y: 10 });

  const trayId = createConceptTray('Detail');
  assert.equal(setConceptTrayPosition(trayId, { x: 11, y: 12 }), true);
  dispose();
  assert.equal(host.count('pagehide'), 0);
  assert.equal(host.count('beforeunload'), 0);
  assert.deepEqual(host.calls.removed.sort(), ['beforeunload', 'pagehide']);
  const stored = JSON.parse(storage.data.get(KEY));
  assert.deepEqual(stored.trays.find(tray => tray.id === trayId).position, { x: 11, y: 12 });
  assert.deepEqual(stored.positions[IDS[0]], { x: 9, y: 10 });

  const writes = storage.calls.set.length;
  dispose();
  assert.equal(storage.calls.set.length, writes, 'cleanup is idempotent');
});

test('flush registration is safe without window or storage', () => {
  setConceptTrayStorageForTests(null);
  reloadConceptTrayLayoutFromStorage();
  assert.equal(typeof globalThis.window, 'undefined');
  const detached = installConceptTrayPersistenceFlush();
  assert.equal(typeof detached, 'function');
  assert.doesNotThrow(() => detached());
  const disabled = installConceptTrayPersistenceFlush(null);
  assert.doesNotThrow(() => disabled());

  floatConceptTrayPanel(IDS[0], { x: 1, y: 2 });
  assert.equal(setConceptTrayFloatingPanelPosition(IDS[0], { x: 3, y: 4 }), true);
  const host = createEventHost();
  const cleanupHost = installConceptTrayPersistenceFlush(host);
  assert.doesNotThrow(() => host.dispatch('pagehide'));
  assert.deepEqual(floatingConceptTrayPanelPosition(IDS[0]), { x: 3, y: 4 });
  assert.doesNotThrow(() => cleanupHost());
});

test('the chrome host installs the flush effect once and relies on its cleanup', async () => {
  const host = await readModule('domains/concept/ConceptToolbarsDialog.tsx');
  assert.ok(host.includes("import { installConceptTrayPersistenceFlush } from './tray-layout.ts';"));
  assert.ok(host.includes('useEffect(() => installConceptTrayPersistenceFlush(), []);'));
  assert.ok(host.includes('export function ConceptDialogs()'));

  const layout = await readModule('domains/concept/tray-layout.ts');
  assert.ok(layout.includes('export function installConceptTrayPersistenceFlush('));
  assert.ok(layout.includes("['pagehide', 'beforeunload']"));
  assert.ok(layout.includes("typeof window === 'undefined'"));
  assert.ok(layout.includes('target.addEventListener(type, flush)'));
  assert.ok(layout.includes('target.removeEventListener(type, flush)'));
  assert.ok(layout.includes('flush();'));
  const helperStart = layout.indexOf('export function installConceptTrayPersistenceFlush(');
  const helperEnd = layout.indexOf('export function conceptTrayPanelIds(', helperStart);
  assert.ok(helperStart >= 0 && helperEnd > helperStart, 'the flush helper body is bounded');
  const helper = layout.slice(helperStart, helperEnd);
  assert.equal(helper.includes('localStorage'), false, 'the helper adds no storage access');
  assert.equal(helper.includes('setItem('), false, 'the helper adds no storage write');
  assert.equal(helper.includes('yacr.concept.'), false, 'the helper adds no storage key');
});

test('the polished chrome files stay unbranded and add no storage key', async () => {
  for (const file of MODIFIED_FILES) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BRAND, `${file} contains forbidden wording`);
    assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff]/.test(source), false, `${file} has no hardcoded CJK`);
  }
  const storage = await readModule('domains/concept/tray-storage.ts');
  assert.ok(storage.includes("CONCEPT_TRAY_LAYOUT_STORAGE_KEY = 'yacr.concept.trayLayout'"));
  const layout = await readModule('domains/concept/tray-layout.ts');
  assert.equal(layout.includes('yacr.concept.'), false, 'no new storage key literal in tray-layout');
});
