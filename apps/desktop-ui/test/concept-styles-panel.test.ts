// The concept Styles tray panel: the two real display styles, the Select/Edit
// tabs, the honest disabled official Edit categories, every command path
// (VSCURRENT / GUIDE STYLE / EDGES / EDGECOLOR), the measured stylesheet values
// and the bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

import {
  STYLE_EDIT_GROUPS,
  STYLE_GALLERY_COLUMNS,
  STYLE_GALLERY_KEYS,
  STYLE_IN_MODEL_COUNT,
  STYLE_PANEL_TABS,
  edgeColorCommand,
  isStyleGalleryKey,
  styleGalleryNavigation,
  stylePanelDescriptionKey,
  stylePanelTabLabelKey,
  stylePanelTileLabelKey,
  stylePanelToken,
} from '../src/domains/concept/styles-panel.ts';
import {
  STYLE_TOKENS,
  guideStyleColorCommand,
  guideStyleDashCommand,
  styleCommand,
  styleLabelKey,
} from '../src/domains/concept/styles.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const FIXTURE = new URL('./fixtures/sketchup-2026-styles-panel.json', import.meta.url);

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

test('the Styles panel has Select and Edit tabs and exactly two built-in styles', () => {
  assert.deepEqual([...STYLE_PANEL_TABS], ['select', 'edit']);
  assert.deepEqual([...STYLE_TOKENS], ['WIREFRAME', 'SHADED']);
  assert.equal(STYLE_IN_MODEL_COUNT, STYLE_TOKENS.length);
  assert.equal(STYLE_IN_MODEL_COUNT, 2);
  assert.equal(stylePanelTabLabelKey('select'), 'concept.styles.panel.tab.select');
  assert.equal(stylePanelTabLabelKey('edit'), 'concept.styles.panel.tab.edit');
});

test('the current style is only highlighted when the host reports an admitted token', () => {
  assert.equal(stylePanelToken('WIREFRAME'), 'WIREFRAME');
  assert.equal(stylePanelToken('SHADED'), 'SHADED');
  for (const refused of ['REALISTIC', 'CONCEPTUAL', 'XRAY', '', null, undefined, 1]) {
    assert.equal(stylePanelToken(refused), null, String(refused));
  }
  for (const token of STYLE_TOKENS) {
    assert.equal(stylePanelTileLabelKey(token), styleLabelKey(token));
    assert.match(stylePanelDescriptionKey(token), /^concept\.styles\.panel\.description\./);
  }
  assert.notEqual(
    stylePanelDescriptionKey('WIREFRAME'),
    stylePanelDescriptionKey('SHADED'),
    'each real token has its own factual description',
  );
});

test('only the backed Edit categories are enabled, in the official order', () => {
  assert.deepEqual(STYLE_EDIT_GROUPS.map(group => group.id), [
    'edges', 'faces', 'background', 'watermark', 'modeling',
  ]);
  assert.deepEqual(
    STYLE_EDIT_GROUPS.filter(group => group.available).map(group => group.id),
    ['edges', 'modeling'],
  );
  assert.deepEqual(
    STYLE_EDIT_GROUPS.filter(group => !group.available).map(group => group.id),
    ['faces', 'background', 'watermark'],
  );
  for (const group of STYLE_EDIT_GROUPS) {
    assert.match(group.labelKey, /^concept\.styles\.panel\.group\./);
  }
});

test('the edge colour helper keeps the exact EDGECOLOR grammar', () => {
  assert.equal(edgeColorCommand([10, 20, 30]), 'EDGECOLOR 10 20 30');
  assert.equal(edgeColorCommand([0, 0, 0]), 'EDGECOLOR 0 0 0');
  assert.equal(edgeColorCommand([-1, 300, Number.NaN]), 'EDGECOLOR 0 255 0');
  assert.equal(edgeColorCommand([1.4, 2.6, 255.9]), 'EDGECOLOR 1 3 255');
});

test('the tile gallery navigation follows the grid rows/columns and clamps at every edge', () => {
  assert.equal(STYLE_GALLERY_COLUMNS, 5);
  assert.deepEqual([...STYLE_GALLERY_KEYS], [
    'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End',
  ]);
  for (const key of STYLE_GALLERY_KEYS) assert.equal(isStyleGalleryKey(key), true, key);
  // Activation and unrelated keys are never handled by the gallery.
  for (const key of ['Enter', ' ', 'Spacebar', 'Escape', 'Delete', 'Tab', 'a']) {
    assert.equal(isStyleGalleryKey(key), false, key);
    assert.deepEqual(
      styleGalleryNavigation(STYLE_TOKENS, 'WIREFRAME', key),
      { handled: false, target: null },
      key,
    );
  }
  // Two real tiles in a five-column grid sit on one row: left/right move,
  // up/down stay put, and every edge clamps instead of wrapping.
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'WIREFRAME', 'ArrowRight'),
    { handled: true, target: 'SHADED' },
  );
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'SHADED', 'ArrowRight'),
    { handled: true, target: null },
  );
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'SHADED', 'ArrowLeft'),
    { handled: true, target: 'WIREFRAME' },
  );
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'WIREFRAME', 'ArrowLeft'),
    { handled: true, target: null },
  );
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'WIREFRAME', 'ArrowDown'),
    { handled: true, target: null },
  );
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'SHADED', 'ArrowUp'),
    { handled: true, target: null },
  );
  // Home/End reach the first/last real tile without wrapping past them.
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'SHADED', 'Home'),
    { handled: true, target: 'WIREFRAME' },
  );
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'WIREFRAME', 'End'),
    { handled: true, target: 'SHADED' },
  );
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'WIREFRAME', 'Home'),
    { handled: true, target: null },
  );
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'SHADED', 'End'),
    { handled: true, target: null },
  );
  // Vertical movement follows the column count (one column = one tile per row).
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'WIREFRAME', 'ArrowDown', 1),
    { handled: true, target: 'SHADED' },
  );
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'SHADED', 'ArrowUp', 1),
    { handled: true, target: 'WIREFRAME' },
  );
  // Empty or unknown input never targets a nonexistent/disabled tile.
  assert.deepEqual(
    styleGalleryNavigation([], 'WIREFRAME', 'ArrowRight'),
    { handled: true, target: null },
  );
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'UNKNOWN' as never, 'Home'),
    { handled: true, target: null },
  );
  // A zero/non-finite column count falls back to one column.
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'WIREFRAME', 'ArrowDown', 0),
    { handled: true, target: 'SHADED' },
  );
  assert.deepEqual(
    styleGalleryNavigation(STYLE_TOKENS, 'WIREFRAME', 'ArrowDown', Number.NaN),
    { handled: true, target: 'SHADED' },
  );
});

test('the Styles tiles move focus with arrows/Home/End and keep Enter/Space native', async () => {
  const source = await readModule('domains/concept/StylesPanel.tsx');
  // The tile button carries the only key handler in the panel; Edit controls,
  // switches and colour inputs are left untouched.
  assert.match(source, /data-style-token=\{token\}/);
  assert.equal((source.match(/onKeyDown=/g) ?? []).length, 1);
  assert.match(source, /onKeyDown=\{event => tileKeyDown\(event, token\)\}/);
  // The handler guards availability, delegates movement and prevents default /
  // bubbling only for recognized gallery keys before moving real focus.
  assert.match(source, /if \(!styleAvailable\) return;/);
  assert.match(source, /styleGalleryNavigation\(STYLE_TOKENS, token, event\.key\)/);
  assert.match(source, /if \(!navigation\.handled\) return;/);
  assert.match(source, /event\.preventDefault\(\);/);
  assert.match(source, /event\.stopPropagation\(\);/);
  assert.match(source, /querySelector<HTMLButtonElement>/);
  assert.match(source, /if \(next != null && !next\.disabled\) next\.focus\(\);/);
  // Enter/Space activation and every command stay outside the key handler.
  const start = source.indexOf('const tileKeyDown');
  const end = source.indexOf('return (', start);
  assert.ok(start >= 0 && end > start);
  const handler = source.slice(start, end);
  assert.doesNotMatch(handler, /runCommand|styleCommand|VSCURRENT/);
  assert.doesNotMatch(handler, /'Enter'|' '|'Space'|Spacebar/);
  assert.doesNotMatch(handler, /REALISTIC|CONCEPTUAL|XRAY/);
  // Still no invented IPC, storage or style tokens introduced by the gallery.
  assert.doesNotMatch(source, /invoke\(|cad_command|cad_set_|localStorage|sessionStorage/);
  const helper = await readModule('domains/concept/styles-panel.ts');
  const helperCode = helper
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/\/\/.*$/gm, '');
  assert.doesNotMatch(helperCode, /localStorage|sessionStorage|cad_command|cad_set_|invoke\(/);
});

test('every Styles panel line is admitted by the shared command grammar', () => {
  const lines = [
    ...STYLE_TOKENS.map(styleCommand),
    guideStyleColorCommand([10, 20, 30]),
    guideStyleDashCommand(true),
    guideStyleDashCommand(false),
    'EDGES',
    edgeColorCommand([255, 128, 0]),
    'EDGECOLOR DEFAULT',
  ];
  for (const line of lines) {
    assert.deepEqual(admitCommandText(line, { status: LOADED }), {
      kind: 'admitted',
      command: line,
      reasonKey: null,
    }, line);
  }
});

test('the Select tab lists the two real styles, highlights the host current style and dispatches VSCURRENT', async () => {
  const source = await readModule('domains/concept/StylesPanel.tsx');
  assert.match(source, /import '\.\/concept-styles\.css';/);
  assert.match(source, /stylePanelToken\(shell\.status\?\.visualStyle \?\? null\)/);
  assert.match(source, /STYLE_TOKENS\.map\(token =>/);
  assert.match(source, /const selected = current === token;/);
  assert.match(source, /aria-pressed=\{selected\}/);
  assert.match(source, /selected \? 'is-selected' : ''/);
  assert.match(source, /shell\.runCommand\(styleCommand\(token\)\)/);
  assert.match(source, /shell\.canCommand\('VSCURRENT'\)/);
  assert.match(source, /disabled=\{!styleAvailable\}/);
  assert.match(source, /title=\{styleAvailable \? t\(stylePanelTileLabelKey\(token\)\) : unavailable\}/);
  assert.match(source, /STYLE_IN_MODEL_COUNT/);
  assert.match(source, /stylePanelDescriptionKey\(current\)/);
  assert.match(source, /<StylePreviewArt token=\{current\} \/>/);
  assert.match(source, /role="tablist"/);
  assert.match(source, /role="tab"/);
  assert.match(source, /aria-selected=\{tab === option\}/);
  assert.match(source, /stylePanelTabLabelKey\(option\)/);
  // No style token outside the two real ones and no fabricated style library.
  assert.doesNotMatch(source, /REALISTIC|CONCEPTUAL|XRAY|ARCHITECTURAL|Default Styles/);
});

test('the Edit tab wires the real edge and guide commands and disables unbacked categories', async () => {
  const source = await readModule('domains/concept/StylesPanel.tsx');
  assert.match(source, /shell\.canCommand\('GUIDE'\) && hasDocument/);
  assert.match(source, /shell\.canCommand\('EDGES'\)/);
  assert.match(source, /shell\.canCommand\('EDGECOLOR'\)/);
  assert.match(source, /shell\.runCommand\('EDGES'\)/);
  assert.match(source, /shell\.runCommand\(edgeColorCommand\(rgb\)\)/);
  assert.match(source, /shell\.runCommand\('EDGECOLOR DEFAULT'\)/);
  assert.match(source, /shell\.runCommand\(guideStyleColorCommand\(rgb\)\)/);
  assert.match(source, /shell\.runCommand\(guideStyleDashCommand\(!guideDashed\)\)/);
  assert.match(source, /role="switch"/);
  assert.match(source, /aria-checked=\{bodyEdges\}/);
  assert.match(source, /aria-checked=\{guideDashed\}/);
  assert.match(source, /disabled=\{!guideAvailable\}/);
  assert.match(source, /disabled=\{!edgesAvailable\}/);
  assert.match(source, /disabled=\{!edgeColorAvailable \|\| bodyEdges === false\}/);
  // Official categories this build cannot back stay disabled with a short
  // neutral title and no invented values.
  assert.match(source, /STYLE_EDIT_GROUPS\.map\(entry =>/);
  assert.match(source, /disabled=\{!entry\.available\}/);
  assert.match(source, /title=\{entry\.available \? undefined : unavailable\}/);
  // Interface appearance is an extra group with the existing theme toggle.
  assert.match(source, /<ThemeToggle \/>/);
  assert.match(source, /concept\.styles\.panel\.theme_hint/);
  // Honest real states rather than fabricated values.
  assert.match(source, /concept\.styles\.panel\.no_document/);
  assert.match(source, /concept\.styles\.panel\.edges_off/);
  assert.match(source, /shell\.status\?\.guideStyle \?\? null/);
  assert.match(source, /shell\.status\?\.bodyEdges \?\? true/);
  assert.match(source, /shell\.status\?\.bodyEdgeColor \?\? DEFAULT_EDGE_COLOR/);
});

test('the Styles panel stays on the shell funnel with no invented copy or direct IPC', async () => {
  const source = await readModule('domains/concept/StylesPanel.tsx');
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/, 'no hardcoded CJK copy');
  assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027|AutoCAD/);
  assert.doesNotMatch(source, /invoke\(|cad_command|cad_set_|localStorage|sessionStorage/);
  assert.doesNotMatch(source, /metallic|roughness|watermarkEnabled|skyColor/i, 'no invented style fields');
  const helper = await readModule('domains/concept/styles-panel.ts');
  const code = helper
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/\/\/.*$/gm, '');
  assert.doesNotMatch(code, /localStorage|sessionStorage|cad_command|cad_set_|invoke\(/);
  const body = await readModule('domains/ui/tray-bodies.tsx');
  assert.match(body, /import \{ StylesPanel \} from '\.\.\/concept\/StylesPanel\.tsx';/);
  assert.match(body, /export function StylesBody\(\) \{\n  return <StylesPanel \/>;\n\}/);
});

test('the Styles stylesheet matches the reference metrics and stays scoped to this panel', async () => {
  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  const css = await readModule('domains/concept/concept-styles.css');
  assert.match(css, /\.concept-tray--default \.concept-tray__body \.concept-stylesPanel \{/);
  assert.equal(STYLE_GALLERY_COLUMNS, fixture.grid.columns, 'nav columns match the stylesheet grid');
  assert.ok(css.includes(`width: ${fixture.preview.width}px;`));
  assert.ok(css.includes(`height: ${fixture.preview.height}px;`));
  assert.ok(css.includes(`border: 1px solid ${fixture.preview.border};`));
  assert.ok(css.includes(`background: ${fixture.preview.background};`));
  assert.ok(css.includes(`min-height: ${fixture.tabs.minHeight}px;`));
  assert.ok(css.includes(`border-bottom: 1px solid ${fixture.tabs.border};`));
  assert.ok(css.includes(`background: ${fixture.tabs.activeBackground};`));
  assert.ok(css.includes(`height: ${fixture.collection.height}px;`));
  assert.ok(css.includes(`border: 1px solid ${fixture.collection.border};`));
  assert.ok(css.includes(`background: ${fixture.collection.background};`));
  assert.ok(css.includes(
    `grid-template-columns: repeat(${fixture.grid.columns}, minmax(0, 1fr));`,
  ));
  assert.ok(css.includes(`gap: ${fixture.grid.gap}px;`));
  assert.ok(css.includes(`max-height: ${fixture.grid.maxHeight}px;`));
  assert.ok(css.includes(`padding: ${fixture.grid.padding}px;`));
  assert.ok(css.includes(`aspect-ratio: ${fixture.grid.tileAspectRatio};`));
  assert.ok(css.includes(
    `border: ${fixture.grid.selectedBorderWidth}px solid ${fixture.grid.selectedBorderColor};`,
  ));
  assert.ok(css.includes(`width: ${fixture.switch.width}px;`));
  assert.ok(css.includes(`height: ${fixture.switch.height}px;`));
  assert.ok(css.includes(`width: ${fixture.switch.thumb}px;`));
  assert.ok(css.includes(`height: ${fixture.switch.thumb}px;`));
  assert.ok(css.includes(`left: 13px;`));
  assert.ok(css.includes(`width: ${fixture.art.previewWidth}px;`));
  assert.ok(css.includes(`height: ${fixture.art.previewHeight}px;`));
  assert.ok(css.includes(`width: ${fixture.art.tileWidth}px;`));
  assert.ok(css.includes(`height: ${fixture.art.tileHeight}px;`));
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.doesNotMatch(stripped, /url\(|data:image|SketchUp|Trimble/i, 'no copied reference image');
  // Every rule stays scoped under the concept tray body; nothing shared changes.
  const selectors = stripped
    .split('}')
    .map(rule => rule.split('{')[0].trim())
    .filter(Boolean);
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    for (const one of selector.split(',')) {
      assert.ok(
        one.trim().startsWith('.concept-tray--default .concept-tray__body .concept-stylesPanel'),
        one.trim(),
      );
    }
  }
});

test('the Styles copy is bilingual, complete and free of development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.styles.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.styles.')).sort();
  assert.deepEqual(zhKeys, enKeys);
  const required = [
    'panel.tab.select',
    'panel.tab.edit',
    'panel.in_model',
    'panel.style_count',
    'panel.styles_label',
    'panel.preview_label',
    'panel.none',
    'panel.none_hint',
    'panel.unavailable',
    'panel.no_document',
    'panel.edges_off',
    'panel.on',
    'panel.off',
    'panel.session_hint',
    'panel.keyboard_hint',
    'panel.theme_hint',
    'panel.groups_label',
    'panel.group.edges',
    'panel.group.faces',
    'panel.group.background',
    'panel.group.watermark',
    'panel.group.modeling',
    'panel.description.wireframe',
    'panel.description.shaded',
  ];
  const banned = /SketchUp|Trimble|AutoCAD|SolidWorks|Revit|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bpending\b|宿主|\bhost\b|stub/i;
  for (const suffix of required) {
    const key = `concept.styles.${suffix}`;
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.doesNotMatch(zh[key], banned, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], banned, `en ${key}`);
  }
  for (const key of zhKeys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.doesNotMatch(zh[key], banned, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], banned, `en ${key}`);
  }
  for (const locale of [zh, en]) {
    assert.match(locale['concept.styles.panel.style_count'], /\{count\}/);
  }
  const source = await readModule('domains/concept/StylesPanel.tsx');
  const helper = await readModule('domains/concept/styles-panel.ts');
  const combined = source + helper;
  for (const suffix of required) {
    assert.ok(combined.includes(`concept.styles.${suffix}`), suffix);
  }
});
