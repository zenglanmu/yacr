// Concept-domain Tags panel contract.
//
// The Tags tray entry is its own `conceptTags` body over the host's real layer
// table (`cad_layers`), built on the shared `createLayersStore`: it lists the
// host's layers/tags, shows the host's current layer, and toggles effective
// visibility through the real `cad_set_layer_visible` write with a read-back.
// It is independent of the Layers palette's shared store and never reuses the
// BIM visibility body.
import test from 'node:test';
import assert from 'node:assert/strict';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import {
  conceptTagsEmptyState,
  conceptTagsMessage,
  currentConceptTag,
  toggledVisibility,
} from '../src/domains/concept/tags.ts';
import {
  createLayersStore,
  EMPTY_LAYERS_STATE,
  LAYERS_COMMAND,
  SET_LAYER_VISIBLE_COMMAND,
} from '../src/layers/layers.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  registerDomainUi,
  registerPluginUi,
  resetDomainUi,
  uiLayoutFor,
  unregisterPluginUi,
} from '../src/domains/ui/registry.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ en }, 'en');
const tZh = createTranslator({ 'zh-CN': zh }, 'zh-CN');

/** One layer row as the host sends it. */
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
    ...overrides,
  };
}

function answer(layers, extra = {}) {
  return { layers, active: null, overridden: 0, ...extra };
}

test('the concept Tags entry is a live conceptTags panel, not the Layers launcher', () => {
  resetDomainUi();
  registerDomainUi('concept', { tray: CONCEPT_TRAY });
  const panel = uiLayoutFor('concept').tray?.find(entry => entry.id === 'concept.tags');
  assert.ok(panel, 'the existing concept.tags route/id is kept');
  assert.equal(panel.kind, 'conceptTags');
  assert.equal(panel.pendingKey, undefined);
  assert.equal(panel.titleKey, 'concept.panel.tags', 'the panel keeps its Tags title');
  // The BIM Visibility/Graphics panel keeps its own shared `tags` body.
  assert.equal(BIM_TRAY.find(entry => entry.id === 'bim.visibility')?.kind, 'tags');
  // The Layers palette entry stays the separate LAYER command.
  const layer = CONCEPT_MENUS
    .flatMap(tab => tab.panels)
    .flatMap(group => group.items)
    .find(item => item.id === 'LAYER');
  assert.equal(layer?.command, 'LAYER');
  resetDomainUi();
});

test('the UI registry accepts the conceptTags tray kind for domain panels and plugins', () => {
  resetDomainUi();
  assert.doesNotThrow(() => registerPluginUi({
    id: 'concept.tags.test',
    domain: 'concept',
    tray: [{ id: 'concept.tags', titleKey: 'concept.panel.tags', kind: 'conceptTags' }],
  }));
  assert.equal(uiLayoutFor('concept').tray?.[0].kind, 'conceptTags');
  assert.equal(unregisterPluginUi('concept.tags.test'), true);
  resetDomainUi();
});

test('the tray dispatcher mounts ConceptTagsPanel next to the shared BIM TagsBody', async () => {
  const dispatcher = await readModule('domains/ui/tray-body.tsx');
  assert.ok(dispatcher.includes("import { ConceptTagsPanel } from '../concept/ConceptTagsPanel.tsx';"));
  assert.ok(dispatcher.includes("case 'conceptTags': return <ConceptTagsPanel />;"));
  assert.ok(dispatcher.includes("case 'tags': return <TagsBody />;"));
  const slots = await readModule('domains/ui/slots.ts');
  assert.ok(slots.includes("| 'conceptTags'"));
});

test('the concept Tags body reads cad_layers through its own layers store', async () => {
  const source = await readModule('domains/concept/ConceptTagsPanel.tsx');
  const notice = await readModule('domains/concept/TagsPanelNotice.tsx');
  assert.ok(source.includes("import { createLayersStore } from '../../layers/layers.ts';"));
  assert.ok(source.includes('createLayersStore(invoke)'));
  assert.ok(source.includes('const state = useSyncExternalStore(store.subscribe, store.getState);'));
  assert.ok(source.includes('void store.load();'), 'the panel reads the host table');
  assert.ok(source.includes('store.setVisible(layer.name, toggledVisibility(layer))'),
    'the toggle rides the store write path');
  assert.ok(source.includes('conceptTagsEmptyState(state)'));
  assert.ok(source.includes('currentConceptTag(state)'));
  assert.ok(notice.includes("t('concept.tags.current_line'"));
  // Independent of the Layers palette and of the BIM body.
  assert.ok(!source.includes('sharedLayersStore'), 'it must not share the Layers palette store');
  assert.ok(!source.includes('TagsBody'), 'it must not reuse the BIM TagsBody');
  assert.ok(!source.includes("runCommand('LAYER')"), 'it must not open the Layers palette');
  const palette = await readModule('components/LayersPalette.tsx');
  assert.ok(palette.includes('sharedLayersStore()'), 'the Layers palette keeps its own shared store');
});

test('the panel has its own store: two stores over one host do not share state', async () => {
  const calls = [];
  let visible = true;
  const invoke = async (command, args) => {
    calls.push([command, args]);
    if (command === LAYERS_COMMAND) return answer([row('0', { current: true }), row('WALLS', { visible })]);
    if (command === SET_LAYER_VISIBLE_COMMAND) {
      visible = args.visible;
      return { accepted: true };
    }
    throw new Error(`unexpected command ${command}`);
  };
  const tags = createLayersStore(invoke, { wait: async () => {} });
  const other = createLayersStore(invoke, { wait: async () => {} });
  await tags.load();
  await other.load();
  assert.notEqual(tags.getState(), other.getState());
  assert.equal(tags.getState().layers.length, 2);
  // A write through the Tags store re-reads the host's answer.
  const ack = await tags.setVisible('WALLS', toggledVisibility(tags.getState().layers[1]));
  assert.deepEqual(ack, { kind: 'ok' });
  assert.equal(tags.getState().layers.find(layer => layer.name === 'WALLS')?.visible, false);
  assert.equal(other.getState().layers.find(layer => layer.name === 'WALLS')?.visible, true,
    'the independent store did not get an optimistic flip');
  assert.deepEqual(calls.filter(([command]) => command === SET_LAYER_VISIBLE_COMMAND), [
    [SET_LAYER_VISIBLE_COMMAND, { name: 'WALLS', visible: false }],
  ]);
});

test('visibility toggle calls cad_set_layer_visible and shows the read-back rows', async () => {
  const log = [];
  let hostVisible = true;
  const store = createLayersStore(async (command, args) => {
    log.push(command);
    if (command === LAYERS_COMMAND) {
      return answer([
        row('0', { current: true }),
        row('WALLS', { visible: hostVisible }),
      ], { active: '0' });
    }
    if (command === SET_LAYER_VISIBLE_COMMAND) {
      hostVisible = args.visible;
      return { accepted: true };
    }
    throw new Error(`unexpected command ${command}`);
  }, { wait: async () => { log.push('tick'); } });

  await store.load();
  log.length = 0;
  assert.equal(store.getState().phase, 'ready');
  assert.equal(currentConceptTag(store.getState()), '0');

  const walls = store.getState().layers.find(layer => layer.name === 'WALLS');
  assert.equal(toggledVisibility(walls), false);
  const ack = await store.setVisible('WALLS', toggledVisibility(walls));
  assert.deepEqual(ack, { kind: 'ok' });
  assert.deepEqual(log, [SET_LAYER_VISIBLE_COMMAND, 'tick', LAYERS_COMMAND],
    'the queued write is followed by the host read-back');
  assert.equal(hostVisible, false);
  assert.equal(store.getState().layers.find(layer => layer.name === 'WALLS')?.visible, false);
});

test('a refused visibility write keeps the host rows and never fabricates a flip', async () => {
  let reads = 0;
  const store = createLayersStore(async (command) => {
    if (command === LAYERS_COMMAND) {
      reads += 1;
      return answer([row('0', { current: true }), row('WALLS', { visible: true })], { active: '0' });
    }
    if (command === SET_LAYER_VISIBLE_COMMAND) throw new Error('layer.unknown: WALLS');
    throw new Error(`unexpected command ${command}`);
  }, { wait: async () => {} });

  await store.load();
  const ack = await store.setVisible('WALLS', false);
  assert.deepEqual(ack, { kind: 'error', reason: 'layer.unknown: WALLS' });
  const state = store.getState();
  assert.equal(state.busy, false);
  assert.equal(state.layers.find(layer => layer.name === 'WALLS')?.visible, true,
    'the refused write leaves the host-reported row untouched');
  assert.deepEqual(state.error, { kind: 'mutation', reason: 'layer.unknown: WALLS' });
  assert.equal(reads, 1, 'a refusal sends no read-back');
  assert.match(conceptTagsMessage(tEn, state.error), /Layer change failed: layer\.unknown: WALLS/);
  assert.match(conceptTagsMessage(tZh, state.error), /图层修改失败：layer\.unknown: WALLS/);
});

test('empty, not-ready and failed reads are honest states', async () => {
  const empty = createLayersStore(async () => answer([]), { wait: async () => {} });
  await empty.load();
  assert.equal(empty.getState().phase, 'empty');
  assert.equal(conceptTagsEmptyState(empty.getState()), 'empty');
  assert.equal(currentConceptTag(empty.getState()), null);
  assert.equal(conceptTagsEmptyState(EMPTY_LAYERS_STATE), 'loading');

  const failed = createLayersStore(async () => { throw new Error('cad_layers: host gone'); },
    { wait: async () => {} });
  await failed.load();
  assert.equal(failed.getState().phase, 'error');
  assert.equal(conceptTagsEmptyState(failed.getState()), 'read_failed');
  assert.match(conceptTagsMessage(tEn, failed.getState().error), /Could not read the layers: cad_layers: host gone/);
  assert.match(conceptTagsMessage(tZh, failed.getState().error), /无法读取图层：cad_layers: host gone/);

  const waiting = createLayersStore(async () => { throw new Error('cad_waiting'); }, {
    wait: async () => {},
  });
  await waiting.load();
  assert.equal(waiting.getState().phase, 'waiting');
  assert.equal(conceptTagsEmptyState(waiting.getState()), 'waiting');
  assert.equal(waiting.getState().error, null, 'not-ready is not a failure');
});

test('the current tag comes from the host fields: active first, else the row current flag', () => {
  assert.equal(currentConceptTag({ active: '0', layers: [] }), '0');
  assert.equal(currentConceptTag({ active: null, layers: [row('WALLS', { current: true })] }), 'WALLS');
  assert.equal(currentConceptTag({ active: null, layers: [row('0', { current: false })] }), null);
  assert.equal(currentConceptTag({ active: '', layers: [] }), null);
});

test('the Tags copy is bilingual, honest about tags-as-layers, and names no product', () => {
  const keys = [
    'concept.panel.tags',
    'concept.tags.no_document',
    'concept.tags.layers_hint',
    'concept.tags.visibility_hint',
    'concept.tags.current_line',
    'concept.tags.no_current',
    'concept.tags.visible',
    'concept.tags.hidden',
    'concept.tags.toggle',
    'concept.tags.loading',
    'concept.tags.empty',
  ];
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
    }
  }
  const forbidden = /auto\s*cad|2024/i;
  for (const key of keys) {
    assert.doesNotMatch(zh[key], forbidden, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], forbidden, `en ${key}`);
  }
  // Tags are the drawing's layers in this profile (not BIM tags).
  assert.match(en['concept.tags.layers_hint'], /layers/i);
  assert.match(zh['concept.tags.layers_hint'], /图层/);
  assert.match(zh['concept.tags.visibility_hint'], /会话/);
});

test('the body renders every state from the store, never a fabricated row', async () => {
  const source = await readModule('domains/concept/ConceptTagsPanel.tsx');
  const row = await readModule('domains/concept/TagsPanelRow.tsx');
  const notice = await readModule('domains/concept/TagsPanelNotice.tsx');
  assert.ok(source.includes("documentLabel === null"));
  assert.ok(source.includes("t('concept.tags.no_document')"));
  assert.ok(source.includes('const empty = conceptTagsEmptyState(state);'),
    'the panel keeps the state selection');
  assert.ok(source.includes('const message = conceptTagsMessage(t, state.error, form.draftError);'),
    'the panel keeps the refusal line selection');
  assert.ok(notice.includes("empty === 'loading'"));
  assert.ok(notice.includes("empty === 'waiting'"));
  assert.ok(notice.includes("t('host.poll_not_ready')"));
  assert.ok(notice.includes("empty === 'empty'"));
  assert.ok(notice.includes("t('concept.tags.empty')"));
  assert.ok(notice.includes('role="alert"'));
  assert.ok(row.includes("aria-pressed={layer.visible}"));
  assert.ok(row.includes("concept.tags.visible"));
  assert.ok(row.includes("concept.tags.hidden"));
  assert.ok(row.includes("layer.name === current ? 'true' : undefined"));
  assert.ok(source.includes('state.layers'), 'rows come from the store state');
});
