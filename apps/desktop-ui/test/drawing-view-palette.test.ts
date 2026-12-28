// Drawing View Palette layout contract.
//
// The reference's Task Pane View Palette content panel is a two-column grid of
// standard-view thumbnails with a yellow instruction strip. This build keeps
// the shipped real buttons (`DRAWVIEW` spellings) and renders them as compact
// icon tiles instead of a single-column tree; the source-view section keeps its
// existing rows, commands and empty state untouched.
//
// These are plain source checks (no DOM library, no browser): the component is
// read as text, the stylesheet is parsed for selectors/blocks, and the catalog
// keys are cross-checked so the layout change cannot smuggle in a new key,
// command, IPC call or storage.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const SOURCE = 'domains/drawing/ViewPalette.tsx';
const CSS = 'domains/drawing/drawing-view-palette.css';
const ROOT = '.drawing-view-palette';
const CATALOG_KEYS = [
  'drawing.view_palette.hint',
  'drawing.view_palette.no_sheet',
  'drawing.view_palette.rotation_invalid',
  'drawing.view_palette.rotation_label',
  'drawing.view_palette.scale_invalid',
  'drawing.view_palette.scale_label',
  'drawing.view_palette.source_empty',
  'drawing.view_palette.source_hint',
  'drawing.view_palette.source_views',
  'drawing.view_palette.standard_views',
];

function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function rules(css) {
  const text = stripComments(css);
  const out = [];
  for (const chunk of text.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

function blockFor(css, selector) {
  const found = rules(css).find(rule => rule.selector === selector);
  assert.ok(found, `missing rule: ${selector}`);
  return found.body;
}

function compact(text) {
  return text.replace(/\s+/g, ' ');
}

function stripJsComments(text) {
  return text
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('standard views render as a two-column tile grid over the same nine commands', async () => {
  const source = await readModule(SOURCE);
  const text = compact(source);

  assert.ok(
    source.includes(
      "import { VIEW_PALETTE_ITEMS, sourceViewCommand, viewPaletteCommand } from './view-palette.ts';",
    ),
  );
  assert.ok(source.includes('{VIEW_PALETTE_ITEMS.map(item => ('), 'the grid still maps the model rows');
  assert.ok(text.includes('className="drawing-view-palette__views"'), 'the list uses the grid class');
  assert.ok(text.includes('className="drawing-view-palette__view"'), 'each tile is a grid item');
  assert.ok(
    text.includes('className="drawing-sheets__select drawing-view-palette__tile"'),
    'the real select semantics stay on the tile button',
  );
  assert.ok(text.includes('disabled={!canInsert}'), 'non-paper sheets still disable every insert tile');
  assert.ok(
    text.includes('onClick={() => insert(item.direction)}'),
    'the tile composes its command from the model direction and the scale field',
  );
  assert.ok(text.includes('className="drawing-view-palette__thumb" aria-hidden="true"'), 'icon well is decorative');
  assert.ok(text.includes('<Icon name={item.icon} size={22} />'), 'the tile keeps the item icon');
  assert.ok(text.includes('className="drawing-view-palette__label"'), 'the tile keeps the catalog label');
  assert.ok(text.includes('{t(item.labelKey)}'), 'the label still comes from the item catalog key');

  // The standard views must no longer be a single-column `.sw-tree` list; the
  // source-view section below still owns that list.
  const standardStart = source.indexOf('drawing-view-palette__section--standard');
  const sourceStart = source.indexOf('drawing-view-palette__section--source');
  assert.ok(standardStart !== -1 && sourceStart !== -1 && standardStart < sourceStart);
  const standardSection = source.slice(standardStart, sourceStart);
  assert.ok(!standardSection.includes('className="sw-tree"'), 'standard views are not a sw-tree list');

  const css = await readModule(CSS);
  const grid = blockFor(css, `${ROOT} .drawing-view-palette__views`);
  assert.ok(grid.includes('display: grid;'));
  assert.ok(grid.includes('grid-template-columns: repeat(2, minmax(0, 1fr));'), 'two compact columns');
  assert.ok(grid.includes('list-style: none;'));
  const item = blockFor(css, `${ROOT} .drawing-view-palette__view`);
  assert.ok(item.includes('min-width: 0;'), 'grid items may shrink');
  const tile = blockFor(css, `${ROOT} .drawing-view-palette__tile`);
  assert.ok(tile.includes('flex-direction: column;'));
  assert.ok(tile.includes('min-width: 0;'));
  assert.ok(tile.includes('width: 100%;'));
  assert.ok(tile.includes('min-height: 66px;'), 'tiles keep a thumbnail height');
  const label = blockFor(css, `${ROOT} .drawing-view-palette__label`);
  assert.ok(label.includes('-webkit-line-clamp: 2;'), 'long labels clamp to two lines');
  assert.ok(label.includes('overflow-wrap: anywhere;'));
});

test('the hint is a yellow banner scoped to the View Palette', async () => {
  const source = await readModule(SOURCE);
  const text = compact(source);
  assert.ok(
    text.includes('className="concept-panel__hint drawing-view-palette__hint"'),
    'the existing hint key keeps the banner class',
  );
  assert.ok(text.includes("{t('drawing.view_palette.hint')}"), 'the hint copy is the existing key');

  const css = await readModule(CSS);
  const hint = blockFor(css, `${ROOT} .drawing-view-palette__section .drawing-view-palette__hint`);
  assert.ok(hint.includes('background: #ffff80;'), 'banner fill matches the reference yellow');
  assert.ok(hint.includes('color: #1f1f1f;'), 'banner text stays readable on yellow');
  assert.ok(hint.includes('min-height: 21px;'), 'banner keeps the reference 21px strip');
  assert.ok(hint.includes('border: 1px solid #c8c850;'));
  assert.ok(hint.includes('margin: 0;'));

  const parsed = rules(css);
  assert.ok(parsed.length > 8, `expected the full palette layout, got ${parsed.length} rules`);
  for (const { selector } of parsed) {
    for (const part of selector.split(',')) {
      const trimmed = part.trim();
      assert.ok(trimmed.startsWith(ROOT), `unscoped selector: ${trimmed}`);
    }
  }
  assert.ok(
    !parsed.some(rule => rule.selector.split(',').some(part => part.trim() === '.concept-panel__hint')),
    'the shared concept hint is never restyled',
  );
});

test('the no-sheet notice still renders before the hint when not on a paper sheet', async () => {
  const source = await readModule(SOURCE);
  const text = compact(source);
  assert.ok(source.includes('{canInsert ? null : ('), 'the notice stays conditional on the sheet');
  assert.ok(
    text.includes('className="concept-panel__hint drawing-view-palette__no-sheet"'),
    'the notice keeps its hint styling plus its local class',
  );
  assert.ok(text.includes("{t('drawing.view_palette.no_sheet')}"), 'the notice copy is unchanged');

  const notice = source.indexOf('drawing.view_palette.no_sheet');
  const hint = source.indexOf('drawing.view_palette.hint');
  assert.ok(notice !== -1 && hint !== -1 && notice < hint, 'no-sheet explains the state above the hint');
});

test('source views keep the existing rows, commands and empty state', async () => {
  const source = await readModule(SOURCE);
  const text = compact(source);
  assert.ok(source.includes("const sourceViews = sourceSurfacesOf(shell.status).filter(row => row.kind === 'view');"));
  assert.ok(source.includes('drawing-view-palette__section--source'), 'the source section has its divider');
  assert.ok(source.includes('{t(\'drawing.view_palette.source_views\')}'));
  assert.ok(source.includes('const command = sourceViewCommand(row);'), 'row commands still come from the model');
  assert.ok(source.includes('className="sw-tree"'), 'source rows keep the shared tree layout');
  assert.ok(source.includes('className="sw-tree__row"'));
  assert.ok(source.includes('className="drawing-sheets__select"'), 'command rows keep the select class');
  assert.ok(source.includes('command === null ?'), 'informational rows stay informational');
  assert.ok(source.includes('<Icon name="reference" size={13} />'));
  assert.ok(source.includes('sourceViews.length === 0 ?'));
  assert.ok(source.includes("{t('drawing.view_palette.source_empty')}"), 'the empty state is unchanged');
  assert.ok(source.includes("{t('drawing.view_palette.source_hint')}"), 'the source hint is unchanged');
  assert.ok(text.includes("const label = row.name !== '' ? row.name : `#${row.id}`;"));
});

test('the scale and rotation fields validate locally and do not dispatch on bad text', async () => {
  const source = await readModule(SOURCE);
  const text = compact(source);
  assert.ok(
    text.includes("const [scaleText, setScaleText] = useState('1');"),
    'the scale field defaults to 1',
  );
  assert.ok(
    text.includes("const [scaleError, setScaleError] = useState('');"),
    'the field error starts empty',
  );
  assert.ok(
    text.includes("const [rotateText, setRotateText] = useState('');"),
    'the rotation field starts empty (optional)',
  );
  assert.ok(
    text.includes("const [rotateError, setRotateError] = useState('');"),
    'the rotation error starts empty',
  );
  assert.ok(text.includes('type="number"'), 'the scale field is numeric');
  assert.ok(text.includes('step="any"'), 'fractional scales are allowed');
  assert.ok(text.includes("{t('drawing.view_palette.scale_label')}"), 'the field has a catalog label');
  assert.ok(
    text.includes("{t('drawing.view_palette.rotation_label')}"),
    'the rotation field has a catalog label',
  );
  assert.ok(text.includes('value={scaleText}'), 'the scale input is controlled');
  assert.ok(text.includes('value={rotateText}'), 'the rotation input is controlled');
  assert.ok(
    text.includes(
      "const scaleOk = scaleTrimmed === '' || (Number.isFinite(scale) && scale > 0 && scale <= 1000);",
    ),
    'the scale check stays positive finite and at most 1000',
  );
  assert.ok(
    text.includes("const rotateOk = rotateTrimmed === '' || Number.isFinite(rotate);"),
    'the rotation check accepts any finite number',
  );
  assert.ok(
    text.includes("setScaleError(scaleOk ? '' : t('drawing.view_palette.scale_invalid'));"),
    'invalid scale text names the scale field error',
  );
  assert.ok(
    text.includes("setRotateError(rotateOk ? '' : t('drawing.view_palette.rotation_invalid'));"),
    'invalid rotation text names the rotation field error',
  );
  assert.ok(
    text.includes("setScaleText(event.target.value); setScaleError('');"),
    'editing the scale clears only the scale error',
  );
  assert.ok(
    text.includes("setRotateText(event.target.value); setRotateError('');"),
    'editing the rotation clears only the rotation error',
  );
  assert.ok(
    text.includes('if (!scaleOk || !rotateOk) return;'),
    'either invalid field stops the insert before the helper call',
  );
  assert.ok(
    text.includes('const command = viewPaletteCommand(direction, scaleText, rotateText);'),
    'the component composes the command through the model helper',
  );
  assert.ok(text.includes('if (command === null) {'), 'a null command stops the insert');
  assert.ok(text.includes('role="alert"'), 'the local error is announced');
  assert.ok(text.includes('aria-invalid={scaleError !== \'\'}'), 'the input marks its invalid state');
  assert.ok(
    text.includes('aria-invalid={rotateError !== \'\'}'),
    'the rotation input marks its invalid state',
  );

  // The field guard and the null guard return before `run` is called: bad text
  // dispatches nothing.
  const fieldGuard = source.indexOf('if (!scaleOk || !rotateOk) return;');
  const guard = source.indexOf('if (command === null) {');
  const ret = source.indexOf('return;', guard);
  const dispatch = source.indexOf('void run(command);', guard);
  assert.ok(
    fieldGuard !== -1 && guard !== -1 && ret !== -1 && dispatch !== -1,
    'the field guard, null guard, return and dispatch all exist',
  );
  assert.ok(fieldGuard < guard, 'the field guard runs before the helper null guard');
  assert.ok(ret < dispatch, 'both guards return before the dispatch');
});

test('the rotation field keeps its own error element and local style', async () => {
  const source = await readModule(SOURCE);
  const text = compact(source);
  assert.ok(
    text.includes(
      'className="concept-panel__hint drawing-view-palette__rotation-error" role="alert"',
    ),
    'rotation errors keep their own local error class and alert role',
  );
  assert.ok(text.includes('{rotateError}'), 'the rotation error copy is rendered');
  assert.ok(
    text.includes('className="concept-panel__hint drawing-view-palette__scale-error" role="alert"'),
    'the existing scale error element is unchanged',
  );

  const css = await readModule(CSS);
  const rule = blockFor(
    css,
    `${ROOT} .drawing-view-palette__section .drawing-view-palette__rotation-error`,
  );
  assert.ok(rule.includes('margin: 0;'));
  assert.ok(rule.includes('color: var(--danger);'));

  const labelRule = blockFor(css, `${ROOT} .drawing-view-palette__scale > span`);
  assert.ok(labelRule.includes('flex: 0 0 auto;'));
  assert.ok(labelRule.includes('white-space: nowrap;'));
});

test('the palette uses only its shipped catalog keys and the existing command seam', async () => {
  const source = await readModule(SOURCE);
  const code = stripJsComments(source);
  const literalKeys = [
    ...new Set([...code.matchAll(/\bt\('([^']+)'\)/g)].map(match => match[1])),
  ].sort();
  assert.deepEqual(literalKeys, CATALOG_KEYS, 'only the shipped View Palette keys are referenced');

  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    const paletteKeys = Object.keys(catalog)
      .filter(key => key.startsWith('drawing.view_palette.'))
      .sort();
    assert.deepEqual(paletteKeys, CATALOG_KEYS, `${locale} catalogs carry exactly the View Palette keys`);
    for (const key of CATALOG_KEYS) {
      assert.equal(typeof catalog[key], 'string', `${locale} ${key} exists`);
      assert.ok(catalog[key].length > 0, `${locale} ${key} is not empty`);
    }
  }

  assert.deepEqual([...code.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]), ['cad_command']);
  assert.ok(code.includes("invoke('cad_command', { command })"), 'only the existing command seam is called');
  assert.ok(!code.includes('DRAWVIEW'), 'no command spelling is hard-coded in the component');
  assert.ok(!code.includes('VIEWSOURCE'), 'no source command spelling is hard-coded in the component');
  assert.ok(!code.includes('VIEW RESTORE'), 'no restore command spelling is hard-coded in the component');
  assert.doesNotMatch(code, /localStorage|sessionStorage|indexedDB|persist|useSyncExternalStore/);
});

test('the palette stylesheet stays scoped, asset-free and under the code-file limit', async () => {
  const css = await readModule(CSS);
  const source = await readModule(SOURCE);
  const clean = stripComments(css);
  assert.doesNotMatch(clean, /@(media|supports|import|font-face|keyframes|layer)\b/);
  assert.ok(!clean.includes('url('), 'no external or embedded asset');
  assert.ok(!clean.includes('!important'), 'no specificity escape hatch');
  const root = blockFor(css, ROOT);
  assert.ok(root.includes('min-width: 0;'));
  assert.ok(root.includes('max-width: 100%;'));
  assert.ok(physicalLines(css) <= 1000, `stylesheet has ${physicalLines(css)} lines`);
  assert.ok(physicalLines(source) <= 1000, `component has ${physicalLines(source)} lines`);
  assert.ok(source.includes("import './drawing-view-palette.css';"), 'the component imports its scoped stylesheet');
});
