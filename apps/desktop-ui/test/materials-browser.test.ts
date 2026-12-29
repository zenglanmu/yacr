// Materials Browser/Editor contracts: filters, Selected-object matching, the
// MATERIAL NEW/COPY builders, the cad_textures read, chrome-local routing,
// catalog/i18n surface and the component source wiring. No React DOM renders.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  builtinMaterialCategories,
  builtinMaterialCategoryId,
  builtinMaterialRows,
  documentMaterialTypeKey,
  duplicateMaterialName,
  filterBuiltinMaterialRows,
  filterDocumentMaterials,
  materialCopyCommand,
  materialMatchesDraft,
  materialNameErrorKey,
  materialNewCommand,
  materialSphereStyle,
  materialsSelectionContext,
  parseHexColor,
  parseTexturesAnswer,
  readTextures,
  searchMaterialRows,
  sortMaterialRowsByName,
  TEXTURES_COMMAND,
} from '../src/cad/materials-browser.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { REFUSAL_COMMAND_CATALOG } from '../src/commands/catalog-refusals.ts';
import { CHROME_COMMAND_NAMES } from '../src/commands/chrome-commands.ts';
import {
  admitCommandText,
  isLocalChromeCommand,
  isSupportedCommand,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import {
  chromeSurfaceSnapshot,
  closeMaterialsBrowser,
  closeMaterialsEditor,
  openMaterialsBrowser,
  openMaterialsEditor,
  openMaterialsEditorFromBrowser,
  openSqlConsole,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { KEY, LOADED, MATERIALS, selectionStatus } from "./applied-unused.ts";

test('the Browser/Editor components wire real reads, commands and pending fields', async () => {
  const browser = await readModule('components/MaterialsBrowserDialog.tsx');
  const browserModel = await readModule('cad/materials-browser.ts');
  assert.ok(browserModel.includes('materials.browser.type.textured'), 'helper returns the textured key');
  assert.match(browser, /\[('all', 'applied', 'selected', 'unused')\]|'all', 'applied', 'selected', 'unused'/);
  assert.match(browser, /materials\.filter\.\$\{option\}/);
  for (const key of [
    'materials.browser.create', 'materials.browser.duplicate', 'materials.browser.edit',
    'materials.browser.apply', 'materials.browser.delete', 'materials.browser.confirm_delete',
  ]) {
    assert.ok(browser.includes(key), key);
  }
  assert.ok(browser.includes('readMaterials(invoke)'));
  assert.ok(browser.includes('openMaterialsEditorFromBrowser'));
  assert.ok(browser.includes('paintCommand(name)'));
  assert.ok(browser.includes('materialDeleteCommand'));
  assert.ok(browser.includes('materialSphereStyle(material.color, material.transparency)'));
  assert.ok(browser.includes('builtinMaterialCategories'));
  assert.ok(browser.includes('builtinMaterialCategoryId'));
  assert.ok(browser.includes('filterBuiltinMaterialRows'));
  assert.ok(browser.includes('sortMaterialRowsByName'));
  assert.ok(browser.includes('documentMaterialTypeKey'));
  assert.ok(browser.includes("shell.canCommand('MATERIAL')"));
  assert.ok(browser.includes("shell.canCommand('PAINT')"));
  assert.ok(browser.includes('selectionCount(shell.status?.selection)'));
  assert.ok(browser.includes('materials.apply_needs_selection'));
  assert.equal(browser.includes('materials.scope_note'), false, 'no scope note in the dialog body');
  assert.equal(browser.includes('materials.browser.hint'), false, 'no long hint in the dialog body');
  assert.equal(browser.includes('materials.browser.builtin_note'), false, 'no builtin note in the body');
  assert.ok(browser.includes('role="dialog"'));
  assert.ok(browser.includes('aria-modal="true"'));
  for (const key of [
    'materials.browser.document_filtered', 'materials.browser.col.name',
    'materials.browser.col.type', 'materials.browser.col.category',
    'materials.browser.sort_name', 'materials.browser.tree_toggle',
    'materials.browser.category_filter', 'materials.browser.home',
    'materials.browser.manage_library', 'materials.browser.new_library',
    'materials.browser.list_unavailable', 'materials.browser.type.flat',
    'materials.browser.category.none',
  ]) {
    assert.ok(browser.includes(key), key);
  }
  assert.ok(browser.includes('aria-pressed={showTree}'), 'the tree toggle is a real toggle');
  assert.doesNotMatch(browser, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(
    browser,
    /<img\b|url\(|data:image|Autodesk|Favorites|Custom Library/i,
    'no fake library entries or bitmaps',
  );

  const editor = await readModule('components/MaterialsEditorDialog.tsx');
  assert.ok(editor.includes('readMaterials(invoke)'));
  assert.ok(editor.includes('readTextures(invoke)'));
  assert.ok(editor.includes('materialNewCommand'));
  assert.ok(editor.includes('materialCopyCommand'));
  assert.ok(editor.includes('materialEditCommands'));
  assert.ok(editor.includes('materialMatchesDraft'));
  assert.ok(editor.includes('materialSphereStyle(draft.color, draft.transparency)'));
  assert.ok(editor.includes('documentMaterialTypeKey(draft)'));
  assert.ok(editor.includes('openMaterialsBrowser'));
  for (const key of [
    'materials.editor.field.name', 'materials.editor.field.color',
    'materials.editor.field.transparency', 'materials.editor.field.texture',
    'materials.editor.preview_label', 'materials.editor.pbr_pending',
    'materials.editor.info_pending', 'materials.editor.show_browser',
    'materials.editor.apply_failed', 'materials.editor.section.generic',
    'materials.editor.section.transparency', 'materials.editor.thumbnail',
    'materials.editor.pending.color_by_object', 'materials.editor.tab.appearance',
    'materials.editor.tab.information',
  ]) {
    assert.ok(editor.includes(key), key);
  }
  // Pending Appearance/Information field labels are derived from the two
  // declared lists; pin the list members and the dynamic key prefix.
  assert.ok(editor.includes('materials.editor.pending.${field}'));
  for (const field of [
    'image', 'image_fade', 'glossiness', 'highlights', 'reflectivity',
    'cutouts', 'self_illumination', 'bump', 'tint', 'description', 'keywords', 'about', 'texture_paths',
  ]) {
    assert.ok(editor.includes(`'${field}'`), field);
  }
  // Official section order: Reflectivity before the real Transparency section,
  // then Cutouts / Self Illumination / Bump / Tint from the pending list.
  const reflectivityAt = editor.indexOf('renderPendingSection(PENDING_SECTIONS[0])');
  const transparencyAt = editor.indexOf('materials.editor.section.transparency');
  const trailingAt = editor.indexOf('PENDING_SECTIONS.slice(1).map(renderPendingSection)');
  assert.ok(reflectivityAt > 0, 'Reflectivity section is rendered');
  assert.ok(transparencyAt > reflectivityAt, 'Transparency follows Reflectivity');
  assert.ok(trailingAt > transparencyAt, 'Cutouts…Tint follow Transparency');
  assert.ok(editor.includes('mateditor-panel-information'), 'Information tab panel is kept');
  assert.ok(editor.includes('aria-expanded={transparencyOpen}'), 'the real Transparency section toggles');
  assert.ok(editor.includes('data-pending="true"'));
  assert.ok(editor.includes('role="dialog"'));
  assert.ok(editor.includes('aria-modal="true"'));
  assert.doesNotMatch(editor, /<img\b|backgroundImage|<canvas\b/i, 'no fake preview image');
  assert.doesNotMatch(editor, /url\(|data:image|Autodesk|Favorites/i, 'no fake texture or library bitmaps');
  assert.doesNotMatch(editor, /[\u4e00-\u9fff]/);

  const tray = await readModule('domains/concept/MaterialsPanel.tsx');
  const actions = await readModule('domains/concept/MaterialsPanelActions.tsx');
  assert.ok(tray.includes('openMaterialsBrowser()'));
  assert.ok(actions.includes('concept.materials.browser'));
  assert.ok(!tray.includes('concept.materials.browser'), 'the browser button markup moved out of the body');
  assert.ok(tray.includes("shell.runCommand('MATERIALS')"), 'the report entry is kept');
});
