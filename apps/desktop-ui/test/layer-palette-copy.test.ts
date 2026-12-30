// Layers palette contract (spec F03), UI half.
//
// Pure-function tests for the wire normalisation, the projections and the
// single-flight mutation store, plus source assertions for the parts that only
// exist as markup (the `LAYER` selector's interception, the docked mount, the
// catalog-only copy). No jsdom: the store is a plain object, so its behaviour is
// exercised with a fake `invoke` instead of a rendered tree.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  ackAdmitted,
  createLayer,
  CREATE_LAYER_COMMAND,
  createLayersStore,
  deleteLayer,
  DELETE_LAYER_COMMAND,
  EMPTY_LAYERS_ANSWER,
  EMPTY_LAYERS_STATE,
  errorCode,
  filterLayers,
  isLayersCommand,
  isWaitingError,
  LAYERS_COMMAND,
  LAYER_READ_DELAY_MS,
  layerNameHash,
  layerTone,
  nextFocusIndex,
  overrideCount,
  parseLayersAnswer,
  refreshLayers,
  renameLayer,
  RENAME_LAYER_COMMAND,
  RESTORE_LAYERS_COMMAND,
  restoreLayers,
  SET_ACTIVE_LAYER_COMMAND,
  setActiveLayer,
  SET_LAYER_VISIBLE_COMMAND,
  setLayerVisible,
  visibleLayers,
  WAITING_CODE,
} from '../src/layers/layers.ts';
import { DEFAULT_LAYER_NAME, deletableLayer, layerErrorKey } from '../src/layers/layer-labels.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { offeredItems, PALETTE_COMMANDS } from '../src/ribbon/ribbon-model.ts';
import { readCatalog, readCss, readModule } from './helpers.ts';

/**
 * One layer row as the host sends it.
 *
 * Every field is present, exactly like the Rust `CadLayer` (the attributes are
 * display/edit inputs, never behaviour — see `layers-wire.test.ts` for their
 * normalisation contracts).
 */
function row(name, overrides = {}) {
  return {
    name,
    visible: true,
    databaseVisible: true,
    overridden: false,
    current: false,
    color: { aci: 7, rgb: '#ffffff' },
    linetype: 'Continuous',
    lineweight: 'ByLayer',
    transparency: '0',
    locked: false,
    frozen: false,
    off: false,
    plottable: true,
    ...overrides,
  };
}

/** One `cad_layers` answer. */
function answer(layers, extra = {}) {
  return { layers, active: null, overridden: 0, ...extra };
}

/** A promise plus its settle handle, for the in-flight tests. */
function deferred() {
  let resolve;
  const promise = new Promise(res => { resolve = res; });
  return { promise, resolve };
}

// The palette body was split into one module per region (rows, header tools,
// status line); a contract on "the palette" reads the whole family.
const PALETTE_MODULES = [
  'components/LayersPalette.tsx',
  'components/LayerRowItem.tsx',
  'components/LayersPaletteTools.tsx',
  'components/LayersPaletteStatus.tsx',
  // The three inline table writes now live in their own module.
  'layers/layer-writes.ts',
  // The one refusal line is built by the presentation model.
  'layers/layer-palette.ts',
];
async function readPaletteSource() {
  const parts = await Promise.all(PALETTE_MODULES.map(name => readModule(name)));
  return parts.join('\n');
}

// --- the selector -------------------------------------------------------



test('every sentence the palette shows comes from the catalog, in both languages', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'layers.panel',
    'layers.manager_title',
    'layers.column.status',
    'layers.column.freeze',
    'layers.column.lock',
    'layers.column.color',
    'layers.column.linetype',
    'layers.column.lineweight',
    'layers.column.transparency',
    'layers.column.plot',
    'layers.freeze',
    'layers.thaw',
    'layers.lock',
    'layers.unlock',
    'layers.restore',
    'layers.override_count',
    'layers.overridden_marker',
    'layers.empty',
    'layers.search_placeholder',
    'layers.clear_search',
    'layers.no_matches',
    'layers.current',
    'layers.set_current',
    'layers.visibility_on',
    'layers.visibility_off',
    'layers.database_hidden',
    'layers.write_failed',
    'layers.read_failed',
    'layers.close',
    // The three table-write forms. The palette renders every one of them: the two
    // header/row entry points, the row's two actions, the create field with its
    // rules, and the confirm step's note.
    'layers.new',
    'layers.rename',
    'layers.delete',
    'layers.name_label',
    'layers.new_hint',
    'layers.delete_confirm',
    'layers.delete_in_use_hint',
    // Reused, not invented: the Cancel verb every tool prompt already uses.
    'tool.cancel',
    // Reused, not invented: the not-ready sentence is the catalog's existing
    // wording for the same fact.
    'host.poll_not_ready',
  ];
  const palette = await readPaletteSource();
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', key);
    assert.equal(typeof en[key], 'string', key);
    assert.ok(palette.includes(`'${key}'`), `the palette renders ${key}`);
  }
  // The attribute surface (color, the four flags with their honest hints, the
  // read-only secondaries). The marks' labels/hints are copy-keyed in
  // `layer-attributes.ts` (pure data) and the details line is its own component
  // (`LayerDetails.tsx`, so the palette keeps a single row of markup), so a key may
  // be literal in any of the three; `layers-attributes.test.ts` covers the
  // behavior.
  const attributes = await readModule('layers/layer-attributes.ts');
  const details = await readModule('components/LayerDetails.tsx');
  // The one refusal line is built by `layers/layer-palette.ts`; its catalog keys
  // are literal there, so it counts as a rendering site too.
  const model = await readModule('layers/layer-palette.ts');
  const renders = (key: string) =>
    palette.includes(`'${key}'`) || attributes.includes(`'${key}'`)
    || details.includes(`'${key}'`) || model.includes(`'${key}'`);
  const attributeKeys = [
    'layers.off', 'layers.frozen', 'layers.locked', 'layers.plottable', 'layers.no_plot',
    'layers.off.hint', 'layers.frozen.hint', 'layers.locked.hint',
    'layers.plottable.hint', 'layers.no_plot.hint',
    'layers.attributes', 'layers.attributes.close', 'layers.attributes.hint',
    'layers.color', 'layers.color.aci', 'layers.color.hint',
    'layers.color.marker', 'layers.color.reported',
    'layers.linetype', 'layers.lineweight', 'layers.transparency',
  ];
  for (const key of attributeKeys) {
    assert.equal(typeof zh[key], 'string', key);
    assert.equal(typeof en[key], 'string', key);
    assert.ok(renders(key), `the palette renders ${key}`);
  }
  // The "+N more states" chip is gone because the table now shows every state in
  // its own column; the catalog keys stay for the pure summary model.
  for (const key of ['layers.marks_more', 'layers.marks_more.hint']) {
    assert.equal(typeof zh[key], 'string', key);
    assert.equal(typeof en[key], 'string', key);
  }
  // The mutation failure sentence is neutral across visibility/create/rename/
  // delete (it used to name visibility only) and carries the host's real reason.
  assert.ok(palette.includes("t('layers.write_failed', { reason: error.reason })"));
  // The delete confirm names the layer it is about to remove.
  assert.ok(palette.includes("t('layers.delete_confirm', { name: layer.name })"));
  // The visibility toggle's accessible name is the action it performs.
  assert.ok(palette.includes("t('layers.visibility_off') : t('layers.visibility_on')"));
  // A forced-on layer says so: the drawing's own flag is not overwritten.
  assert.ok(palette.includes('layer.visible && !layer.databaseVisible'));
  assert.ok(palette.includes("t('layers.database_hidden')"));
  // The one refusal this panel makes itself (a blank name, refused before any
  // IPC) reuses the catalog's own sentence instead of carrying copy of its own.
  assert.ok(palette.includes("setDraftError('layers.error.layer.name_empty')"));
  assert.equal(/[\u3400-\u9fff]/.test(palette), false, 'and it is never written in the source');
});

test('every layer refusal code maps to catalog copy, in both languages', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  // The host refuses a layer-table write with a stable code, and the catalog keys
  // one sentence per code (`layers.error.<wire code>`, the same
  // `options.error.<wire code>` convention the options dialog uses). The mapper
  // (`layer-labels.ts`) is the only place the two are joined.
  const refusals = [
    'layer.name_empty',
    'layer.name_illegal_char',
    'layer.duplicate_name',
    'layer.default_undeletable',
    'layer.in_use',
    // The two attribute refusals the palette's own controls can provoke.
    'layer.property.unsupported',
    'layer.property.value',
  ];
  const labels = await readModule('layers/layer-labels.ts');
  for (const code of refusals) {
    const key = `layers.error.${code}`;
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.notEqual(zh[key].trim(), '', `zh-CN ${key} is not blank`);
    assert.notEqual(en[key].trim(), '', `en ${key} is not blank`);
    // No placeholder in either copy: these sentences name no measurement.
    assert.equal(/\{[a-z]+\}/i.test(zh[key]) || /\{[a-z]+\}/i.test(en[key]), false, key);
    // The mapper names the catalog key **literally**, so neither half of the pair
    // can be dropped silently: removing the copy fails the catalog checks above,
    // removing the mapping fails this one. The behavioural `layerErrorKey` call is
    // the same pair, not a second, looser spelling of it.
    assert.ok(labels.includes(`case '${code}': return '${key}';`), `${code} maps to ${key}`);
    assert.equal(layerErrorKey(code), key);
  }
  // The host appends its own prose after the code (`layer.in_use: layer 'WALLS'
  // (id 2) is still referenced by 4 entities; not deleted`); only the code is
  // matched, so the sentence can change without breaking the lookup.
  assert.equal(
    layerErrorKey(errorCode("layer.in_use: layer 'WALLS' (id 2) is still referenced by 4 entities; not deleted")),
    'layers.error.layer.in_use',
  );
  // A code this build has no sentence for is never guessed at: the palette falls
  // back to its generic refusal sentence plus the host's own words.
  for (const unmapped of ['layer.unknown', 'cad_waiting', '', null, undefined, 42, {}]) {
    assert.equal(layerErrorKey(unmapped), null, `${String(unmapped)} is not mapped`);
  }
  // And the palette really routes a refused write through it. The one message
  // line lives in `layers/layer-palette.ts`.
  const palette = await readModule('layers/layer-palette.ts');
  assert.ok(
    palette.includes('layerErrorKey(errorCode(error.reason))'),
    'a refused write is named by its code, never by the raw reason alone',
  );
  assert.ok(
    palette.indexOf('layerErrorKey(errorCode(error.reason))') < palette.indexOf('t(key) : t(\'layers.write_failed\''),
    'the mapped copy is what wins; the raw reason is the fallback',
  );
  // The model declares the three IPC names and the three store actions.
  const model = await readModule('layers/layers.ts');
  for (const name of ['cad_create_layer', 'cad_rename_layer', 'cad_delete_layer']) {
    assert.ok(model.includes(`'${name}'`), `${name} is the wire name the model sends`);
  }
  for (const action of ['createLayer(name: string)', 'renameLayer(layer: string, name: string)', 'deleteLayer(layer: string)']) {
    assert.ok(model.includes(action), `the store exposes ${action}`);
  }
});

test('the default layer is never offered for deletion', () => {
  // The host refuses it (`layer.default_undeletable`); a destructive affordance
  // that can only ever be refused must not be shown at all.
  assert.equal(DEFAULT_LAYER_NAME, '0');
  assert.equal(deletableLayer('0'), false);
  assert.equal(deletableLayer(DEFAULT_LAYER_NAME), false);
  assert.equal(deletableLayer('WALLS'), true);
  assert.equal(deletableLayer('inner wall'), true);
  // A row with no addressable name is not a layer, so nothing is offered for it.
  assert.equal(deletableLayer(''), false);
  assert.equal(deletableLayer(null), false);
  assert.equal(deletableLayer(undefined), false);
  assert.equal(deletableLayer(0), false, 'the number is not the name');
});

test('create, rename and delete are one inline form each, keyboard and focus included', async () => {
  const palette = await readPaletteSource();
  const occurrences = (needle: string) => palette.split(needle).length - 1;

  // --- entry points: real buttons, named by catalog copy --------------------
  // New Layer is the compact toolbar button (icon + catalog label); rename and
  // delete are icon buttons whose accessible name is their catalog label.
  assert.ok(palette.includes("aria-label={t('layers.new')}"), 'the New Layer button is named by catalogue copy');
  assert.ok(palette.includes("title={t('layers.new')}"), 'and carries the same tooltip');
  for (const label of ['t(\'layers.rename\')', 't(\'layers.delete\')']) {
    assert.ok(palette.includes(`label={${label}}`), `${label} names a real button`);
  }
  // Only one form at a time: a single piece of state decides which.
  assert.equal(occurrences('setForm({ kind:'), 3, 'create, rename and delete each open the one form');
  assert.ok(palette.includes("form?.kind === 'create'"), 'the create trigger and the create form agree');
  // A create is only offered for a layer table the host answered, and the open
  // form always keeps its own trigger mounted so Escape has a focus target.
  assert.ok(palette.includes("const canCreate = documentLabel !== null && (state.phase === 'ready' || state.phase === 'empty');"));
  assert.ok(palette.includes('noDocument={documentLabel === null}'));
  assert.ok(palette.includes("canCreate || form?.kind === 'create'"));
  // Both rename paths are the same call: the double-click shortcut and the pencil.
  assert.equal(occurrences('onOpenRename(layer)'), 2, 'double-click and the explicit pencil both rename');
  assert.ok(palette.includes('onDoubleClick={() => onOpenRename(layer)}'));
  // Delete is gated on the row's name, not on a guess.
  assert.ok(palette.includes('deletableLayer(layer.name)'), 'the default layer offers no delete');

  // --- one key handler for both fields: Enter submits, Escape cancels -------
  assert.equal(occurrences('onFieldKeyDown(event'), 2, 'the create field and the rename field share one handler');
  assert.ok(palette.includes("if (event.key === 'Escape')"), 'Escape cancels');
  assert.ok(palette.includes("if (event.key === 'Enter')"), 'Enter submits');
  assert.ok(palette.includes('event.isComposing || event.keyCode === 229'), 'an IME keeps its own Enter');
  // The row itself closes on Escape too (the confirm has no field to catch it).
  assert.ok(palette.includes("event.key !== 'Escape' || event.defaultPrevented"));

  // --- a blank name is refused here, before any IPC ------------------------
  assert.ok(palette.includes('const name = draft.trim();'));
  assert.equal(occurrences("setDraftError('layers.error.layer.name_empty')"), 2,
    'create and rename both refuse a blank name locally');
  // An unchanged rename is not written either: no round trip, just a close.
  assert.ok(palette.includes('if (name === layer.name) {'));
  assert.ok(palette.indexOf('if (name === layer.name) {') < palette.indexOf('store.renameLayer('),
    'the unchanged-name guard runs before the store call');

  // --- blur cancels, and it is the only blur path -------------------------
  assert.equal(occurrences('onBlur='), 1, 'one blur path, on the editing row');
  assert.ok(palette.includes('if (event.currentTarget.contains(event.relatedTarget as Node | null)) return;'),
    'focus moving inside the row is not a blur out of the edit');
  assert.ok(palette.indexOf('onBlur=') < palette.indexOf('onCancelForm();', palette.indexOf('onBlur=')),
    'blur cancels — it never commits');

  // --- focus goes in, and it comes back ------------------------------------
  assert.ok(palette.includes('newFieldRef.current?.focus?.()'), 'the create field takes focus on open');
  assert.ok(palette.includes('renameFieldRef.current?.focus?.()'), 'the rename field takes focus on open');
  assert.ok(palette.includes('restoreFocus.current = () => newTriggerRef.current?.focus?.();'),
    'the header trigger takes focus back');
  assert.ok(palette.includes('if (form === null) {'), 'the restore runs after the closing commit');

  // --- feedback is the palette's own error affordance ----------------------
  assert.ok(palette.includes('className="layers__error" role="alert"'), 'refusals land on the palette line');
  assert.equal(/\b(?:window\.)?(?:alert|confirm|prompt)\s*\(/.test(palette), false, 'no browser dialog, ever');
  // Nothing takes the pointer away from a control in the translucent dock.
  assert.equal(palette.includes('pointer-events'), false, 'the controls stay clickable');
});

test('the panel and the model carry no hardcoded CJK', async () => {
  const sources = [
    await readModule('layers/layers.ts'),
    await readModule('components/LayersPalette.tsx'),
    await readModule('App.tsx'),
    await readModule('components/Workspace.tsx'),
  ];
  for (const source of sources) {
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
  }
});

test('the palette styles reuse the chrome tokens and never float over the drawing', async () => {
  const css = await readCss();
  const start = css.indexOf('/* Layers palette');
  const end = css.indexOf('/* Navigation dock');
  assert.ok(start > 0 && end > start, 'the layers block exists between the docks');
  const block = css.slice(start, end);
  for (const token of ['var(--hover)', 'var(--field)', 'var(--line-soft)', 'var(--focus)', 'var(--accent)']) {
    assert.ok(block.includes(token), `the layers block uses ${token}`);
  }
  assert.ok(block.includes('.layers__row'));
  assert.ok(block.includes('.layers__eye'));
  assert.ok(block.includes('.layers__search:focus-within'));
  // The inline forms reuse the same tokens and the same field ring, and the
  // reserved actions column is what keeps a row from moving when a form opens.
  assert.ok(block.includes('.layers__field:focus-within'), 'the create field focuses into the shared ring');
  assert.ok(block.includes('.layers__rename:focus-visible'), 'so does the inline rename field');
  assert.ok(block.includes('.layers__actions'), 'the row actions keep their reserved space');
  assert.ok(block.includes('.layers__confirm'), 'the delete confirm stays inside the row');
  assert.ok(block.includes('var(--danger)'), 'the destructive press uses the chrome danger token');
  // The shared window owns placement and input; this block may not switch the
  // pointer off for a control (the rows rely on the default `auto`) or position
  // itself independently.
  assert.equal(block.includes('pointer-events'), false, 'no control is made pointer-transparent');
  assert.equal(block.includes('position: fixed'), false, 'placement belongs to PaletteWindow, never to the layers body');
});

test('the column band labels real columns and sorts only the local view', async () => {
  const palette = await readPaletteSource();
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const tools = await readModule('components/LayersPaletteTools.tsx');
  // The window title is the AutoCAD Layer Properties Manager name, while the
  // ribbon panel keeps its own short title (`layers.panel`).
  assert.equal(typeof zh['layers.manager_title'], 'string');
  assert.equal(typeof en['layers.manager_title'], 'string');
  assert.ok(zh['layers.manager_title'].trim() && en['layers.manager_title'].trim());
  assert.ok(tools.includes("t('layers.manager_title')"), 'the header title uses the manager copy');
  const paletteSource = await readModule('components/LayersPalette.tsx');
  assert.ok(paletteSource.includes("t('layers.panel')"), 'the palette keeps the short panel name');
  // AutoCAD 2024's Layer Properties Manager pairs a "Current layer" header with
  // a bottom "All: n layers displayed of m total layers" status line.
  assert.ok(tools.includes("t('layers.current_layer')"), 'the current-layer header line names the host current layer');
  assert.ok(tools.includes('data-testid="layers-current-layer"'), 'the current-layer value is addressable');
  assert.ok(paletteSource.includes("t('layers.status_line'"), 'the bottom status line reports the filtered/total counts');
  assert.ok(paletteSource.includes("data-testid=\"layers-statusline\""), 'the status line has a stable test hook');
  // AutoCAD 2024's Refresh button re-reads the host layer table and status.
  assert.ok(tools.includes("t('layers.refresh')"), 'the toolbar exposes the official Refresh action');
  assert.ok(tools.includes("className=\"layers__refresh\""), 'Refresh has its stable toolbar class');
  assert.ok(paletteSource.includes('onRefresh={() => { void store.load(); }}'), 'Refresh calls the real host reload');
  for (const locale of [zh, en]) {
    assert.ok(typeof locale['layers.refresh'] === 'string' && locale['layers.refresh'].trim());
    assert.ok(typeof locale['layers.refresh_hint'] === 'string' && locale['layers.refresh_hint'].trim());
    assert.ok(typeof locale['layers.current_layer'] === 'string' && locale['layers.current_layer'].trim());
    assert.ok(typeof locale['layers.status_line'] === 'string' && locale['layers.status_line'].trim());
  }
  // Every header cell names a real table column and comes from the catalog.
  const columnKeys = [
    'layers.column.status',
    'layers.column.name',
    'layers.column.visibility',
    'layers.column.freeze',
    'layers.column.lock',
    'layers.column.color',
    'layers.column.linetype',
    'layers.column.lineweight',
    'layers.column.transparency',
    'layers.column.plot',
  ];
  for (const key of columnKeys) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim() && en[key].trim());
    assert.ok(palette.includes(`t('${key}')`), `the column band labels ${key}`);
  }
  // The band is interactive now: each sortable column is a real button with an
  // accessible name and next-state title, and the band itself is no longer
  // `aria-hidden` (a hidden container may not keep focusable buttons reachable).
  assert.equal(palette.includes('className="layers__columns" aria-hidden="true"'), false,
    'the interactive column band is not hidden from assistive tech');
  assert.ok(paletteSource.includes("t('layers.sort.hint')"), 'the band explains that sorting is local');
  assert.ok(paletteSource.includes("t('layers.sort.aria', { column: label, state: t(stateKey), action: t(actionKey) })"),
    'each column button states its column, its state and what a press does next');
  // The sort is the pure `layer-sort.ts` helper applied after the search filter:
  // it never calls the store or the host, and the caret appears only when a
  // column is the active sort (`direction` is null for every other column).
  const viewFilterHook = await readModule('layers/use-layer-view-filters.ts');
  assert.ok(paletteSource.includes('useLayerViewFilters(state.layers, filteredRows)'), 'the palette uses the shared view-filter hook');
  assert.ok(paletteSource.includes('sortLayers(viewRows, sort)'), 'the local view is sorted after search + filter + invert');
  assert.ok(viewFilterHook.includes('filterLayersByState(searched, stateFilter)'), 'the state filter runs on the search result');
  assert.ok(viewFilterHook.includes('invertLayerRows(layers, matchedRows)'), 'the invert checkbox complements the filtered view without writing');
  assert.ok(viewFilterHook.includes('filterLayersByUserFilter(searched, activeUserFilter)'), 'the session user filter runs on the search result');
  assert.ok(paletteSource.includes('setSort(current => nextSort(current, key))'), 'a press steps the sort state');
  assert.ok(paletteSource.includes("{direction ? ("), 'the caret renders only for the active column');
  assert.ok(paletteSource.includes("direction === 'asc' ? '\\u25b2' : '\\u25bc'"),
    'ascending and descending have distinct carets');
  assert.ok(paletteSource.includes("'layers__column',"), 'the header cells keep their shared class');
  assert.ok(paletteSource.includes("'layers__column--sortable'"), 'sortable columns carry the modifier class');
  assert.ok(paletteSource.includes("'is-active'"), 'the active sort column carries the active modifier');
  assert.ok(paletteSource.includes('className="layers__column layers__column--actions"'), 'the actions cell stays a plain span');
  // The band exists exactly while there are rows to label.
  const band = palette.indexOf('className="layers__columns"');
  assert.ok(band > palette.indexOf('{rows.length > 0 ? ('), 'the band sits behind the row guard');
  assert.ok(band < palette.indexOf('<ul className="layers__list"'), 'the band sits above the list');
});
