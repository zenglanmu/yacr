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
  selection: { count: 1, empty: false, rows: [], mixedKeys: [] },
};

const KEY = '4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png';

const MATERIALS = [
  { name: 'Red', color: '#b22222', transparency: 0, texture: null, entities: [7], faces: [] },
  { name: 'Glass', color: '#aadcf0', transparency: 0.6, texture: null, entities: [], faces: [] },
  { name: 'Faced', color: '#010203', transparency: 0, texture: null, entities: [], faces: [{ entity: 8, face: 'face-a' }] },
  { name: 'Both', color: '#040506', transparency: 0, texture: null, entities: [], faces: [{ entity: 9, face: 'face-b' }] },
  { name: 'Whole', color: '#070809', transparency: 0, texture: null, entities: [9], faces: [] },
];

function selectionStatus(rows, count = 1) {
  return {
    selection: {
      count,
      empty: count === 0,
      rows,
      mixedKeys: [],
    },
  };
}

test('All/Applied/Unused filters use the real entity and face paint tables', () => {
  const none = materialsSelectionContext(null);
  assert.deepEqual(filterDocumentMaterials(MATERIALS, 'all', none).map(row => row.name), [
    'Red', 'Glass', 'Faced', 'Both', 'Whole',
  ]);
  assert.deepEqual(filterDocumentMaterials(MATERIALS, 'applied', none).map(row => row.name), [
    'Red', 'Faced', 'Both', 'Whole',
  ]);
  assert.deepEqual(filterDocumentMaterials(MATERIALS, 'unused', none).map(row => row.name), ['Glass']);
});

test('Selected filter needs one addressable top-level object and explains why not', () => {
  assert.equal(materialsSelectionContext(null).unavailableKey, 'materials.filter.selected_none');
  assert.equal(
    materialsSelectionContext(selectionStatus([], 0)).unavailableKey,
    'materials.filter.selected_none',
  );
  assert.equal(
    materialsSelectionContext(selectionStatus([{ key: 'id', value: '7', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }], 2)).unavailableKey,
    'materials.filter.selected_multi',
  );
  assert.equal(
    materialsSelectionContext(selectionStatus([])).unavailableKey,
    'materials.filter.selected_unknown',
    'a missing id row is not evidence',
  );
  assert.equal(
    materialsSelectionContext(selectionStatus([{ key: 'id', value: 'nope', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }])).unavailableKey,
    'materials.filter.selected_unknown',
  );
  assert.equal(
    materialsSelectionContext(selectionStatus([
      { key: 'id', value: '7', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] },
      { key: 'instance', value: 'BLOCK', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] },
    ])).unavailableKey,
    'materials.filter.selected_unknown',
    'a block member is not a paintable entity id',
  );
});

test('Selected filter matches the single entity or the selected mesh face', () => {
  const idRow = value => ({ key: 'id', value, group: 'entity', mixed: false, editable: false, kind: 'text', options: [] });
  const whole7 = materialsSelectionContext(selectionStatus([idRow('7')]));
  assert.equal(whole7.unavailableKey, null);
  assert.deepEqual(filterDocumentMaterials(MATERIALS, 'selected', whole7).map(row => row.name), ['Red']);

  const whole9 = materialsSelectionContext(selectionStatus([idRow('9')]));
  assert.deepEqual(filterDocumentMaterials(MATERIALS, 'selected', whole9).map(row => row.name), ['Both', 'Whole']);

  const faceA = materialsSelectionContext(selectionStatus([
    idRow('8'),
    { key: 'sub_element', value: 'face-a', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] },
  ]));
  assert.equal(faceA.face, 'face-a');
  assert.deepEqual(filterDocumentMaterials(MATERIALS, 'selected', faceA).map(row => row.name), ['Faced']);

  // A face paint wins over the entity's own material for that exact face.
  const faceB = materialsSelectionContext(selectionStatus([
    idRow('9'),
    { key: 'sub_element', value: 'face-b', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] },
  ]));
  assert.deepEqual(filterDocumentMaterials(MATERIALS, 'selected', faceB).map(row => row.name), ['Both']);

  // A face without a face paint falls back to the object's whole-entity paint.
  const faceC = materialsSelectionContext(selectionStatus([
    idRow('9'),
    { key: 'sub_element', value: 'face-c', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] },
  ]));
  assert.deepEqual(filterDocumentMaterials(MATERIALS, 'selected', faceC).map(row => row.name), ['Whole']);
});

test('search is case-insensitive over material names and empty means all', () => {
  assert.deepEqual(searchMaterialRows(MATERIALS, ' gl ').map(row => row.name), ['Glass']);
  assert.deepEqual(searchMaterialRows(MATERIALS, 'zzz'), []);
  assert.equal(searchMaterialRows(MATERIALS, '').length, MATERIALS.length);
  assert.equal(searchMaterialRows(MATERIALS, null).length, MATERIALS.length);
});

test('built-in categories are derived from the real palette transparency rows', () => {
  const rows = builtinMaterialRows();
  const categories = builtinMaterialCategories();
  assert.deepEqual(categories.map(category => category.id), ['opaque', 'transparent']);
  assert.deepEqual(
    categories.flatMap(category => category.rows.map(row => row.name)).sort(),
    rows.map(row => row.name).sort(),
    'the categories partition every real palette row exactly once',
  );
  const transparent = categories.find(category => category.id === 'transparent');
  assert.ok(transparent !== undefined);
  assert.deepEqual(transparent.rows.map(row => row.name), ['Glass']);
  assert.equal(transparent.labelKey, 'materials.browser.category.transparent');
  assert.equal(builtinMaterialCategoryId({ transparency: 0 }), 'opaque');
  assert.equal(builtinMaterialCategoryId({ transparency: 0.4 }), 'transparent');
  assert.deepEqual(
    filterBuiltinMaterialRows(rows, 'transparent').map(row => row.name),
    ['Glass'],
  );
  assert.equal(filterBuiltinMaterialRows(rows, 'all').length, rows.length);
  assert.equal(filterBuiltinMaterialRows(rows, 'opaque').length, rows.length - 1);
});

test('search also matches the derived category/type text', () => {
  const rows = builtinMaterialRows();
  const keywords = (row) => [row.transparency > 0 ? 'Transparent' : 'Opaque'];
  assert.deepEqual(searchMaterialRows(rows, 'trans', keywords).map(row => row.name), ['Glass']);
  assert.deepEqual(searchMaterialRows(rows, 'OPAQUE', keywords).length, rows.length - 1);
  assert.deepEqual(searchMaterialRows(rows, 'wood', keywords).map(row => row.name), ['Wood']);
});

test('name sorting is case-insensitive and stable for equal names', () => {
  const rows = [{ name: 'beta' }, { name: 'Alpha' }, { name: 'Gamma' }];
  assert.deepEqual(sortMaterialRowsByName(rows, 'asc').map(row => row.name), ['Alpha', 'beta', 'Gamma']);
  assert.deepEqual(sortMaterialRowsByName(rows, 'desc').map(row => row.name), ['Gamma', 'beta', 'Alpha']);
  const ties = [{ name: 'a', id: 1 }, { name: 'A', id: 2 }];
  assert.deepEqual(sortMaterialRowsByName(ties, 'desc').map(row => row.id), [1, 2]);
  assert.deepEqual(sortMaterialRowsByName(rows, 'asc').map(row => row.name), ['Alpha', 'beta', 'Gamma']);
});

test('document type and the CSS sphere derive from the real row values', () => {
  assert.equal(documentMaterialTypeKey({ texture: null }), 'materials.browser.type.flat');
  assert.equal(documentMaterialTypeKey({ texture: KEY }), 'materials.browser.type.textured');
  const red = materialSphereStyle('#b22222', 0.25);
  assert.match(red.backgroundImage, /^radial-gradient\(circle at 32% 27%/);
  assert.ok(red.backgroundImage.includes('rgb(178, 34, 34)'), red.backgroundImage);
  assert.equal(red.backgroundColor, 'rgb(178, 34, 34)');
  assert.equal(red.opacity, 0.75);
  assert.equal(materialSphereStyle('#000000', 0).opacity, 1);
  assert.equal(materialSphereStyle('#000000', 5).opacity, 0);
  assert.equal(materialSphereStyle('#000000', -2).opacity, 1);
  const fallback = materialSphereStyle('not-a-colour', 0);
  assert.equal(fallback.backgroundColor, 'rgb(236, 240, 241)');
  assert.equal(materialSphereStyle('#000000', Number.NaN).opacity, 1);
});

test('MATERIAL NEW/COPY builders emit the exact quoted host grammar', () => {
  assert.equal(
    materialNewCommand({ name: 'Steel', color: '#0A141E', transparency: 0 }),
    'MATERIAL "Steel" NEW 10 20 30',
  );
  assert.equal(
    materialNewCommand({ name: 'Glass', color: '#0a141e', transparency: 0.5 }),
    'MATERIAL "Glass" NEW 10 20 30 0.5',
  );
  assert.equal(
    materialNewCommand({ name: 'Dark Wood', color: '#010203', transparency: 0.25 }),
    'MATERIAL "Dark Wood" NEW 1 2 3 0.25',
  );
  assert.equal(materialCopyCommand('Red', 'Dark Red'), 'MATERIAL "Red" COPY "Dark Red"');
  assert.equal(materialCopyCommand('Glass', 'Glass Copy'), 'MATERIAL "Glass" COPY "Glass Copy"');

  for (const bad of [
    { name: '', color: '#010203', transparency: 0 },
    { name: 'a"b', color: '#010203', transparency: 0 },
    { name: 'a\nb', color: '#010203', transparency: 0 },
    { name: 'M'.repeat(65), color: '#010203', transparency: 0 },
    { name: 'Ok', color: '#12345', transparency: 0 },
    { name: 'Ok', color: '#010203', transparency: 1.5 },
    { name: 'Ok', color: '#010203', transparency: Number.NaN },
  ]) {
    assert.equal(materialNewCommand(bad), null, String(bad.name));
  }
  assert.equal(materialCopyCommand('', 'Copy'), null);
  assert.equal(materialCopyCommand('Red', 'a"b'), null);
  assert.equal(materialCopyCommand('Red', null), null);

  for (const line of [
    materialNewCommand({ name: 'Steel', color: '#0a141e', transparency: 0 }),
    materialNewCommand({ name: 'Glass', color: '#0a141e', transparency: 0.5 }),
    materialCopyCommand('Red', 'Dark Red'),
  ]) {
    assert.deepEqual(admitCommandText(line, { status: LOADED }), {
      kind: 'admitted',
      command: line,
      reasonKey: null,
    }, line);
  }
});

test('material name validation and Duplicate naming keep the host rules', () => {
  assert.equal(materialNameErrorKey('', []), 'materials.error.name_required');
  assert.equal(materialNameErrorKey('  ', []), 'materials.error.name_required');
  assert.equal(materialNameErrorKey('a"b', []), 'materials.error.name_quote');
  assert.equal(materialNameErrorKey('a\u0001b', []), 'materials.error.name_invalid');
  assert.equal(materialNameErrorKey('M'.repeat(65), []), 'materials.error.name_too_long');
  assert.equal(materialNameErrorKey('Red', ['Red']), 'materials.error.name_duplicate');
  assert.equal(materialNameErrorKey('red', ['Red']), 'materials.error.name_duplicate');
  assert.equal(materialNameErrorKey('Red', ['Red'], 'Red'), null, 'the row never conflicts with itself');
  assert.equal(parseHexColor('#AABBCC').hex, '#aabbcc');
  assert.deepEqual(parseHexColor('#AABBCC'), { r: 170, g: 187, b: 204, hex: '#aabbcc' });
  assert.equal(parseHexColor('#abc'), null);

  assert.equal(duplicateMaterialName('Red', ['Red']), 'Red Copy');
  assert.equal(duplicateMaterialName('Red', ['Red', 'Red Copy']), 'Red Copy 2');
  assert.equal(duplicateMaterialName('Red', ['Red', 'Red Copy', 'red copy 2']), 'Red Copy 3');
  assert.equal(duplicateMaterialName('', []), 'Material Copy');
  const long = duplicateMaterialName('M'.repeat(64), ['M'.repeat(64)]);
  assert.ok(long.length <= 64, long);
  assert.equal([...long].length, 64);
});

test('materialMatchesDraft verifies the host re-read values exactly', () => {
  const row = { name: 'Red', color: '#b22222', transparency: 0.25, texture: KEY, entities: [], faces: [] };
  assert.equal(materialMatchesDraft(row, { name: 'Red', color: '#B22222', transparency: 0.25, texture: KEY }), true);
  assert.equal(materialMatchesDraft(row, { name: 'Red', color: '#b22222', transparency: 0.25, texture: null }), false);
  assert.equal(materialMatchesDraft(row, { name: 'Red', color: '#b22222', transparency: 0.5, texture: KEY }), false);
  assert.equal(materialMatchesDraft(row, { name: 'Blue', color: '#b22222', transparency: 0.25, texture: KEY }), false);
  assert.equal(materialMatchesDraft(row, { name: 'Red', color: '#b22222', transparency: 0.25, texture: '' }), false);
});

test('the cad_textures read normalises keys and drops malformed rows', async () => {
  const answer = parseTexturesAnswer({
    textures: [
      { key: KEY, bytes: 12 },
      { key: KEY, bytes: 12 },
      { key: 'not-a-key.png', bytes: 1 },
      { key: '0f9e8d7c6b5a4938271605f4e3d2c1b0.jpg', bytes: -1 },
      { key: '0f9e8d7c6b5a4938271605f4e3d2c1b0.jpg' },
    ],
    total: 5,
    truncated: true,
  });
  assert.deepEqual(answer, {
    textures: [{ key: KEY, bytes: 12 }],
    total: 5,
    truncated: true,
  });
  assert.equal(TEXTURES_COMMAND, 'cad_textures');
  const calls = [];
  const invoke = async (...args) => {
    calls.push(args);
    return { textures: [{ key: KEY, bytes: 9 }], total: 1, truncated: false };
  };
  const read = await readTextures(invoke);
  assert.deepEqual(calls, [['cad_textures']]);
  assert.deepEqual(read.textures, [{ key: KEY, bytes: 9 }]);
});

test('MATBROWSEROPEN/MATEDITOROPEN resolve as chrome-local dialogs', () => {
  assert.deepEqual(localSelectorFor('MATBROWSEROPEN', 'desktop'), { kind: 'materialsBrowser' });
  assert.deepEqual(localSelectorFor('  matbrowseropen ', 'desktop'), { kind: 'materialsBrowser' });
  assert.deepEqual(localSelectorFor('MATEDITOROPEN', 'desktop'), { kind: 'materialsEditor' });
  assert.deepEqual(localSelectorFor('mateditoropen', 'mobile'), { kind: 'materialsEditor' });
  assert.equal(localSelectorFor('MATBROWSEROPEN extra', 'desktop'), null);
  assert.equal(localSelectorFor('MATEDITOROPEN extra', 'desktop'), null);

  for (const id of ['MATBROWSEROPEN', 'MATEDITOROPEN']) {
    assert.equal(isLocalChromeCommand(id), true, id);
    assert.equal(isLocalChromeCommand(id.toLowerCase()), true, id);
    assert.equal(isSupportedCommand(id), true, id);
    assert.equal(admitCommandText(id, { status: null }).kind, 'admitted', id);
    assert.equal(admitCommandText(id, { status: null, pending: true }).kind, 'admitted', id);
    assert.equal(LOCAL_CHROME_COMMANDS.includes(id), true, id);
    assert.equal(HOST_NAMES.includes(id), true, id);
  }
  setCommandCatalog([]);
  assert.equal(admitCommandText('MATBROWSEROPEN', { status: LOADED }).kind, 'admitted');
  assert.equal(admitCommandText('MATEDITOROPEN', { status: LOADED }).kind, 'admitted');
  setCommandCatalog(HOST_NAMES);
});

test('the surface store opens the Browser/Editor one at a time and closes idempotently', () => {
  resetChromeSurfaces();
  openSqlConsole();
  assert.equal(chromeSurfaceSnapshot().sqlConsole, true);
  openMaterialsBrowser();
  assert.equal(chromeSurfaceSnapshot().materialsBrowser, true);
  assert.equal(chromeSurfaceSnapshot().sqlConsole, false);
  assert.equal(chromeSurfaceSnapshot().materialsEditor, null);
  closeMaterialsBrowser();
  assert.equal(chromeSurfaceSnapshot().materialsBrowser, false);
  closeMaterialsBrowser();
  assert.equal(chromeSurfaceSnapshot().materialsBrowser, false);

  openMaterialsEditor({ mode: 'auto', material: null, fromBrowser: false });
  assert.deepEqual(chromeSurfaceSnapshot().materialsEditor, {
    mode: 'auto', material: null, fromBrowser: false,
  });
  openMaterialsBrowser();
  assert.equal(chromeSurfaceSnapshot().materialsBrowser, true);
  assert.equal(chromeSurfaceSnapshot().materialsEditor, null);

  openMaterialsEditorFromBrowser({ mode: 'copy', material: 'Red' });
  assert.equal(chromeSurfaceSnapshot().materialsBrowser, false);
  assert.deepEqual(chromeSurfaceSnapshot().materialsEditor, {
    mode: 'copy', material: 'Red', fromBrowser: true,
  });
  closeMaterialsEditor();
  assert.equal(chromeSurfaceSnapshot().materialsEditor, null);
  closeMaterialsEditor();
  resetChromeSurfaces();
});

test('the catalog and i18n advertise the dialog selectors as real, not refusals', async () => {
  assert.equal(COMMAND_CATALOG.filter(row => row.id === 'MATBROWSEROPEN').length, 1);
  assert.equal(COMMAND_CATALOG.filter(row => row.id === 'MATEDITOROPEN').length, 1);
  assert.equal(REFUSAL_COMMAND_CATALOG.some(row => row.id === 'MATBROWSEROPEN'), false);
  assert.equal(REFUSAL_COMMAND_CATALOG.some(row => row.id === 'MATEDITOROPEN'), false);
  assert.ok(CHROME_COMMAND_NAMES.includes('MATBROWSEROPEN'));
  assert.ok(CHROME_COMMAND_NAMES.includes('MATEDITOROPEN'));
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const id of ['MATBROWSEROPEN', 'MATEDITOROPEN']) {
    const slug = `draw.kind.${id.toLowerCase()}`;
    assert.equal(typeof zh[slug], 'string', slug);
    assert.equal(typeof en[slug], 'string', slug);
    assert.equal(typeof zh[`${slug}.hint`], 'string', slug);
    assert.equal(typeof en[`${slug}.hint`], 'string', slug);
    assert.doesNotMatch(zh[`${slug}.hint`], /\.unsupported:/, slug);
    assert.doesNotMatch(en[`${slug}.hint`], /\.unsupported:/, slug);
    assert.doesNotMatch(en[slug], /not implemented/i, slug);
    assert.doesNotMatch(zh[slug], /\u672a\u5b9e\u73b0/, slug);
  }
  // The stale "no material/texture model" copy and stable-code prefixes are
  // gone from the remaining material refusals too; the reasons name the real gap.
  for (const key of [
    'draw.kind.matbrowserclose.hint', 'draw.kind.mateditorclose.hint',
    'draw.kind.materialassign.hint', 'draw.kind.materialattach.hint',
    'draw.kind.materialmap.hint', 'draw.kind.materialsclose.hint',
    'draw.kind.migratematerials.hint', 'draw.kind.convertoldmaterials.hint',
  ]) {
    assert.equal(typeof en[key], 'string', key);
    assert.doesNotMatch(en[key], /no material\/texture model/i, key);
    assert.doesNotMatch(en[key], /\.unsupported:/, key);
    assert.match(en[key], /not supported|not sent|no application session/i, key);
  }
  assert.equal(typeof zh['concept.materials.browser'], 'string');
  assert.equal(typeof en['concept.materials.browser'], 'string');
  for (const key of [
    'materials.browser.category.all', 'materials.browser.category.none',
    'materials.browser.category.opaque', 'materials.browser.category.transparent',
    'materials.browser.category_filter', 'materials.browser.col.category',
    'materials.browser.col.name', 'materials.browser.col.type',
    'materials.browser.document_filtered', 'materials.browser.home',
    'materials.browser.list_unavailable', 'materials.browser.manage_library',
    'materials.browser.new_library', 'materials.browser.sort_name',
    'materials.browser.tree', 'materials.browser.tree_toggle',
    'materials.browser.type.flat', 'materials.browser.type.textured',
    'materials.editor.pending.color_by_object', 'materials.editor.preview_label',
    'materials.editor.section.generic', 'materials.editor.section.transparency',
    'materials.editor.thumbnail',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
  // Every pending field/section label the Editor derives dynamically exists in
  // both languages.
  for (const field of [
    'color_by_object', 'image', 'image_fade', 'glossiness', 'highlights',
    'reflectivity', 'cutouts', 'self_illumination', 'bump', 'tint',
    'description', 'keywords', 'about', 'texture_paths',
  ]) {
    assert.equal(typeof zh[`materials.editor.pending.${field}`], 'string', field);
    assert.equal(typeof en[`materials.editor.pending.${field}`], 'string', field);
  }
  // New user-visible copy never names the reference product or a release year.
  for (const [locale, catalog] of [['zh', zh], ['en', en]]) {
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('materials.') && key !== 'concept.materials.browser') continue;
      assert.doesNotMatch(
        String(value),
        /AutoCAD|2024|Autodesk|Favorites|Custom Library/i,
        `${locale} ${key} names an invented library or reference product`,
      );
      assert.doesNotMatch(
        String(value),
        /not modelled|not modeled|this build|reference implementation|\bhost\b|本构建|未建模|参考实现|宿主|待实现/i,
        `${locale} ${key} has development wording`,
      );
      assert.ok(String(value).length <= 180, `${locale} ${key} is too long`);
    }
  }
  // The long development notes were removed from the dialog body and catalogs.
  for (const key of [
    'materials.scope_note', 'materials.browser.hint', 'materials.browser.builtin_note',
    'materials.editor.preview_pending', 'materials.editor.generic_pending',
  ]) {
    assert.equal(en[key], undefined, `en ${key} removed`);
    assert.equal(zh[key], undefined, `zh-CN ${key} removed`);
  }
});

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
