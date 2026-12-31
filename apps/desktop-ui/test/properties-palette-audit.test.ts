// Shared Properties palette audit: selection/context states, section folding,
// row editing/read-only, value display/mixed placeholder, the one property
// write channel (including `param.*` row refusals), keyboard/IME handling,
// tooltips/ARIA/disabled attributes, stable keys, touch/overflow CSS scope and
// the no-new-keys / no-CJK / no-product-name / no-I/O / no-status-write
// boundaries. Source reads and pure models only: no DOM or CSS engine.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createTranslator } from '../src/i18n.ts';
import { parseSelection } from '../src/cad/selection-wire.ts';
import {
  GENERAL_ROW_ORDER,
  PROPERTY_GROUP_ORDER,
  PROPERTY_NUMBER_RANGES,
  groupPropertyRows,
  propertiesView,
  propertyEditor,
  propertyRowView,
  propertySectionGroup,
} from '../src/properties/properties-view.ts';
import {
  PROPERTY_ERRORS,
  PROPERTY_WRITE_COMMAND,
  isPropertyErrorCode,
  propertyCommit,
  propertyEditMessage,
  propertyErrorCode,
  validatePropertyValue,
} from '../src/properties/properties.ts';
import { readCatalog, readCss, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const t = createTranslator({ en }, 'en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:Autodesk|Revit|RVT|AutoCAD|YACR|SolidWorks|ArchiCAD)\b/i;
const NON_INVOKE_IO = /\bfetch\s*\(|\bXMLHttpRequest\b|localStorage|sessionStorage|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const DIRECT_IO = /\binvoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;
const DOM_TOUCH = /\bwindow\.|\bdocument\./;

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

function stripCssComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function cssRules(css) {
  const out = [];
  const code = stripCssComments(css);
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const head = match[1].trim();
    if (head.startsWith('@')) continue;
    out.push({
      selectors: head.split(',').map(part => part.trim()),
      body: match[2],
    });
  }
  return out;
}

function selectorsOf(css) {
  return cssRules(css).flatMap(rule => rule.selectors);
}

function declarations(css, selector) {
  const out = {};
  for (const rule of cssRules(css)) {
    if (!rule.selectors.includes(selector)) continue;
    for (const part of rule.body.split(';')) {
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

function row(overrides = {}) {
  return {
    key: 'layer',
    label: null,
    value: '0',
    group: 'entity',
    mixed: false,
    editable: true,
    kind: 'enum',
    options: ['0', 'WALLS'],
    ...overrides,
  };
}

function selection(count, rows, mixedKeys = []) {
  return parseSelection({
    count,
    empty: count === 0,
    rows,
    mixedKeys,
  });
}

test('selection states: empty/no document/loading collapse honestly, single and multi build the real view', () => {
  const emptyWire = selection(0, []);
  for (const input of [null, undefined, emptyWire, { ...emptyWire, count: 0 }]) {
    const view = propertiesView(input, t);
    assert.equal(view.kind, 'empty');
    assert.equal(view.count, 0);
    assert.equal(view.countLabel, null);
    assert.equal(view.contextLabel, null);
    assert.equal(view.mixedHelp, null);
    assert.equal(view.unmodelledNote, null);
    assert.deepEqual(view.sections, []);
  }

  const singleRows = [
    row({ key: 'type', value: 'Line', editable: false, kind: 'text', options: [] }),
    row({ key: 'layer', value: '0', options: ['0', 'WALLS'] }),
    row({ key: 'color', group: 'display', value: 'aci:7', kind: 'text', options: [] }),
    row({ key: 'start', group: 'geometry', value: '0,0', kind: 'text', options: [] }),
    row({ key: 'text', group: 'text', value: 'hello', kind: 'text', options: [] }),
    row({ key: 'param.r', group: 'param', label: 'r', value: '10', kind: 'number', options: [] }),
    row({ key: 'bim.pset.0.0', group: 'bim', label: 'Pset_WallCommon.IsExternal', value: 'true', kind: 'bool', options: [] }),
  ];
  const single = propertiesView(selection(1, singleRows), t);
  assert.equal(single.kind, 'single');
  assert.equal(single.count, 1);
  assert.equal(single.countLabel, null);
  assert.equal(single.mixedHelp, null);
  assert.equal(single.contextLabel, 'Line');
  assert.equal(single.unmodelledNote, en['properties.selected.unmodelled_note']);
  assert.deepEqual(single.sections.map(section => section.group), ['entity', 'geometry', 'text', 'param', 'bim']);
  // `display` folds into General and the host rows follow the catalog order.
  assert.deepEqual(single.sections[0].rows.map(entry => entry.key), ['color', 'layer', 'type']);
  // Dynamic label/key data is shown verbatim; unknown catalog keys stay raw.
  const dynamic = single.sections[4].rows[0];
  assert.equal(dynamic.label, 'Pset_WallCommon.IsExternal');
  assert.equal(dynamic.key, 'bim.pset.0.0');
  assert.ok(single.sections[1].rows[0].label.length > 0);
  assert.equal(single.sections[5], undefined);

  const multiRows = [
    row({ key: 'layer', mixed: true, value: null, editable: true, options: ['0', 'WALLS'] }),
    row({ key: 'start', group: 'geometry', value: '1,2', editable: false, kind: 'text', options: [] }),
  ];
  const multi = propertiesView(selection(2, multiRows, ['layer']), t);
  assert.equal(multi.kind, 'multi');
  assert.equal(multi.count, 2);
  assert.equal(multi.countLabel, '2 selected');
  assert.equal(multi.contextLabel, multi.countLabel);
  assert.equal(multi.mixedHelp, 'Changes apply to all 2 selected objects.');
  const mixed = multi.sections[0].rows[0];
  assert.equal(mixed.mixed, true);
  assert.equal(mixed.rawValue, null);
  assert.equal(mixed.value, 'Multiple values: Layer');
  assert.equal(mixed.mixedText, 'Multiple values: Layer');
  assert.equal(mixed.mixedHelp, multi.mixedHelp);
  // A mixed row stays editable when the host says so (the write reaches every
  // selected object), and the model never invents a raw value for it.
  assert.equal(mixed.editor, 'select');
  assert.equal(mixed.options.length, 2);

  // A single selection without a type row names the panel, never a guessed type.
  assert.equal(propertiesView(selection(1, [row()]), t).contextLabel, en['properties.panel']);
  // Unknown groups are appended in first-seen order, never dropped or merged.
  const unknown = groupPropertyRows([
    row({ key: 'z', group: 'zeta' }),
    row({ key: 'a', group: 'alpha' }),
    row({ key: 'layer', group: 'entity' }),
  ]);
  assert.deepEqual(unknown.map(section => section.group), ['entity', 'zeta', 'alpha']);
  assert.deepEqual(PROPERTY_GROUP_ORDER, ['entity', 'geometry', 'text', 'param']);
  assert.equal(propertySectionGroup('display'), 'entity');
  assert.equal(propertySectionGroup('bim'), 'bim');
  assert.ok(GENERAL_ROW_ORDER.indexOf('color') < GENERAL_ROW_ORDER.indexOf('layer'));
});

test('row editors and write grammar stay honest for read-only, mixed, invalid and unchanged rows', () => {
  assert.equal(propertyEditor(null), 'value');
  assert.equal(propertyEditor(undefined), 'value');
  assert.equal(propertyEditor(row({ editable: false })), 'value');
  assert.equal(propertyEditor(row({ editable: false, kind: 'number' })), 'value');
  assert.equal(propertyEditor(row({ kind: 'enum', options: [] })), 'text');
  assert.equal(propertyEditor(row({ kind: 'enum', options: ['a'] })), 'select');
  assert.equal(propertyEditor(row({ kind: 'bool', options: [] })), 'select');
  assert.equal(propertyEditor(row({ kind: 'number', options: [] })), 'number');
  assert.equal(propertyEditor(row({ kind: 'text', options: [] })), 'text');
  assert.deepEqual(PROPERTY_NUMBER_RANGES.transparency, { min: 0, max: 90 });
  assert.equal(propertyRowView(row({ key: 'transparency', kind: 'number', options: [] }), t).range?.max, 90);
  assert.equal(propertyRowView(row({ key: 'start', kind: 'number', options: [] }), t).range, null);

  const editable = propertyRowView(row({ key: 'layer', options: ['0', 'WALLS'] }), t);
  assert.deepEqual(propertyCommit(editable, null), { kind: 'skip', reason: 'untouched' });
  assert.deepEqual(propertyCommit(editable, '0'), { kind: 'skip', reason: 'unchanged' });
  assert.deepEqual(propertyCommit(editable, 'WALLS'), { kind: 'send', key: 'layer', value: 'WALLS' });
  assert.deepEqual(propertyCommit(editable, 'NOPE'), { kind: 'invalid', code: PROPERTY_ERRORS.unknownLayer });
  assert.deepEqual(propertyCommit(editable, ''), { kind: 'invalid', code: PROPERTY_ERRORS.invalidValue });
  const readOnly = propertyRowView(row({ key: 'type', editable: false, kind: 'text', options: [] }), t);
  assert.deepEqual(propertyCommit(readOnly, 'changed'), { kind: 'skip', reason: 'read_only' });
  // Mixed rows send the typed value even though the host has no single value.
  const mixed = propertyRowView(row({ key: 'layer', mixed: true, value: null, options: ['0', 'WALLS'] }), t);
  assert.deepEqual(propertyCommit(mixed, 'WALLS'), { kind: 'send', key: 'layer', value: 'WALLS' });
  assert.equal(validatePropertyValue('color', '#ff0000'), null);
  assert.equal(validatePropertyValue('color', '#fff'), PROPERTY_ERRORS.invalidValue);
  assert.equal(validatePropertyValue('transparency', '91'), PROPERTY_ERRORS.invalidValue);
});

test('param.* row refusals are property-channel errors, not unconfirmed writes', () => {
  assert.equal(PROPERTY_WRITE_COMMAND, 'cad_set_selected_property');
  for (const code of [
    'property.unknown_layer',
    'property.bim_conflict',
    'popup.modal_open',
    'param.mixed',
    'param.config_override',
    'param.unknown_name',
    'param.invalid_value',
  ]) {
    assert.equal(isPropertyErrorCode(code), true, code);
    assert.equal(isPropertyErrorCode(propertyErrorCode(`write refused: ${code}`)), true, code);
  }
  for (const code of [null, undefined, '', 'command failed', 'layers.write_failed', 'propertyish.code']) {
    assert.equal(isPropertyErrorCode(code), false, String(code));
  }
  assert.equal(propertyErrorCode('param.config_override: overridden'), 'param.config_override');
  assert.equal(propertyErrorCode(''), PROPERTY_ERRORS.writeFailed);
  assert.equal(propertyErrorCode(null), PROPERTY_ERRORS.writeFailed);
  assert.equal(propertyErrorCode('no stable code'), 'no stable code');
  // Every shipped param_* edit copy resolves through its own namespace, and an
  // unknown suffix falls back to the generic message with the code kept aside.
  const paramKeys = Object.keys(en).filter(key => key.startsWith('properties.edit.param_'));
  assert.ok(paramKeys.length > 0);
  for (const key of paramKeys) {
    const suffix = key.slice('properties.edit.param_'.length);
    const code = `param.${suffix}`;
    assert.equal(propertyEditMessage(code, t).text, en[key], code);
    assert.equal(propertyEditMessage(code, t).code, code);
    assert.equal(typeof zh[key], 'string', `zh-CN keeps ${key}`);
  }
  assert.equal(propertyEditMessage('param.some_future', t).text, en['properties.edit.failed']);
});

test('the palette renders the host view, real selection states and local folding; drafts are scoped to the selection', async () => {
  const source = await readModule('components/PropertiesPalette.tsx');
  assert.ok(source.includes('const selection = shell.status?.selection ?? null;'));
  assert.ok(source.includes('const fullView = propertiesView(selection, t);'));
  assert.ok(source.includes("quickPropertiesView(fullView, quickRowLimit, quickCustomization)"));
  assert.ok(source.includes("const contextLabel = view.contextLabel ?? view.countLabel ?? t('properties.empty');"));
  assert.ok(source.includes('const currentProps = (shell.status?.currentProperties ?? null) as CadCurrentProperties | null;'));
  // Empty/no-document/loading (no status or no selection) only show the strip's
  // honest empty copy; no rows are fabricated. Current properties render only
  // when the host sent them and the quick variant does not own the header.
  assert.ok(source.includes("view.kind === 'empty' && !quick && currentProps"));
  assert.ok(source.includes("view.kind !== 'empty'"));
  assert.ok(source.includes("view.kind === 'multi'"));
  assert.ok(source.includes('if (view.kind === \'empty\' && !quick) void layersStore.load();'));
  assert.ok(source.includes("t('properties.empty')"));
  assert.equal(source.includes('properties.clear_selection'), false);

  // Folding is component-local state keyed by the section group; a collapsed
  // section unmounts its rows (drafts live in `edits`, not in the editors).
  assert.ok(source.includes('const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});'));
  assert.ok(source.includes('function toggleSection(group: string) {'));
  assert.ok(source.includes('const [edits, setEdits] = useState<Record<string, EditEntry>>({});'));
  assert.ok(source.includes('const open = !collapsed[section.group];'));
  assert.ok(source.includes('aria-expanded={open}'));
  assert.ok(source.includes('onClick={() => toggleSection(section.group)}'));
  assert.ok(source.includes('key={section.group}'));
  assert.ok(source.includes('aria-labelledby={`properties-group-${section.group}`}'));
  const openAt = source.indexOf('{open ? (');
  assert.ok(openAt > 0 && source.indexOf('className="properties__rows"', openAt) > openAt);
  assert.equal(/localStorage|sessionStorage/.test(source), false, 'folding/drafts persist nothing');

  // A selection/document swap clears all parked and queued drafts so a draft
  // typed for one object cannot commit to the next same-key/same-value row.
  assert.ok(source.includes('const selectionScope = `${shell.status?.selectionKey ?? \'\'}\\u0000${documentLabel ?? \'\'}`;'));
  assert.ok(source.includes('if (Object.keys(editsRef.current).length === 0) return;'));
  assert.ok(source.includes('}, [selectionScope]);'));
  // A refusal-created entry has no base; the next typed draft falls back to the
  // host row so the status reconciler does not drop it as stale.
  assert.ok(source.includes('const base = entry && entry.sent === null && entry.base !== null'));
  assert.ok(source.includes(': row.rawValue;'));

  // The held states stay explicit: loading layers disables the layer select,
  // a mutation error is an alert with the raw reason in `title`.
  assert.ok(source.includes('disabled={currentLayerOptions.length === 0 || layersState.busy}'));
  assert.ok(source.includes("layersState.error?.kind === 'mutation'"));
  assert.ok(source.includes('title={layersState.error.reason}'));
  assert.ok(source.includes("t('layers.write_failed')"));
});

test('editing commits once through the one shell channel with Enter/blur/Escape, IME and single-flight guards', async () => {
  const palette = await readModule('components/PropertiesPalette.tsx');
  const editor = await readModule('components/PropertiesRowEditor.tsx');

  // One IPC owner: the palette uses the shell funnel and never names the IPC.
  assert.ok(palette.includes('shell.applySelectedProperty(check.key, check.value)'));
  assert.equal(palette.includes('invoke('), false, 'the palette never calls Tauri directly');
  assert.equal(palette.includes('cad_set_selected_property'), false, 'the IPC name lives in properties.ts only');
  assert.ok(palette.includes('isPropertyErrorCode,'));
  assert.ok(palette.includes('propertyError = isPropertyErrorCode(code)'));
  assert.equal(palette.includes('function isPropertyCode('), false, 'the prefix check is the shared model');

  // Staged edits: typing stores only a draft; Enter/blur/select-change commit;
  // a queued write is single-flight and disables the editor.
  assert.ok(palette.includes('function change(row: PropertyRowView, value: string) {'));
  assert.ok(palette.includes('async function send(row: PropertyRowView, draft: string | null) {'));
  assert.ok(palette.includes('function commit(row: PropertyRowView) {'));
  assert.ok(palette.includes('if (entry && entry.sent !== null) return;'));
  assert.ok(palette.includes('const check = propertyCommit(row, draft);'));
  assert.ok(palette.includes("if (check.kind === 'skip') {"));
  assert.ok(palette.includes("if (check.reason === 'unchanged') clear(row.key);"));
  assert.ok(palette.includes("if (check.kind === 'invalid') {"));
  assert.ok(palette.includes('mutate(row.key, { ...EMPTY_ENTRY, draft, base: row.rawValue, error: check.code });'));
  assert.ok(palette.includes('const errorAtStart = shell.status?.error ? propertyErrorCode(shell.status.error) : null;'));
  assert.ok(palette.includes('const latest = editsRef.current[row.key];'));
  assert.ok(palette.includes('if (!latest || latest.sent !== check.value) return;'));
  assert.ok(palette.includes('mutate(row.key, { ...EMPTY_ENTRY, error: result.code });'));
  // The reconciler confirms by echo/canonical change, attaches a fresh
  // property/popup/param refusal to the oldest pending write, and marks a write
  // the host never answers as unconfirmed rather than success.
  assert.ok(palette.includes('const PROPERTY_CONFIRM_POLLS = 8;'));
  assert.ok(palette.includes('const rows = new Map(wireRows.map(row => [row.key, row]));'));
  assert.ok(palette.includes('const freshError = propertyError && code !== entry.errorAtStart && !errorTaken;'));
  assert.ok(palette.includes('if (row.value === entry.sent || (row.value !== entry.base && !freshError)) {'));
  assert.ok(palette.includes('if (polls > PROPERTY_CONFIRM_POLLS) {'));
  assert.ok(palette.includes('next[key] = { ...EMPTY_ENTRY, error: PROPERTY_ERRORS.unconfirmed };'));
  assert.ok(palette.includes('if (changed) writeEdits(next);'));
  assert.ok(palette.includes('function rowMessage(row: PropertyRowView) {'));
  assert.ok(palette.includes('return propertyEditMessage(code, t);'));
  assert.ok(palette.includes('title={message.code}'));
  assert.ok(palette.includes('role="alert"'));

  // Row editor: read-only rows stay plain text; editable rows stage on change
  // and share the IME-aware Enter/Escape/blur path.
  const readonlyAt = editor.indexOf("if (row.editor === 'value')");
  const selectAt = editor.indexOf("if (row.editor === 'select')");
  const readonly = editor.slice(readonlyAt, selectAt);
  assert.ok(readonly.includes('properties__readonly'));
  assert.ok(readonly.includes('{row.value}'));
  assert.equal(readonly.includes('<input'), false);
  assert.equal(readonly.includes('<select'), false);
  assert.equal(readonly.includes('disabled'), false);
  assert.ok(editor.includes('const saving = entry.sent !== null;'));
  assert.ok(editor.includes('onChange={event => onChange(row, event.target.value)}'));
  assert.equal(editor.split('onBlur={() => onCommit(row)}').length - 1, 2);
  assert.ok(editor.includes('if (event.isComposing || event.keyCode === 229) return;'));
  assert.ok(editor.includes("if (event.key === 'Escape')"));
  assert.ok(editor.includes('event.preventDefault();'));
  assert.ok(editor.includes('event.stopPropagation();'));
  assert.ok(editor.includes('onCancel(row);'));
  assert.ok(editor.includes("if (event.key === 'Enter')"));
  assert.ok(editor.includes('onCommit(row);'));
  assert.ok(editor.includes('disabled={saving}'));
  assert.ok(editor.includes('disabled: saving,'));
  assert.ok(editor.includes('aria-invalid={entry.error ? true : undefined}'));
  assert.ok(editor.includes('const keyHandler = (event: ComposingKeyEvent<HTMLInputElement>) => {'));
  assert.ok(editor.includes('onKeyDown={keyHandler}'));
  assert.equal(editor.split('onKeyDown={keyHandler}').length - 1, 2, 'number and text share the key handler');

  // Select rows commit on their own change, keep the mixed placeholder option,
  // ignore re-selecting it and expose the error state.
  assert.ok(editor.includes("if (row.mixed && value === '') return;"));
  assert.ok(editor.includes('onChange(row, value);'));
  assert.ok(editor.includes('onCommit(row);'));
  assert.ok(editor.includes("if (row.editor === 'select')"));
  assert.ok(editor.includes('<option value="">{placeholder}</option>'));
  // Number/text kinds keep their native type, range and mode.
  assert.ok(editor.includes('type="number"'));
  assert.ok(editor.includes('inputMode="numeric"'));
  assert.ok(editor.includes('min={row.range ? row.range.min : undefined}'));
  assert.ok(editor.includes('max={row.range ? row.range.max : undefined}'));
  assert.ok(editor.includes('type="text"'));
  // Only the colour row gets the chooser beside its text fallback.
  assert.ok(editor.includes("if (row.key === 'color') {"));
  assert.ok(editor.includes('<ColorField'));
  assert.ok(editor.includes('busy={saving}'));
  assert.ok(editor.includes('onPick={value => onPick(row, value)}'));

  // The no-selection linetype scale field uses the same IME/Escape discipline
  // and commits through SETVAR rather than a local write.
  assert.ok(palette.includes('if (event.nativeEvent.isComposing || event.keyCode === 229) return;'));
  assert.ok(palette.includes('commitLinetypeScale();'));
  assert.ok(palette.includes('writeScaleDraft(null);'));
  assert.ok(palette.includes('aria-invalid={scaleInvalid}'));
  assert.ok(palette.includes('function commitLinetypeScale() {'));
  assert.ok(palette.includes('void shell.submitCommand(command);'));
});

test('labels, values, controls and errors keep full titles, ARIA state and disabled semantics', async () => {
  const palette = await readModule('components/PropertiesPalette.tsx');
  const editor = await readModule('components/PropertiesRowEditor.tsx');

  // Full text in every tooltip: context, group labels (selected and current),
  // row labels (full label, not the machine key), read-only values, pending and
  // mixed scopes, and the current-property selects/scale input.
  assert.equal(palette.split('<span className="properties__context-label" title={contextLabel}>{contextLabel}</span>').length - 1, 2);
  assert.ok(palette.includes('<dt title={row.label}>'));
  assert.ok(palette.includes('<span className="properties__group-label" title={section.label}>{section.label}</span>'));
  assert.ok(palette.includes("title={t('properties.group.general')}"));
  assert.ok(palette.includes("title={t('properties.group.view')}"));
  assert.ok(palette.includes("title={t('properties.group.misc')}"));
  assert.ok(editor.includes('title={mixedTitle ?? row.value ?? undefined}'));
  assert.ok(editor.includes('const title = saving'));
  assert.ok(editor.includes("? t('properties.edit.pending')"));
  assert.ok(editor.includes(": mixedTitle ?? (current !== '' ? current : undefined);"));
  assert.ok(editor.includes('title={title}'));
  assert.ok(palette.includes('title={pickAddTitle}'));
  assert.ok(palette.includes('title={currentLayer || undefined}'));
  assert.ok(palette.includes('title={currentLinetype}'));
  assert.ok(palette.includes('title={currentLineweight}'));
  assert.ok(palette.includes('title={currentTransparency}'));
  assert.ok(palette.includes('title={scaleValue}'));
  assert.ok(palette.includes('title={t(\'quick_properties.open_full\')}'));

  // The Object Type strip is a read-only combobox in both placements; the
  // topbar toggles are labelled and disabled/title explained honestly.
  assert.ok(palette.includes('role="combobox"'));
  assert.ok(palette.includes('aria-readonly="true"'));
  assert.ok(palette.includes('aria-live="polite"'));
  assert.ok(palette.includes("aria-label={t('properties.topbar.object_type')}"));
  assert.ok(palette.includes('pressed={pickAdd === null ? undefined : pickAddAdds(pickAdd)}'));
  assert.ok(palette.includes('disabled={!pickAddAdmitted}'));
  assert.ok(palette.includes("aria-describedby={pickAdd === null ? 'properties-topbar-pending' : undefined}"));
  assert.ok(palette.includes('id="properties-topbar-pending"'));
  assert.ok(palette.includes('title={t(\'properties.topbar.select_objects_pending\')}'));
  assert.ok(palette.includes('aria-describedby="properties-topbar-pending"'));
  assert.ok(palette.includes('onClick={openQuickSelect}'));
  assert.ok(palette.includes('label={t(\'draw.kind.qselect\')}'));

  // Row editors: every input/select has the label id, an accessible name via
  // the row label and an error/invalid state; read-only rows have no disabled
  // input; mixed rows show the placeholder and mixed help tooltip.
  assert.ok(editor.includes('const id = `properties-value-${row.key}`;'));
  assert.ok(palette.includes('htmlFor={`properties-value-${row.key}`}'));
  assert.ok(editor.includes("'aria-invalid': entry.error ? true : undefined,"));
  assert.ok(editor.includes('aria-invalid={entry.error ? true : undefined}'));
  assert.ok(editor.includes('const mixedTitle = row.mixed ? row.mixedHelp : null;'));
  assert.ok(editor.includes('placeholder: (row.mixed && entry.draft === null ? row.mixedText : null) ?? undefined'));
  assert.ok(editor.includes('const placeholder = row.mixed && current === \'\' ? row.mixedText : null;'));
  assert.ok(editor.includes("const current = entry.draft !== null"));
  assert.ok(editor.includes("(row.mixed ? '' : row.rawValue ?? '')"));

  // Quick header controls keep their aria-labels/titles, and the dialog roles
  // only appear in the compact sheet placement.
  assert.ok(palette.includes("aria-label={t('quick_properties.customize')}"));
  assert.ok(palette.includes("title={t('quick_properties.customize')}"));
  assert.ok(palette.includes("label={t('properties.close')}"));
  assert.ok(palette.includes("role={floating ? 'dialog' : undefined}"));
  assert.ok(palette.includes("aria-modal={floating ? true : undefined}"));

  // Current (no-selection) controls are associated with their labels and keep
  // real ids; the group bands are real buttons with aria-expanded.
  for (const id of [
    'properties-current-layer',
    'properties-current-linetype',
    'properties-current-linetype-scale',
    'properties-current-lineweight',
    'properties-current-transparency',
  ]) {
    assert.ok(palette.includes(`id="${id}"`), id);
    assert.ok(palette.includes(`htmlFor="${id}"`), id);
  }
  assert.ok(palette.includes('className="properties__group-toggle"'));
  assert.ok(palette.includes('aria-expanded={currentGeneralOpen}'));
  assert.ok(palette.includes('aria-expanded={currentViewOpen}'));
  assert.ok(palette.includes('aria-expanded={currentMiscOpen}'));
  // Layer/linetype/lineweight/transparency changes dispatch real commands/store
  // writes; the palette never fabricates a local mirror.
  assert.ok(palette.includes('currentColorCommand(picked)'));
  assert.ok(palette.includes('layersStore.setActive(name)'));
  assert.ok(palette.includes('currentLinetypeCommand(event.target.value)'));
  assert.ok(palette.includes('currentLineweightCommand(event.target.value)'));
  assert.ok(palette.includes('currentTransparencyCommand(event.target.value)'));
});

test('keys are stable host identities, never list indexes or random values', async () => {
  const palette = await readModule('components/PropertiesPalette.tsx');
  const editor = await readModule('components/PropertiesRowEditor.tsx');
  assert.ok(palette.includes('key={section.group}'));
  assert.ok(palette.includes('key={row.key}'));
  assert.ok(editor.includes('key={choice.value}'));
  assert.ok(palette.includes('key={name}'));
  assert.ok(palette.includes('key={option}'));
  assert.equal(/\bkey=\{index\}/.test(palette + editor), false);
  assert.equal(/Math\.random|Date\.now|performance\.now/.test(palette + editor), false);
  assert.equal(/crypto\.randomUUID/.test(palette + editor), false);
});

test('CSS stays scoped, keeps 22px touch targets, bounds the narrow tray and hides no overflow', async () => {
  const paletteCss = await readModule('properties-palette.css');
  const styleCss = await readCss();
  const mobileCss = await readModule('mobile.css');

  for (const selector of selectorsOf(paletteCss)) {
    assert.ok(
      selector.startsWith('.properties')
      || selector.startsWith('.plugin-properties')
      || selector.startsWith(':root[data-layout="mobile"] .properties--floating'),
      `unscoped properties selector: ${selector}`,
    );
    assert.equal(/^(?:\*|html|body|:root)(?!\[data-layout)/.test(selector), false, `global leak: ${selector}`);
  }
  assert.equal(/@import/.test(paletteCss), false);
  assert.equal(/url\(\s*["']?https?:/.test(paletteCss), false);
  assert.doesNotMatch(paletteCss, CJK);
  assert.doesNotMatch(stripCssComments(paletteCss), PRODUCT);

  // The body is the bounded scroll region; rows never widen it and long text
  // wraps inside its own cell.
  const paletteBody = declarations(styleCss, '.palette__body');
  assert.equal(paletteBody['min-height'], '0');
  assert.equal(paletteBody['min-width'], '0');
  assert.equal(paletteBody.overflow, 'auto');
  assert.equal(declarations(paletteCss, '.properties__body')['padding'], '0');
  assert.equal(declarations(paletteCss, '.properties__groups')['min-width'], '0');
  assert.equal(declarations(paletteCss, '.properties__group')['min-width'], '0');
  assert.equal(declarations(paletteCss, '.properties__rows')['min-width'], '0');
  assert.equal(declarations(paletteCss, '.properties__row dd')['min-width'], '0');
  const grid = declarations(paletteCss, '.properties__row');
  assert.equal(grid['grid-template-columns'], '42% minmax(0, 1fr)');
  assert.equal(grid['min-height'], '22px');
  assert.ok(styleCss.includes('.properties__row { grid-template-columns: clamp(64px, 32%, 110px) minmax(0, 1fr); }'));
  assert.ok(mobileCss.includes(':root[data-layout="mobile"] .properties--floating .properties__row'));
  assert.ok(mobileCss.includes('grid-template-columns: 88px minmax(0, 1fr);'));
  assert.ok(mobileCss.includes(':root[data-layout="mobile"] .properties--floating .properties__row dt'));
  // Long labels/values ellipsize or wrap; every cell has the escape hatch.
  const label = declarations(paletteCss, '.properties__group-label');
  assert.equal(label['text-overflow'], 'ellipsis');
  assert.equal(label.overflow, 'hidden');
  assert.equal(label['white-space'], 'nowrap');
  assert.equal(declarations(paletteCss, '.properties__row dt > span')['text-overflow'], 'ellipsis');
  assert.equal(declarations(paletteCss, '.properties__readonly')['overflow-wrap'], 'anywhere');
  assert.equal(declarations(paletteCss, '.properties__row-error')['overflow-wrap'], 'anywhere');
  const hint = declarations(paletteCss, '.properties__hint');
  assert.equal(hint['overflow-wrap'], 'anywhere');
  assert.equal(hint['min-width'], '0');

  // Touch: toggles, fields, colour swatches and palette buttons are >= 22px and
  // opt out of double-tap zoom; the compact sheet grows fields to 30px and the
  // head/toggle to 44px.
  const toggle = declarations(paletteCss, '.properties__group-toggle');
  assert.equal(px(toggle.height), 22);
  assert.equal(toggle['touch-action'], 'manipulation');
  for (const selector of ['.properties__input', '.properties__select']) {
    const rule = declarations(paletteCss, selector);
    assert.ok(px(rule.height) >= 22, `${selector} height`);
    assert.equal(rule['touch-action'], 'manipulation');
    assert.equal(rule['min-width'], '0');
  }
  const trigger = declarations(paletteCss, '.properties .color-field__trigger');
  assert.ok(px(trigger.width) >= 22);
  assert.ok(px(trigger.height) >= 22);
  assert.equal(trigger['touch-action'], 'manipulation');
  for (const selector of ['.properties .palette__head .ui-icon-button', '.properties__topbar .ui-icon-button']) {
    const rule = declarations(paletteCss, selector);
    assert.ok(px(rule.width) >= 22, `${selector} width`);
    assert.ok(px(rule.height) >= 22, `${selector} height`);
  }
  assert.ok(mobileCss.includes(':root[data-layout="mobile"] .properties--floating .properties__input,'));
  assert.ok(mobileCss.includes('height: 30px;'));
  assert.ok(mobileCss.includes(':root[data-layout="mobile"] .properties--floating .properties__group-toggle { height: auto; min-height: 44px; }'));
  assert.ok(mobileCss.includes(':root[data-layout="mobile"] .properties--floating .palette__head .ui-icon-button { width: 44px; height: 44px; }'));

  // Invalid inputs draw the danger border, with focus-visible still winning.
  for (const selector of [".properties__input[aria-invalid='true']", ".properties__select[aria-invalid='true']"]) {
    assert.equal(declarations(paletteCss, selector)['border-color'], 'var(--danger)');
  }
  assert.ok(
    paletteCss.indexOf(".properties__select[aria-invalid='true']")
      < paletteCss.indexOf('.properties__select:focus-visible'),
    'focus styling still overrides the invalid border',
  );
});

test('both components add no CJK/product copy, no new catalog keys, no direct I/O and no status writes', async () => {
  const files = {
    palette: await readModule('components/PropertiesPalette.tsx'),
    rowEditor: await readModule('components/PropertiesRowEditor.tsx'),
    view: await readModule('properties/properties-view.ts'),
    write: await readModule('properties/properties.ts'),
    labels: await readModule('properties/property-labels.ts'),
  };
  for (const [name, source] of Object.entries(files)) {
    assert.doesNotMatch(source, CJK, `${name}: hard-coded CJK`);
    assert.doesNotMatch(stripComments(source), PRODUCT, `${name}: vendor product name`);
    assert.doesNotMatch(stripComments(source), NON_INVOKE_IO, `${name}: direct file/network I/O`);
    assert.doesNotMatch(source, STATUS_WRITE, `${name}: status write`);
    assert.doesNotMatch(stripComments(source), DOM_TOUCH, `${name}: DOM access`);
    assert.doesNotMatch(source, /Math\.random/, `${name}: nondeterministic key/value`);
  }
  // The components and pure models never call an IPC handle directly. The one
  // exception is the existing property-write adapter in `properties.ts`, which
  // must keep exactly one `invoke(PROPERTY_WRITE_COMMAND, { key, value })`
  // call and no other IPC name/payload shape.
  for (const name of ['palette', 'rowEditor', 'view', 'labels']) {
    assert.doesNotMatch(stripComments(files[name]), DIRECT_IO, `${name}: direct invoke`);
  }
  const writeCode = stripComments(files.write);
  assert.equal(
    (writeCode.match(/\binvoke\s*\(/g) ?? []).length,
    1,
    'properties.ts owns the one property-write invoke call',
  );
  assert.equal(
    writeCode.split('await invoke(PROPERTY_WRITE_COMMAND, { key, value })').length - 1,
    1,
    'the only invoke is the two-string property payload on the one command',
  );
  assert.equal(
    writeCode.replace('await invoke(PROPERTY_WRITE_COMMAND, { key, value })', '').match(/\binvoke\s*\(/g),
    null,
    'no second invoke call or alternate command/payload form',
  );
  // The write module owns the IPC name; the components route through the shell.
  assert.equal(files.write.includes(PROPERTY_WRITE_COMMAND), true);
  assert.equal(files.palette.includes('cad_set_selected_property'), false);
  assert.equal(files.rowEditor.includes('cad_set_selected_property'), false);
  assert.ok(files.palette.includes('shell.applySelectedProperty('));

  // Every literal catalog key used by the palette/row editor/labels exists in
  // both locales; the test never pins the total key count.
  const keys = new Set();
  for (const source of [files.palette, files.rowEditor, files.labels]) {
    for (const match of source.matchAll(/\bt\('([^']+)'/g)) keys.add(match[1]);
  }
  assert.ok(keys.size > 20);
  for (const locale of ['zh-CN', 'en']) {
    const catalog = locale === 'zh-CN' ? zh : en;
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} keeps ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is not empty`);
    }
  }
  // The palette adds no vendor-specific edit namespace of its own. The three
  // existing read-only vendor row labels owned by `property-labels.ts` are
  // catalog assets, not new edit keys; every other vendor/autodesk key stays
  // forbidden, including any `*.vendor.*` / `*.autodesk.*` edit namespace.
  const EXISTING_VENDOR_ROW_KEYS = new Set([
    'properties.row.vendor_derived',
    'properties.row.vendor_primitives',
    'properties.row.vendor_revision',
  ]);
  const vendorKeys = [...keys].filter(key => key.includes('vendor'));
  assert.deepEqual([...vendorKeys].sort(), [...EXISTING_VENDOR_ROW_KEYS].sort());
  const dynamicKeys = [...keys].filter(key =>
    !EXISTING_VENDOR_ROW_KEYS.has(key)
    && (key.includes('vendor') || key.includes('autodesk')));
  assert.deepEqual(dynamicKeys, []);
  const editNamespaceKeys = [...keys].filter(key => /(?:^|\.)(?:vendor|autodesk)\./.test(key));
  assert.deepEqual(editNamespaceKeys, []);
});

test('pure models tolerate absent inputs and the palette exposes the current-property boundary copy', async () => {
  const viewSource = await readModule('properties/properties-view.ts');
  const palette = await readModule('components/PropertiesPalette.tsx');
  assert.equal(propertiesView(null, t).kind, 'empty');
  assert.deepEqual(groupPropertyRows(null), []);
  assert.deepEqual(groupPropertyRows(undefined), []);
  assert.deepEqual(groupPropertyRows([]), []);
  const fallback = propertyRowView(row({ key: 'vendor_custom', label: null, value: '7' }), t);
  assert.equal(fallback.label, 'vendor_custom');
  assert.equal(fallback.value, '7');
  // The no-selection current-properties sections use real host projections and
  // state their unmodelled boundary honestly instead of fake rows.
  assert.ok(viewSource.includes('unmodelledNote'));
  assert.ok(palette.includes("t('properties.current.hint')"));
  assert.ok(palette.includes("t('properties.current.view_hint')"));
  assert.ok(palette.includes("t('properties.current.misc_hint')"));
  assert.equal(palette.includes('properties.row.thickness'), false);
  assert.equal(palette.includes('properties.group.plot_style'), false);
  assert.ok(palette.includes("t('properties.selected.unmodelled_note')") || viewSource.includes("t('properties.selected.unmodelled_note')"));
});
