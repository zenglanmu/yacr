// Layers palette and BIM Visibility/Graphics entry audit.
//
// The shared Layers palette (Layer Properties Manager) is the one surface for
// the layer table: every row action goes through the shared `LayersStore`
// (`cad_layers` read, `cad_create_layer`, `cad_rename_layer`,
// `cad_delete_layer`, `cad_set_active_layer`, `cad_set_layer_visible`,
// `cad_set_layer_property`). This suite pins the audited contracts without a
// DOM: state/empty/no-document/error copy, search/filter/sort locality, row
// action wiring, accessibility attributes, the BIM `bim.visibility` tray entry
// (`TagsBody` -> `LAYER`), stable list keys, touch/overflow/scoped CSS, and the
// absence of new catalog keys, hard-coded CJK/product copy, extra I/O or status
// writes. Reads run against the real pure models and the source text only.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  CREATE_LAYER_COMMAND,
  createLayersStore,
  DELETE_LAYER_COMMAND,
  LAYERS_COMMAND,
  RENAME_LAYER_COMMAND,
  SET_ACTIVE_LAYER_COMMAND,
  SET_LAYER_PROPERTY_COMMAND,
  SET_LAYER_VISIBLE_COMMAND,
  filterLayers,
} from '../src/layers/layers.ts';
import { layersPaletteMessage } from '../src/layers/layer-palette.ts';
import { createTranslator } from '../src/i18n.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ en }, 'en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:Revit|AutoCAD|YACR|SolidWorks|ArchiCAD)\b/i;
const FILE_IO = /\bfetch\s*\(|\bXMLHttpRequest\b|localStorage|sessionStorage|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const DIRECT_INVOKE = /\binvoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

/** The palette source family (components + presentation models). */
const PALETTE_SOURCES = [
  'components/LayersPalette.tsx',
  'components/LayersPaletteTools.tsx',
  'components/LayersPaletteStatus.tsx',
  'components/LayerRowItem.tsx',
  'components/LayerDetails.tsx',
  'components/LayersFilterPane.tsx',
  'layers/layer-palette.ts',
  'layers/layer-writes.ts',
  'layers/layer-attributes.ts',
  'layers/layer-labels.ts',
  'layers/layer-columns.ts',
  'layers/layer-sort.ts',
  'layers/use-layer-view-filters.ts',
];

function row(name, overrides = {}) {
  return {
    name,
    visible: true,
    databaseVisible: true,
    overridden: false,
    current: false,
    used: true,
    color: { aci: 7, rgb: '#ffffff' },
    linetype: 'Continuous',
    lineweight: 'ByLayer',
    transparency: '0',
    locked: false,
    frozen: false,
    off: false,
    plottable: true,
    xrefDependent: false,
    viewportOverridden: false,
    ...overrides,
  };
}

function answer(layers, extra = {}) {
  return { layers, active: null, overridden: 0, ...extra };
}

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

/** Declarations of every rule whose selector list names `selector`. */
function declarations(css, selector) {
  const out = {};
  const code = stripComments(css);
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(part => part.trim());
    if (!selectors.includes(selector)) continue;
    for (const part of match[2].split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(String(value ?? '').trim());
  return match === null ? Number.NaN : Number(match[1]);
}

/** Every comma-separated selector, with @keyframes bodies removed first. */
function selectorsOf(css) {
  const code = stripComments(css);
  let outside = '';
  let index = 0;
  while (index < code.length) {
    const at = code.indexOf('@keyframes', index);
    if (at < 0) {
      outside += code.slice(index);
      break;
    }
    outside += code.slice(index, at);
    const open = code.indexOf('{', at);
    if (open < 0) break;
    let depth = 0;
    let cursor = open;
    for (; cursor < code.length; cursor += 1) {
      if (code[cursor] === '{') depth += 1;
      else if (code[cursor] === '}') {
        depth -= 1;
        if (depth === 0) { cursor += 1; break; }
      }
    }
    index = cursor;
  }
  const selectors = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(outside)) !== null) {
    const raw = match[1].trim();
    if (!raw || raw.startsWith('@')) continue;
    for (const part of raw.split(',')) {
      const selector = part.trim();
      if (selector !== '') selectors.push(selector);
    }
  }
  return selectors;
}

// --- states -------------------------------------------------------------

test('empty, no-document, not-ready and error are distinct palette states', async () => {
  const palette = await readModule('components/LayersPalette.tsx');
  const status = await readModule('components/LayersPaletteStatus.tsx');

  // The palette knows the real document identity and gates creation on it: the
  // host's `CadLayers::empty` answer is also what no document returns, so an
  // empty table must not offer New Layer without a drawing.
  assert.match(palette, /const documentLabel = shell\.documentLabel \?\? null;/);
  assert.match(
    palette,
    /const canCreate = documentLabel !== null && \(state\.phase === 'ready' \|\| state\.phase === 'empty'\);/,
  );
  assert.ok(palette.includes('noDocument={documentLabel === null}'));

  // Each non-row state has its own sentence and is announced as status; the
  // one refusal keeps the alert role and the raw host reason tooltip.
  for (const needle of [
    "phase === 'waiting'",
    "t('host.poll_not_ready')",
    'phase !== \'waiting\' && noDocument && rowCount === 0',
    "t('concept.tags.no_document')",
    "!noDocument && phase === 'empty'",
    "t('layers.empty')",
    "!noDocument && phase === 'ready' && rowCount === 0",
    "t('layers.no_matches')",
    'role="alert"',
    "title={draftError ? undefined : errorReason ?? undefined}",
    'aria-hidden="true"',
    'SKELETON_ROWS.map',
  ]) assert.ok(status.includes(needle), needle);
  assert.equal((status.match(/role="status"/g) ?? []).length, 4, 'four status sentences');
  assert.ok(palette.includes('aria-busy={firstRead ? true : undefined}'));
  assert.ok(palette.includes('aria-busy={controlsBusy || undefined}'));

  // A read failure with no rows is a real error state; the refusal-line model
  // resolves local validation, mapped refusal codes and raw read failures in
  // that order.
  const failed = createLayersStore(async () => { throw new Error('cad_layers: host gone'); }, {
    wait: async () => {},
  });
  await failed.load();
  assert.equal(failed.getState().phase, 'error');
  assert.match(
    layersPaletteMessage(tEn, null, failed.getState().error),
    /Could not read the layers: cad_layers: host gone/,
  );
  const empty = createLayersStore(async () => answer([]), { wait: async () => {} });
  await empty.load();
  assert.equal(empty.getState().phase, 'empty');
  assert.deepEqual(empty.getState().layers, [], 'no row is invented');
  const waiting = createLayersStore(async () => { throw new Error('cad_waiting'); }, {
    wait: async () => {},
  });
  await waiting.load();
  assert.equal(waiting.getState().phase, 'waiting');
  assert.equal(waiting.getState().error, null, 'not-ready is not a failure');
  assert.equal(layersPaletteMessage(tEn, null, null), null, 'no error line on a healthy panel');
  assert.equal(
    layersPaletteMessage(tEn, 'layers.error.layer.name_empty', { kind: 'mutation', reason: 'layer.in_use: x' }),
    'A layer name cannot be empty.',
    'the local blank-name refusal wins over a stale store error',
  );
  assert.equal(
    layersPaletteMessage(tEn, null, { kind: 'mutation', reason: 'layer.in_use: layer \'WALLS\' is still used' }),
    'That layer still contains objects, so it cannot be deleted.',
    'a mapped refusal code is shown in catalog words',
  );
  assert.match(
    layersPaletteMessage(tEn, null, { kind: 'mutation', reason: 'layer.unknown: WALLS' }),
    /Layer change failed: layer\.unknown: WALLS/,
    'an unmapped code keeps the host reason verbatim',
  );
  assert.match(
    layersPaletteMessage(tEn, null, { kind: 'read', reason: 'cad_layers: gone' }),
    /Could not read the layers: cad_layers: gone/,
  );

  // With no document the host answers an empty table and refuses every write:
  // the palette's local create gate stays closed, and the refusal is reported.
  const noDoc = createLayersStore(async (command) => {
    if (command === LAYERS_COMMAND) return answer([]);
    throw new Error('layer.no_document: no drawing is open');
  }, { wait: async () => {} });
  await noDoc.load();
  assert.equal(noDoc.getState().phase, 'empty');
  const refused = await noDoc.createLayer('WALLS');
  assert.deepEqual(refused, { kind: 'error', reason: 'layer.no_document: no drawing is open' });
  assert.deepEqual(noDoc.getState().error, {
    kind: 'mutation', reason: 'layer.no_document: no drawing is open',
  });
  assert.equal(noDoc.getState().busy, false);
});

// --- search / filters ---------------------------------------------------

test('search, state filters and sorting stay local views over the host rows', async () => {
  const rows = [row('0'), row('WALLS'), row('inner wall'), row('DIMS')];
  assert.deepEqual(filterLayers(rows, 'wall').map(r => r.name), ['WALLS', 'inner wall']);
  assert.deepEqual(filterLayers(rows, 'w*').map(r => r.name), ['WALLS']);
  assert.deepEqual(filterLayers(rows, 'no-such').map(r => r.name), []);
  assert.equal(filterLayers(rows, ''), rows, 'an empty query returns the same array');

  const palette = await readModule('components/LayersPalette.tsx');
  const tools = await readModule('components/LayersPaletteTools.tsx');
  const pane = await readModule('components/LayersFilterPane.tsx');
  const hook = await readModule('layers/use-layer-view-filters.ts');
  assert.ok(palette.includes('const filteredRows = useMemo(() => filterLayers(state.layers, query), [state.layers, query]);'));
  assert.ok(palette.includes('useLayerViewFilters(state.layers, filteredRows)'));
  assert.ok(palette.includes('sortLayers(viewRows, sort)'));
  assert.ok(hook.includes('filterLayersByState(searched, stateFilter)'));
  assert.ok(hook.includes('filterLayersByUserFilter(searched, activeUserFilter)'));
  assert.ok(hook.includes('invertLayerRows(layers, matchedRows)'));
  assert.ok(hook.indexOf('filterLayersByState(searched, stateFilter)') < hook.indexOf('invertLayerRows(layers, matchedRows)'));

  // Search input: placeholder + accessible name + wildcard title, a real clear
  // button, and ArrowDown hands focus to the first row.
  assert.ok(tools.includes("placeholder={t('layers.search_placeholder')}"));
  assert.ok(tools.includes("aria-label={t('layers.search_placeholder')}"));
  assert.ok(tools.includes("title={t('layers.search_hint')}"));
  assert.ok(tools.includes("label={t('layers.clear_search')}"));
  assert.ok(tools.includes("if (event.key !== 'ArrowDown' || rowCount === 0) return;"));
  assert.ok(tools.includes('onFocusRow(nextFocusIndex(-1, 1, rowCount))'));
  assert.equal(palette.includes('localStorage'), false, 'search/filters are not persisted');
  assert.ok(pane.includes('LAYER_PREDEFINED_FILTERS.map'));
  assert.ok(pane.includes('LAYER_STATE_FILTER_KEYS.map'));
  assert.ok(pane.includes('data-filter={key}'));
  assert.ok(pane.includes('aria-pressed={active}'));
  assert.ok(palette.includes('className="layers__statusline"'));
});

// --- row actions / command channel -------------------------------------

test('row operations ride the real layer command channel and its payload grammar', async () => {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push([command, args]);
    if (command === LAYERS_COMMAND) {
      return answer([row('0', { current: true }), row('WALLS')], { active: '0' });
    }
    if ([
      CREATE_LAYER_COMMAND,
      RENAME_LAYER_COMMAND,
      DELETE_LAYER_COMMAND,
      SET_ACTIVE_LAYER_COMMAND,
      SET_LAYER_VISIBLE_COMMAND,
      SET_LAYER_PROPERTY_COMMAND,
    ].includes(command)) return { accepted: true };
    throw new Error(`unexpected command ${command}`);
  };
  const store = createLayersStore(invoke, { wait: async () => {} });
  await store.load();
  assert.equal(store.getState().phase, 'ready');
  assert.deepEqual(await store.setVisible('WALLS', false), { kind: 'ok' });
  assert.deepEqual(await store.setActive('WALLS'), { kind: 'ok' });
  assert.deepEqual(await store.createLayer('DOORS'), { kind: 'ok' });
  assert.deepEqual(await store.renameLayer('DOORS', 'DOORS_2'), { kind: 'ok' });
  assert.deepEqual(await store.deleteLayer('DOORS_2'), { kind: 'ok' });
  assert.deepEqual(await store.setProperty('WALLS', 'locked', 'true'), { kind: 'ok' });
  assert.deepEqual(await store.setProperty('WALLS', 'frozen', 'true'), { kind: 'ok' });
  assert.deepEqual(await store.setProperty('WALLS', 'plottable', 'false'), { kind: 'ok' });
  assert.deepEqual(await store.setProperty('WALLS', 'color', 'aci:1'), { kind: 'ok' });
  assert.deepEqual(await store.setProperty('WALLS', 'linetype', 'DASHED'), { kind: 'ok' });
  assert.deepEqual(await store.setProperty('WALLS', 'lineweight', '35'), { kind: 'ok' });
  assert.deepEqual(await store.setProperty('WALLS', 'transparency', '40'), { kind: 'ok' });
  const mutations = calls.filter(([command]) => command !== LAYERS_COMMAND);
  assert.deepEqual(mutations, [
    [SET_LAYER_VISIBLE_COMMAND, { name: 'WALLS', visible: false }],
    [SET_ACTIVE_LAYER_COMMAND, { name: 'WALLS' }],
    [CREATE_LAYER_COMMAND, { name: 'DOORS' }],
    [RENAME_LAYER_COMMAND, { layer: 'DOORS', name: 'DOORS_2' }],
    [DELETE_LAYER_COMMAND, { layer: 'DOORS_2' }],
    [SET_LAYER_PROPERTY_COMMAND, { layer: 'WALLS', key: 'locked', value: 'true' }],
    [SET_LAYER_PROPERTY_COMMAND, { layer: 'WALLS', key: 'frozen', value: 'true' }],
    [SET_LAYER_PROPERTY_COMMAND, { layer: 'WALLS', key: 'plottable', value: 'false' }],
    [SET_LAYER_PROPERTY_COMMAND, { layer: 'WALLS', key: 'color', value: 'aci:1' }],
    [SET_LAYER_PROPERTY_COMMAND, { layer: 'WALLS', key: 'linetype', value: 'DASHED' }],
    [SET_LAYER_PROPERTY_COMMAND, { layer: 'WALLS', key: 'lineweight', value: '35' }],
    [SET_LAYER_PROPERTY_COMMAND, { layer: 'WALLS', key: 'transparency', value: '40' }],
  ]);

  const palette = await readModule('components/LayersPalette.tsx');
  const writes = await readModule('layers/layer-writes.ts');
  const rowItem = await readModule('components/LayerRowItem.tsx');
  for (const needle of [
    'void store.setVisible(layer.name, !layer.visible);',
    'void store.setActive(layer.name);',
    'void store.setProperty(layer.name, key, value);',
    "writeProperty(layer, 'color', color);",
    'const { submitCreate, submitRename, confirmDelete } = layerWriteHandlers({',
    'onToggleVisibility={toggleVisibility}',
    'onMakeCurrent={makeCurrent}',
    'onToggleFlag={toggleFlag}',
    'onPickColor={pickColor}',
  ]) assert.ok(palette.includes(needle), needle);
  assert.ok(palette.includes('if (controlsBusy) return;'));
  assert.ok(palette.includes('const color = colorPayload(value);'));
  assert.ok(palette.indexOf('if (!color) return;') < palette.indexOf("writeProperty(layer, 'color', color);"));
  assert.ok(writes.includes('const ack = await store.createLayer(name);'));
  assert.ok(writes.includes('const ack = await store.renameLayer(layer.name, name);'));
  assert.ok(writes.includes('const ack = await store.deleteLayer(layer.name);'));
  assert.ok(writes.includes("setDraftError('layers.error.layer.name_empty')"));
  for (const needle of [
    'onToggleVisibility(layer)',
    'onMakeCurrent(layer)',
    "onToggleFlag(layer, 'frozen', flagPayload(!layer.frozen))",
    "onToggleFlag(layer, 'locked', flagPayload(!layer.locked))",
    "onToggleFlag(layer, 'plottable', flagPayload(!layer.plottable))",
    'onToggleFlag(layer, key, value)',
    'onPick={value => onPickColor(layer, value)}',
    "onCommit={value => commitAttribute('linetype', value)}",
    "onCommit={value => commitAttribute('lineweight', value)}",
    "onCommit={value => commitAttribute('transparency', value)}",
    'onToggleFlag={(key, value) => onToggleFlag(layer, key, value)}',
  ]) assert.ok(rowItem.includes(needle), needle);
  assert.equal(rowItem.includes('host/invoke'), false, 'the row never imports invoke');
  assert.equal(DIRECT_INVOKE.test(rowItem), false, 'the row never calls invoke directly');
  assert.equal(rowItem.includes('cad_'), false, 'the row never names a host command');
});

// --- accessibility / titles / stable keys ------------------------------

test('row and header controls expose titles, aria states, busy guards and stable keys', async () => {
  const palette = await readModule('components/LayersPalette.tsx');
  const tools = await readModule('components/LayersPaletteTools.tsx');
  const row = await readModule('components/LayerRowItem.tsx');

  // Long names ellipsize and carry the full name in title.
  assert.ok(row.includes('className="layers__name" id={nameId} title={layer.name}'));
  assert.ok(tools.includes('title={currentLayer ?? undefined}'));
  assert.ok(palette.includes('title={statusLine}'));
  assert.ok(palette.includes('data-testid="layers-statusline"'));

  // Stable list keys: layer name for rows and columns, ids for filters, flags
  // and attributes — never an array index for a host row.
  assert.ok(palette.includes('rows.map((layer, index) => ('));
  assert.ok(palette.includes('key={layer.name}'));
  assert.equal(palette.includes('key={index}'), false, 'no index key on the layer list');
  assert.ok(palette.includes('visibleColumns.map(key => {'));
  assert.ok(palette.includes('<span\n                    key={key}') || palette.includes('key={key}'));
  assert.ok(row.includes('{columns.map(key => <React.Fragment key={key}>{renderCell(key)}</React.Fragment>)}'));
  assert.equal(row.includes('key={index}'), false, 'the row never keys by index');
  // The flag and read-only-attribute maps live in `LayerDetails`, keyed by
  // their own stable identity fields, never by the array index.
  const details = await readModule('components/LayerDetails.tsx');
  assert.ok(details.includes('key={flag.key}'));
  assert.ok(details.includes('key={attribute.key}'));
  assert.equal(details.includes('key={index}'), false, 'the details line never keys by index');
  const pane = await readModule('components/LayersFilterPane.tsx');
  assert.ok(pane.includes('key={entry.id}'));
  assert.ok(pane.includes('key={key}'));


  // Every row control has an accessible name and a state, and writes stay
  // busy-guarded through aria-disabled instead of dropping keyboard focus.
  for (const needle of [
    "aria-label={t('layers.current')}",
    "aria-label={t('layers.set_current')}",
    'aria-current={layer.current ? \'true\' : undefined}',
    'aria-describedby={nameId}',
    'aria-disabled={busy || undefined}',
    "aria-label={layer.visible ? t('layers.visibility_off') : t('layers.visibility_on')}",
    "aria-label={layer.frozen ? t('layers.thaw') : t('layers.freeze')}",
    "aria-label={layer.locked ? t('layers.unlock') : t('layers.lock')}",
    "aria-label={layer.plottable ? t('layers.plottable') : t('layers.no_plot')}",
    'aria-pressed={layer.plottable}',
    "title={t('layers.frozen.hint')}",
    "title={t('layers.locked.hint')}",
    "title={layer.plottable ? t('layers.plottable.hint') : t('layers.no_plot.hint')}",
    'aria-haspopup="dialog"',
    'aria-expanded={attributeDialog === \'linetype\'}',
    'aria-expanded={detailsOpen}',
    "label={t('layers.attributes')}",
    "label={t('layers.rename')}",
    "label={t('layers.delete')}",
    "aria-label={t('layers.empty_layer')}",
    "title={t('layers.empty_layer')}",
    'role="img"',
    'data-selected={selected ? \'true\' : undefined}',
  ]) assert.ok(row.includes(needle), needle);

  // Header/tools controls: tooltips and disabled reasons; New and States keep
  // their triggers mounted while their forms/dialogs open.
  for (const needle of [
    "aria-label={t('layers.new')}",
    "title={t('layers.new')}",
    'aria-expanded={form?.kind === \'create\' || undefined}',
    "label={t('layers.filters.toggle')}",
    "title={t('layers.filters.toggle')}",
    'pressed={filtersOpen}',
    "aria-label={t('layers.states.manager')}",
    'aria-haspopup="dialog"',
    'aria-expanded={statesOpen}',
    'disabled={busy}',
    "title={t('layers.refresh_hint')}",
    "title={t('layers.settings.button_hint')}",
    'aria-expanded={settingsOpen}',
    "title={t('layers.restore')}",
    "aria-describedby={NEW_LAYER_HINT_ID}",
    'aria-invalid={draftError ? true : undefined}',
    "onFocusRow(nextFocusIndex(-1, 1, rowCount))",
  ]) assert.ok(tools.includes(needle), needle);

  // The palette list/panel are labelled, and header sort buttons state their
  // column, state and next action.
  assert.ok(palette.includes('aria-label={t(\'layers.panel\')}'));
  assert.ok(palette.includes('aria-label={t(\'layers.panel\')} aria-busy={controlsBusy || undefined}'));
  assert.ok(palette.includes("aria-label={t('layers.sort.aria', { column: label, state: t(stateKey), action: t(actionKey) })}"));
  assert.ok(palette.includes("title={t(actionKey)}"));
  assert.ok(palette.includes('title={t(\'layers.sort.hint\')}'));
});

// --- BIM Visibility/Graphics entry -------------------------------------

test('the BIM Visibility/Graphics entry opens the real LAYER palette only with a document', async () => {
  const tray = BIM_TRAY.find(entry => entry.id === 'bim.visibility');
  assert.equal(tray?.kind, 'tags', 'the BIM tray entry keeps its shared Tags body');
  const rowItem = BIM_RIBBON_TABS
    .flatMap(tab => tab.panels)
    .flatMap(panel => panel.items)
    .find(item => item.id === 'bim.visibility');
  assert.equal(rowItem?.command, 'LAYER', 'the ribbon row dispatches the real LAYER selector');

  const bodies = await readModule('domains/ui/tray-bodies.tsx');
  const dispatcher = await readModule('domains/ui/tray-body.tsx');
  assert.ok(dispatcher.includes("case 'tags': return <TagsBody />;"));
  assert.ok(bodies.includes('export function TagsBody()'));
  assert.ok(bodies.includes("const documentLabel = shell.status?.documentLabel ?? null;"));
  assert.ok(bodies.includes("const available = shell.canCommand('LAYER') && documentLabel !== null;"));
  assert.ok(bodies.includes('disabled={!available}'));
  assert.ok(bodies.includes("title={available ? undefined : t('concept.tags.no_document')}"));
  assert.ok(bodies.includes("onClick={() => shell.runCommand('LAYER')}"));
  assert.ok(bodies.includes("{t('concept.tags.open')}"));
  assert.ok(bodies.includes("{t('concept.tags.hint')}"));
  // The LAYER selector is chrome-local; this entry sends no host command of its
  // own and reads no store directly.
  assert.equal(bodies.includes('sharedLayersStore'), false);
  assert.equal(DIRECT_INVOKE.test(stripComments(bodies)), false);
  assert.equal(stripComments(bodies).includes('cad_'), false);
});

// --- CSS ----------------------------------------------------------------

test('the palette CSS is scoped, narrow-safe and keeps touch targets at least 22px', async () => {
  const css = await readModule('layers-palette.css');
  const style = await readModule('style.css');

  assert.equal(CJK.test(css), false, 'no hard-coded CJK in the stylesheet');
  assert.doesNotMatch(stripComments(css), PRODUCT, 'no product name in the rules');
  for (const selector of selectorsOf(css)) {
    const scoped = selector.startsWith('.layers')
      || selector.startsWith('.ui-button.layers__danger')
      || selector.startsWith('.context-menu__item[id^="cad-context-item-layer_filter.');
    assert.ok(scoped, `selector escaped the layers scope: ${selector}`);
  }

  // Narrow palette (280px): the toolbar wraps instead of clipping its actions,
  // and the wide table scrolls inside the shared body.
  assert.equal(declarations(css, '.layers__toolbar')['flex-wrap'], 'wrap');
  assert.equal(declarations(css, '.layers__toolbar-left')['flex-wrap'], 'wrap');
  assert.equal(declarations(css, '.layers__split')['min-width'], '0');
  assert.equal(declarations(css, '.layers__filters')['min-width'], '0');
  assert.equal(declarations(style, '.palette__body')['min-width'], '0');
  assert.equal(declarations(style, '.palette__body').overflow, 'auto');
  assert.equal(declarations(css, '.layers__filters')['flex'], '0 0 150px');
  assert.equal(declarations(css, '.layers__columns')['min-width'], '636px');
  assert.equal(declarations(css, '.layers__list')['min-width'], '636px');
  assert.equal(declarations(css, '.layers__search')['min-width'], '110px');

  // Touch targets: toolbar, search, filter pane, attribute chips, confirm
  // buttons, rename field, color trigger hit area and row cells are >=22px.
  assert.ok(px(declarations(css, '.layers__tool').height) >= 22);
  assert.ok(px(declarations(css, '.layers__search').height) >= 22);
  assert.ok(px(declarations(css, '.layers__filter').height) >= 22);
  assert.ok(px(declarations(css, '.layers__refresh').width) >= 22);
  assert.ok(px(declarations(css, '.layers__refresh').height) >= 22);
  assert.ok(px(declarations(css, '.layers__filters-toggle').width) >= 22);
  assert.ok(px(declarations(css, '.layers__filters-toggle').height) >= 22);
  assert.ok(px(declarations(css, '.layers__filter-item')['min-height']) >= 22);
  assert.ok(px(declarations(css, '.layers__filter-tool')['min-height']) >= 22);
  assert.ok(px(declarations(css, '.layers__invert').height) >= 22);
  assert.ok(px(declarations(css, '.layers__eye')['min-height']) >= 24);
  assert.ok(px(declarations(css, '.layers__flag')['min-height']) >= 24);
  assert.ok(px(declarations(css, '.layers__status-button').height) >= 24);
  assert.ok(px(declarations(css, '.layers__row')['min-height']) >= 24);
  assert.ok(px(declarations(css, '.layers__rename').height) >= 22);
  assert.ok(px(declarations(css, '.layers__chip--action')['min-height']) >= 22);
  assert.ok(px(declarations(css, '.layers__form-actions .ui-button')['min-height']) >= 22);
  assert.equal(declarations(css, '.layers__color .color-field__trigger').width, '12px');
  assert.equal(declarations(css, '.layers__color .color-field__trigger::after').inset, '-5px',
    '12px swatch + 5px on each side = 22px hit target');
  assert.match(
    css,
    /\.layers \.palette__head \.ui-icon-button,\s*\n\.layers__toolbar \.ui-icon-button,\s*\n\.layers__search \.ui-icon-button,\s*\n\.layers__details-head \.ui-icon-button,\s*\n\.layers__actions \.ui-icon-button \{\s*\n\s*width: 22px; height: 22px;\s*\n\}/,
  );
  // Existing shared-window rules: the palette never floats itself or disables
  // pointer input for its controls.
  assert.equal(css.includes('position: fixed'), false);
  assert.equal(css.includes('pointer-events'), false);
});

// --- catalog, I/O and copy hygiene -------------------------------------

test('the audited modules add no catalog key, CJK/product copy, extra I/O or status writes', async () => {
  const sources = new Map();
  for (const name of [...PALETTE_SOURCES, 'domains/ui/tray-bodies.tsx']) {
    sources.set(name, await readModule(name));
  }
  const literalKeys = new Set();
  for (const [name, source] of sources) {
    assert.equal(CJK.test(source), false, `${name}: hard-coded CJK`);
    const code = stripComments(source);
    assert.doesNotMatch(code, PRODUCT, `${name}: product name in code`);
    assert.doesNotMatch(code, FILE_IO, `${name}: file/storage I/O`);
    assert.doesNotMatch(code, STATUS_WRITE, `${name}: direct status write`);
    if (!name.endsWith('/layers.ts') && !name.startsWith('layers/')) {
      assert.doesNotMatch(code, DIRECT_INVOKE, `${name}: direct IPC invoke`);
      assert.doesNotMatch(code, /\bcad_[a-z_]+/, `${name}: direct host command`);
    }
    for (const match of source.matchAll(/\bt\(\s*'([^']+)'/g)) literalKeys.add(match[1]);
  }
  for (const key of literalKeys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
  }
  // The no-document sentence the palette and TagsBody reuse already exists in
  // both catalogs; this audit adds no new key of its own.
  assert.equal(typeof en['concept.tags.no_document'], 'string');
  assert.equal(typeof zh['concept.tags.no_document'], 'string');
  assert.ok(literalKeys.has('concept.tags.no_document'));
});
