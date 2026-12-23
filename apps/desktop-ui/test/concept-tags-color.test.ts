// Concept Tags panel colour editing contract (round 140).
//
// The Tags panel edits one real layer colour through the shared layers store's
// existing `setProperty(layer, 'color', value)` write (the layer colour grammar
// in `crates/cad-app/src/layer_property.rs`: `aci:1..=255` or `#RRGGBB`; an
// index and a true colour are separate facts). These Node-only contract tests
// exercise the pure helpers, drive the store against a fake host, and pin the
// panel's source wiring. No DOM is used.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  conceptTagColorParseAci,
  conceptTagColorParseHex,
  conceptTagsBeginColorEdit,
  conceptTagsColorDraftError,
  conceptTagsColorPickHex,
  conceptTagsColorPickerValue,
  conceptTagsColorPlan,
  conceptTagsColorText,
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
const tZh = createTranslator({ 'zh-CN': zh }, 'zh-CN');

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

test('the two colour fields accept only the layer grammar spellings', () => {
  assert.equal(conceptTagColorParseHex('#ff00aa'), '#FF00AA');
  assert.equal(conceptTagColorParseHex('  #Aa00Ff  '), '#AA00FF');
  assert.equal(conceptTagColorParseHex('#FfFfFf'), '#FFFFFF');
  for (const bad of [
    '', '   ', 'ff00aa', '#f00', '#12345', '#1234567', '#gggggg',
    'ByLayer', 'ByBlock', 'aci:7', '#ff00aa extra',
  ]) {
    assert.equal(conceptTagColorParseHex(bad), null, `hex ${JSON.stringify(bad)}`);
  }

  assert.equal(conceptTagColorParseAci('aci:7'), 7);
  assert.equal(conceptTagColorParseAci('ACI:255'), 255);
  assert.equal(conceptTagColorParseAci('7'), 7);
  assert.equal(conceptTagColorParseAci(' 007 '), 7);
  for (const bad of [
    '', 'aci:', 'aci:0', 'aci:256', '0', '256', 'aci:-1', 'aci:1.5',
    'aci:abc', 'ByLayer', 'ByBlock', 'red', 'aci:1a', '999999999999999999999999',
  ]) {
    assert.equal(conceptTagColorParseAci(bad), null, `aci ${JSON.stringify(bad)}`);
  }
});

test('opening the editor prefills both facts of the host colour', () => {
  const aci = conceptTagsBeginColorEdit({ name: 'WALLS', color: { aci: 7, rgb: '#ffffff' } });
  assert.equal(aci.layer, 'WALLS');
  assert.equal(aci.initialAci, 7);
  assert.equal(aci.initialRgb, '#ffffff');
  assert.equal(aci.aciText, 'aci:7');
  assert.equal(aci.hexText, '#ffffff');
  assert.equal(aci.source, null);
  assert.equal(aci.errorKey, null);
  assert.deepEqual(conceptTagsColorPlan(aci), { kind: 'noop', why: 'untouched' });
  assert.equal(conceptTagsColorPickerValue(aci), '#ffffff');

  const rgb = conceptTagsBeginColorEdit({ name: 'GLASS', color: { aci: null, rgb: '#00A0A0' } });
  assert.equal(rgb.initialAci, null);
  assert.equal(rgb.initialRgb, '#00a0a0', 'the row hex is canonicalised for comparison');
  assert.equal(rgb.aciText, '');
  assert.equal(rgb.hexText, '#00a0a0');
  assert.deepEqual(conceptTagsColorPlan(rgb), { kind: 'noop', why: 'untouched' });

  // An unusable host hex is not turned into black: the field stays empty and
  // the native control gets a display-only fallback.
  const none = conceptTagsBeginColorEdit({ name: 'RAW', color: { aci: null, rgb: '' } });
  assert.equal(none.initialRgb, '');
  assert.equal(none.hexText, '');
  assert.equal(conceptTagsColorPickerValue(none), '#000000');
  assert.deepEqual(conceptTagsColorPlan(none), { kind: 'noop', why: 'untouched' });
});

test('an ACI row is not silently converted; explicit RGB and index choices write their own spelling', () => {
  const base = conceptTagsBeginColorEdit({ name: 'WALLS', color: { aci: 7, rgb: '#ffffff' } });

  // Re-typing the same index (or another spelling of it) changes nothing.
  assert.deepEqual(
    conceptTagsColorPlan(conceptTagsColorText(base, 'aci', 'aci:7')),
    { kind: 'noop', why: 'unchanged' },
  );
  assert.deepEqual(
    conceptTagsColorPlan(conceptTagsColorText(base, 'aci', '007')),
    { kind: 'noop', why: 'unchanged' },
  );

  // Choosing an index writes aci:N.
  assert.deepEqual(
    conceptTagsColorPlan(conceptTagsColorText(base, 'aci', 'aci:1')),
    { kind: 'write', layer: 'WALLS', value: 'aci:1' },
  );
  assert.deepEqual(
    conceptTagsColorPlan(conceptTagsColorText(base, 'aci', ' 30 ')),
    { kind: 'write', layer: 'WALLS', value: 'aci:30' },
  );

  // Picking the same visible hex is still an explicit RGB choice: the host
  // stores a true colour and clears the ACI. No index is inferred.
  const sameHex = conceptTagsColorPickHex(base, '#ffffff');
  assert.equal(sameHex.hexText, '#FFFFFF');
  assert.equal(conceptTagsColorPickerValue(sameHex), '#ffffff',
    'the native control always receives the lowercase #rrggbb spelling');
  assert.deepEqual(
    conceptTagsColorPlan(sameHex),
    { kind: 'write', layer: 'WALLS', value: '#FFFFFF' },
  );
  assert.deepEqual(
    conceptTagsColorPlan(conceptTagsColorText(base, 'hex', ' #ff0000 ')),
    { kind: 'write', layer: 'WALLS', value: '#FF0000' },
  );

  // A true-colour row: the same hex in any case is unchanged, a new hex writes,
  // and an index choice writes aci:N (the user asked for an index explicitly).
  const trueColor = conceptTagsBeginColorEdit({ name: 'GLASS', color: { aci: null, rgb: '#00a0a0' } });
  assert.deepEqual(
    conceptTagsColorPlan(conceptTagsColorText(trueColor, 'hex', '#00A0A0')),
    { kind: 'noop', why: 'unchanged' },
  );
  assert.deepEqual(
    conceptTagsColorPlan(conceptTagsColorText(trueColor, 'hex', '#00A0A1')),
    { kind: 'write', layer: 'GLASS', value: '#00A0A1' },
  );
  assert.deepEqual(
    conceptTagsColorPlan(conceptTagsColorText(trueColor, 'aci', 'aci:1')),
    { kind: 'write', layer: 'GLASS', value: 'aci:1' },
  );
});

test('invalid fields are refused locally with an explicit key and no write plan', () => {
  const base = conceptTagsBeginColorEdit({ name: 'WALLS', color: { aci: 7, rgb: '#ffffff' } });
  for (const raw of ['ByLayer', 'ByBlock', 'aci:0', 'aci:256', '301', 'aci:-1', 'red', '']) {
    const draft = conceptTagsColorText(base, 'aci', raw);
    assert.deepEqual(
      conceptTagsColorPlan(draft),
      { kind: 'invalid', errorKey: 'concept.tags.color_invalid_aci' },
      `aci ${JSON.stringify(raw)}`,
    );
    assert.equal(draft.errorKey, null, 'typing clears the previous refusal until Apply');
  }
  for (const raw of ['ByLayer', 'ByBlock', 'ff0000', '#f00', '#gggggg', '#1234567', '']) {
    const draft = conceptTagsColorText(base, 'hex', raw);
    assert.deepEqual(
      conceptTagsColorPlan(draft),
      { kind: 'invalid', errorKey: 'concept.tags.color_invalid_hex' },
      `hex ${JSON.stringify(raw)}`,
    );
  }

  // A refusal recorded by Apply is cleared as soon as either field changes.
  const failed = conceptTagsColorDraftError(
    conceptTagsColorText(base, 'hex', '#f00'),
    'concept.tags.color_invalid_hex',
  );
  assert.equal(failed.errorKey, 'concept.tags.color_invalid_hex');
  assert.equal(conceptTagsColorText(failed, 'hex', '#ff0000').errorKey, null);
  assert.equal(conceptTagsColorText(failed, 'aci', 'aci:7').errorKey, null);

  // The native control guard ignores an impossible value instead of inventing one.
  assert.equal(conceptTagsColorPickHex(base, 'not-a-color'), base);
  assert.equal(conceptTagsColorPlan(base).kind, 'noop', 'nothing was selected');
});

test('the store writes a real layer colour and the re-read row paints the new swatch', async () => {
  let layers = [row('0'), row('WALLS')];
  const calls = [];
  const invoke = async (command, args) => {
    calls.push([command, args]);
    if (command === LAYERS_COMMAND) {
      return answer(layers.map(layer => ({ ...layer, color: { ...layer.color } })));
    }
    if (command === SET_LAYER_PROPERTY_COMMAND) {
      assert.equal(args.key, 'color');
      if (/^aci:(\d+)$/i.test(args.value)) {
        layers = layers.map(layer => layer.name === args.layer
          ? { ...layer, color: { aci: Number(args.value.slice(4)), rgb: '#ff0000' } }
          : layer);
      } else if (/^#[0-9a-f]{6}$/i.test(args.value)) {
        layers = layers.map(layer => layer.name === args.layer
          ? { ...layer, color: { aci: null, rgb: args.value.toLowerCase() } }
          : layer);
      } else {
        throw new Error(`layer.property.value: ${args.value}`);
      }
      return { accepted: true };
    }
    throw new Error(`unexpected command ${command}`);
  };
  const store = createLayersStore(invoke, { wait: async () => {} });
  await store.load();
  const before = store.getState().layers.find(layer => layer.name === 'WALLS');
  assert.deepEqual(before.color, { aci: 7, rgb: '#ffffff' });

  const rgbPlan = conceptTagsColorPlan(conceptTagsColorPickHex(
    conceptTagsBeginColorEdit(before),
    '#ff7f00',
  ));
  assert.deepEqual(rgbPlan, { kind: 'write', layer: 'WALLS', value: '#FF7F00' });
  calls.length = 0;
  assert.deepEqual(await store.setProperty(rgbPlan.layer, 'color', rgbPlan.value), { kind: 'ok' });
  assert.deepEqual(
    store.getState().layers.find(layer => layer.name === 'WALLS').color,
    { aci: null, rgb: '#ff7f00' },
    'the read-back is the new true colour; the ACI is gone',
  );
  assert.deepEqual(
    calls.filter(([command]) => command === SET_LAYER_PROPERTY_COMMAND),
    [[SET_LAYER_PROPERTY_COMMAND, { layer: 'WALLS', key: 'color', value: '#FF7F00' }]],
  );
  assert.ok(calls.filter(([command]) => command === LAYERS_COMMAND).length >= 1,
    'the admitted write is followed by a host read-back');

  const aciPlan = conceptTagsColorPlan(conceptTagsColorText(
    conceptTagsBeginColorEdit(store.getState().layers.find(layer => layer.name === 'WALLS')),
    'aci',
    'aci:1',
  ));
  assert.deepEqual(aciPlan, { kind: 'write', layer: 'WALLS', value: 'aci:1' });
  calls.length = 0;
  assert.deepEqual(await store.setProperty(aciPlan.layer, 'color', aciPlan.value), { kind: 'ok' });
  assert.deepEqual(
    store.getState().layers.find(layer => layer.name === 'WALLS').color,
    { aci: 1, rgb: '#ff0000' },
  );
  assert.deepEqual(
    calls.filter(([command]) => command === SET_LAYER_PROPERTY_COMMAND),
    [[SET_LAYER_PROPERTY_COMMAND, { layer: 'WALLS', key: 'color', value: 'aci:1' }]],
  );
});

test('a refused colour write keeps the host row and reports the host reason word for word', async () => {
  const reason = "layer.property.value: 'color' needs a concrete colour on a layer (aci:1..=255, #RRGGBB, r,g,b)";
  let reads = 0;
  const store = createLayersStore(async command => {
    if (command === LAYERS_COMMAND) {
      reads += 1;
      return answer([row('0'), row('WALLS')]);
    }
    if (command === SET_LAYER_PROPERTY_COMMAND) throw new Error(reason);
    throw new Error(`unexpected command ${command}`);
  }, { wait: async () => {} });
  await store.load();
  const plan = conceptTagsColorPlan(conceptTagsColorText(
    conceptTagsBeginColorEdit(store.getState().layers.find(layer => layer.name === 'WALLS')),
    'hex',
    '#123456',
  ));
  assert.equal(plan.kind, 'write');
  const ack = await store.setProperty(plan.layer, 'color', plan.value);
  assert.deepEqual(ack, { kind: 'error', reason });
  const state = store.getState();
  assert.equal(state.busy, false);
  assert.deepEqual(
    state.layers.find(layer => layer.name === 'WALLS').color,
    { aci: 7, rgb: '#ffffff' },
    'the refused write leaves the host row untouched',
  );
  assert.deepEqual(state.error, { kind: 'mutation', reason });
  assert.equal(reads, 1, 'a refused write does not read back');
  assert.equal(conceptTagsMessage(tEn, state.error), `Layer change failed: ${reason}`);
  assert.equal(conceptTagsMessage(tZh, state.error), `图层修改失败：${reason}`);
});

test('the store single-flight guard refuses a second colour write and sends one IPC only', async () => {
  let release;
  const gate = new Promise(resolve => { release = resolve; });
  const calls = [];
  let layers = [row('0'), row('WALLS')];
  const store = createLayersStore(async (command, args) => {
    calls.push([command, args]);
    if (command === LAYERS_COMMAND) return answer(layers);
    if (command === SET_LAYER_PROPERTY_COMMAND) {
      await gate;
      layers = layers.map(layer => layer.name === 'WALLS'
        ? { ...layer, color: { aci: null, rgb: args.value.toLowerCase() } }
        : layer);
      return { accepted: true };
    }
    throw new Error(`unexpected command ${command}`);
  }, { wait: async () => {} });
  await store.load();
  calls.length = 0;

  const first = store.setProperty('WALLS', 'color', '#112233');
  assert.equal(store.getState().busy, true, 'busy is published before the host answers');
  assert.deepEqual(await store.setProperty('WALLS', 'color', '#445566'), { kind: 'busy' });
  release();
  assert.deepEqual(await first, { kind: 'ok' });
  assert.equal(store.getState().busy, false);
  assert.deepEqual(
    calls.filter(([command]) => command === SET_LAYER_PROPERTY_COMMAND),
    [[SET_LAYER_PROPERTY_COMMAND, { layer: 'WALLS', key: 'color', value: '#112233' }]],
    'the second write never reached the host',
  );
  assert.equal(
    store.getState().layers.find(layer => layer.name === 'WALLS').color.rgb,
    '#112233',
  );
});

test('the panel sends colour through the store path only and keeps every existing action', async () => {
  const source = await readModule('domains/concept/ConceptTagsPanel.tsx');
  const list = await readModule('domains/concept/TagsPanelList.tsx');
  const row = await readModule('domains/concept/TagsPanelRow.tsx');
  const editor = await readModule('domains/concept/TagsColorEditor.tsx');
  for (const needle of [
    "store.setProperty(plan.layer, 'color', plan.value)",
    'conceptTagsColorPlan(colorDraft)',
    'colorDraft === null',
    'conceptTagsBeginColorEdit(layer)',
    "conceptTagsColorText(previous, 'hex', value)",
    "conceptTagsColorText(previous, 'aci', value)",
    'conceptTagsColorPickHex(previous, value)',
    'conceptTagsColorDraftError',
    'conceptTagsColorPickerValue(colorDraft)',
    'if (state.busy) return;',
    'if (state.busy || applyingColor.current || colorDraft === null) return;',
    "event.key === 'Escape'",
    'event.stopPropagation()',
    'setColorDraft(null)',
    'onApply={() => { void submitColor(); }}',
    'onCancel={() => setColorDraft(null)}',
  ]) assert.ok(source.includes(needle), needle);
  for (const needle of [
    'draft={colorDraft}',
    'pickerValue={colorPicker}',
    'plan={colorPlan}',
    'colorEditing={colorLayer === layer.name}',
  ]) assert.ok(list.includes(needle), needle);
  for (const needle of [
    "aria-label={t('concept.tags.color_edit', { name: layer.name })}",
    'aria-expanded={colorEditing}',
    "aria-controls={colorEditing ? 'concept-tags-color-editor' : undefined}",
  ]) assert.ok(row.includes(needle), needle);
  for (const needle of [
    'draft.errorKey',
    'type="color"',
    'role="group"',
    'role="alert"',
    "title={plan !== null && plan.kind === 'noop'",
    'disabled={busy || (plan !== null && plan.kind === \'noop\')}',
    'value={draft.hexText}',
    'value={draft.aciText}',
    "t('concept.tags.color_apply')",
    "t('concept.tags.color_cancel')",
  ]) assert.ok(editor.includes(needle), needle);

  assert.equal(source.split('store.setProperty').length - 1, 2,
    'the colour and linetype writes, both through the store');
  assert.ok(source.includes("store.setProperty(plan.layer, 'color', plan.value)"));
  assert.ok(source.includes("store.setProperty(plan.layer, 'linetype', plan.value)"));
  assert.ok(!source.includes('setLayerProperty'), 'no module-level helper bypasses the store');
  assert.ok(!source.includes('SET_LAYER_PROPERTY_COMMAND'));
  assert.ok(!source.includes('cad_set_layer_property'), 'no new IPC command literal');
  assert.ok(!/\binvoke\s*\(/.test(source), 'the panel still only passes invoke to createLayersStore');
  assert.ok(!source.includes('COLOR_GRID'), 'no colour swatch grid is fabricated');
  assert.ok(!source.includes('ACI_COLORS'), 'no colour library is fabricated');
  assert.ok(!source.includes('aci-palette'), 'no palette import is added');
  assert.ok(!source.includes('concept.tags.folder'));
  assert.ok(!source.includes('window.confirm'));

  // Cancel and Escape close without reaching the write path.
  const close = source.slice(
    source.indexOf('const closeColorEditor'),
    source.indexOf('const colorFieldKeyDown'),
  );
  assert.ok(close.length > 0);
  assert.ok(close.includes('setColorDraft(null)'));
  assert.ok(!close.includes('store.setProperty'));

  // The existing tag actions stay wired next to the new editor.
  for (const needle of [
    'store.createLayer(name)',
    'store.renameLayer(rename.layer, name)',
    'store.deleteLayer(name)',
    'store.setActive(layer.name)',
    'store.setVisible(layer.name, toggledVisibility(layer))',
    'conceptTagsBeginRename',
    'conceptTagsRequestRemove(previous, layer.name)',
    'conceptTagsCancelRemove',
  ]) assert.ok(source.includes(needle), needle);
  assert.ok(list.includes('role="table"'));
  for (const needle of [
    'aria-pressed={layer.visible}',
    'onDoubleClick={onNameDoubleClick}',
    "aria-current={layer.name === current ? 'true' : undefined}",
  ]) assert.ok(row.includes(needle), needle);
  assert.equal(source.split('store.deleteLayer').length - 1, 1);
});

test('the colour editor styles stay scoped to the Tags panel and expose focus states', async () => {
  const css = await readModule('domains/concept/concept-tags.css');
  for (const selector of [
    '.concept-tags__swatch {',
    '.concept-tags__swatch:focus-visible',
    ".concept-tags__swatch[aria-expanded='true']",
    '.concept-tags__color {',
    '.concept-tags__color-native',
    '.concept-tags__color-hex,',
    '.concept-tags__color-aci {',
    '.concept-tags__color-hint',
    '.concept-tags__color-error',
    '.concept-tags__color-buttons',
  ]) assert.ok(css.includes(selector), selector);
  assert.match(css, /\.concept-tags__swatch \{[^}]*cursor: pointer/);
  assert.match(css, /\.concept-tags__color-hex:focus-visible,\s*\.concept-tags__color-aci:focus-visible/);
  assert.ok(!/^\s*\.concept-(?!tags|tray)/m.test(css), 'no bare concept selectors outside the panel');
  assert.ok(!/^\s*input\[[^\]]*\]\s*\{/m.test(css), 'input rules stay scoped under the panel');
});

test('the colour editor copy is bilingual, complete and names no product or dev term', () => {
  const keys = [
    'concept.tags.color',
    'concept.tags.color_edit',
    'concept.tags.color_title',
    'concept.tags.color_hex',
    'concept.tags.color_hex_placeholder',
    'concept.tags.color_pick',
    'concept.tags.color_aci',
    'concept.tags.color_aci_placeholder',
    'concept.tags.color_hint',
    'concept.tags.color_no_change',
    'concept.tags.color_apply',
    'concept.tags.color_cancel',
    'concept.tags.color_invalid_hex',
    'concept.tags.color_invalid_aci',
    'concept.tags.color_apply_failed',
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
  assert.match(zh['concept.tags.color_edit'], /标记/);
  assert.ok(!zh['concept.tags.color_edit'].includes('标签'));
  assert.match(en['concept.tags.color_hint'], /#RRGGBB/);
  assert.match(zh['concept.tags.color_hint'], /aci:N/);
  assert.match(zh['concept.tags.color_invalid_aci'], /1–255/);
  const zhColorKeys = Object.keys(zh).filter(key => key.startsWith('concept.tags.color')).sort();
  const enColorKeys = Object.keys(en).filter(key => key.startsWith('concept.tags.color')).sort();
  assert.deepEqual(zhColorKeys, enColorKeys, 'both catalogs carry the same colour keys');
});
