// The Materials tray's thumbnail preview mode is chrome-local and remembered
// per browser profile. These Node tests exercise the versioned storage helper
// with an injected storage, the panel store's lazy restore / save / reload /
// reset behaviour, and the real source wiring of the Select grid, mode menu and
// Edit preview. Storage is treated as hostile: absent, throwing, corrupt, stale
// or oversized values must fall back without breaking the session.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  MATERIAL_PREVIEW_STORAGE_KEY,
  MATERIAL_PREVIEW_STORAGE_VERSION,
  MATERIAL_THUMBNAIL_DEFAULT_MODE,
  MATERIAL_THUMBNAIL_MODES,
  clearMaterialPreviewStorage,
  loadMaterialThumbnailMode,
  parseMaterialPreviewMode,
  resetMaterialPreviewStorageForTests,
  saveMaterialThumbnailMode,
  serializeMaterialPreviewMode,
  setMaterialPreviewStorageForTests,
} from '../src/domains/concept/material-preview-storage.ts';
import {
  materialThumbnailModeSnapshot,
  materialThumbnailShape,
  reloadMaterialThumbnailModeFromStorage,
  resetMaterialThumbnailMode,
  setMaterialThumbnailMode,
  subscribeMaterialThumbnailMode,
} from '../src/domains/concept/materials-panel.ts';
import { readModule } from './helpers.ts';

/** A `Storage` stand-in that records every read/write/remove. */
function memoryStorage(initial = {}) {
  const entries = new Map(Object.entries(initial));
  const writes = [];
  const removes = [];
  let reads = 0;
  return {
    entries,
    writes,
    removes,
    get reads() { return reads; },
    getItem(key) {
      reads += 1;
      return entries.has(key) ? entries.get(key) : null;
    },
    setItem(key, value) {
      writes.push([key, String(value)]);
      entries.set(key, String(value));
    },
    removeItem(key) {
      removes.push(key);
      entries.delete(key);
    },
  };
}

function throwingStorage() {
  return {
    getItem() { throw new Error('denied'); },
    setItem() { throw new Error('denied'); },
    removeItem() { throw new Error('denied'); },
  };
}

/** Point the store at a fresh fake storage and re-read it as a reload would. */
function useStorage(initial = {}) {
  const storage = memoryStorage(initial);
  setMaterialPreviewStorageForTests(storage);
  reloadMaterialThumbnailModeFromStorage();
  return storage;
}

/** Restore the plain no-storage session after a test. */
function resetStores() {
  setMaterialPreviewStorageForTests(null);
  resetMaterialThumbnailMode();
  resetMaterialPreviewStorageForTests();
}

test('the preview storage is versioned and parses only real modes', () => {
  assert.equal(MATERIAL_PREVIEW_STORAGE_KEY, 'yacr.concept.materialsView');
  assert.equal(MATERIAL_PREVIEW_STORAGE_VERSION, 1);
  assert.equal(MATERIAL_THUMBNAIL_DEFAULT_MODE, 'cube');
  assert.deepEqual([...MATERIAL_THUMBNAIL_MODES], ['auto', 'cube', 'flat']);

  for (const mode of MATERIAL_THUMBNAIL_MODES) {
    const raw = serializeMaterialPreviewMode(mode);
    assert.deepEqual(JSON.parse(raw), { version: 1, mode });
    assert.equal(parseMaterialPreviewMode(raw), mode, mode);
  }
  // Invalid input is normalized to the default before it is written.
  assert.deepEqual(JSON.parse(serializeMaterialPreviewMode('bogus')), { version: 1, mode: 'cube' });
  assert.deepEqual(JSON.parse(serializeMaterialPreviewMode(null)), { version: 1, mode: 'cube' });

  for (const bad of [
    null,
    undefined,
    42,
    '',
    '###',
    'null',
    '[]',
    '{}',
    'true',
    JSON.stringify({ version: 0, mode: 'flat' }),
    JSON.stringify({ version: 2, mode: 'flat' }),
    JSON.stringify({ version: 1 }),
    JSON.stringify({ version: 1, mode: 'unknown' }),
    JSON.stringify({ version: 1, mode: 7 }),
    JSON.stringify({ version: 1, mode: 'AUTO' }),
    JSON.stringify({ version: 1, mode: 'flat' }).padEnd(2048, ' '),
  ]) {
    assert.equal(
      parseMaterialPreviewMode(bad),
      MATERIAL_THUMBNAIL_DEFAULT_MODE,
      `falls back for ${String(bad).slice(0, 32)}`,
    );
  }
});

test('loading restores a valid stored mode and falls back to Cube for corrupt data', () => {
  resetStores();
  useStorage({ [MATERIAL_PREVIEW_STORAGE_KEY]: serializeMaterialPreviewMode('flat') });
  assert.equal(materialThumbnailModeSnapshot(), 'flat', 'the getter restores the saved mode');
  assert.equal(loadMaterialThumbnailMode(), 'flat');

  useStorage({ [MATERIAL_PREVIEW_STORAGE_KEY]: '###' });
  assert.equal(materialThumbnailModeSnapshot(), 'cube', 'corrupt data falls back to Cube');

  useStorage({ [MATERIAL_PREVIEW_STORAGE_KEY]: JSON.stringify({ version: 9, mode: 'flat' }) });
  assert.equal(materialThumbnailModeSnapshot(), 'cube', 'an old/unknown version falls back to Cube');

  useStorage({ [MATERIAL_PREVIEW_STORAGE_KEY]: JSON.stringify({ version: 1, mode: 'wide' }) });
  assert.equal(materialThumbnailModeSnapshot(), 'cube', 'an unknown mode falls back to Cube');

  // A missing entry is the default; reading never writes.
  const empty = useStorage();
  assert.equal(materialThumbnailModeSnapshot(), 'cube');
  assert.equal(empty.writes.length, 0, 'loading never writes');
  assert.equal(empty.removes.length, 0, 'loading never removes');
});

test('a real mode change writes the versioned payload and no-ops stay silent', () => {
  resetStores();
  const storage = useStorage();
  let calls = 0;
  const off = subscribeMaterialThumbnailMode(() => { calls += 1; });

  setMaterialThumbnailMode('cube');
  assert.equal(calls, 0, 'setting the current mode publishes nothing');
  assert.equal(storage.writes.length, 0, 'a no-op never touches storage');

  setMaterialThumbnailMode('auto');
  assert.equal(materialThumbnailModeSnapshot(), 'auto');
  assert.equal(calls, 1);
  assert.equal(storage.writes.length, 1);
  assert.deepEqual(storage.writes[0], [
    MATERIAL_PREVIEW_STORAGE_KEY,
    JSON.stringify({ version: 1, mode: 'auto' }),
  ]);
  assert.equal(loadMaterialThumbnailMode(storage), 'auto');

  setMaterialThumbnailMode('auto');
  assert.equal(calls, 1, 'repeating the current mode publishes nothing');
  assert.equal(storage.writes.length, 1, 'repeating the current mode does not write');

  setMaterialThumbnailMode('bogus');
  assert.equal(materialThumbnailModeSnapshot(), 'auto', 'an invalid mode is ignored');
  assert.equal(calls, 1);
  assert.equal(storage.writes.length, 1, 'an invalid mode does not write');

  setMaterialThumbnailMode('flat');
  assert.equal(calls, 2);
  assert.equal(storage.writes.length, 2);
  assert.equal(storage.writes[1][1], JSON.stringify({ version: 1, mode: 'flat' }));
  assert.equal(loadMaterialThumbnailMode(storage), 'flat');
  off();

  setMaterialThumbnailMode('cube');
  assert.equal(calls, 2, 'unsubscribed listeners are not called');
  assert.equal(storage.writes.length, 3);
});

test('absent or throwing storage degrades silently to in-memory state', () => {
  resetStores();
  setMaterialPreviewStorageForTests(null);
  reloadMaterialThumbnailModeFromStorage();
  assert.equal(materialThumbnailModeSnapshot(), 'cube');
  setMaterialThumbnailMode('flat');
  assert.equal(materialThumbnailModeSnapshot(), 'flat', 'the mode still changes in memory');
  resetMaterialThumbnailMode();
  assert.equal(materialThumbnailModeSnapshot(), 'cube');

  setMaterialPreviewStorageForTests(throwingStorage());
  assert.equal(reloadMaterialThumbnailModeFromStorage(), 'cube', 'a throwing read is the default');
  assert.equal(materialThumbnailModeSnapshot(), 'cube');
  assert.doesNotThrow(() => setMaterialThumbnailMode('auto'));
  assert.equal(materialThumbnailModeSnapshot(), 'auto', 'the mode still changes in memory');
  assert.doesNotThrow(() => resetMaterialThumbnailMode());
  assert.equal(materialThumbnailModeSnapshot(), 'cube');

  // The pure helpers also report refusal instead of throwing.
  assert.equal(loadMaterialThumbnailMode(throwingStorage()), 'cube');
  assert.equal(saveMaterialThumbnailMode('flat', throwingStorage()), false);
  assert.equal(clearMaterialPreviewStorage(throwingStorage()), false);
  assert.equal(loadMaterialThumbnailMode(null), 'cube');
  assert.equal(saveMaterialThumbnailMode('flat', null), false);
  assert.equal(clearMaterialPreviewStorage(null), false);
});

test('a storage without removeItem still clears to the default payload', () => {
  const storage = memoryStorage({ [MATERIAL_PREVIEW_STORAGE_KEY]: serializeMaterialPreviewMode('auto') });
  const withoutRemove = { getItem: storage.getItem, setItem: storage.setItem };
  assert.equal(clearMaterialPreviewStorage(withoutRemove), true);
  assert.equal(loadMaterialThumbnailMode(withoutRemove), 'cube');
});

test('reload picks up an external storage change and notifies only when the value differs', () => {
  resetStores();
  const storage = useStorage({ [MATERIAL_PREVIEW_STORAGE_KEY]: serializeMaterialPreviewMode('flat') });
  assert.equal(materialThumbnailModeSnapshot(), 'flat');
  let calls = 0;
  const off = subscribeMaterialThumbnailMode(() => { calls += 1; });

  assert.equal(reloadMaterialThumbnailModeFromStorage(), 'flat');
  assert.equal(calls, 0, 'reloading the same stored value publishes nothing');

  storage.entries.set(MATERIAL_PREVIEW_STORAGE_KEY, serializeMaterialPreviewMode('auto'));
  assert.equal(reloadMaterialThumbnailModeFromStorage(), 'auto');
  assert.equal(materialThumbnailModeSnapshot(), 'auto');
  assert.equal(calls, 1, 'a changed stored value notifies subscribers');

  reloadMaterialThumbnailModeFromStorage();
  assert.equal(calls, 1);

  storage.entries.set(MATERIAL_PREVIEW_STORAGE_KEY, 'corrupt');
  assert.equal(reloadMaterialThumbnailModeFromStorage(), 'cube');
  assert.equal(materialThumbnailModeSnapshot(), 'cube');
  assert.equal(calls, 2, 'a corrupt stored value falls back to Cube with a change notice');
  off();
});

test('reset returns to Cube, forgets the stored key and only notifies on change', () => {
  resetStores();
  const storage = useStorage({ [MATERIAL_PREVIEW_STORAGE_KEY]: serializeMaterialPreviewMode('flat') });
  assert.equal(materialThumbnailModeSnapshot(), 'flat');
  let calls = 0;
  const off = subscribeMaterialThumbnailMode(() => { calls += 1; });

  resetMaterialThumbnailMode();
  assert.equal(materialThumbnailModeSnapshot(), 'cube');
  assert.equal(calls, 1);
  assert.equal(storage.entries.has(MATERIAL_PREVIEW_STORAGE_KEY), false, 'the stored key is removed');
  assert.deepEqual(storage.removes, [MATERIAL_PREVIEW_STORAGE_KEY]);
  assert.equal(loadMaterialThumbnailMode(storage), 'cube');

  // A reload after reset stays at Cube.
  assert.equal(reloadMaterialThumbnailModeFromStorage(), 'cube');
  assert.equal(calls, 1);

  // Already at default: reset still clears any stored key but publishes nothing.
  storage.entries.set(MATERIAL_PREVIEW_STORAGE_KEY, serializeMaterialPreviewMode('cube'));
  resetMaterialThumbnailMode();
  assert.equal(calls, 1, 'resetting the current default publishes nothing');
  assert.equal(storage.entries.has(MATERIAL_PREVIEW_STORAGE_KEY), false);
  off();
});

test('a real mode change affects both the Select tiles and the shared preview', async () => {
  const panel = await readModule('domains/concept/MaterialsPanel.tsx');
  const gallery = await readModule('domains/concept/MaterialsGallery.tsx');
  const preview = await readModule('domains/concept/MaterialsPreview.tsx');
  const edit = await readModule('domains/concept/MaterialsPanelEdit.tsx');
  const header = await readModule('domains/concept/MaterialsPanelHeader.tsx');
  const tabs = await readModule('domains/concept/MaterialsPanelTabs.tsx');
  const notice = await readModule('domains/concept/MaterialsPanelNotice.tsx');
  const actions = await readModule('domains/concept/MaterialsPanelActions.tsx');
  const modeMenu = await readModule('domains/concept/MaterialsPanelModeMenu.tsx');
  assert.match(panel, /const previewShape = previewEntry === null/);
  assert.match(panel, /materialThumbnailShape\(thumbnailMode, previewEntry\)/);
  assert.match(preview, /concept-materialsPanel__flat--preview/);
  assert.match(gallery, /materialThumbnailShape\(thumbnailMode, entry\)/);
  assert.match(panel, /setMaterialThumbnailMode\(option\)/);
  assert.match(panel, /subscribeMaterialThumbnailMode/);
  assert.doesNotMatch(panel, /localStorage|sessionStorage/, 'the panel never touches storage directly');
  assert.doesNotMatch(
    gallery + preview + edit + header + tabs + notice + actions + modeMenu,
    /localStorage|sessionStorage/,
    'the display components never touch storage directly',
  );
  assert.doesNotMatch(
    panel + gallery + preview + edit + header + tabs + notice + actions + modeMenu,
    /SketchUp|Trimble|2026|2027/,
  );

  const helper = await readModule('domains/concept/materials-panel.ts');
  assert.doesNotMatch(helper, /session-only/i);
  assert.doesNotMatch(helper, /never persisted|not persisted/i);
  assert.match(helper, /reloadMaterialThumbnailModeFromStorage/);

  const css = await readModule('domains/concept/concept-materials.css');
  assert.match(css, /\.concept-materialsPanel__flat--preview\s*\{/);

  // The mode is still read from the shared store so Select and Edit share it.
  assert.equal(materialThumbnailShape('cube', { texture: null }), 'cube');
  assert.equal(materialThumbnailShape('flat', { texture: null }), 'flat');
  assert.equal(materialThumbnailShape('auto', { texture: null }), 'flat');
  assert.equal(materialThumbnailShape('auto', { texture: 'x.png' }), 'cube');
  resetStores();
});
