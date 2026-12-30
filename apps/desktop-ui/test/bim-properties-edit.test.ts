// Inline editing of editable BIM Properties instance rows.
//
// The pure model owns the editor choice (bool/enum selects, text/number
// fields, read-only everything else), the transient per-row draft/queued-write
// state and the commit decision — which delegates to the existing
// `properties.ts` contract. The component source contract pins that editable
// rows render real controls, read-only/mixed rows keep their spans, and every
// write goes through `setSelectedProperty(invoke, ...)` with no status write,
// no new IPC and no local I/O. The stylesheet contract pins the row-edit rules
// to the property palette scope.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  EMPTY_BIM_PROPERTY_EDITS,
  bimPropertyAcceptedEntry,
  bimPropertyCommit,
  bimPropertyDraftEntry,
  bimPropertyEditEntry,
  bimPropertyEditView,
  bimPropertyEditor,
  bimPropertyErrorEntry,
  bimPropertyLabel,
  bimPropertyPendingEntry,
  bimPropertyRefusedEntry,
  bimPropertyScope,
  bimPropertyStatusError,
  clearBimPropertyEdit,
  setBimPropertyEdit,
} from '../src/domains/bim/bim-properties-edit.ts';
import {
  PROPERTY_ERRORS,
  propertyCommit,
  propertyEditMessage,
  propertyErrorCode,
  setSelectedProperty,
  validatePropertyValue,
} from '../src/properties/properties.ts';
import { readCatalog, readModule } from './helpers.ts';

function row(overrides = {}) {
  return {
    key: 'bim.pset.0.1',
    label: 'Pset_WallCommon.IsExternal',
    value: 'true',
    group: 'bim',
    mixed: false,
    editable: true,
    kind: 'bool',
    options: [],
    ...overrides,
  };
}

function translator(map = {}) {
  return key => (key in map ? map[key] : key);
}

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function declarations(css, selector) {
  const pattern = new RegExp(`(?:^|\\n)\\s*${escapeRegExp(selector)}\\s*\\{([^}]*)\\}`, 'g');
  const out = {};
  let match;
  while ((match = pattern.exec(css)) !== null) {
    const body = match[1].replace(/\/\*[\s\S]*?\*\//g, '');
    for (const part of body.split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function selectorList(css) {
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  for (const chunk of stripped.split('}')) {
    const brace = chunk.indexOf('{');
    if (brace < 0) continue;
    const head = chunk.slice(0, brace).trim();
    if (head === '' || head.startsWith('@')) continue;
    for (const part of head.split(',')) out.push(part.trim());
  }
  return out;
}

function propertiesBlock(css) {
  const start = css.indexOf('/* Properties');
  const end = css.indexOf('/* Project Browser');
  assert.ok(start >= 0 && end > start, 'the Properties block is delimited in dock.css');
  return css.slice(start, end);
}

test('row labels use the dynamic source name when present and the shared catalog otherwise', () => {
  const t = translator();
  assert.equal(
    bimPropertyLabel(t, row({ label: 'Pset_WallCommon.IsExternal' })),
    'Pset_WallCommon.IsExternal',
  );
  assert.equal(bimPropertyLabel(t, row({ key: 'layer', label: null })), 'properties.row.layer');
  assert.equal(bimPropertyLabel(t, row({ key: 'bim.pset.0.1', label: undefined })), 'bim.pset.0.1');
  assert.equal(bimPropertyLabel(t, row({ key: 'bim.pset.0.1', label: '' })), 'bim.pset.0.1');
});

test('the row editor maps bool/enum to selects, text/number to decimal inputs, and keeps read-only rows as values', () => {
  const t = translator({
    'properties.value.true': 'Yes',
    'properties.value.false': 'No',
  });
  assert.deepEqual(bimPropertyEditor(row({ editable: false, kind: 'text' }), t), { kind: 'value' });
  assert.deepEqual(bimPropertyEditor(row({ editable: true, mixed: true }), t), { kind: 'value' });
  assert.deepEqual(bimPropertyEditor(null, t), { kind: 'value' });
  assert.deepEqual(bimPropertyEditor(row({ kind: 'bool', value: 'true' }), t), {
    kind: 'select',
    choices: [
      { value: 'true', label: 'Yes' },
      { value: 'false', label: 'No' },
    ],
  });
  // A stale bool value stays visible verbatim rather than snapping to an option.
  assert.deepEqual(bimPropertyEditor(row({ kind: 'bool', value: 'maybe' }), t), {
    kind: 'select',
    choices: [
      { value: 'maybe', label: 'maybe' },
      { value: 'true', label: 'Yes' },
      { value: 'false', label: 'No' },
    ],
  });
  assert.deepEqual(
    bimPropertyEditor(row({ kind: 'enum', value: 'WALLS', options: ['0', 'WALLS'] }), t),
    {
      kind: 'select',
      choices: [
        { value: '0', label: '0' },
        { value: 'WALLS', label: 'WALLS' },
      ],
    },
  );
  assert.deepEqual(
    bimPropertyEditor(row({ kind: 'enum', value: 'STALE', options: ['0', 'WALLS'] }), t),
    {
      kind: 'select',
      choices: [
        { value: 'STALE', label: 'STALE' },
        { value: '0', label: '0' },
        { value: 'WALLS', label: 'WALLS' },
      ],
    },
  );
  // An enum without delivered options falls back to the text field.
  assert.deepEqual(
    bimPropertyEditor(row({ kind: 'enum', value: 'x', options: [] }), t),
    { kind: 'text' },
  );
  assert.deepEqual(bimPropertyEditor(row({ kind: 'text', value: 'abc' }), t), { kind: 'text' });
  assert.deepEqual(bimPropertyEditor(row({ kind: 'number', value: '3.5' }), t), { kind: 'text' });
  // An unknown future kind is never guessed into an editor.
  assert.deepEqual(bimPropertyEditor(row({ kind: 'future', editable: true }), t), { kind: 'value' });
});

test('the draft scope tracks the document/selection/row set and ignores host value updates', () => {
  const status = { documentLabel: 'doc.ymodel', selectionKey: 'sel-1' };
  const selection = { count: 1, rows: [{ key: 'bim.pset.0.0' }, { key: 'layer' }] };
  const scope = bimPropertyScope(status, selection);
  assert.equal(typeof scope, 'string');
  assert.equal(bimPropertyScope(status, selection), scope);
  assert.equal(
    bimPropertyScope(status, { count: 1, rows: [{ key: 'bim.pset.0.0' }, { key: 'layer' }] }),
    scope,
  );
  assert.notEqual(bimPropertyScope({ ...status, documentLabel: 'other' }, selection), scope);
  assert.notEqual(bimPropertyScope({ ...status, selectionKey: 'sel-2' }, selection), scope);
  assert.notEqual(bimPropertyScope(status, { count: 2, rows: selection.rows }), scope);
  assert.notEqual(
    bimPropertyScope(status, { count: 1, rows: [{ key: 'bim.pset.0.0' }] }),
    scope,
  );
  assert.equal(typeof bimPropertyScope(null, null), 'string');
  assert.equal(typeof bimPropertyScope({}, {}), 'string');
});

test('only property/popup/param status errors attach to an inline row refusal', () => {
  assert.equal(bimPropertyStatusError(null), null);
  assert.equal(bimPropertyStatusError(undefined), null);
  assert.equal(bimPropertyStatusError(''), null);
  assert.equal(bimPropertyStatusError('command failed'), null);
  assert.equal(
    bimPropertyStatusError('property.bim_conflict: two objects disagree'),
    'property.bim_conflict',
  );
  assert.equal(
    bimPropertyStatusError('property.bim_too_long: over budget'),
    'property.bim_too_long',
  );
  assert.equal(bimPropertyStatusError(new Error('popup.modal_open')), 'popup.modal_open');
  assert.equal(bimPropertyStatusError('param.unknown_name'), 'param.unknown_name');
});

test('drafts stay local per row, drop on a moved host value, and clear on cancel', () => {
  const editable = row({ kind: 'text', value: 'old', label: 'Pset.Name' });
  const scope = 'scope-1';
  assert.deepEqual(
    bimPropertyEditView(EMPTY_BIM_PROPERTY_EDITS, editable, scope, null),
    { draft: null, pending: false, error: null },
  );
  const entry = bimPropertyDraftEntry(scope, editable, 'new');
  const state = setBimPropertyEdit(EMPTY_BIM_PROPERTY_EDITS, editable.key, entry);
  assert.equal(bimPropertyEditEntry(state, editable.key, scope), entry);
  assert.equal(bimPropertyEditEntry(state, editable.key, 'other-scope'), undefined);
  assert.equal(bimPropertyEditEntry(state, 'missing', scope), undefined);
  assert.deepEqual(
    bimPropertyEditView(state, editable, scope, null),
    { draft: 'new', pending: false, error: null },
  );
  // The host truth moved underneath the unsent draft: the draft is ignored.
  assert.deepEqual(
    bimPropertyEditView(state, { ...editable, value: 'host2' }, scope, null),
    { draft: null, pending: false, error: null },
  );
  // Another selection scope never sees this row's draft.
  assert.deepEqual(
    bimPropertyEditView(state, editable, 'other-scope', null),
    { draft: null, pending: false, error: null },
  );
  // Clearing removes the entry without touching other rows.
  assert.equal(Object.keys(EMPTY_BIM_PROPERTY_EDITS).length, 0);
  assert.equal(clearBimPropertyEdit(state, editable.key).hasOwnProperty?.(editable.key), false);
  assert.deepEqual(clearBimPropertyEdit(state, editable.key), {});
  assert.equal(clearBimPropertyEdit(EMPTY_BIM_PROPERTY_EDITS, 'missing'), EMPTY_BIM_PROPERTY_EDITS);
  assert.equal(state[editable.key], entry, 'the previous state is not mutated');
});

test('invalid, pending, accepted and refused entries follow the host-echo contract', () => {
  const editable = row({ kind: 'text', value: 'old', label: 'Pset.Name' });
  const scope = 'scope-1';

  const invalid = bimPropertyErrorEntry(scope, editable, '', 'property.invalid_value');
  assert.deepEqual(
    bimPropertyEditView(
      setBimPropertyEdit(EMPTY_BIM_PROPERTY_EDITS, editable.key, invalid),
      editable,
      scope,
      null,
    ),
    { draft: '', pending: false, error: 'property.invalid_value' },
  );

  const pending = bimPropertyPendingEntry(scope, editable, 'new', 'property.other');
  const pendingState = setBimPropertyEdit(EMPTY_BIM_PROPERTY_EDITS, editable.key, pending);
  // While the invoke is in flight the typed draft stays visible and disabled;
  // the same old status error is not a fresh refusal.
  assert.deepEqual(
    bimPropertyEditView(pendingState, editable, scope, null),
    { draft: 'new', pending: true, error: null },
  );
  assert.deepEqual(
    bimPropertyEditView(pendingState, editable, scope, 'property.other'),
    { draft: 'new', pending: true, error: null },
  );
  // A fresh status refusal restores the attempted text with its code.
  assert.deepEqual(
    bimPropertyEditView(pendingState, editable, scope, 'property.bim_conflict'),
    { draft: 'new', pending: false, error: 'property.bim_conflict' },
  );
  // The host echo wins over any pending/stale state.
  assert.deepEqual(
    bimPropertyEditView(pendingState, { ...editable, value: 'new' }, scope, 'property.bim_conflict'),
    { draft: null, pending: false, error: null },
  );

  const accepted = bimPropertyAcceptedEntry(pending);
  const acceptedState = setBimPropertyEdit(EMPTY_BIM_PROPERTY_EDITS, editable.key, accepted);
  // Accepted clears the draft: the old host value shows until the next push.
  assert.deepEqual(
    bimPropertyEditView(acceptedState, editable, scope, null),
    { draft: null, pending: false, error: null },
  );
  assert.deepEqual(
    bimPropertyEditView(acceptedState, { ...editable, value: 'new' }, scope, null),
    { draft: null, pending: false, error: null },
  );

  const refused = bimPropertyRefusedEntry(pending, 'property.bim_too_long');
  assert.deepEqual(
    bimPropertyEditView(
      setBimPropertyEdit(EMPTY_BIM_PROPERTY_EDITS, editable.key, refused),
      editable,
      scope,
      null,
    ),
    { draft: 'new', pending: false, error: 'property.bim_too_long' },
  );
});

test('bimPropertyCommit delegates to propertyCommit and keeps mixed rows read-only', () => {
  const textRow = row({ kind: 'text', editable: true, value: 'old', options: [], mixed: false });
  assert.deepEqual(bimPropertyCommit(textRow, null), { kind: 'skip', reason: 'untouched' });
  assert.deepEqual(bimPropertyCommit(textRow, undefined), { kind: 'skip', reason: 'untouched' });
  assert.deepEqual(bimPropertyCommit(textRow, 'old'), { kind: 'skip', reason: 'unchanged' });
  assert.deepEqual(bimPropertyCommit(textRow, 'new'), {
    kind: 'send',
    key: textRow.key,
    value: 'new',
  });
  assert.deepEqual(bimPropertyCommit(textRow, ''), {
    kind: 'invalid',
    code: PROPERTY_ERRORS.invalidValue,
  });
  assert.deepEqual(bimPropertyCommit(row({ editable: false }), 'new'), {
    kind: 'skip',
    reason: 'read_only',
  });
  assert.deepEqual(bimPropertyCommit(row({ editable: true, mixed: true }), 'new'), {
    kind: 'skip',
    reason: 'read_only',
  });
  const layerRow = row({ key: 'layer', kind: 'enum', value: '0', options: ['0', 'WALLS'] });
  assert.deepEqual(bimPropertyCommit(layerRow, 'WALLS'), {
    kind: 'send',
    key: 'layer',
    value: 'WALLS',
  });
  assert.deepEqual(bimPropertyCommit(layerRow, 'UNKNOWN'), {
    kind: 'invalid',
    code: PROPERTY_ERRORS.unknownLayer,
  });
});

test('the shared property contract keeps its existing commit/error semantics for dynamic BIM keys', () => {
  const commitRow = {
    key: 'bim.pset.2.7',
    editable: true,
    mixed: false,
    rawValue: '200',
    options: [],
  };
  assert.deepEqual(propertyCommit(commitRow, '250'), {
    kind: 'send',
    key: 'bim.pset.2.7',
    value: '250',
  });
  assert.deepEqual(propertyCommit(commitRow, '200'), { kind: 'skip', reason: 'unchanged' });
  assert.deepEqual(propertyCommit(commitRow, null), { kind: 'skip', reason: 'untouched' });
  assert.deepEqual(propertyCommit(commitRow, ''), {
    kind: 'invalid',
    code: PROPERTY_ERRORS.invalidValue,
  });
  assert.deepEqual(
    propertyCommit({ ...commitRow, editable: false }, '250'),
    { kind: 'skip', reason: 'read_only' },
  );
  assert.equal(validatePropertyValue('bim.pset.2.7', '3.5 m'), null);
  assert.equal(validatePropertyValue('bim.pset.2.7', ''), PROPERTY_ERRORS.invalidValue);
  assert.equal(validatePropertyValue('layer', 'missing', ['0']), PROPERTY_ERRORS.unknownLayer);
  assert.equal(propertyErrorCode('property.bim_conflict: nope'), 'property.bim_conflict');
  assert.equal(propertyErrorCode(new Error('popup.modal_open')), 'popup.modal_open');
});

test('setSelectedProperty queues exactly the two-string payload on the one IPC and normalizes refusals', async () => {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    return { accepted: true };
  };
  assert.deepEqual(await setSelectedProperty(invoke, 'bim.pset.0.1', '3.5'), { kind: 'accepted' });
  assert.deepEqual(calls, [{
    command: 'cad_set_selected_property',
    args: { key: 'bim.pset.0.1', value: '3.5' },
  }]);
  assert.deepEqual(
    await setSelectedProperty(async () => ({ accepted: false }), 'k', 'v'),
    { kind: 'refused', code: PROPERTY_ERRORS.invalidValue },
  );
  assert.deepEqual(
    await setSelectedProperty(async () => null, 'k', 'v'),
    { kind: 'refused', code: PROPERTY_ERRORS.invalidValue },
  );
  assert.deepEqual(
    await setSelectedProperty(async () => {
      throw Error('property.bim_conflict: two objects disagree');
    }, 'k', 'v'),
    { kind: 'refused', code: 'property.bim_conflict' },
  );
  assert.deepEqual(
    await setSelectedProperty(async () => {
      throw Error('popup.modal_open');
    }, 'k', 'v'),
    { kind: 'refused', code: 'popup.modal_open' },
  );
  assert.deepEqual(
    await setSelectedProperty(async () => {
      throw Error('something odd');
    }, 'k', 'v'),
    { kind: 'refused', code: 'Error: something odd' },
  );
});

test('property refusals map to existing localized properties.edit keys in both locales', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    const t = key => (key in catalog ? catalog[key] : key);
    const conflict = propertyEditMessage('property.bim_conflict', t);
    assert.equal(conflict.code, 'property.bim_conflict');
    assert.equal(conflict.text, catalog['properties.edit.bim_conflict'], locale);
    assert.notEqual(conflict.text, 'property.bim_conflict');
    assert.equal(
      propertyEditMessage('property.bim_too_long', t).text,
      catalog['properties.edit.bim_too_long'],
    );
    assert.equal(
      propertyEditMessage('property.invalid_value', t).text,
      catalog['properties.edit.invalid_value'],
    );
    assert.equal(
      propertyEditMessage('property.unsupported_key', t).text,
      catalog['properties.edit.unsupported_key'],
    );
    const fallback = propertyEditMessage('property.future_unknown', t);
    assert.equal(fallback.code, 'property.future_unknown');
    assert.equal(fallback.text, catalog['properties.edit.failed']);
    for (const key of [
      'properties.edit.pending',
      'properties.value.edit',
      'properties.value.true',
      'properties.value.false',
      'bim.dock.properties.mixed',
    ]) {
      assert.equal(typeof catalog[key], 'string', `${locale} ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key}`);
    }
  }
});

test('BimPropertiesBody renders editable rows as controls and preserves read-only spans', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  const model = await readModule('domains/bim/bim-properties-edit.ts');

  // Editable row path: editor choice, select for bool/options, decimal text
  // input for text/number, inline alert, pending/disabled and aria wiring.
  assert.ok(source.includes('const editor = bimPropertyEditor(row, t)'));
  assert.ok(source.includes("if (editor.kind === 'value')"));
  assert.ok(source.includes("{editor.kind === 'select' ? ("));
  assert.ok(source.includes('<select'));
  assert.ok(source.includes('<input'));
  assert.ok(source.includes('type="text"'));
  assert.ok(source.includes('inputMode="decimal"'));
  assert.ok(source.includes('bim-dock__row-edit-field'));
  assert.ok(source.includes('bim-dock__row-edit-error'));
  assert.ok(source.includes('role="alert"'));
  assert.ok(source.includes('disabled={view.pending}'));
  assert.ok(source.includes("view.pending ? 'is-pending' : ''"));
  assert.ok(source.includes('aria-label={editLabel}'));
  assert.ok(source.includes('aria-invalid={view.error !== null ? true : undefined}'));
  assert.ok(source.includes('placeholder={display}'));
  assert.ok(source.includes('const psetLabel = psetParameterLabel(row, pset)'));
  assert.ok(source.includes(
    'const display = psetLabel.display !== null && psetLabel.display !== \'\'',
  ));
  assert.ok(source.includes('const title = pset === null ? undefined : (psetLabel.full ?? undefined)'));
  assert.ok(source.includes('title={title}>{display}</label>'));
  assert.ok(source.includes('title={title}>{display}</span>'));
  assert.ok(source.includes("t('properties.value.edit', { property: label })"));
  assert.ok(source.includes("t('properties.edit.pending')"));
  assert.ok(source.includes('onBlur={() => blurRow(row)}'));
  assert.ok(source.includes("event.key === 'Enter'"));
  assert.ok(source.includes("event.key === 'Escape'"));
  assert.ok(source.includes('cancelRow(row)'));
  assert.ok(source.includes('propertyEditMessage(view.error, t)'));
  assert.ok(source.includes('title={message.code}'));
  assert.ok(source.includes('{message.text}'));

  // Read-only / mixed row path stays the existing span with the empty marker.
  assert.ok(source.includes('const value = selectionValue(row)'));
  assert.ok(source.includes("'bim-dock__row-value',"));
  assert.ok(source.includes('value === EMPTY_VALUE ? \'is-empty\' : \'\''));
  assert.ok(source.includes('className="bim-dock__row-label"'));
  assert.ok(source.includes("row.mixed ? t('bim.dock.properties.mixed') : (row.value ?? undefined)"));

  // Every write goes through the one existing selected-property channel and
  // the shared commit contract; acceptance waits for the host push.
  assert.ok(source.includes("import { invoke } from '../../host/invoke.ts'"));
  assert.ok(source.includes('setSelectedProperty(invoke, check.key, check.value)'));
  assert.ok(source.includes('bimPropertyCommit(row, draft)'));
  assert.ok(source.includes("check.kind === 'skip'"));
  assert.ok(source.includes("check.reason === 'unchanged' || check.reason === 'read_only'"));
  assert.ok(source.includes("check.kind === 'invalid'"));
  assert.ok(source.includes("result.kind === 'refused'"));
  assert.ok(source.includes('bimPropertyRefusedEntry(latest, result.code)'));
  assert.ok(source.includes('bimPropertyAcceptedEntry(latest)'));
  assert.ok(source.includes('bimPropertyPendingEntry(selectionScope, row, check.value, statusError)'));
  assert.ok(source.includes('clearBimPropertyEdit(rowEditsRef.current, key)'));

  // No status write, no raw IPC name, no local I/O, no effects, no product names.
  assert.doesNotMatch(source, /shell\.status\s*=/);
  assert.equal(source.includes('cad_set_selected_property'), false);
  assert.doesNotMatch(source, /invoke\(/);
  assert.doesNotMatch(source, /useEffect|useReducer/);
  assert.doesNotMatch(source, /localStorage|sessionStorage/);
  assert.doesNotMatch(source, /document\.|window\./);
  for (const text of [source, model]) {
    assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    assert.doesNotMatch(text, /Autodesk|Revit|RVT|AutoCAD/i);
    assert.doesNotMatch(text, /fetch\(|readFile|writeFile|XMLHttpRequest/);
    assert.doesNotMatch(text, /shell\.status\s*=/);
  }

  // The pure model owns the editor/draft/view helpers and reuses properties.ts.
  assert.ok(model.includes("from '../../properties/properties.ts'"));
  assert.ok(model.includes('propertyCommit('));
  assert.ok(model.includes('propertyErrorCode('));
  assert.ok(model.includes('function bimPropertyEditor'));
  assert.ok(model.includes('function bimPropertyEditView'));
  assert.ok(model.includes('function bimPropertyCommit'));
  assert.doesNotMatch(model, /setSelectedProperty\(/);
  assert.doesNotMatch(model, /invoke\s*\(/);
  assert.doesNotMatch(model, /from ['"]react['"]|useState|useEffect/);
  assert.doesNotMatch(model, /document\.|window\./);
  assert.equal(model.includes('cad_set_selected_property'), false);
});

test('inline edit copy and keys are existing catalog entries', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  const keys = [...new Set(
    [...source.matchAll(/t\('([^']+)'/g)].map(match => match[1]),
  )];
  assert.ok(keys.includes('properties.value.edit'));
  assert.ok(keys.includes('properties.edit.pending'));
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} keeps ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is not empty`);
    }
  }
});

test('editable row styles are scoped to the BIM property palette row-edit classes', async () => {
  const css = await readModule('domains/bim/dock.css');
  const props = propertiesBlock(css);

  const edit = declarations(props, '.bim-dock__row-edit');
  assert.equal(edit.display, 'flex');
  assert.equal(edit['flex-direction'], 'column');
  assert.equal(edit['align-items'], 'stretch');
  assert.equal(edit['min-width'], '0');

  const field = declarations(props, '.bim-dock__row-edit-field');
  assert.equal(field.width, '100%');
  assert.equal(field['min-width'], '0');
  assert.equal(field.height, '20px');
  assert.equal(field['border-radius'], '2px');
  assert.equal(field.color, 'var(--bim-dock-ink)');
  assert.equal(field['font-size'], '11px');

  const invalid = declarations(props, '.bim-dock__row-edit-field[aria-invalid="true"]');
  assert.equal(invalid['border-color'], 'var(--danger)');

  const error = declarations(props, '.bim-dock__row-edit-error');
  assert.equal(error.margin, '0');
  assert.equal(error.color, 'var(--danger)');
  assert.equal(error['font-size'], '10px');

  // Hover, focus and disabled/pending treatments exist and stay inside scope.
  assert.match(props, /\.bim-dock__row-edit-field:hover/);
  assert.match(props, /\.bim-dock__row-edit-field:focus-visible/);
  assert.match(props, /\.bim-dock__row-edit-field:disabled/);
  assert.match(props, /\.bim-dock__row-edit\.is-pending \.bim-dock__row-edit-field/);

  const editSelectors = selectorList(props).filter(selector => selector.includes('row-edit'));
  assert.ok(editSelectors.length >= 6, 'the row-edit rules are parsed');
  for (const selector of editSelectors) {
    assert.ok(selector.startsWith('.bim-dock__row-edit'), `scoped selector: ${selector}`);
  }
  assert.equal(/(?:Autodesk|Revit|RVT|AutoCAD)/i.test(props), false);
  assert.equal(/url\(\s*["']?https?:/.test(props), false);
});
