// Layer row + details parts audit.
//
// `LayerRowItem.tsx` is the layer table line (status, name, On, Freeze, Lock,
// Plot, Color, Linetype, Lineweight, Transparency + the actions cell) and
// `LayerDetails.tsx` is the row's second line (color, the four flag toggles and
// the read-only attribute strings). This suite pins the split-out parts without
// a DOM: real row/column model behavior, the row/details markup contracts, the
// palette wiring these props come from, keyboard/IME/focus rules, touch target
// and narrow-table CSS, stable keys, catalog hygiene and the absence of extra
// I/O, status writes or new catalog keys. No jsdom, no window.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  colorPayload,
  flagPayload,
  layerAttributes,
  layerFlags,
  layerLineweightOptions,
  layerLinetypeOptions,
  layerSwatch,
  lineweightDisplayLabel,
} from '../src/layers/layer-attributes.ts';
import {
  DEFAULT_LAYER_COLUMN_ORDER,
  DEFAULT_LAYER_COLUMN_VISIBILITY,
  DEFAULT_LAYER_COLUMN_WIDTHS,
  LAYER_ACTIONS_WIDTH,
  LAYER_COLUMNS,
  LAYER_PENDING_COLUMNS,
  frozenLayerColumnKeys,
  isLayerColumnKey,
  layerGridTemplate,
} from '../src/layers/layer-columns.ts';
import { deletableLayer } from '../src/layers/layer-labels.ts';
import { rowClass } from '../src/layers/layer-palette.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const rowSource = await readModule('components/LayerRowItem.tsx');
const detailsSource = await readModule('components/LayerDetails.tsx');
const paletteSource = await readModule('components/LayersPalette.tsx');
const statusSource = await readModule('components/LayersPaletteStatus.tsx');
const css = await readModule('layers-palette.css');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:Revit|AutoCAD|YACR|SolidWorks|ArchiCAD)\b/i;
const FILE_IO = /\bfetch\s*\(|\bXMLHttpRequest\b|localStorage|sessionStorage|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const DIRECT_INVOKE = /\binvoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

/** One layer row exactly as the Rust `CadLayer` serializes it. */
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

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

/** Declarations of every rule whose selector list names `selector`. */
function declarations(source, selector) {
  const out = {};
  const code = stripComments(source);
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
function selectorsOf(source) {
  const code = stripComments(source);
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

test('rows and details exist only behind the real palette states and rows', async () => {
  // The palette gates the table/list on real host rows; no-document, waiting,
  // empty, no-match and error each have their own sentence in the status line.
  assert.ok(paletteSource.includes('{rows.length > 0 ? ('));
  assert.ok(paletteSource.includes("phase={state.phase}"));
  assert.ok(paletteSource.includes('rowCount={rows.length}'));
  assert.ok(paletteSource.includes('noDocument={documentLabel === null}'));
  for (const needle of [
    "phase === 'waiting'",
    "!noDocument && phase === 'empty'",
    "!noDocument && phase === 'ready' && rowCount === 0",
    'role="alert"',
  ]) assert.ok(statusSource.includes(needle), needle);
  assert.ok(paletteSource.indexOf('<LayerRowItem') > paletteSource.indexOf('{rows.length > 0 ? ('));

  // The details line has one owner by name, opens only while that name is
  // still listed and is unmounted with its row — never a second empty panel.
  assert.ok(paletteSource.includes('const [detailsFor, setDetailsFor] = useState<string | null>(null);'));
  assert.ok(paletteSource.includes('if (rows.some(layer => layer.name === detailsFor)) return;'));
  assert.ok(paletteSource.includes('setDetailsFor(null);'));
  assert.ok(paletteSource.includes('(detailsTriggers.current.get(name) ?? searchRef.current)?.focus?.();'));
  assert.ok(rowSource.includes('const detailsOpen = detailsFor === layer.name;'));
  assert.ok(rowSource.includes('{detailsOpen ? ('));
  assert.ok(rowSource.includes('<LayerDetails'));

  // Neither split-out part owns a fetch, a store read, or a fake empty/loading
  // row: they render what the palette handed them.
  for (const [name, source] of [['row', rowSource], ['details', detailsSource]]) {
    const code = stripComments(source);
    assert.equal(code.includes('store.'), false, `${name}: no store access`);
    assert.equal(code.includes('createLayersStore'), false, `${name}: no own store`);
    assert.equal(code.includes('.load('), false, `${name}: no own read`);
  }
});

// --- pure row/details models --------------------------------------------

test('flag, attribute, swatch and payload models are the row values, verbatim', () => {
  // The four flags in the host grouping, each flipping its own stored value.
  const flags = layerFlags(row('WALLS', { off: true, frozen: false, locked: true, plottable: false }));
  assert.deepEqual(flags.map(flag => [flag.key, flag.value, flag.next]), [
    ['off', true, 'false'],
    ['frozen', false, 'true'],
    ['locked', true, 'false'],
    ['plottable', false, 'true'],
  ]);
  assert.ok(flags.every(flag => typeof flag.labelKey === 'string' && typeof flag.hintKey === 'string'));
  // No row (host field absent) is never presented as a set flag.
  assert.deepEqual(layerFlags(null).map(flag => [flag.value, flag.next]), [
    [false, 'true'], [false, 'true'], [false, 'true'], [false, 'true'],
  ]);
  assert.equal(flagPayload(true), 'true');
  assert.equal(flagPayload(false), 'false');
  assert.equal(flagPayload('true'), 'false', 'only boolean true sends true');
  assert.equal(flagPayload(undefined), 'false');

  // Read-only secondaries: the host strings exactly, in palette order; absent
  // fields answer an empty string (never a fabricated unit or symbol).
  assert.deepEqual(
    layerAttributes(row('WALLS', { linetype: 'DASHED', lineweight: '35', transparency: '40' })),
    [
      { key: 'linetype', labelKey: 'layers.linetype', value: 'DASHED' },
      { key: 'lineweight', labelKey: 'layers.lineweight', value: '35' },
      { key: 'transparency', labelKey: 'layers.transparency', value: '40' },
    ],
  );
  assert.deepEqual(layerAttributes(null).map(attribute => attribute.value), ['', '', '']);
  assert.equal(lineweightDisplayLabel('35'), '0.35 mm');
  assert.equal(lineweightDisplayLabel('ByLayer'), 'ByLayer');
  assert.equal(lineweightDisplayLabel('999'), '999', 'an out-of-range stored value stays visible');

  // Swatch: only a real `#rrggbb` is the drawing's own colour (lower-cased for
  // one spelling); an absent/shorthand colour keeps the name-derived marker.
  assert.deepEqual(layerSwatch(row('WALLS', { color: { aci: 7, rgb: '#AABBCC' } })), {
    color: '#aabbcc', fromColor: true,
  });
  assert.equal(layerSwatch(row('WALLS', { color: { aci: 7, rgb: '#fff' } })).fromColor, false);
  assert.equal(layerSwatch(null).fromColor, false);
  assert.ok(layerSwatch(null).color.length > 0, 'the marker is always paintable');

  // The colour grammar the row/details chooser routes through: ACI 1..=255 and
  // true colour upper-cased; by-block/by-layer, shorthand and prose are refused.
  assert.equal(colorPayload('aci:1'), 'aci:1');
  assert.equal(colorPayload(' ACI:255 '), 'aci:255');
  assert.equal(colorPayload('aci:0'), '');
  assert.equal(colorPayload('aci:256'), '');
  assert.equal(colorPayload('#aabbcc'), '#AABBCC');
  assert.equal(colorPayload('#abc'), '');
  assert.equal(colorPayload('red'), '');
  assert.equal(colorPayload(''), '');

  // The modal editor option lists stay on the layer grammar (no ByBlock, no
  // invented entries, host spellings preserved).
  assert.deepEqual(layerLinetypeOptions(['ByLayer', 'ByBlock', 'Continuous', 'DASHED', 'Continuous', '']), [
    'Continuous', 'DASHED',
  ]);
  assert.deepEqual(
    layerLineweightOptions(['ByLayer', 'ByBlock', 'Default', '0.35', '0.35', 'bad']).map(option => option.value),
    ['ByLayer', 'Default', '35'],
  );
});

test('row/media classes, delete affordance and the column model stay honest', () => {
  assert.equal(
    rowClass(row('0', { visible: false, current: true }), true),
    'layers__row is-hidden is-current is-editing',
  );
  assert.equal(rowClass(row('WALLS'), false), 'layers__row');
  assert.equal(deletableLayer('0'), false, 'the default layer is never offered for deletion');
  assert.equal(deletableLayer('WALLS'), true);
  assert.equal(deletableLayer(''), false);
  assert.equal(deletableLayer(null), false);

  assert.deepEqual(
    [...DEFAULT_LAYER_COLUMN_ORDER],
    LAYER_COLUMNS.map(column => column.key),
  );
  assert.equal(isLayerColumnKey('description'), false, 'the pending Description column is not a model key');
  assert.ok(LAYER_PENDING_COLUMNS.some(column => column.key === 'description'));
  assert.deepEqual(
    frozenLayerColumnKeys(DEFAULT_LAYER_COLUMN_ORDER, DEFAULT_LAYER_COLUMN_VISIBILITY, 'freeze'),
    ['status', 'name', 'visibility', 'freeze'],
  );
  assert.deepEqual(
    frozenLayerColumnKeys(DEFAULT_LAYER_COLUMN_ORDER, DEFAULT_LAYER_COLUMN_VISIBILITY, null),
    [],
  );
  assert.deepEqual(
    frozenLayerColumnKeys(
      DEFAULT_LAYER_COLUMN_ORDER,
      { ...DEFAULT_LAYER_COLUMN_VISIBILITY, freeze: false },
      'freeze',
    ),
    [],
    'a hidden through-column freezes nothing',
  );

  // The reserved actions track fits the details chevron plus a rename/delete
  // (or commit/cancel) pair at the 22px touch target; the table minimum width
  // is the sum of the tracks so a narrow palette scrolls instead of clipping.
  assert.equal(LAYER_ACTIONS_WIDTH, '72px');
  const template = layerGridTemplate(
    DEFAULT_LAYER_COLUMN_VISIBILITY,
    DEFAULT_LAYER_COLUMN_WIDTHS,
    DEFAULT_LAYER_COLUMN_ORDER,
  );
  assert.equal(
    template,
    '28px minmax(110px, 1fr) 30px 30px 30px 34px 82px 82px 66px 72px 72px',
  );
  for (const column of LAYER_COLUMNS) assert.equal(template.includes(column.width), true, column.key);
  assert.ok(css.includes(`--layers-grid: ${template};`), 'the stylesheet default grid matches the model');
});

// --- row cells / details / callbacks ------------------------------------

test('row cells render the real columns, with titles, aria states and busy guards', () => {
  // Each modelled column is a real cell and the map has no invented fallback.
  for (const needle of [
    "case 'status':",
    "case 'name':",
    "case 'visibility':",
    "case 'freeze':",
    "case 'lock':",
    "case 'plot':",
    "case 'color':",
    "case 'linetype':",
    "case 'lineweight':",
    "case 'transparency':",
  ]) assert.ok(rowSource.includes(needle), needle);
  assert.match(rowSource, /default:\s*\n\s*return null;/);
  assert.ok(rowSource.includes('{columns.map(key => <React.Fragment key={key}>{renderCell(key)}</React.Fragment>)}'));

  // Status / name.
  for (const needle of [
    'className="layers__cell layers__cell--status"',
    "aria-label={t('layers.current')}",
    "title={t('layers.current')}",
    "aria-label={t('layers.set_current')}",
    "title={t('layers.set_current')}",
    'onClick={() => onMakeCurrent(layer)}',
    'aria-current={layer.current ? \'true\' : undefined}',
    'className="layers__name" id={nameId} title={layer.name}',
    'onDoubleClick={() => onOpenRename(layer)}',
    "aria-label={t('layers.name_label')}",
    "aria-invalid={draftError ? true : undefined}",
    'onChange={event => { onDraft(event.target.value); onDraftError(null); }}',
    'onKeyDown={event => onFieldKeyDown(event, () => { void onSubmitRename(layer); })}',
    '{showUsage && !layer.used ? (',
    'className="layers__chip is-temp"',
    "t('layers.override_count', { count: 1 })",
    'aria-describedby={nameId}',
  ]) assert.ok(rowSource.includes(needle), needle);

  // On / Freeze / Lock / Plot: accessible names, state, title and the exact
  // write callback with the flipped boolean grammar.
  for (const needle of [
    "aria-label={layer.visible ? t('layers.visibility_off') : t('layers.visibility_on')}",
    "title={layer.visible ? t('layers.visibility_off') : t('layers.visibility_on')}",
    'onClick={() => onToggleVisibility(layer)}',
    "aria-label={layer.frozen ? t('layers.thaw') : t('layers.freeze')}",
    "title={t('layers.frozen.hint')}",
    "onClick={() => onToggleFlag(layer, 'frozen', flagPayload(!layer.frozen))}",
    "aria-label={layer.locked ? t('layers.unlock') : t('layers.lock')}",
    "title={t('layers.locked.hint')}",
    "onClick={() => onToggleFlag(layer, 'locked', flagPayload(!layer.locked))}",
    "aria-label={layer.plottable ? t('layers.plottable') : t('layers.no_plot')}",
    'aria-pressed={layer.plottable}',
    "title={layer.plottable ? t('layers.plottable.hint') : t('layers.no_plot.hint')}",
    "onClick={() => onToggleFlag(layer, 'plottable', flagPayload(!layer.plottable))}",
    'aria-disabled={busy || undefined}',
  ]) assert.ok(rowSource.includes(needle), needle);

  // Color: the shared chooser, host spelling beside it, honest marker wording
  // and one pick straight into the row's callback.
  for (const needle of [
    '<ColorField',
    'value={colorValue}',
    "label={t('layers.color')}",
    'symbols={LAYER_COLOR_SYMBOLS}',
    'custom={colorPayload}',
    'busy={busy}',
    'paint={swatch.color}',
    'onPick={value => onPickColor(layer, value)}',
    "t('layers.color.reported', { color: swatch.color })",
    "t('layers.color.marker')",
    'className="layers__color-text" title={t(\'layers.color\')}',
  ]) assert.ok(rowSource.includes(needle), needle);

  // The three attribute cells are real dialog triggers, keeping the host text
  // verbatim and the dialog/expanded state; each commit goes through the same
  // `onToggleFlag` write path.
  for (const key of ['linetype', 'lineweight', 'transparency']) {
    assert.ok(rowSource.includes(`layers__attr-cell--${key} layers__attr-button`));
    assert.ok(rowSource.includes(`aria-expanded={attributeDialog === '${key}'}`));
    assert.ok(rowSource.includes(`onClick={() => openAttributeDialog('${key}')}`));
  }
  for (const needle of [
    "aria-label={t('layers.attribute_dialog.edit_linetype')}",
    "aria-label={t('layers.attribute_dialog.edit_lineweight')}",
    "aria-label={t('layers.attribute_dialog.edit_transparency')}",
    'aria-haspopup="dialog"',
    'title={layer.linetype || undefined}',
    'title={layer.lineweight || undefined}',
    'title={layer.transparency || undefined}',
    'onToggleFlag(layer, key, value);',
    '<SelectLinetypeDialog',
    '<LineweightDialog',
    '<LayerTransparencyDialog',
    "onCommit={value => commitAttribute('linetype', value)}",
    "onCommit={value => commitAttribute('lineweight', value)}",
    "onCommit={value => commitAttribute('transparency', value)}",
    'onClose={closeAttributeDialog}',
    'if (busy) return;',
  ]) assert.ok(rowSource.includes(needle), needle);

  // Row actions: the details chevron, rename and delete (hidden for the
  // default layer), the inline commit/cancel pair and the confirm step.
  for (const needle of [
    "icon={detailsOpen ? 'chevronUp' : 'chevronDown'}",
    "label={t('layers.attributes')}",
    'aria-expanded={detailsOpen}',
    'onClick={() => onToggleDetails(layer)}',
    "label={t('layers.rename')}",
    'onClick={() => onOpenRename(layer)}',
    'deletableLayer(layer.name)',
    "label={t('layers.delete')}",
    'aria-pressed={confirming}',
    'onClick={() => { if (confirming) onCancelForm(); else onOpenDelete(layer); }}',
    'className="layers__confirm"',
    "t('layers.delete_confirm', { name: layer.name })",
    "id={confirmHintId}",
    'onClick={() => { void onConfirmDelete(layer, index); }}',
    'aria-describedby={confirmHintId}',
  ]) assert.ok(rowSource.includes(needle), needle);
  // The details line is handed the row's real values and callbacks only.
  for (const needle of [
    'layer={layer}',
    'color={swatch.color}',
    'fromColor={swatch.fromColor}',
    'hintId={colorHintId}',
    'busy={busy}',
    'onPickColor={value => onPickColor(layer, value)}',
    'onToggleFlag={(key, value) => onToggleFlag(layer, key, value)}',
    'onClose={onCloseDetails}',
  ]) assert.ok(rowSource.includes(needle), needle);
});

test('details line keeps its editable/read-only boundary and real callbacks', () => {
  const code = detailsSource.slice(detailsSource.indexOf('export function'));
  for (const needle of [
    'className="layers__details"',
    'role="group"',
    "aria-label={t('layers.attributes')}",
    '<span className="layers__field-label">{t(\'layers.color\')}</span>',
    '<ColorField',
    'value={layer.color.aci !== null ? `aci:${layer.color.aci}` : layer.color.rgb}',
    "label={t('layers.color')}",
    'symbols={LAYER_COLOR_SYMBOLS}',
    'custom={colorPayload}',
    'busy={busy}',
    'paint={color}',
    'onPick={onPickColor}',
    '{layer.color.rgb}',
    "t('layers.color.aci', { index: layer.color.aci })",
    "label={t('layers.attributes.close')}",
    'onClick={onClose}',
    "t('layers.color.hint')",
    '{fromColor ? null : (',
    "t('layers.color.marker')",
    '{layerFlags(layer).map(flag => (',
    'key={flag.key}',
    'type="button"',
    'aria-pressed={flag.value}',
    'aria-disabled={busy || undefined}',
    'title={t(flag.hintKey)}',
    'onClick={() => onToggleFlag(flag.key, flag.next)}',
    '{t(flag.labelKey)}',
    '{layerAttributes(layer).map(attribute => (',
    'key={attribute.key}',
    '{t(attribute.labelKey)}',
    '{attribute.value}',
    "t('layers.attributes.hint')",
  ]) assert.ok(code.includes(needle), needle);

  // Editable: only the shared colour chooser and the four flag toggles; the
  // three stored attributes are read-only text (the hint sends edits to their
  // row cells), and the unmodelled Description is not invented as an editor.
  assert.equal(code.includes('<input'), false, 'no free-form field in the details line');
  assert.equal(code.includes('description'), false, 'no Description field invented');
  assert.equal(code.includes("layers.column.description"), false);
  assert.equal(code.split('<ColorField').length - 1, 1, 'one colour control');
});

// --- selection / context / keyboard / focus -----------------------------

test('row selection, double-click, context menu and keyboard follow the row box', () => {
  // A press on the row body (not its controls, details line or confirm step)
  // selects; Ctrl/Meta toggles and Shift extends.
  assert.ok(rowSource.includes("event.target.closest('button, input, select, textarea, a, label, .layers__details, .layers__confirm')"));
  assert.ok(rowSource.includes('onSelect(layer, { toggle: event.ctrlKey || event.metaKey, range: event.shiftKey });'));
  assert.ok(rowSource.includes('onDoubleClick={() => onOpenRename(layer)}'));

  // Right-click and the keyboard menu key open the same row menu at the
  // pointer / the row box; an open rename field keeps its native text menu.
  for (const needle of [
    'onContextMenu={event => {',
    "event.target.tagName === 'INPUT'",
    'event.preventDefault();',
    'onOpenContextMenu(layer, event.clientX, event.clientY)',
    "event.key === 'ContextMenu'",
    "event.shiftKey && event.key === 'F10'",
    'const rect = event.currentTarget.getBoundingClientRect();',
    'onOpenContextMenu(layer, rect.left + 12, rect.bottom)',
  ]) assert.ok(rowSource.includes(needle), needle);

  // IME: a composing Escape belongs to the composition, not to the row form.
  assert.ok(rowSource.includes('if (event.nativeEvent.isComposing || event.keyCode === 229) return;'));
  assert.ok(detailsSource.includes('if (event.nativeEvent.isComposing || event.keyCode === 229) return;'));

  // Escape: an open inline form cancels; otherwise an open details line closes
  // from a row control too (the panel owns Escape while focus is inside it),
  // after the defaultPrevented check and without letting the shell see it.
  for (const needle of [
    "if (event.key !== 'Escape' || event.defaultPrevented) return;",
    'if (editing) {',
    'onCancelForm();',
    'if (detailsOpen) {',
    'onCloseDetails();',
    'event.stopPropagation();',
  ]) assert.ok(rowSource.includes(needle), needle);

  // Focus moves the roving cursor to the focused row; leaving an inline edit
  // cancels it (focus moving inside the row does not).
  assert.ok(rowSource.includes('onFocus={() => onCursor(index)}'));
  assert.ok(rowSource.includes('if (event.currentTarget.contains(event.relatedTarget as Node | null)) return;'));
  assert.ok(rowSource.includes('onBlur={editing'));

  // The details panel catches its own Escape (never a second cancel in the row).
  assert.ok(detailsSource.includes("if (event.key !== 'Escape' || event.defaultPrevented) return;"));
  assert.ok(detailsSource.includes('event.preventDefault();'));
  assert.ok(detailsSource.includes('event.stopPropagation();'));
  assert.ok(detailsSource.includes('onClose();'));
});

// --- stable keys and palette wiring -------------------------------------

test('stable keys and the palette callbacks are the real channel', async () => {
  // Stable list keys: layer name for rows, column key for cells, flag/attr key
  // for the details maps — never an array index.
  assert.ok(paletteSource.includes('rows.map((layer, index) => ('));
  const rowsMapStart = paletteSource.indexOf('rows.map((layer, index) => (');
  const rowsMap = paletteSource.slice(rowsMapStart, paletteSource.indexOf('</ul>', rowsMapStart));
  assert.ok(rowsMap.includes('key={layer.name}'));
  assert.equal(rowsMap.includes('key={index}'), false);
  assert.equal(rowSource.includes('key={index}'), false);
  assert.equal(detailsSource.includes('key={index}'), false);
  assert.ok(rowSource.includes('{columns.map(key => <React.Fragment key={key}>{renderCell(key)}</React.Fragment>)}'));
  assert.ok(detailsSource.includes('key={flag.key}'));
  assert.ok(detailsSource.includes('key={attribute.key}'));

  // The palette hands the row every callback; these are the store's real
  // single-flight writes, not local mirrors.
  for (const prop of [
    'onCursor={setCursor}',
    'onCancelForm={cancelForm}',
    'onFieldKeyDown={onFieldKeyDown}',
    'onDraft={setDraft}',
    'onDraftError={setDraftError}',
    'onToggleVisibility={toggleVisibility}',
    'onMakeCurrent={makeCurrent}',
    'onToggleFlag={toggleFlag}',
    'onPickColor={pickColor}',
    'onToggleDetails={toggleDetails}',
    'onCloseDetails={closeDetails}',
    'onOpenContextMenu={openLayerMenu}',
    'onSelect={rowSelection.selectRow}',
    'onOpenRename={openRename}',
    'onOpenDelete={openDelete}',
    'onConfirmDelete={confirmDelete}',
    'onSubmitRename={submitRename}',
  ]) assert.ok(paletteSource.includes(prop), prop);
  for (const needle of [
    'void store.setVisible(layer.name, !layer.visible);',
    'void store.setActive(layer.name);',
    'void store.setProperty(layer.name, key, value);',
    'writeProperty(layer, \'color\', color);',
    'if (!color) return;',
    'const color = colorPayload(value);',
  ]) assert.ok(paletteSource.includes(needle), needle);

  // The row's attribute dialogs write through its one `onToggleFlag` prop; the
  // details panel writes through the same prop passed by the row.
  assert.ok(rowSource.includes('onToggleFlag(layer, key, value);'));
  assert.ok(rowSource.includes('onToggleFlag={(key, value) => onToggleFlag(layer, key, value)}'));
});

// --- CSS: scope, touch, width -------------------------------------------

test('row/details CSS is scoped, narrow-safe and keeps row actions at 22px', async () => {
  const full = await readCss();
  assert.equal(CJK.test(css), false, 'no hard-coded CJK in the stylesheet');
  assert.doesNotMatch(stripComments(css), PRODUCT, 'no product name in the rules');
  for (const selector of selectorsOf(css)) {
    const scoped = selector.startsWith('.layers')
      || selector.startsWith('.ui-button.layers__danger')
      || selector.startsWith('.context-menu__item[id^="cad-context-item-layer_filter.');
    assert.ok(scoped, `selector escaped the layers scope: ${selector}`);
  }
  assert.equal(css.includes('position: fixed'), false);
  assert.equal(css.includes('pointer-events'), false);

  // Touch targets: the row's action icon buttons and the details colour swatch
  // are real 22px controls (the row colour swatch is 12px + a 5px ring).
  const actionButton = declarations(css, '.layers__actions .ui-icon-button');
  assert.equal(actionButton.width, '22px');
  assert.equal(actionButton.height, '22px');
  const detailsColor = declarations(css, '.layers__details-head .color-field__trigger');
  assert.equal(detailsColor.width, '22px');
  assert.equal(detailsColor.height, '22px');
  assert.ok(px(declarations(css, '.layers__details-head .ui-icon-button').width) >= 22);
  assert.ok(px(declarations(css, '.layers__eye')['min-height']) >= 22);
  assert.ok(px(declarations(css, '.layers__flag')['min-height']) >= 22);
  assert.ok(px(declarations(css, '.layers__status-button').height) >= 22);
  assert.ok(px(declarations(css, '.layers__rename').height) >= 22);
  assert.ok(px(declarations(css, '.layers__chip--action')['min-height']) >= 22);
  assert.ok(px(declarations(css, '.layers__form-actions .ui-button')['min-height']) >= 22);
  assert.equal(declarations(css, '.layers__color .color-field__trigger').width, '12px');
  assert.equal(declarations(css, '.layers__color .color-field__trigger::after').inset, '-5px');
  // The reserved actions track holds three 22px controls + gaps + padding.
  const actions = declarations(css, '.layers__actions');
  assert.equal(actions.gap, '1px');
  assert.equal(actions.padding, '0 2px');
  assert.ok(
    3 * px(actionButton.width) + 2 * px(actions.gap) + 2 * 2 <= px(LAYER_ACTIONS_WIDTH),
    'three row action buttons fit the actions track',
  );

  // Width/overflow: long names ellipsize with the full name in `title`; the
  // table keeps its minimum width and the shared body scrolls a narrow tray;
  // the details line spans the grid and wraps its chips/attributes.
  assert.equal(declarations(css, '.layers__name')['text-overflow'], 'ellipsis');
  assert.equal(declarations(css, '.layers__name')['white-space'], 'nowrap');
  assert.equal(declarations(css, '.layers__name')['min-width'], '0');
  assert.equal(declarations(css, '.layers__name-cell')['min-width'], '0');
  assert.equal(declarations(css, '.layers__details')['grid-column'], '1 / -1');
  assert.equal(declarations(css, '.layers__details-head')['min-width'], '0');
  assert.equal(declarations(css, '.layers__flags')['flex-wrap'], 'wrap');
  assert.equal(declarations(css, '.layers__attrs')['flex-wrap'], 'wrap');
  assert.equal(declarations(css, '.layers__hint')['overflow-wrap'], 'anywhere');
  assert.equal(declarations(css, '.layers__list')['min-width'], '636px');
  assert.equal(declarations(css, '.layers__columns')['min-width'], '636px');
  assert.equal(declarations(await readModule('style.css'), '.palette__body')['min-width'], '0');
  assert.equal(declarations(await readModule('style.css'), '.palette__body').overflow, 'auto');
  assert.ok(full.includes('--layers-grid: 28px minmax(110px, 1fr) 30px 30px 30px 34px 82px 82px 66px 72px 72px;'));
  assert.ok(full.includes('min-width: 636px'));
});

// --- catalog / I/O / copy hygiene ---------------------------------------

test('row/details parts add no catalog key, CJK/product copy, I/O or status write', async () => {
  const names = [
    'components/LayerRowItem.tsx',
    'components/LayerDetails.tsx',
    'layers/layer-columns.ts',
    'layers/layer-attributes.ts',
    'layers/layer-labels.ts',
    'layers/layer-palette.ts',
  ];
  const literalKeys = new Set();
  for (const name of names) {
    const source = await readModule(name);
    assert.equal(CJK.test(source), false, `${name}: hard-coded CJK`);
    const code = stripComments(source);
    assert.doesNotMatch(code, PRODUCT, `${name}: product name in code`);
    assert.doesNotMatch(code, FILE_IO, `${name}: file/storage I/O`);
    assert.doesNotMatch(code, STATUS_WRITE, `${name}: direct status write`);
    assert.doesNotMatch(code, DIRECT_INVOKE, `${name}: direct IPC invoke`);
    assert.doesNotMatch(code, /\bcad_[a-z_]+/, `${name}: direct host command`);
    for (const match of source.matchAll(/\bt\(\s*'([^']+)'/g)) literalKeys.add(match[1]);
  }
  for (const key of literalKeys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
  }
  // Dynamic labels (flags, read-only attributes, columns, pending columns) are
  // catalog keys too and exist in both locales; no Description editor key.
  const dynamic = [
    ...layerFlags(row('WALLS')).flatMap(flag => [flag.labelKey, flag.hintKey]),
    ...layerAttributes(row('WALLS')).map(attribute => attribute.labelKey),
    ...LAYER_COLUMNS.map(column => column.labelKey),
    ...LAYER_PENDING_COLUMNS.flatMap(column => [column.labelKey, column.pendingKey]),
  ];
  for (const key of dynamic) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
  }
  // The row and details never touch the host directly.
  for (const source of [rowSource, detailsSource]) {
    const code = stripComments(source);
    assert.equal(code.includes('host/invoke'), false);
    assert.equal(DIRECT_INVOKE.test(code), false);
    assert.equal(code.includes('cad_'), false);
  }
});
