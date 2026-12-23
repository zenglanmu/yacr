// Concept Tags panel search + linetype editing contract (round 141).
//
// Search is a local, case-insensitive name filter over the real rows the host's
// `cad_layers` answer reports; it writes nothing, changes no current/visible
// state and closes any row editor it hides. The Dashes cell edits one layer's
// real linetype through the shared layers store's existing
// `setProperty(layer, 'linetype', value)` write; its options come only from
// `cad_status.currentProperties.linetypeOptions` (minus the ByLayer/ByBlock
// symbols the layer grammar refuses), with the row's own table value appended
// when the status list omits it. These Node-only contract tests exercise the
// pure helpers, drive the store against a fake host, and pin the panel source
// wiring. No DOM is used.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  conceptTagLinetypeField,
  conceptTagLinetypeOptions,
  conceptTagLinetypePlan,
  conceptTagLinetypeWritable,
  conceptTagsFilterRows,
  conceptTagsHiddenEditors,
  conceptTagsMessage,
} from '../src/domains/concept/tags.ts';
import {
  LAYERS_COMMAND,
  SET_LAYER_PROPERTY_COMMAND,
  createLayersStore,
} from '../src/layers/layers.ts';
import { createTranslator } from '../src/i18n.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ en }, 'en');

/** One layer row as the host sends it. */
function row(name, overrides = {}) {
  return {
    name,
    visible: true,
    databaseVisible: true,
    overridden: false,
    current: name === '0',
    used: true,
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

function answer(layers) {
  return { layers, active: '0', overridden: 0 };
}

test('the local search filters the host rows by name, case-insensitively, without touching the answer', () => {
  const layers = [row('0'), row('WALLS'), row('wall-cover'), row('Doors')];
  const all = conceptTagsFilterRows(layers, '');
  assert.equal(all, layers, 'an empty query returns the host rows themselves');
  assert.equal(conceptTagsFilterRows(layers, '   '), layers, 'a blank query filters nothing');
  assert.deepEqual(
    conceptTagsFilterRows(layers, 'WALL').map(layer => layer.name),
    ['WALLS', 'wall-cover'],
  );
  assert.deepEqual(
    conceptTagsFilterRows(layers, '  walls  ').map(layer => layer.name),
    ['WALLS'],
    'the query is trimmed and matched case-insensitively',
  );
  assert.deepEqual(
    conceptTagsFilterRows(layers, 'OOR').map(layer => layer.name),
    ['Doors'],
  );
  assert.deepEqual(conceptTagsFilterRows(layers, 'nothing'), []);
  assert.equal(layers.length, 4, 'the input rows are never changed');
});

test('a search hides open row editors so they close unwritten', () => {
  const layers = [row('0'), row('WALLS'), row('Doors')];
  assert.deepEqual(
    conceptTagsHiddenEditors(layers, 'wall', { rename: 'WALLS', color: 'Doors', remove: '0' }),
    { rename: false, color: true, remove: true },
  );
  assert.deepEqual(
    conceptTagsHiddenEditors(layers, '', { rename: 'WALLS', color: 'WALLS', remove: 'WALLS' }),
    { rename: false, color: false, remove: false },
  );
  assert.deepEqual(
    conceptTagsHiddenEditors(layers, 'zzz', { rename: 'WALLS', color: null, remove: null }),
    { rename: true, color: false, remove: false },
  );
  assert.deepEqual(
    conceptTagsHiddenEditors(layers, '', { rename: 'GONE', color: 'GONE', remove: 'GONE' }),
    { rename: true, color: true, remove: true },
    'a draft for a row no longer reported is hidden too',
  );
});

test('linetype options come only from the status list: symbols dropped, blanks and duplicates ignored', () => {
  assert.equal(conceptTagLinetypeWritable('Continuous'), true);
  for (const bad of ['', '   ', 'ByLayer', 'bylayer', 'BYBLOCK', 'ByBlock']) {
    assert.equal(conceptTagLinetypeWritable(bad), false, `symbol ${JSON.stringify(bad)}`);
  }
  const hostOptions = ['ByLayer', 'ByBlock', 'Continuous', 'Dashed', 'Continuous', '', '  ', 'bylayer'];
  assert.deepEqual(
    conceptTagLinetypeOptions(hostOptions, 'Continuous'),
    ['Continuous', 'Dashed'],
    'the host spelling is kept and the two session symbols are dropped',
  );
  assert.deepEqual(
    conceptTagLinetypeOptions(hostOptions, 'Center'),
    ['Continuous', 'Dashed', 'Center'],
    'a real current table name the list omits is appended so the row stays representable',
  );
  assert.deepEqual(
    conceptTagLinetypeOptions(hostOptions, 'ByLayer'),
    ['Continuous', 'Dashed'],
    'a symbolic current value is never appended as an option',
  );
  assert.deepEqual(conceptTagLinetypeOptions(hostOptions, ''), ['Continuous', 'Dashed']);
  // A missing list, a list with only symbols or an empty list offers nothing.
  for (const absent of [undefined, null, [], ['ByLayer', 'ByBlock']]) {
    assert.deepEqual(
      conceptTagLinetypeOptions(absent, 'Continuous'),
      [],
      `no options invented for ${JSON.stringify(absent)}`,
    );
  }
});

test('the Dashes field selects only offered values and never fakes an unknown one', () => {
  const hostOptions = ['ByLayer', 'ByBlock', 'Continuous', 'Dashed'];
  const current = conceptTagLinetypeField(hostOptions, 'Continuous');
  assert.deepEqual(current.options, ['Continuous', 'Dashed']);
  assert.equal(current.selected, 'Continuous');
  assert.equal(current.displayOnly, false);
  assert.equal(current.editable, true);

  const empty = conceptTagLinetypeField(hostOptions, '');
  assert.equal(empty.selected, '');
  assert.equal(empty.displayOnly, false);
  assert.equal(empty.editable, true, 'the placeholder is display-only; the real options are offered');

  const symbol = conceptTagLinetypeField(hostOptions, 'ByLayer');
  assert.equal(symbol.selected, 'ByLayer');
  assert.equal(symbol.displayOnly, true, 'a symbolic current value is shown read-only');
  assert.equal(symbol.editable, true);
  assert.ok(!symbol.options.includes('ByLayer'));

  const absent = conceptTagLinetypeField(undefined, 'Continuous');
  assert.deepEqual(absent.options, []);
  assert.equal(absent.editable, false);
  assert.equal(absent.displayOnly, true, 'the current value is shown but cannot be selected or written');
});

test('the linetype plan writes only an offered table name and skips unchanged or unknown values', () => {
  const field = conceptTagLinetypeField(['ByLayer', 'ByBlock', 'Continuous', 'Dashed'], 'Continuous');
  assert.deepEqual(
    conceptTagLinetypePlan('WALLS', field, 'Continuous'),
    { kind: 'noop', why: 'unchanged' },
  );
  assert.deepEqual(
    conceptTagLinetypePlan('WALLS', field, 'Dashed'),
    { kind: 'write', layer: 'WALLS', value: 'Dashed' },
  );
  for (const value of ['Center', 'ByLayer', 'ByBlock', '', '   ']) {
    assert.deepEqual(
      conceptTagLinetypePlan('WALLS', field, value),
      { kind: 'noop', why: 'not-offered' },
      `value ${JSON.stringify(value)} is not offered`,
    );
  }
  const unavailable = conceptTagLinetypeField(undefined, 'Continuous');
  assert.deepEqual(
    conceptTagLinetypePlan('WALLS', unavailable, 'Dashed'),
    { kind: 'noop', why: 'not-offered' },
    'no status options means no write path',
  );
});

test('the store writes a real layer linetype, re-reads it, and the next status list reflects it', async () => {
  let layers = [row('0'), row('WALLS', { linetype: 'Continuous' })];
  const calls = [];
  const invoke = async (command, args) => {
    calls.push([command, args]);
    if (command === LAYERS_COMMAND) {
      return answer(layers.map(layer => ({ ...layer })));
    }
    if (command === SET_LAYER_PROPERTY_COMMAND) {
      assert.equal(args.key, 'linetype');
      if (args.value === 'ByLayer' || args.value === 'ByBlock' || args.value === '') {
        throw new Error(`layer.property.value: '${args.value}' is not a layer linetype`);
      }
      if (!['Continuous', 'Dashed', 'Center'].includes(args.value)) {
        throw new Error(`layer.linetype_missing: no linetype named '${args.value}'`);
      }
      layers = layers.map(layer => layer.name === args.layer
        ? { ...layer, linetype: args.value }
        : layer);
      return { accepted: true };
    }
    throw new Error(`unexpected command ${command}`);
  };
  const store = createLayersStore(invoke, { wait: async () => {} });
  await store.load();
  const hostOptions = ['ByLayer', 'ByBlock', 'Continuous', 'Dashed'];
  const before = store.getState().layers.find(layer => layer.name === 'WALLS');
  const field = conceptTagLinetypeField(hostOptions, before.linetype);
  const plan = conceptTagLinetypePlan('WALLS', field, 'Dashed');
  assert.equal(plan.kind, 'write');
  calls.length = 0;
  assert.deepEqual(await store.setProperty(plan.layer, 'linetype', plan.value), { kind: 'ok' });
  assert.equal(
    store.getState().layers.find(layer => layer.name === 'WALLS').linetype,
    'Dashed',
    'the read-back row carries the new linetype',
  );
  assert.deepEqual(
    calls.filter(([command]) => command === SET_LAYER_PROPERTY_COMMAND),
    [[SET_LAYER_PROPERTY_COMMAND, { layer: 'WALLS', key: 'linetype', value: 'Dashed' }]],
  );
  assert.ok(calls.filter(([command]) => command === LAYERS_COMMAND).length >= 1,
    'the admitted write is followed by a host read-back');

  // The layer's current value can be appended when the status list omits it,
  // and a different offered name writes through the same path.
  const exotic = conceptTagLinetypeField(hostOptions, 'Center');
  assert.deepEqual(exotic.options, ['Continuous', 'Dashed', 'Center']);
  assert.equal(exotic.selected, 'Center');
  const afterDash = store.getState().layers.find(layer => layer.name === 'WALLS');
  const nextField = conceptTagLinetypeField(hostOptions, afterDash.linetype);
  const second = conceptTagLinetypePlan('WALLS', nextField, 'Continuous');
  assert.equal(second.kind, 'write');
  calls.length = 0;
  assert.deepEqual(await store.setProperty(second.layer, 'linetype', second.value), { kind: 'ok' });
  assert.equal(store.getState().layers.find(layer => layer.name === 'WALLS').linetype, 'Continuous');
});

test('a refused linetype write keeps the host row and reports the host reason word for word', async () => {
  const reason = "layer.linetype_missing: no linetype named 'Ghost'";
  let reads = 0;
  const store = createLayersStore(async command => {
    if (command === LAYERS_COMMAND) {
      reads += 1;
      return answer([row('0'), row('WALLS', { linetype: 'Continuous' })]);
    }
    if (command === SET_LAYER_PROPERTY_COMMAND) throw new Error(reason);
    throw new Error(`unexpected command ${command}`);
  }, { wait: async () => {} });
  await store.load();
  const ack = await store.setProperty('WALLS', 'linetype', 'Ghost');
  assert.deepEqual(ack, { kind: 'error', reason });
  const state = store.getState();
  assert.equal(state.busy, false);
  assert.equal(
    state.layers.find(layer => layer.name === 'WALLS').linetype,
    'Continuous',
    'the refused write leaves the host row untouched',
  );
  assert.deepEqual(state.error, { kind: 'mutation', reason });
  assert.equal(reads, 1, 'a refused write does not read back');
  assert.equal(conceptTagsMessage(tEn, state.error), `Layer change failed: ${reason}`);
});

test('the store single-flight guard refuses a second linetype write and sends one IPC only', async () => {
  let release;
  const gate = new Promise(resolve => { release = resolve; });
  const calls = [];
  let layers = [row('0'), row('WALLS', { linetype: 'Continuous' })];
  const store = createLayersStore(async (command, args) => {
    calls.push([command, args]);
    if (command === LAYERS_COMMAND) return answer(layers);
    if (command === SET_LAYER_PROPERTY_COMMAND) {
      await gate;
      layers = layers.map(layer => layer.name === 'WALLS'
        ? { ...layer, linetype: args.value }
        : layer);
      return { accepted: true };
    }
    throw new Error(`unexpected command ${command}`);
  }, { wait: async () => {} });
  await store.load();
  calls.length = 0;

  const first = store.setProperty('WALLS', 'linetype', 'Dashed');
  assert.equal(store.getState().busy, true, 'busy is published before the host answers');
  assert.deepEqual(await store.setProperty('WALLS', 'linetype', 'Center'), { kind: 'busy' });
  release();
  assert.deepEqual(await first, { kind: 'ok' });
  assert.equal(store.getState().busy, false);
  assert.deepEqual(
    calls.filter(([command]) => command === SET_LAYER_PROPERTY_COMMAND),
    [[SET_LAYER_PROPERTY_COMMAND, { layer: 'WALLS', key: 'linetype', value: 'Dashed' }]],
    'the second write never reached the host',
  );
  assert.equal(store.getState().layers.find(layer => layer.name === 'WALLS').linetype, 'Dashed');
});

test('the panel wires search and linetype editing through the real store and keeps the old actions', async () => {
  const source = await readModule('domains/concept/ConceptTagsPanel.tsx');
  const list = await readModule('domains/concept/TagsPanelList.tsx');
  const row = await readModule('domains/concept/TagsPanelRow.tsx');
  const toolbar = await readModule('domains/concept/TagsPanelToolbar.tsx');
  const notice = await readModule('domains/concept/TagsPanelNotice.tsx');
  for (const needle of [
    'const linetypeOptions = currentProperties?.linetypeOptions;',
    'const rows = conceptTagsFilterRows(state.layers, query);',
    'conceptTagsHiddenEditors(state.layers, text,',
    'const plan = conceptTagLinetypePlan(layer.name, field, value);',
    "store.setProperty(plan.layer, 'linetype', plan.value)",
    'applyingLinetype.current',
    'if (state.busy || applyingLinetype.current) return;',
    "if (plan.kind !== 'write') return;",
    'busy={state.busy}',
    'conceptTagsMessage(t, state.error, form.draftError)',
    'store.createLayer(name)',
    'store.renameLayer(rename.layer, name)',
    'store.deleteLayer(name)',
    'store.setActive(layer.name)',
    'store.setVisible(layer.name, toggledVisibility(layer))',
    'conceptTagsBeginRename',
    'conceptTagsRequestRemove(previous, layer.name)',
    'conceptTagsCancelRemove',
    'onLinetypeChange={(layer, linetype, value) => { void submitLinetype(layer, linetype, value); }}',
  ]) assert.ok(source.includes(needle), needle);
  for (const needle of [
    'conceptTagLinetypeField(linetypeOptions, layer.linetype)',
    'disabled={busy}',
    'role="table"',
    'onLinetypeChange={value => { onLinetypeChange(layer, linetype, value); }}',
  ]) assert.ok(list.includes(needle), needle);
  for (const needle of [
    'type="search"',
    "placeholder={t('concept.tags.search')}",
    "aria-label={t('concept.tags.search')}",
    "t('concept.tags.search_clear')",
    'disabled={busy}',
    'readOnly={busy}',
    'onChange={event => onSearch(event.currentTarget.value)}',
    "if (event.key === 'Escape' && query !== '') {",
    "onClick={() => onSearch('')}",
  ]) assert.ok(toolbar.includes(needle), needle);
  for (const needle of [
    "t('concept.tags.search_empty', { query: trimmedQuery })",
    'role="alert"',
    'role="status"',
  ]) assert.ok(notice.includes(needle), needle);
  for (const needle of [
    '<select',
    'className="concept-tags__linetype"',
    "aria-label={t('concept.tags.linetype_label', { name: layer.name })}",
    'title={linetype.editable',
    "t('concept.tags.linetype_unavailable')",
    "t('concept.tags.linetype_none')",
    'value={linetype.selected}',
    'disabled={busy || !linetype.editable}',
    'data-unavailable={linetype.editable ? undefined',
    'option value={linetype.current} disabled>{linetype.current}</option>',
    'onChange={event => { onLinetypeChange(event.currentTarget.value); }}',
    "aria-current={layer.name === current ? 'true' : undefined}",
  ]) assert.ok(row.includes(needle), needle);

  assert.equal(source.split('store.setProperty').length - 1, 2,
    'the colour and linetype writes, both through the store');
  assert.ok(!source.includes('setLayerProperty'), 'no module-level helper bypasses the store');
  assert.ok(!source.includes('SET_LAYER_PROPERTY_COMMAND'));
  assert.ok(!source.includes('cad_set_layer_property'), 'no new IPC command literal');
  assert.ok(!/\binvoke\s*\(/.test(source), 'the panel still only passes invoke to createLayersStore');
  assert.ok(!source.includes('concept.tags.folder'));
  assert.ok(!source.includes("name=\"folder\""));
  assert.ok(!source.includes("'Default'") && !source.includes('"Default"'),
    'no fabricated Default linetype option');
  assert.ok(!source.includes('Continuous') && !source.includes('Dashed'),
    'no hardcoded linetype list is written into the panel');
  assert.ok(!/\blayerLinetypeOptions\s*\(/.test(source),
    'the options come from the status list through the tags helper only');
  assert.ok(!source.includes('window.confirm'));

  // Search changes only the painted rows and close hidden drafts; no store write.
  const search = source.slice(
    source.indexOf('const changeSearch'),
    source.indexOf('const submitLinetype'),
  );
  assert.ok(search.length > 0);
  assert.ok(search.includes('setQuery(text)'));
  assert.ok(search.includes('conceptTagsHiddenEditors(state.layers, text,'));
  assert.ok(search.includes('conceptTagsEndRename'));
  assert.ok(search.includes('conceptTagsCancelRemove'));
  assert.ok(search.includes('setColorDraft(null)'));
  assert.ok(!search.includes('store.'), 'typing a query never writes the host');
  assert.ok(!search.includes('setVisible'));
  assert.ok(!search.includes('setActive'));

  // The linetype write is one guarded store call; nothing is optimistically set.
  const write = source.slice(
    source.indexOf('const submitLinetype'),
    source.indexOf('const submitCreate'),
  );
  assert.ok(write.length > 0);
  assert.ok(write.includes('conceptTagLinetypePlan(layer.name, field, value)'));
  assert.ok(write.includes("if (plan.kind !== 'write') return;"));
  assert.equal(write.split('store.setProperty').length - 1, 1);
  assert.ok(!write.includes('setLayerProperty'));
  assert.ok(!write.includes('layers ='), 'no optimistic local row mutation');
});

test('the search and Dashes styles stay scoped to the Tags panel with focus states', async () => {
  const css = await readModule('domains/concept/concept-tags.css');
  for (const selector of [
    '.concept-tags__search {',
    '.concept-tags__search:focus-within',
    '.concept-tray--default .concept-tray__body .concept-tags .concept-tags__search-input {',
    '.concept-tags__search-input::placeholder',
    '.concept-tags__search-input::-webkit-search-cancel-button',
    '.concept-tags__search-clear {',
    '.concept-tags__search-clear:focus-visible',
    '.concept-tags__linetype {',
    '.concept-tags__linetype:hover:not(:disabled)',
    '.concept-tags__linetype:focus-visible',
    '.concept-tags__linetype:disabled',
    ".concept-tags__linetype[data-unavailable='true']",
  ]) assert.ok(css.includes(selector), selector);
  assert.match(css, /\.concept-tags__linetype \{[^}]*height: 17px;/);
  assert.ok(!/^\s*(?:input|select|button)\b/m.test(css), 'form rules stay scoped under the panel class');
  assert.ok(!/^\s*\.concept-(?!tags|tray)/m.test(css), 'no bare concept selectors outside the panel');
  assert.ok(!/^\s*input\[[^\]]*\]\s*\{/m.test(css), 'input rules stay scoped under the panel');
});

test('the search and linetype copy is bilingual, complete and names no product or dev term', () => {
  const keys = [
    'concept.tags.search',
    'concept.tags.search_clear',
    'concept.tags.search_empty',
    'concept.tags.linetype_label',
    'concept.tags.linetype_edit',
    'concept.tags.linetype_unavailable',
    'concept.tags.linetype_none',
  ];
  const placeholders = text => [...text.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
    .map(match => match[1])
    .sort();
  const forbidden = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bhost\b|宿主|pending|stub/i;
  for (const key of keys) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
      assert.doesNotMatch(catalog[key], forbidden, `${locale} ${key}`);
    }
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
  assert.match(zh['concept.tags.search'], /标记/);
  assert.match(zh['concept.tags.linetype_label'], /标记/);
  assert.ok(!zh['concept.tags.linetype_label'].includes('标签'));
  assert.match(zh['concept.tags.search_empty'], /\{query\}/);
  assert.match(en['concept.tags.search_empty'], /\{query\}/);
  assert.match(zh['concept.tags.linetype_edit'], /\{name\}/);
  assert.match(en['concept.tags.linetype_edit'], /\{name\}/);
  assert.ok(!('concept.tags.folder' in zh) && !('concept.tags.folder' in en),
    'no folder control copy is invented');
});
