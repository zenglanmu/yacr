// Layer attribute editors: the Linetype / Lineweight / Transparency cells open
// AutoCAD 2024-style modal dialogs and write the layer table through the
// existing single-flight property path.
//
// Pure conversion/filter/validation lives in `layers/layer-attributes.ts` and is
// exercised directly; the three dialog components and `LayerRowItem.tsx` are
// read as source, the same way the other palette suites assert markup contracts
// (no jsdom, no window). The bilingual catalogs are checked for the official
// labels and matching placeholders.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  LAYER_LINEWEIGHT_MAX_HUNDREDTHS,
  TRANSPARENCY_DIALOG_MAX,
  TRANSPARENCY_DIALOG_MIN,
  layerLinetypeOptions,
  layerLineweightOptions,
  lineweightDisplayLabel,
  lineweightHundredthsFromMm,
  lineweightMmFromHundredths,
  transparencyErrorKey,
  transparencyPayload,
} from '../src/layers/layer-attributes.ts';
import { createLayersStore, LAYERS_COMMAND, SET_LAYER_PROPERTY_COMMAND } from '../src/layers/layers.ts';
import { readCatalog, readModule } from './helpers.ts';

/** The host's canonical session lineweight options (`lineweight_options()` in Rust). */
const HOST_LINEWEIGHT_OPTIONS = [
  'ByLayer', 'ByBlock', 'Default',
  '0.00', '0.05', '0.09', '0.13', '0.15', '0.18', '0.20', '0.25', '0.30', '0.35', '0.40',
  '0.50', '0.53', '0.60', '0.70', '0.80', '0.90', '1.00', '1.06', '1.20', '1.40', '1.58',
  '2.00', '2.11',
];

const HOST_LINETYPE_OPTIONS = ['ByLayer', 'ByBlock', 'Continuous', 'CENTER2', 'HIDDEN', 'HIDDEN2'];

const CATALOG_KEYS = [
  'layers.attribute_dialog.edit_linetype',
  'layers.attribute_dialog.edit_lineweight',
  'layers.attribute_dialog.edit_transparency',
  'layers.attribute_dialog.help',
  'layers.attribute_dialog.help_pending',
  'layers.linetype_dialog.title',
  'layers.linetype_dialog.loaded',
  'layers.linetype_dialog.column.linetype',
  'layers.linetype_dialog.column.appearance',
  'layers.linetype_dialog.column.description',
  'layers.linetype_dialog.columns_hint',
  'layers.linetype_dialog.empty',
  'layers.linetype_dialog.current_missing',
  'layers.linetype_dialog.load',
  'layers.linetype_dialog.load_pending',
  'layers.linetype_dialog.pending_note',
  'layers.lineweight_dialog.title',
  'layers.lineweight_dialog.lineweights',
  'layers.lineweight_dialog.original',
  'layers.lineweight_dialog.new',
  'layers.lineweight_dialog.empty',
  'layers.lineweight_dialog.current_missing',
  'layers.transparency_dialog.title',
  'layers.transparency_dialog.value_label',
  'layers.transparency_dialog.hint',
  'layers.transparency_dialog.bounds_note',
  'layers.transparency_dialog.error_empty',
  'layers.transparency_dialog.error_integer',
  'layers.transparency_dialog.error_range',
];

// --- linetype options ----------------------------------------------------

test('linetype options drop the layer-refused symbols and keep table names verbatim', () => {
  assert.deepEqual(layerLinetypeOptions(HOST_LINETYPE_OPTIONS), [
    'Continuous', 'CENTER2', 'HIDDEN', 'HIDDEN2',
  ]);
  // Symbols are refused case-insensitively; blanks and duplicates disappear.
  assert.deepEqual(
    layerLinetypeOptions(['bylayer', 'ByBlock', 'BYBLOCK', '', '   ', 'DASHED', 'DASHED', 'DashDot']),
    ['DASHED', 'DashDot'],
  );
  // Absent/older host answers invent nothing.
  assert.deepEqual(layerLinetypeOptions(undefined), []);
  assert.deepEqual(layerLinetypeOptions(null), []);
  assert.deepEqual(layerLinetypeOptions([]), []);
});

// --- lineweight mm <-> 1/100 mm -----------------------------------------

test('lineweight mm strings convert to the layer grammar 1/100 mm integer', () => {
  assert.equal(lineweightHundredthsFromMm('0.00'), 0);
  assert.equal(lineweightHundredthsFromMm('0.05'), 5);
  assert.equal(lineweightHundredthsFromMm('0.35'), 35);
  assert.equal(lineweightHundredthsFromMm('1.06'), 106);
  assert.equal(lineweightHundredthsFromMm('2.11'), LAYER_LINEWEIGHT_MAX_HUNDREDTHS);
  assert.equal(lineweightHundredthsFromMm('0.5'), 50);
  // The layer grammar is 0..=211 1/100 mm: symbols, signs, decimals that do not
  // land on a whole hundredth and out-of-range weights never convert.
  for (const bad of ['ByLayer', 'Default', 'ByBlock', '-0.05', '+0.05', '2.12', '3.00', '0.055', '1e-2', '', 'NaN']) {
    assert.equal(lineweightHundredthsFromMm(bad), null, bad);
  }
  assert.equal(lineweightMmFromHundredths(0), '0.00 mm');
  assert.equal(lineweightMmFromHundredths(35), '0.35 mm');
  assert.equal(lineweightMmFromHundredths(211), '2.11 mm');
  for (const bad of [-1, 212, 1.5, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.equal(lineweightMmFromHundredths(bad), null, String(bad));
  }
});

test('layer lineweight options keep ByLayer/Default, convert mm rows and drop ByBlock', () => {
  const options = layerLineweightOptions(HOST_LINEWEIGHT_OPTIONS);
  assert.deepEqual(options.map(entry => entry.value).slice(0, 4), ['ByLayer', 'Default', '0', '5']);
  assert.equal(options.some(entry => entry.value === 'ByBlock' || entry.label === 'ByBlock'), false);
  assert.equal(options.length, 26, 'ByLayer + Default + 24 canonical weights');
  assert.deepEqual(options[0], { value: 'ByLayer', label: 'ByLayer', hundredths: null });
  assert.deepEqual(options[1], { value: 'Default', label: 'Default', hundredths: null });
  assert.deepEqual(options[2], { value: '0', label: '0.00 mm', hundredths: 0 });
  assert.deepEqual(options[options.length - 1], { value: '211', label: '2.11 mm', hundredths: 211 });
  // The layer grammar values are pure 1/100 mm integers, never mm decimals.
  for (const entry of options.filter(item => item.hundredths !== null)) {
    assert.match(entry.value, /^\d+$/);
    assert.match(entry.label, /^\d+\.\d{2} mm$/);
  }

  // Malformed/duplicate entries are filtered and deduplicated in host order.
  assert.deepEqual(
    layerLineweightOptions(['ByLayer', 'ByBlock', 'Default', 'bogus', '0.35', '0.35', '2.12', '-0.1', '0.40'])
      .map(entry => entry.value),
    ['ByLayer', 'Default', '35', '40'],
  );
  assert.deepEqual(layerLineweightOptions(undefined), []);
  assert.deepEqual(layerLineweightOptions(null), []);
});

test('the stored lineweight display label converts numeric hundredths and never clamps', () => {
  assert.equal(lineweightDisplayLabel('35'), '0.35 mm');
  assert.equal(lineweightDisplayLabel('0'), '0.00 mm');
  assert.equal(lineweightDisplayLabel('211'), '2.11 mm');
  assert.equal(lineweightDisplayLabel('ByLayer'), 'ByLayer');
  assert.equal(lineweightDisplayLabel('Default'), 'Default');
  assert.equal(lineweightDisplayLabel(''), '');
  // A corrupt stored value stays visible instead of becoming a rounded guess.
  assert.equal(lineweightDisplayLabel('999'), '999');
  assert.equal(lineweightDisplayLabel('ByBlock'), 'ByBlock');
  assert.equal(lineweightDisplayLabel(undefined), '');
});

// --- transparency --------------------------------------------------------

test('transparency validation accepts whole 0..=90 percents and refuses everything else', () => {
  assert.equal(TRANSPARENCY_DIALOG_MIN, 0);
  assert.equal(TRANSPARENCY_DIALOG_MAX, 90);
  assert.equal(transparencyErrorKey('0'), null);
  assert.equal(transparencyErrorKey('45'), null);
  assert.equal(transparencyErrorKey(' 40 '), null);
  assert.equal(transparencyErrorKey('90'), null);
  assert.equal(transparencyPayload('0'), '0');
  assert.equal(transparencyPayload('05'), '5');
  assert.equal(transparencyPayload('40'), '40');
  assert.equal(transparencyPayload(' 90 '), '90');

  assert.equal(transparencyErrorKey(''), 'layers.transparency_dialog.error_empty');
  assert.equal(transparencyErrorKey('   '), 'layers.transparency_dialog.error_empty');
  assert.equal(transparencyErrorKey(undefined), 'layers.transparency_dialog.error_empty');
  for (const bad of ['5.0', '4,0', '-1', '+5', 'abc', '1 0', '0x10']) {
    assert.equal(transparencyErrorKey(bad), 'layers.transparency_dialog.error_integer', bad);
    assert.equal(transparencyPayload(bad), null, bad);
  }
  for (const outOfRange of ['91', '100', '999999999999999999999']) {
    assert.equal(transparencyErrorKey(outOfRange), 'layers.transparency_dialog.error_range', outOfRange);
    assert.equal(transparencyPayload(outOfRange), null, outOfRange);
  }
});

test('the converted values are the keys the existing layer property write carries', async () => {
  const calls = [];
  const row = {
    name: 'WALLS', visible: true, databaseVisible: true, overridden: false, current: true,
    color: { aci: 7, rgb: '#ffffff' }, linetype: 'Continuous', lineweight: 'ByLayer',
    transparency: '0', locked: false, frozen: false, off: false, plottable: true,
  };
  const store = createLayersStore(async (command, args) => {
    calls.push({ command, args });
    if (command === SET_LAYER_PROPERTY_COMMAND) return { accepted: true };
    if (command === LAYERS_COMMAND) {
      return { layers: [{ ...row, linetype: 'HIDDEN', lineweight: '35', transparency: '40' }], active: null, overridden: 0 };
    }
    throw new Error(`unexpected ${command}`);
  }, { wait: async () => {} });
  assert.deepEqual(await store.setProperty('WALLS', 'linetype', layerLinetypeOptions(HOST_LINETYPE_OPTIONS)[2]), { kind: 'ok' });
  assert.deepEqual(await store.setProperty('WALLS', 'lineweight', layerLineweightOptions(HOST_LINEWEIGHT_OPTIONS).find(entry => entry.label === '0.35 mm').value), { kind: 'ok' });
  assert.deepEqual(await store.setProperty('WALLS', 'transparency', transparencyPayload('40')), { kind: 'ok' });
  assert.deepEqual(
    calls.filter(call => call.command === SET_LAYER_PROPERTY_COMMAND).map(call => call.args),
    [
      { layer: 'WALLS', key: 'linetype', value: 'HIDDEN' },
      { layer: 'WALLS', key: 'lineweight', value: '35' },
      { layer: 'WALLS', key: 'transparency', value: '40' },
    ],
  );
});

// --- catalogs ------------------------------------------------------------

test('both catalogs carry the official dialog labels and matching placeholders', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const key of CATALOG_KEYS) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.notEqual(en[key].trim(), '', `en ${key}`);
    assert.notEqual(zh[key].trim(), '', `zh ${key}`);
    const placeholders = source => [...String(source).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
      .map(match => match[1]).sort();
    assert.deepEqual(placeholders(en[key]), placeholders(zh[key]), `${key} placeholders`);
  }
  // The official AutoCAD 2024 labels, verbatim in English.
  assert.equal(en['layers.linetype_dialog.title'], 'Select Linetype');
  assert.equal(en['layers.linetype_dialog.loaded'], 'Loaded linetypes');
  assert.equal(en['layers.linetype_dialog.column.linetype'], 'Linetype');
  assert.equal(en['layers.linetype_dialog.column.appearance'], 'Appearance');
  assert.equal(en['layers.linetype_dialog.column.description'], 'Description');
  assert.equal(en['layers.linetype_dialog.load'], 'Load...');
  assert.equal(en['layers.lineweight_dialog.title'], 'Lineweight');
  assert.equal(en['layers.lineweight_dialog.lineweights'], 'Lineweights:');
  assert.equal(en['layers.lineweight_dialog.original'], 'Original:');
  assert.equal(en['layers.lineweight_dialog.new'], 'New:');
  assert.equal(en['layers.transparency_dialog.title'], 'Layer Transparency');
  assert.equal(en['layers.transparency_dialog.value_label'], 'Transparency Value');
  assert.equal(en['layers.attribute_dialog.help'], 'Help');
  assert.equal(en['dialog.options.ok'], 'OK');
  assert.equal(en['dialog.options.cancel'], 'Cancel');
  // The 0–90 official range and the honest pending wording are in the copy.
  assert.match(en['layers.transparency_dialog.hint'], /0 and 90/);
  assert.match(en['layers.transparency_dialog.hint'], /percentage of transparency/i);
  assert.match(en['layers.linetype_dialog.load_pending'], /^Not available: .*\.lin.*cannot be parsed or loaded/);
  assert.match(en['layers.attribute_dialog.help_pending'], /^No help content is available for this dialog/);
  assert.match(en['layers.linetype_dialog.columns_hint'], /Appearance and Description/i);
  assert.match(en['layers.linetype_dialog.columns_hint'], /no pattern is drawn/i);
  assert.match(en['layers.transparency_dialog.bounds_note'], /0–100/);
  assert.match(en['layers.transparency_dialog.bounds_note'], /0 to 90/);
});

// --- dialog source contracts --------------------------------------------

test('the three dialogs are portalled modals, close on Escape/backdrop and never call invoke', async () => {
  const modules = {
    linetype: await readModule('components/SelectLinetypeDialog.tsx'),
    lineweight: await readModule('components/LineweightDialog.tsx'),
    transparency: await readModule('components/LayerTransparencyDialog.tsx'),
  };
  for (const [name, source] of Object.entries(modules)) {
    assert.ok(source.includes("import { createPortal } from 'react-dom'"), `${name}: portal import`);
    assert.ok(source.includes('document.body'), `${name}: portals to body`);
    assert.ok(source.includes('role="dialog"'), `${name}: dialog role`);
    assert.ok(source.includes('aria-modal="true"'), `${name}: aria-modal`);
    assert.ok(source.includes("event.key !== 'Escape'"), `${name}: Escape closes`);
    assert.ok(source.includes('event.target === event.currentTarget'), `${name}: backdrop press closes`);
    assert.ok(source.includes('focus?.({ preventScroll: true })'), `${name}: initial focus`);
    assert.ok(source.includes('disabled'), `${name}: has a disabled pending control`);
    assert.equal(source.includes('host/invoke'), false, `${name}: no direct invoke import`);
    assert.equal(/\binvoke\s*\(/.test(source), false, `${name}: no direct invoke call`);
    assert.equal(/\b(?:window\.)?(?:alert|confirm|prompt)\s*\(/.test(source), false, `${name}: no browser dialog`);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${name}: no hardcoded CJK`);
    assert.ok(source.includes('onCommit'), `${name}: writes through the row callback`);
    assert.ok(source.includes('onClose'), `${name}: cancel callback`);
  }

  const linetype = modules.linetype;
  assert.ok(linetype.includes('currentProperties'));
  assert.ok(linetype.includes('linetypeOptions'));
  assert.ok(linetype.includes('layerLinetypeOptions('));
  assert.ok(linetype.includes("t('layers.linetype_dialog.title')"));
  assert.ok(linetype.includes("t('layers.linetype_dialog.loaded')"));
  assert.ok(linetype.includes("t('layers.linetype_dialog.column.linetype')"));
  assert.ok(linetype.includes("t('layers.linetype_dialog.column.appearance')"));
  assert.ok(linetype.includes("t('layers.linetype_dialog.column.description')"));
  assert.ok(linetype.includes("t('layers.linetype_dialog.load')"));
  assert.ok(linetype.includes("t('layers.attribute_dialog.help')"));
  assert.ok(linetype.includes("t('layers.attribute_dialog.help_pending')"));
  assert.ok(linetype.includes("t('dialog.options.ok')"));
  assert.ok(linetype.includes("t('dialog.options.cancel')"));
  assert.ok(linetype.includes('aria-pressed={active}'));
  assert.ok(linetype.includes('disabled={busy}'));
  assert.ok(linetype.includes("import { LoadLinetypesDialog } from './LoadLinetypesDialog.tsx';"));
  assert.ok(linetype.includes('<LoadLinetypesDialog onClose={() => setLoadOpen(false)} />'),
    'Load... really opens the Load or Reload Linetypes dialog');
  assert.ok(linetype.includes('onClick={() => setLoadOpen(true)}'));
  assert.ok(linetype.includes('ref={loadRef}'));
  assert.ok(linetype.includes('aria-haspopup="dialog"'));
  assert.ok(linetype.includes('aria-expanded={loadOpen}'));
  assert.equal(linetype.includes("t('layers.linetype_dialog.load_pending')"), false,
    'Load... is wired, no longer a disabled pending sentence');
  assert.ok(linetype.includes('if (loadOpen) return;'),
    'Escape leaves the nested dialog to handle itself');
  assert.ok(linetype.includes('loadRef.current?.focus?.({ preventScroll: true })'),
    'closing the nested dialog returns focus to Load...');
  assert.ok(linetype.includes('disabled\n            title={t(\'layers.attribute_dialog.help_pending\')}'),
    'Help is disabled with its pending sentence');
  assert.ok(linetype.includes('onCommit(selected)') || linetype.includes('onCommit(name)'));
  // Appearance/Description have no host data: column headers stay, cells are a
  // dash, and the note explains why no appearance pattern is drawn.
  assert.ok(linetype.includes("const NONE = '\\u2014';"));
  assert.ok(linetype.includes("t('layers.linetype_dialog.columns_hint')"));
  assert.ok(linetype.includes('<span>{t(\'layers.linetype_dialog.column.appearance\')}</span>'));

  const lineweight = modules.lineweight;
  assert.ok(lineweight.includes('currentProperties'));
  assert.ok(lineweight.includes('lineweightOptions'));
  assert.ok(lineweight.includes('layerLineweightOptions('));
  assert.ok(lineweight.includes('lineweightDisplayLabel('));
  assert.ok(lineweight.includes("t('layers.lineweight_dialog.title')"));
  assert.ok(lineweight.includes("t('layers.lineweight_dialog.lineweights')"));
  assert.ok(lineweight.includes("t('layers.lineweight_dialog.original')"));
  assert.ok(lineweight.includes("t('layers.lineweight_dialog.new')"));
  assert.ok(lineweight.includes("t('dialog.options.ok')"));
  assert.ok(lineweight.includes("t('dialog.options.cancel')"));
  assert.ok(lineweight.includes("t('layers.attribute_dialog.help_pending')"));
  assert.ok(lineweight.includes('aria-pressed={active}'));
  assert.ok(lineweight.includes('disabled={busy}'));
  assert.ok(lineweight.includes('disabled={selected === null || busy}'));
  assert.ok(lineweight.includes('disabled\n            title={t(\'layers.attribute_dialog.help_pending\')}'));
  assert.ok(lineweight.includes('onCommit(selected)') || lineweight.includes('onCommit(entry.value)'));
  assert.ok(lineweight.includes("{t('layers.lineweight_dialog.original')}"));

  const transparency = modules.transparency;
  assert.ok(transparency.includes('transparencyErrorKey(draft)'));
  assert.ok(transparency.includes('transparencyPayload(draft)'));
  assert.ok(transparency.includes("t('layers.transparency_dialog.title')"));
  assert.ok(transparency.includes("t('layers.transparency_dialog.value_label')"));
  assert.ok(transparency.includes("t('layers.transparency_dialog.hint')"));
  assert.ok(transparency.includes("t('layers.transparency_dialog.bounds_note')"));
  assert.ok(transparency.includes("t('dialog.options.ok')"));
  assert.ok(transparency.includes("t('dialog.options.cancel')"));
  assert.ok(transparency.includes("t('layers.attribute_dialog.help_pending')"));
  assert.ok(transparency.includes('inputMode="numeric"'));
  assert.ok(transparency.includes('aria-invalid={error !== null || undefined}'));
  assert.ok(transparency.includes('role="alert"'));
  assert.ok(transparency.includes('onCommit(payload)'));
  assert.ok(transparency.includes('disabled\n              title={t(\'layers.attribute_dialog.help_pending\')}'));
  // Invalid input stays local: the only commit is after validation/payload.
  const submitBlock = transparency.slice(transparency.indexOf('const submit ='), transparency.indexOf('const error ='));
  assert.ok(submitBlock.indexOf('if (key !== null)') < submitBlock.indexOf('onCommit(payload)'));
  assert.ok(submitBlock.includes('setErrorKey(key)'));
});

// --- row wiring ----------------------------------------------------------

test('LayerRowItem turns the three cells into buttons and mounts the dialogs', async () => {
  const row = await readModule('components/LayerRowItem.tsx');
  const palette = await readModule('components/LayersPalette.tsx');
  for (const kind of ['linetype', 'lineweight', 'transparency']) {
    assert.ok(row.includes(`layers__attr-cell--${kind} layers__attr-button`), `${kind}: button class keeps the cell class`);
    assert.ok(row.includes(`data-column="${kind}"`), `${kind}: data-column stays`);
    assert.ok(row.includes(`data-frozen={frozenAttr('${kind}')}`), `${kind}: data-frozen stays`);
    assert.ok(row.includes(`data-frozen-edge={frozenEdgeAttr('${kind}')}`), `${kind}: data-frozen-edge stays`);
    assert.ok(row.includes(`ref={node => { attrTriggers.current.${kind} = node; }}`), `${kind}: trigger ref`);
    assert.ok(row.includes(`onClick={() => openAttributeDialog('${kind}')}`), `${kind}: opens its dialog`);
    assert.ok(row.includes(`aria-haspopup="dialog"`));
    assert.ok(row.includes(`aria-expanded={attributeDialog === '${kind}'}`), `${kind}: expanded state`);
    assert.ok(row.includes(`aria-label={t('layers.attribute_dialog.edit_${kind}')}`), `${kind}: named control`);
    assert.ok(row.includes(`aria-disabled={busy || undefined}`), `${kind}: busy state`);
  }
  // The cell keeps showing the host's verbatim string (or an em dash).
  assert.ok(row.includes("{layer.linetype || '\\u2014'}"));
  assert.ok(row.includes("{layer.lineweight || '\\u2014'}"));
  assert.ok(row.includes("{layer.transparency || '\\u2014'}"));
  // Each dialog is mounted only when its cell opened it.
  assert.ok(row.includes("attributeDialog === 'linetype' ? ("));
  assert.ok(row.includes("attributeDialog === 'lineweight' ? ("));
  assert.ok(row.includes("attributeDialog === 'transparency' ? ("));
  assert.ok(row.includes('<SelectLinetypeDialog'));
  assert.ok(row.includes('<LineweightDialog'));
  assert.ok(row.includes('<LayerTransparencyDialog'));
  assert.ok(row.includes("onCommit={value => commitAttribute('linetype', value)}"));
  assert.ok(row.includes("onCommit={value => commitAttribute('lineweight', value)}"));
  assert.ok(row.includes("onCommit={value => commitAttribute('transparency', value)}"));
  // The one write path is the palette's guarded property write (`onToggleFlag`
  // is the generic `(layer, key, value)` handler over `writeProperty` →
  // `store.setProperty`); no second IPC or optimistic local mirror is added.
  assert.ok(row.includes('onToggleFlag(layer, key, value)'));
  assert.ok(palette.includes('void store.setProperty(layer.name, key, value);'));
  assert.equal(row.includes('host/invoke'), false, 'no direct invoke import in the row');
  assert.equal(/\binvoke\s*\(/.test(row), false, 'no direct invoke call in the row');
  // Busy drops the press locally, and focus returns to the triggering cell.
  assert.ok(row.includes('if (busy) return;'));
  assert.ok(row.includes('attrTriggers.current[kind]?.focus?.();'));
  // Existing row behaviours stay: color cell, details line, rename/delete and
  // row selection/context-menu handlers are still present.
  assert.ok(row.includes("className=\"layers__color-text\""));
  assert.ok(row.includes('<LayerDetails'));
  assert.ok(row.includes('onDoubleClick={() => onOpenRename(layer)}'));
  assert.ok(row.includes('onOpenContextMenu(layer, event.clientX, event.clientY)'));
  assert.ok(row.includes('onSelect(layer, { toggle: event.ctrlKey || event.metaKey, range: event.shiftKey })'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(row), false, 'no hardcoded CJK in the row');
});

test('the dialogs are portalled out of the row and stop portal events from selecting it', async () => {
  for (const name of ['SelectLinetypeDialog.tsx', 'LineweightDialog.tsx', 'LayerTransparencyDialog.tsx']) {
    const source = await readModule(`components/${name}`);
    assert.ok(source.includes('onClick={event => event.stopPropagation()}'), `${name}: click stays in the dialog`);
    assert.ok(source.includes('onContextMenu={event => event.stopPropagation()}'), `${name}: context menu stays in the dialog`);
    assert.ok(source.includes('onKeyDown={event => event.stopPropagation()}'), `${name}: key events stay in the dialog`);
    assert.ok(source.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'),
      `${name}: backdrop press closes without selecting the row`);
  }
});

test('the new editor styles reuse chrome tokens and add no pointer-transparent controls', async () => {
  const css = await readModule('components/layer-attribute-dialogs.css');
  for (const selector of [
    '.layers__attr-button',
    '.layer-attr-dialog__backdrop',
    '.layer-attr-dialog__footer',
    '.layer-linetype-dialog__row',
    '.layer-linetype-dialog__row.is-selected',
    '.layer-lineweight-dialog__list',
    '.layer-lineweight-dialog__preview',
    '.layer-attr-dialog__error',
  ]) {
    assert.ok(css.includes(selector), selector);
  }
  for (const token of ['var(--field)', 'var(--line-soft)', 'var(--focus)', 'var(--accent-strong)', 'var(--text-muted)', 'var(--hover)']) {
    assert.ok(css.includes(token), token);
  }
  assert.equal(css.includes('pointer-events'), false, 'no pointer-transparent controls');
  // The dialog surface stays in the new file; the palette stylesheet is untouched.
  const paletteCss = await readModule('layers-palette.css');
  assert.equal(paletteCss.includes('.layer-attr-dialog'), false);
});
