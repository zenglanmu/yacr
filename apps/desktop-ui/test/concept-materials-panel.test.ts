// The Materials tray panel: source filtering and de-duplication, the CSS preview
// cube colour mapping, the real NEW/COPY lines, the chrome-local persisted
// thumbnail mode, Select/Edit wiring, the stylesheet metrics and the bilingual
// copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

import {
  MATERIAL_PALETTE_SOURCES,
  MATERIAL_THUMBNAIL_MODES,
  MATERIAL_UNAVAILABLE_FIELDS,
  materialCubeFaces,
  materialEditHasChanges,
  materialOpacityPercent,
  materialPanelCopyCommand,
  materialPanelEntries,
  materialPanelNewCommand,
  materialSourceLabelKey,
  materialTextureKeyValid,
  materialThumbnailModeLabelKey,
  materialThumbnailModeSnapshot,
  materialThumbnailShape,
  materialTransparencyFromOpacity,
  materialUnavailableLabelKey,
  resetMaterialThumbnailMode,
  setMaterialThumbnailMode,
  subscribeMaterialThumbnailMode,
  uniqueNewMaterialName,
} from '../src/domains/concept/materials-panel.ts';
import {
  BUILTIN_MATERIALS,
  materialEditCommands,
} from '../src/domains/concept/materials.ts';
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
  selection: { count: 1, empty: false, rows: [], mixedKeys: [] },
};

const KEY = '4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png';

const DOCUMENT = [
  { name: 'Zinc', color: '#808080', transparency: 0.2, texture: null, entities: [], faces: [] },
  { name: 'Red', color: '#b22222', transparency: 0, texture: null, entities: [], faces: [] },
  { name: 'Glass', color: '#aadcf0', transparency: 0.6, texture: null, entities: [], faces: [] },
];

test('the source filter lists sorted document rows, the frozen palette, and a de-duplicated merge', () => {
  const documentOnly = materialPanelEntries(DOCUMENT, 'document');
  assert.deepEqual(documentOnly.map(entry => entry.name), ['Glass', 'Red', 'Zinc']);
  assert.ok(documentOnly.every(entry => entry.origin === 'document'));

  const builtinOnly = materialPanelEntries(DOCUMENT, 'builtin');
  assert.equal(builtinOnly.length, BUILTIN_MATERIALS.length);
  assert.deepEqual(builtinOnly.map(entry => entry.name), BUILTIN_MATERIALS.map(material => material.name));
  assert.ok(builtinOnly.every(entry => entry.origin === 'builtin' && entry.texture === null));
  assert.equal(builtinOnly.find(entry => entry.name === 'Glass').transparency, 0.6);

  const merged = materialPanelEntries(DOCUMENT, 'all');
  assert.deepEqual(merged.map(entry => entry.name), [
    'Glass', 'Red', 'Zinc',
    'Orange', 'Yellow', 'Green', 'Cyan', 'Blue', 'Purple', 'Gray', 'White', 'Black', 'Wood',
  ]);
  const glass = merged.find(entry => entry.name === 'Glass');
  assert.equal(glass.origin, 'document');
  assert.equal(glass.color, '#aadcf0');
  assert.equal(merged.find(entry => entry.name === 'Orange').origin, 'builtin');
  assert.deepEqual([...MATERIAL_PALETTE_SOURCES], ['document', 'builtin', 'all']);
});

test('the merge compares names case-insensitively and keeps the document row values', () => {
  const rows = [
    { name: 'red', color: '#010203', transparency: 0.5, texture: KEY, entities: [], faces: [] },
  ];
  const merged = materialPanelEntries(rows, 'all');
  const reds = merged.filter(entry => entry.name.toLowerCase() === 'red');
  assert.equal(reds.length, 1);
  assert.equal(reds[0].origin, 'document');
  assert.equal(reds[0].color, '#010203');
  assert.equal(reds[0].texture, KEY);
});

test('the preview cube maps the real sRGB colour, transparency and texture flag', () => {
  const opaque = materialCubeFaces({ color: '#808080', transparency: 0, texture: null });
  assert.deepEqual(opaque, {
    top: '#b0b0b0',
    left: '#737373',
    right: '#545454',
    opacity: 1,
    textured: false,
  });
  const glass = materialCubeFaces({ color: '#aadcf0', transparency: 0.6, texture: KEY });
  assert.ok(Math.abs(glass.opacity - 0.4) < 1e-9);
  assert.equal(glass.textured, true);
  assert.notEqual(glass.top, '#aadcf0', 'the top face is a derived shade of the stored colour');
  // Transparency is clamped to 0..1 before the opacity is derived.
  const clampedOpaque = materialCubeFaces({ color: '#808080', transparency: 2, texture: null });
  assert.equal(clampedOpaque.opacity, 0);
  const clampedTransparent = materialCubeFaces({ color: '#808080', transparency: -1, texture: null });
  assert.equal(clampedTransparent.opacity, 1);
  const nonFinite = materialCubeFaces({ color: '#808080', transparency: Number.NaN, texture: null });
  assert.equal(nonFinite.opacity, 1);
  const invalid = materialCubeFaces({ color: 'not-a-colour', transparency: 0, texture: null });
  assert.equal(invalid.opacity, 1);
  for (const face of [invalid.top, invalid.left, invalid.right]) {
    assert.match(face, /^#[0-9a-f]{6}$/);
  }
});

test('the toolbar builds real unique NEW/COPY lines that pass chrome admission', () => {
  assert.equal(uniqueNewMaterialName(['Material', 'Material 2']), 'Material 3');
  assert.equal(uniqueNewMaterialName(['material', 'MATERIAL 2']), 'Material 3');
  assert.equal(uniqueNewMaterialName([], 'Material'), 'Material');

  const newLine = materialPanelNewCommand(['Material', 'Red']);
  assert.equal(newLine, 'MATERIAL "Material 2" NEW 217 217 217');
  const copyLine = materialPanelCopyCommand('Glass', ['Glass', 'Glass Copy']);
  assert.equal(copyLine, 'MATERIAL "Glass" COPY "Glass Copy 2"');
  assert.equal(materialPanelCopyCommand(null, []), null);
  assert.equal(materialPanelCopyCommand('', []), null);

  for (const line of [newLine, copyLine]) {
    assert.deepEqual(admitCommandText(line, { status: LOADED }), {
      kind: 'admitted',
      command: line,
      reasonKey: null,
    }, line);
  }
});

test('the thumbnail preview mode really changes the drawn shape and resets to Cube', () => {
  resetMaterialThumbnailMode();
  assert.equal(materialThumbnailModeSnapshot(), 'cube');
  let calls = 0;
  const off = subscribeMaterialThumbnailMode(() => { calls += 1; });

  setMaterialThumbnailMode('cube');
  assert.equal(calls, 0, 'setting the current mode publishes nothing');
  setMaterialThumbnailMode('flat');
  assert.equal(materialThumbnailModeSnapshot(), 'flat');
  assert.equal(calls, 1);

  assert.equal(materialThumbnailShape('cube', { texture: null }), 'cube');
  assert.equal(materialThumbnailShape('cube', { texture: KEY }), 'cube');
  assert.equal(materialThumbnailShape('flat', { texture: KEY }), 'flat');
  assert.equal(materialThumbnailShape('auto', { texture: null }), 'flat');
  assert.equal(materialThumbnailShape('auto', { texture: KEY }), 'cube');
  assert.deepEqual([...MATERIAL_THUMBNAIL_MODES], ['auto', 'cube', 'flat']);

  off();
  setMaterialThumbnailMode('auto');
  assert.equal(calls, 1, 'unsubscribed listeners are not called');
  resetMaterialThumbnailMode();
  assert.equal(materialThumbnailModeSnapshot(), 'cube');
});

test('the panel keeps storage access in its helper module and never writes the document', async () => {
  const helper = await readModule('domains/concept/materials-panel.ts');
  const code = helper
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/\/\/.*$/gm, '');
  assert.match(code, /from '\.\/material-preview-storage\.ts'/, 'storage lives in its own module');
  assert.match(code, /loadMaterialThumbnailMode\(\)/);
  assert.match(code, /saveMaterialThumbnailMode\(next\)/);
  assert.match(code, /clearMaterialPreviewStorage\(\)/);
  assert.doesNotMatch(helper, /session-only/i, 'the stale session-only claim is gone');
  assert.doesNotMatch(code, /localStorage|sessionStorage|cad_command|cad_set_|invoke\(/);

  const storage = await readModule('domains/concept/material-preview-storage.ts');
  const storageCode = storage
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/\/\/.*$/gm, '');
  assert.match(storageCode, /'yacr\.concept\.materialsView'/);
  assert.match(storageCode, /localStorage/);
  assert.doesNotMatch(storageCode, /cad_command|cad_set_|invoke\(/);
});

test('the Edit tab accepts only canonical texture keys and maps opacity honestly', () => {
  assert.equal(materialTextureKeyValid(KEY), true);
  for (const bad of [
    null,
    '',
    'not-a-key.png',
    `/tmp/${KEY}`,
    KEY.toUpperCase(),
    KEY.replace('.png', '.jpeg'),
    KEY.replace('.png', ''),
  ]) {
    assert.equal(materialTextureKeyValid(bad), false, String(bad));
  }
  assert.equal(materialOpacityPercent(0), 100);
  assert.equal(materialOpacityPercent(0.6), 40);
  assert.equal(materialOpacityPercent(-1), 100);
  assert.equal(materialOpacityPercent(2), 0);
  assert.equal(materialOpacityPercent(Number.NaN), 100);
  assert.equal(materialTransparencyFromOpacity(100), 0);
  assert.equal(materialTransparencyFromOpacity(40), 0.6);
  assert.equal(materialTransparencyFromOpacity(-5), 1);
  assert.equal(materialTransparencyFromOpacity(150), 0);
  assert.equal(materialTransparencyFromOpacity(Number.NaN), 0);
});

test('the Edit draft fires no command when nothing changed and none when invalid', () => {
  const current = { name: 'Red', color: '#b22222', transparency: 0, texture: null };
  assert.equal(materialEditHasChanges(current, current), false);
  assert.equal(materialEditHasChanges(current, { ...current, name: '  ' }), false);
  assert.equal(materialEditHasChanges(current, { ...current, color: '#12345' }), false);
  assert.equal(materialEditHasChanges(current, { ...current, transparency: 2 }), false);
  assert.equal(materialEditHasChanges(current, { ...current, texture: 'bad.png' }), false);
  assert.equal(materialEditHasChanges(current, { ...current, color: '#0a141e' }), true);
  assert.equal(materialEditHasChanges(current, { ...current, transparency: 0.5 }), true);
  assert.equal(materialEditHasChanges(current, { ...current, texture: KEY }), true);
  assert.deepEqual(
    materialEditCommands(current, { ...current, name: 'Dark Red', color: '#0a141e', transparency: 0.5 }),
    [
      'MATERIAL "Red" RENAME "Dark Red"',
      'MATERIAL "Dark Red" COLOR 10 20 30',
      'MATERIAL "Dark Red" TRANSPARENCY 0.5',
    ],
  );
  assert.deepEqual(
    materialEditCommands(current, { ...current, color: '#0a141e' }),
    ['MATERIAL "Red" COLOR 10 20 30'],
  );
});

test('the official Edit fields without a document value stay disabled and labelled', async () => {
  const fields = [
    'image_size', 'colorize', 'reset_color', 'section_fill', 'metalness',
    'roughness', 'invert', 'normal', 'ambient_occlusion',
  ];
  assert.deepEqual([...MATERIAL_UNAVAILABLE_FIELDS], fields);
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const field of fields) {
    const key = materialUnavailableLabelKey(field);
    assert.match(key, /^concept\.materials\.edit_unavailable\./);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, key);
  }

  const source = await readModule('domains/concept/MaterialsPanel.tsx');
  const preview = await readModule('domains/concept/MaterialsPreview.tsx');
  const edit = await readModule('domains/concept/MaterialsPanelEdit.tsx');
  const header = await readModule('domains/concept/MaterialsPanelHeader.tsx');
  const tabs = await readModule('domains/concept/MaterialsPanelTabs.tsx');
  const notice = await readModule('domains/concept/MaterialsPanelNotice.tsx');
  // Real fields, grouped after the preview/name/tabs, in the reference order.
  const previewAt = source.indexOf('<MaterialsPreview');
  const headerAt = source.indexOf('<MaterialsPanelHeader');
  const tabsAt = source.indexOf('<MaterialsPanelTabs');
  const editAt = source.indexOf('<MaterialsPanelEdit');
  const editPanelAt = edit.indexOf('concept-materialsPanel__edit');
  const formAt = edit.indexOf('concept-materialsPanel__form');
  assert.ok(preview.includes('concept-materialsPanel__preview'), 'preview box is drawn');
  assert.ok(previewAt > 0, 'preview is drawn');
  assert.ok(headerAt > previewAt, 'the name row follows the preview');
  assert.ok(tabsAt > headerAt, 'the Select/Edit tabs follow the name row');
  assert.ok(editAt > tabsAt, 'the Edit view follows the tabs');
  assert.ok(header.includes('concept-materialsPanel__nameRow'), 'the header draws the name row');
  assert.ok(tabs.includes('concept-materialsPanel__tabs'), 'the tabs module draws the tab strip');
  assert.ok(editPanelAt >= 0 && editPanelAt < formAt, 'the Edit form sits inside the Edit tab panel');

  assert.match(source, /materialOpacityPercent\(editDraft\.transparency\)/);
  assert.match(source, /materialTransparencyFromOpacity\(percent\)/);
  assert.match(source, /materialTextureKeyValid\(editDraft\.texture\)/);
  assert.match(source, /const nameDraft = tab === 'edit'/);
  assert.match(header, /readOnly=\{nameDraft === null \|\| !canEditMaterial\}/);
  assert.ok(!source.includes('readOnly={nameDraft'), 'the name input moved out of the body');
  assert.match(source, /const previewEntry = tab === 'edit'/);
  assert.match(edit, /type="range"/);
  assert.equal((edit.match(/type="range"/g) ?? []).length, 1, 'only the real opacity slider');
  assert.equal((edit.match(/type="number"/g) ?? []).length, 1, 'only the real opacity percent field');
  assert.equal(
    (source.match(/type="range"|type="number"/g) ?? []).length,
    0,
    'the Edit inputs moved out of the body',
  );
  assert.match(edit, /disabled=\{!canSave\}/);
  assert.match(source, /saveCommands === null/);
  assert.match(notice, /role="alert"/);
  assert.match(edit, /role="alert"/);
  assert.ok(!source.includes('role="alert"'), 'the notice markup moved out of the body');
  assert.ok(source.includes('<MaterialsPanelNotice kind={noticeKind} reason={state.reason} />'));
  assert.match(source, /state\.reason/);
  assert.match(source, /const canDelete = canEditMaterial && deleteCommand !== null;/);
  assert.match(edit, /disabled=\{!canDelete\}/);

  for (const field of fields) {
    assert.ok(edit.includes(`'${field}'`), `the unavailable field ${field} is rendered`);
  }
  assert.ok(!source.includes('renderUnavailableCheck'), 'the unavailable rows live in the Edit view');
  assert.match(edit, /renderUnavailableCheck = \(field: MaterialUnavailableField\)/);
  assert.match(edit, /<input type="checkbox" checked=\{false\} readOnly disabled \/>/);

  const actionsAt = edit.indexOf('concept-materialsPanel__editActions');
  assert.ok(actionsAt > formAt, 'the save/cancel/delete actions close the form');
  const beforeActions = edit.slice(formAt, actionsAt);
  assert.doesNotMatch(
    beforeActions,
    /runCommand|dispatch|MATERIAL\s+"/,
    'the unavailable official groups neither dispatch nor print fake values',
  );
  assert.doesNotMatch(beforeActions, /value=\{\d/, 'no fabricated numeric values');
});

test('the Materials panel wires Select/Edit tabs and every real command path', async () => {
  const source = await readModule('domains/concept/MaterialsPanel.tsx');
  const header = await readModule('domains/concept/MaterialsPanelHeader.tsx');
  const tabs = await readModule('domains/concept/MaterialsPanelTabs.tsx');
  const actions = await readModule('domains/concept/MaterialsPanelActions.tsx');
  const modeMenu = await readModule('domains/concept/MaterialsPanelModeMenu.tsx');
  assert.match(source, /readMaterials\(invoke\)/);
  assert.match(source, /paintCommand\(entry\.name\)/);
  assert.match(source, /paintCommand\(selectedEntry\.name\)/);
  assert.match(source, /materialEditCommands\(material, editDraft\)/);
  assert.match(source, /materialDeleteCommand\(material\.name\)/);
  assert.match(source, /materialPanelNewCommand\(knownNames\)/);
  assert.match(source, /materialPanelCopyCommand\(selectedEntry\.name, knownNames\)/);
  assert.match(source, /shell\.runCommand\('MATERIALS'\)/);
  assert.match(source, /openMaterialsBrowser\(\)/);
  assert.match(source, /shell\.canCommand\('PAINT'\)/);
  assert.match(source, /shell\.canCommand\('MATERIAL'\)/);
  assert.match(source, /shell\.canCommand\('MATERIALS'\)/);
  assert.match(tabs, /role="tab"/);
  assert.match(tabs, /aria-selected=\{tab === 'select'\}/);
  assert.match(tabs, /aria-selected=\{tab === 'edit'\}/);
  assert.match(tabs, /onSwitchTab/);
  assert.match(modeMenu, /onContextMenu=/);
  assert.match(modeMenu, /role="menuitemradio"/);
  assert.match(modeMenu, /onSelect\(option\)/);
  assert.match(source, /setMaterialThumbnailMode\(option\)/);
  assert.match(header, /readOnly/);
  assert.match(actions, /disabled=\{!canReadReport\}/);
  assert.ok(!source.includes('role="tab"'), 'the tab markup moved out of the body');
  assert.ok(!source.includes('role="menuitemradio"'), 'the mode menu moved out of the body');
  assert.ok(!source.includes('readOnly'), 'the name input moved out of the body');
  assert.doesNotMatch(source, /SketchUp|Trimble|2026/);
  assert.doesNotMatch(source, /\bPBR\b/i, 'no invented PBR write path');
  assert.doesNotMatch(
    source,
    /MATERIAL[^\n]*(?:METAL|ROUGH|NORMAL|OCCLUSION|SECTION)/,
    'the unavailable official fields dispatch no materials command',
  );
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/, 'no hardcoded CJK copy');

  const tray = await readModule('domains/ui/tray-panels.tsx');
  assert.match(tray, /export \{ MaterialsBody \} from '\.\.\/concept\/MaterialsPanel\.tsx'/);
  assert.doesNotMatch(tray, /readMaterials\(invoke\)/, 'the tray wrapper no longer owns the read');
  const body = await readModule('domains/ui/tray-body.tsx');
  // The concept Default Tray supplies `.concept-tray--default
  // .concept-tray__body` itself, so only the BIM tray entry wraps the body.
  assert.match(body, /case 'materials': return panel\.id === 'bim\.materials'/);
  assert.match(body, /<div className="concept-tray--default bim-materials-tray">/);
  assert.match(body, /:\s*<MaterialsBody \/>;/);
});

test('the panel stylesheet keeps the reference metrics, 5 columns and the blue selection frame', async () => {
  const fixture = JSON.parse(await readFile(
    new URL('./fixtures/concept-materials-panel.json', import.meta.url),
    'utf8',
  ));
  const css = await readModule('domains/concept/concept-materials.css');
  assert.match(css, /\.concept-tray--default \.concept-tray__body \.concept-materialsPanel/);
  assert.match(css, new RegExp(
    `grid-template-columns:\\s*repeat\\(${fixture.grid.columns},\\s*minmax\\(0,\\s*1fr\\)\\)`,
  ));
  assert.ok(css.includes(`height: ${fixture.preview.height}px;`));
  assert.ok(css.includes(`background: ${fixture.preview.background};`));
  assert.ok(css.includes(`gap: ${fixture.grid.gap}px;`));
  assert.ok(css.includes(`max-height: ${fixture.grid.maxHeight}px;`));
  assert.ok(css.includes(`padding: ${fixture.grid.padding}px;`));
  assert.ok(css.includes('overflow-y: auto;'));
  assert.ok(css.includes(
    `border: ${fixture.tile.selectedBorderWidth}px solid ${fixture.tile.selectedBorderColor};`,
  ));
  assert.ok(css.includes(`aspect-ratio: ${fixture.tile.aspectRatio};`));
  assert.ok(css.includes(`width: ${fixture.cube.previewWidth}px;`));
  assert.ok(css.includes(`height: ${fixture.cube.previewHeight}px;`));
  assert.ok(css.includes(`width: ${fixture.cube.tileWidth}px;`));
  assert.ok(css.includes(`height: ${fixture.cube.tileHeight}px;`));
  assert.ok(css.includes(`border-top: 1px solid ${fixture.edit.groupBorderColor};`));
  assert.ok(css.includes(`padding-top: ${fixture.edit.groupPaddingTop}px;`));
  assert.ok(css.includes(`width: ${fixture.edit.colorWidth}px;`));
  assert.ok(css.includes(`height: ${fixture.edit.colorHeight}px;`));
  assert.ok(css.includes(`width: ${fixture.edit.opacityNumberWidth}px;`));
  assert.ok(css.includes(`color: ${fixture.edit.disabledColor};`));
  assert.ok(css.includes(`background: ${fixture.edit.disabledBackground};`));
  assert.ok(css.includes(`color: ${fixture.edit.invalidColor};`));
  assert.ok(css.includes(`color: ${fixture.edit.hintColor};`));
  assert.ok(css.includes(`font-size: ${fixture.edit.hintFontSize}px;`));
  assert.doesNotMatch(css, /url\(|data:image|SketchUp|Trimble/i, 'no copied reference image');

  // Every rule stays scoped under the concept tray body; nothing shared changes.
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = stripped
    .split('}')
    .map(rule => rule.split('{')[0].trim())
    .filter(Boolean);
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    for (const one of selector.split(',')) {
      assert.ok(
        one.trim().startsWith('.concept-tray--default .concept-tray__body .concept-materialsPanel'),
        one.trim(),
      );
    }
  }
});

test('the new Materials copy is bilingual, user-facing and complete', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const staticKeys = [
    'concept.materials.panel.preview_label',
    'concept.materials.panel.toolbar',
    'concept.materials.panel.new',
    'concept.materials.panel.copy',
    'concept.materials.panel.preview_mode',
    'concept.materials.panel.mode_menu',
    'concept.materials.panel.source_label',
    'concept.materials.panel.source.document',
    'concept.materials.panel.grid_label',
    'concept.materials.panel.textured',
    'concept.materials.empty',
    'concept.materials.search',
    'concept.materials.search_clear',
    'concept.materials.no_matches',
  ];
  for (const key of staticKeys) {
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, key);
  }
  for (const source of MATERIAL_PALETTE_SOURCES) {
    const key = materialSourceLabelKey(source);
    assert.match(key, /^concept\.materials\.panel\.source\./);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
  }
  for (const mode of MATERIAL_THUMBNAIL_MODES) {
    const key = materialThumbnailModeLabelKey(mode);
    assert.match(key, /^concept\.materials\.panel\.mode\./);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
  }
  const banned = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bstub\b|\bADR\b|\bcontract\b|\bhost\b|宿主/;
  for (const key of Object.keys(zh).filter(name => name.startsWith('concept.materials.'))) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.doesNotMatch(zh[key], banned, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], banned, `en ${key}`);
  }
  const helper = await readModule('domains/concept/materials-panel.ts');
  const panel = await readModule('domains/concept/MaterialsPanel.tsx');
  const gallery = await readModule('domains/concept/MaterialsGallery.tsx');
  const search = await readModule('domains/concept/MaterialsSearch.tsx');
  const preview = await readModule('domains/concept/MaterialsPreview.tsx');
  const edit = await readModule('domains/concept/MaterialsPanelEdit.tsx');
  const header = await readModule('domains/concept/MaterialsPanelHeader.tsx');
  const tabs = await readModule('domains/concept/MaterialsPanelTabs.tsx');
  const notice = await readModule('domains/concept/MaterialsPanelNotice.tsx');
  const actions = await readModule('domains/concept/MaterialsPanelActions.tsx');
  const modeMenu = await readModule('domains/concept/MaterialsPanelModeMenu.tsx');
  const combined = helper + panel + gallery + search + preview + edit
    + header + tabs + notice + actions + modeMenu;
  for (const suffix of [
    'preview_label', 'toolbar', 'new', 'copy', 'preview_mode', 'mode_menu',
    'source_label', 'source.document', 'grid_label', 'textured',
    'edit_use_texture', 'edit_use_texture_hint', 'edit_texture_hint',
    'edit_opacity', 'edit_invalid', 'edit_choose', 'edit_unavailable',
  ]) {
    assert.ok(
      combined.includes(`concept.materials.panel.${suffix}`)
        || combined.includes(`concept.materials.${suffix}`),
      suffix,
    );
  }
});
