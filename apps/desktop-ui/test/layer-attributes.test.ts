// Layer attributes in the palette, UI half.
//
// `layers.test.ts` owns the palette's model (selector, projections, identity dot,
// the structural table writes and the frozen `layers.*` key list);
// `layers-wire.test.ts` owns the attribute *wire* (normalisation of the new row
// fields, the sender, the store action). This file owns what the palette **does**
// with those fields: which color the row's dot paints, which state chips a row
// marks, what a press on one writes, and which strings the read-only secondaries
// show.
//
// The behaviour lives in `layer-attributes.ts` (pure data + predicates), so the
// interesting contracts are exercised directly instead of through a rendered
// tree; the markup contracts are read as source, the same way the other palette
// suites do it. No jsdom, no window.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  colorPayload,
  EMPTY_MARK_SUMMARY,
  flagPayload,
  layerAttributes,
  layerFlags,
  layerMarks,
  layerMarkSummary,
  layerSwatch,
  RESTING_MARK_LIMIT,
} from '../src/layers/layer-attributes.ts';
import {
  createLayersStore,
  LAYERS_COMMAND,
  layerTone,
  parseLayersAnswer,
  SET_LAYER_PROPERTY_COMMAND,
} from '../src/layers/layers.ts';
import { readCatalog, readCss, readModule } from './helpers.ts';

/** One layer row exactly as the Rust `CadLayer` serializes it. */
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

function answer(layers, extra = {}) {
  return { layers, active: null, overridden: 0, ...extra };
}

/** A promise plus its settle handle, for the in-flight test. */
function deferred() {
  let resolve;
  const promise = new Promise(res => { resolve = res; });
  return { promise, resolve };
}

/**
 * The catalog keys this lane adds. Every one of them is a sentence (or a mark)
 * the palette shows, so each must exist in both catalogs and be referenced
 * literally somewhere in the two modules that render the attribute surface.
 */
const ATTRIBUTE_KEYS = [
  // The four flags, their marks and the honest behavior behind each one.
  'layers.off',
  'layers.frozen',
  'layers.locked',
  'layers.plottable',
  'layers.no_plot',
  'layers.off.hint',
  'layers.frozen.hint',
  'layers.locked.hint',
  'layers.plottable.hint',
  'layers.no_plot.hint',
  // The details line itself.
  'layers.attributes',
  'layers.attributes.close',
  'layers.attributes.hint',
  // The color control and the two things the dot may say about itself.
  'layers.color',
  'layers.color.aci',
  'layers.color.hint',
  'layers.color.marker',
  'layers.color.reported',
  // The three read-only secondaries.
  'layers.linetype',
  'layers.lineweight',
  'layers.transparency',
];

// --- the swatch ---------------------------------------------------------



// --- the read-only secondaries ------------------------------------------

test('the secondary attributes are the wire strings, verbatim and in order', () => {
  const [walls] = parseLayersAnswer(answer([
    row('WALLS', { linetype: 'DASHED', lineweight: '35', transparency: '40' }),
  ])).layers;
  const attributes = layerAttributes(walls);
  assert.deepEqual(attributes.map(attribute => attribute.key), ['linetype', 'lineweight', 'transparency']);
  assert.deepEqual(attributes.map(attribute => attribute.labelKey), [
    'layers.linetype', 'layers.lineweight', 'layers.transparency',
  ]);
  // No conversion, no re-scaling, no unit appended: `35` stays 1/100 mm as the
  // host stores it, `40` stays percent transparent.
  assert.deepEqual(attributes.map(attribute => attribute.value), ['DASHED', '35', '40']);

  // The host's non-numeric lineweights pass through as their own words.
  assert.deepEqual(
    layerAttributes({ name: 'X', lineweight: 'Default' }).map(attribute => attribute.value),
    ['', 'Default', ''],
  );
  // A row that reported nothing shows nothing — it is never padded with a guess.
  assert.deepEqual(layerAttributes(undefined).map(attribute => attribute.value), ['', '', '']);
});

// --- the catalog --------------------------------------------------------

test('every attribute key exists in both catalogs and is rendered, never invented', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  // The row (swatch, marks, details trigger) moved to `LayerRowItem.tsx`, the
  // header tools and the error line to their own components; the palette family
  // is all four modules.
  const palette = [
    await readModule('components/LayersPalette.tsx'),
    await readModule('components/LayerRowItem.tsx'),
    await readModule('components/LayersPaletteTools.tsx'),
    await readModule('components/LayersPaletteStatus.tsx'),
  ].join('\n');
  const attributes = await readModule('layers/layer-attributes.ts');
  const details = await readModule('components/LayerDetails.tsx');
  const renders = (key: string) =>
    palette.includes(`'${key}'`) || attributes.includes(`'${key}'`) || details.includes(`'${key}'`);
  for (const key of ATTRIBUTE_KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.notEqual(zh[key].trim(), '', `zh-CN ${key} is not blank`);
    assert.notEqual(en[key].trim(), '', `en ${key} is not blank`);
    // The two languages must say the same thing structurally: the same
    // placeholders, or one language would print a raw `{color}`.
    const placeholders = source => [...String(source).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
      .map(match => match[1]).sort();
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
    // The mark names come from `layer-attributes.ts` (pure data), the details line
    // from its own component and the rest from the palette, so the key has to be
    // literal in one of the three.
    assert.ok(renders(key), `${key} is referenced literally`);
  }
  // Nothing else may reach the catalogs under these two namespaces without copy:
  // the palette's attribute surface has no inline sentences.
  for (const key of ATTRIBUTE_KEYS) {
    assert.match(
      key,
      /^layers\.(off|frozen|locked|plottable|no_plot|attributes|color|linetype|lineweight|transparency)(\.|$)/,
      key,
    );
  }
  // The "+N more states" chip is gone because the table shows every state in
  // its own column; the pure summary model still names those keys.
  for (const key of ['layers.marks_more', 'layers.marks_more.hint']) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
});

test('the copy states what off, frozen, locked and plottable actually do', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  // `off` and `frozen` both hide through the same visibility path today: both
  // hints say so, and neither claims an independent freeze rule.
  for (const key of ['layers.off.hint', 'layers.frozen.hint']) {
    assert.match(en[key], /same visibility path/i, `en ${key}`);
  }
  assert.match(en['layers.frozen.hint'], /other freeze rules are not supported/i, 'freezing rules are not claimed');
  // `locked` now refuses entity writes (one database choke point), while
  // `plottable` is still stored only. Each hint must state its own truth.
  assert.match(en['layers.locked.hint'], /cannot be created, changed or deleted/i);
  assert.match(en['layers.locked.hint'], /making a locked layer current is not refused yet/i);
  assert.match(en['layers.plottable.hint'], /nothing else changes yet/i);
  assert.match(en['layers.plottable.hint'], /does not read it yet/i);
  // The summary line repeats the same facts, so a reader who never opens a
  // tooltip still sees them.
  assert.match(en['layers.attributes.hint'], /off and frozen both hide/i);
  assert.match(en['layers.attributes.hint'], /locked refuses creating, changing or deleting/i);
  assert.match(en['layers.attributes.hint'], /plotting does not read it yet/i);
  // The colour cell says which identity it writes, and which ones a layer cannot
  // take: an index color from the palette, a true color from the value field, and
  // no by-layer/by-block because there is no layer above a layer.
  assert.match(en['layers.color.hint'], /#RRGGBB/);
  assert.match(en['layers.color.hint'], /index color/i);
  assert.match(en['layers.color.hint'], /aci:N/);
  assert.match(en['layers.color.hint'], /cannot be by-layer/i);
  // The copy does not claim the drawing is left alone: a ByLayer object does take
  // the layer's new colour on the next expansion (cad-db resolves it), so the hint
  // names exactly which objects follow and which keep their own colour.
  assert.match(en['layers.color.hint'], /drawn by layer show the new color/i);
  assert.match(en['layers.color.hint'], /explicit color keep it/i);
  assert.match(en['layers.color.marker'], /not reported/i);
  // And both languages carry the same facts (no bare "已冻结" that explains
  // nothing): each Chinese hint is at least as long as its English sibling's
  // information — a short check that neither was left as a bare label.
  for (const key of ATTRIBUTE_KEYS.filter(entry => entry.endsWith('.hint'))) {
    assert.ok(zh[key].length >= 12, `zh-CN ${key} explains itself`);
    assert.ok(en[key].length >= 24, `en ${key} explains itself`);
  }
});

// --- the markup ---------------------------------------------------------

test('the swatch, the marks and the details line are the palette\'s own rows', async () => {
  // The row (swatch, marks, details trigger) moved to `LayerRowItem.tsx`, the
  // header tools and the error line to their own components; the palette family
  // is all four modules.
  const palette = [
    await readModule('components/LayersPalette.tsx'),
    await readModule('components/LayerRowItem.tsx'),
    await readModule('components/LayersPaletteTools.tsx'),
    await readModule('components/LayersPaletteStatus.tsx'),
  ].join('\n');
  const details = await readModule('components/LayerDetails.tsx');
  const occurrences = needle => palette.split(needle).length - 1;

  // The color cell: the shared `ColorField` in the Color column, painted from
  // `layerSwatch`, and its wrapper carries the honest color state (reported
  // hex, or "not reported, name marker"). No native colour input exists.
  assert.ok(palette.includes('const swatch = layerSwatch(layer);'));
  assert.ok(palette.includes("swatch.fromColor ? '' : 'is-tone'"), 'the fallback is visually distinguishable');
  assert.ok(palette.includes("t('layers.color.reported', { color: swatch.color })"));
  assert.ok(palette.includes("t('layers.color.marker')"));
  assert.equal(palette.includes('aria-hidden="true" />'), false, 'the color cell is no longer decorative');
  assert.ok(palette.includes("title={t('layers.color')}"));
  assert.equal(palette.includes('layerTone'), false, 'the dot\'s color is decided in one place');
  const rowSource = await readModule('components/LayerRowItem.tsx');
  assert.ok(rowSource.includes('<ColorField'), 'the row color cell is the shared chooser');
  assert.ok(rowSource.includes('value={colorValue}'), 'the chooser keeps the host\'s wire spelling');
  assert.ok(rowSource.includes('symbols={LAYER_COLOR_SYMBOLS}'), 'only entries the layer grammar takes');
  assert.ok(rowSource.includes('custom={colorPayload}'), 'the free-form entry is the layer grammar');
  assert.ok(rowSource.includes('paint={swatch.color}'), 'the swatch paints what `layerSwatch` decided');
  assert.ok(rowSource.includes('onPick={value => onPickColor(layer, value)}'), 'one pick is one write');
  assert.ok(rowSource.includes('className="layers__color-text"'), 'the host spelling sits beside the swatch');

  // The AutoCAD-style table cells are real rows/columns, not decorative chips:
  // status check, On (lightbulb), Freeze, Lock, Color, the three attribute
  // editors (Linetype/Lineweight/Transparency, each a button opening its dialog)
  // and Plot. Each flag toggle sends the flipped boolean through `flagPayload`.
  assert.ok(palette.includes('className="layers__cell layers__cell--status"'));
  assert.ok(palette.includes("t('layers.current')"), 'the current layer check is named');
  assert.ok(palette.includes("t('layers.set_current')"), 'a non-current status button sets current');
  assert.ok(palette.includes("name={layer.visible ? 'lightbulb' : 'lightbulbOff'}"));
  assert.ok(palette.includes("onToggleFlag(layer, 'frozen', flagPayload(!layer.frozen))"));
  assert.ok(palette.includes("onToggleFlag(layer, 'locked', flagPayload(!layer.locked))"));
  assert.ok(palette.includes("onToggleFlag(layer, 'plottable', flagPayload(!layer.plottable))"));
  assert.ok(palette.includes("layer.plottable ? t('layers.plottable.hint') : t('layers.no_plot.hint')"));
  assert.ok(palette.includes('aria-pressed={layer.plottable}'));
  assert.ok(palette.includes('layers__attr-cell layers__attr-cell--linetype layers__attr-button'));
  assert.ok(palette.includes('layers__attr-cell layers__attr-cell--lineweight layers__attr-button'));
  assert.ok(palette.includes('layers__attr-cell layers__attr-cell--transparency layers__attr-button'));
  assert.ok(palette.includes('<SelectLinetypeDialog'));
  assert.ok(palette.includes('<LineweightDialog'));
  assert.ok(palette.includes('<LayerTransparencyDialog'));
  assert.ok(palette.includes('className="layers__chip is-temp"'), 'the override mark stays on the row');
  assert.ok(palette.includes("t('layers.overridden_marker')"));

  // The details line: one per row, on demand, in the row's existing second-line
  // slot — the resting row therefore keeps its height. The panel itself is
  // `LayerDetails`, so this file keeps a single row of markup.
  assert.ok(palette.includes('{detailsOpen ? ('));
  assert.ok(palette.includes('<LayerDetails'), 'the open line is the one component');
  const head = palette.slice(palette.indexOf('<LayerDetails'), palette.indexOf('/>', palette.indexOf('<LayerDetails')));
  // The row now receives its `busy` flag and its write callbacks from the
  // palette, and forwards each one to the details line.
  for (const prop of ['layer={layer}', 'color={swatch.color}', 'fromColor={swatch.fromColor}',
    'hintId={colorHintId}', 'busy={busy}', 'onPickColor={value => onPickColor(layer, value)}',
    'onToggleFlag={(key, value) => onToggleFlag(layer, key, value)}', 'onClose={onCloseDetails}']) {
    assert.ok(head.includes(prop), `the details line is handed ${prop}`);
  }
  // The panel renders what the row says and sends one write per press. The colour
  // cell is the shared in-DOM chooser: no webview colour dialog, no symbolic entry
  // the layer grammar would refuse, and the free-form entry routed by the layer
  // grammar's own `colorPayload`.
  const code = details.slice(details.indexOf('export function'));
  assert.ok(code.includes('className="layers__details"'));
  assert.ok(code.includes('role="group"'));
  assert.ok(details.includes("aria-label={t('layers.attributes')}"), 'the panel is named in catalog copy');
  assert.equal(code.split('type="color"').length - 1, 0, 'no webview colour dialog');
  assert.ok(details.includes('<ColorField'), 'one shared colour cell');
  assert.ok(details.includes('symbols={LAYER_COLOR_SYMBOLS}'), 'only entries the layer grammar takes');
  assert.ok(details.includes('custom={colorPayload}'), 'the free-form entry is the layer grammar');
  assert.ok(details.includes('onPick={onPickColor}'), 'one committed press is one write');
  assert.ok(details.includes("t('layers.color.aci', { index: layer.color.aci })"));
  assert.ok(details.includes('{layerFlags(layer).map(flag => ('));
  assert.ok(details.includes('aria-pressed={flag.value}'));
  assert.ok(details.includes('onClick={() => onToggleFlag(flag.key, flag.next)}'));
  assert.ok(details.includes('{layerAttributes(layer).map(attribute => ('));
  assert.ok(details.includes('{attribute.value}'), 'the wire string is rendered as it arrived');
  assert.ok(details.includes("t('layers.attributes.hint')"), 'the honest summary is on screen, not in a comment');
  assert.ok(details.includes("t('layers.attributes.close')"), 'the line closes with a named button');
  assert.ok(details.includes("if (event.key !== 'Escape' || event.defaultPrevented) return;"),
    'the panel catches its own Escape');
  assert.ok(details.includes('event.stopPropagation();'), 'so the row form never sees a second cancel');

  // The trailing details chevron is the one trigger that discloses the panel;
  // the color cell is the chooser's own trigger (`ColorField`).
  assert.equal(occurrences('aria-expanded={detailsOpen}'), 1, 'the details chevron discloses the line');
  assert.ok(palette.includes("icon={detailsOpen ? 'chevronUp' : 'chevronDown'}"));

  // A press writes the row's own key/value through one guarded path: busy drops
  // the press locally (the store would refuse it too), and a colour the grammar
  // cannot take is never sent.
  assert.ok(palette.includes([
    'const writeProperty = (layer: LayerRow, key: string, value: string) => {',
    '    if (controlsBusy) return;',
    '    void store.setProperty(layer.name, key, value);',
    '  };',
  ].join('\n')), 'one guarded write path for every attribute');
  assert.ok(palette.includes("onToggleFlag(layer, 'frozen', flagPayload(!layer.frozen))"));
  assert.ok(palette.includes('onToggleFlag={(key, value) => onToggleFlag(layer, key, value)}'));
  assert.ok(palette.includes('const color = colorPayload(value);'));
  assert.ok(palette.indexOf('if (!color) return;') < palette.indexOf("writeProperty(layer, 'color', color);"),
    'an unparsable colour never reaches the wire');

  // Refusals use the palette's existing error line — no dialog, ever.
  assert.ok(palette.includes('className="layers__error" role="alert"'));
  for (const [name, source] of [['palette', palette], ['details', details]]) {
    assert.equal(/\b(?:window\.)?(?:alert|confirm|prompt)\s*\(/.test(source), false, `${name}: no browser dialog`);
    // And the attribute surface adds no second copy: every sentence is a catalog key.
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${name}: no hardcoded CJK`);
  }
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(await readModule('layers/layer-attributes.ts')), false,
    'no hardcoded CJK in the attribute model');
});

test('the attribute styles reuse the chrome tokens and keep the resting row 24px', async () => {
  const css = await readCss();
  const start = css.indexOf('/* Layers palette');
  const end = css.indexOf('/* Navigation dock');
  assert.ok(start > 0 && end > start, 'the layers block exists between the palette blocks');
  const block = css.slice(start, end);

  // The resting row height is untouched; the details line is the only thing that
  // makes a row taller, and it only exists while it is open.
  assert.ok(block.includes('min-height: 24px'), 'the row keeps its resting height');
  assert.ok(block.includes('.layers__details {'));
  assert.ok(block.includes('grid-column: 1 / -1'), 'the details line spans the row grid');
  assert.ok(block.includes('.layers__chip--action'));
  assert.ok(block.includes('.layers__chip--action[aria-pressed=\'true\']'), 'pressed is a real state');
  // The color swatch is the shared colour cell, compacted inside the color
  // column, and the name-derived marker stays visually distinguishable.
  assert.ok(block.includes('.layers__color .color-field__trigger::after'));
  assert.ok(block.includes('.layers__color.is-tone'));
  // The details line has no colour control of its own: it renders the shared
  // colour cell, styled once in that component's own block (see below).
  assert.equal(block.includes('.layers__color-input'), false, 'no native colour dialog is left');
  assert.ok(css.includes('.color-field__trigger'), 'the shared colour cell is the one control');
  // Same tokens as the rest of the chrome; the shared window owns the float and
  // no control goes pointer-transparent inside it.
  for (const token of ['var(--field)', 'var(--line-soft)', 'var(--focus)', 'var(--pressed)', 'var(--text-muted)']) {
    assert.ok(block.includes(token), `the layers block uses ${token}`);
  }
  assert.equal(block.includes('pointer-events'), false, 'no control is made pointer-transparent');
  assert.equal(block.includes('position: fixed'), false, 'placement belongs to PaletteWindow, never to the layers body');
});
