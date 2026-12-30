// BIM Properties palette audit: PSet grouping/folding/prefix stripping,
// editable instance-row commits (Enter/blur/Escape, pending, inline alert,
// draft scope), Type Selector states (empty/mixed/no type/disabled), type
// parameter editing (input/update/invalid/draft cleanup), ARIA/title/touch/
// narrow-tray CSS, honest empty/no-document fallbacks, key closure over both
// catalogs, and the no-status-write / no-I/O / no-CJK / no-product-name
// boundaries. Source-level like the sibling properties suites: no DOM or CSS
// engine is loaded, and every rule is pinned against the real sources.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  EMPTY_BIM_PSET_COLLAPSED,
  bimPsetIsCollapsed,
  bimPsetSectionId,
  bimPsetToggleCollapsed,
  groupBimPsetRows,
  psetParameterLabel,
} from '../src/domains/bim/properties-groups.ts';
import {
  EMPTY_BIM_PROPERTY_EDITS,
  bimPropertyCommit,
  bimPropertyDraftEntry,
  bimPropertyEditView,
  bimPropertyEditor,
  bimPropertyPendingEntry,
  bimPropertyScope,
  bimPropertyStatusError,
  setBimPropertyEdit,
} from '../src/domains/bim/bim-properties-edit.ts';
import {
  EMPTY_TYPE_PARAMETER_DRAFTS,
  TYPE_PARAMETER_INVALID_KEY,
  typeParameterDraft,
  typeParameterDraftInput,
  typeParameterEdit,
  typeParameterEditCommand,
  typePropertyInfo,
  typePropertyKey,
} from '../src/domains/bim/properties-type-model.ts';
import {
  typeSelectorCommand,
  typeSelectorCurrentValue,
  typeSelectorOptions,
  typeSelectorSelection,
  typeSelectorValue,
} from '../src/domains/bim/type-selector-model.ts';
import { readCatalog, readModule } from './helpers.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /Autodesk|Revit|RVT|AutoCAD/i;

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

function translator(map = {}) {
  return key => (key in map ? map[key] : key);
}

function propertyRow(overrides = {}) {
  return {
    key: 'bim.pset.0.0',
    label: 'Pset_A.Width',
    value: '200',
    group: 'bim',
    mixed: false,
    editable: true,
    kind: 'number',
    options: [],
    ...overrides,
  };
}

test('pset folding controls only the rendered list and every row label keeps a full tooltip', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');

  // The toggle points at the list id only while that list is rendered; a
  // collapsed pset unmounts its rows, so a bare aria-controls would dangle.
  assert.ok(source.includes('aria-controls={collapsed ? undefined : listId}'));
  assert.equal(source.includes('aria-controls={listId}'), false);
  const toggleAt = source.indexOf('aria-controls={collapsed ? undefined : listId}');
  const collapsedAt = source.indexOf('collapsed ? null : (');
  const listAt = source.indexOf('<ul className="bim-dock__pset-rows" id={listId}>');
  assert.ok(toggleAt > 0 && collapsedAt > toggleAt && listAt > collapsedAt);
  assert.equal(/hidden\s*=/.test(source), false, 'collapsed rows are unrendered, not hidden');

  // The visible pset row drops the prefix while title keeps the full source
  // name; non-pset rows now carry the catalog/source label as their tooltip too.
  assert.ok(source.includes('const title = psetLabel.full ?? label;'));
  assert.ok(source.includes('title={title}>{display}</label>'));
  assert.ok(source.includes('title={title}>{display}</span>'));
  assert.ok(source.includes("const label = bimPropertyLabel(t, row)"));
  assert.ok(source.includes(
    'const display = psetLabel.display !== null && psetLabel.display !== \'\'',
  ));
  // The pset heading is source data, never a catalog key, and folding stays local.
  assert.equal(/t\([^)]*block\.pset/.test(source), false);
  assert.equal(/bim\.dock\.properties\.[a-z_]*pset/.test(source), false);
  assert.equal(/localStorage|sessionStorage/.test(source), false);
});

test('pset grouping, collapse keys, ids and prefix stripping stay pure and scoped', () => {
  const rows = [
    propertyRow({ key: 'bim.pset.0.0', label: 'Pset.A' }),
    propertyRow({ key: 'plain', label: null }),
    propertyRow({ key: 'bim.pset.0.1', label: 'Other.B' }),
  ];
  const groups = groupBimPsetRows(rows);
  assert.deepEqual(groups.map(group => group.blocks.map(block => block.pset)),
    [['Pset', null, 'Other']]);
  assert.equal(groups[0].blocks[0].rows[0], rows[0], 'host rows are returned by reference');
  assert.deepEqual(groupBimPsetRows([]), []);

  // Fold state defaults to expanded, is scoped to (group, pset) and toggles back.
  let state = EMPTY_BIM_PSET_COLLAPSED;
  assert.equal(bimPsetIsCollapsed(state, 'bim', 'Pset'), false);
  state = bimPsetToggleCollapsed(state, 'bim', 'Pset');
  assert.equal(bimPsetIsCollapsed(state, 'bim', 'Pset'), true);
  assert.equal(bimPsetIsCollapsed(state, 'entity', 'Pset'), false);
  state = bimPsetToggleCollapsed(state, 'bim', 'Pset');
  assert.equal(bimPsetIsCollapsed(state, 'bim', 'Pset'), false);

  // List ids are id-safe and distinct for punctuation-heavy names.
  const id = bimPsetSectionId('bim', 'Pset "A"', 0);
  assert.match(id, /^[A-Za-z0-9_-]+$/);
  assert.notEqual(bimPsetSectionId('bim', 'Pset A', 0), bimPsetSectionId('bim', 'Pset-A', 0));
  assert.notEqual(bimPsetSectionId('bim', 'Pset', 0), bimPsetSectionId('bim', 'Pset', 1));

  // Only the owning prefix is removed; other sets and missing labels stay whole.
  assert.deepEqual(psetParameterLabel({ label: 'Pset.A.B' }, 'Pset'),
    { display: 'A.B', full: 'Pset.A.B' });
  assert.deepEqual(psetParameterLabel({ label: 'Other.A' }, 'Pset'),
    { display: 'Other.A', full: 'Other.A' });
  assert.deepEqual(psetParameterLabel({ label: 'NoDot' }, 'Pset'),
    { display: 'NoDot', full: 'NoDot' });
  assert.deepEqual(psetParameterLabel({}, 'Pset'), { display: null, full: null });
});

test('editable rows keep Enter/blur/Escape, pending and inline alert wiring; mixed rows stay read-only', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  const t = translator();

  // Mixed rows never get an editor and never commit, even if the host marked
  // them editable; a moved host value drops the draft in the pure model.
  const mixed = propertyRow({ mixed: true, value: null, editable: true, kind: 'text' });
  assert.deepEqual(bimPropertyEditor(mixed, t), { kind: 'value' });
  assert.deepEqual(bimPropertyCommit(mixed, 'x'), { kind: 'skip', reason: 'read_only' });
  const editable = propertyRow({ kind: 'text', value: 'old', label: 'Pset.Name' });
  const pending = bimPropertyPendingEntry('scope', editable, 'new', null);
  const pendingState = setBimPropertyEdit(EMPTY_BIM_PROPERTY_EDITS, editable.key, pending);
  assert.deepEqual(bimPropertyEditView(pendingState, editable, 'scope', null),
    { draft: 'new', pending: true, error: null });

  // The component wiring: one commit channel, pending disables the field, the
  // alert is linked to the field, and mixed rows render no typed control value.
  assert.ok(source.includes('onBlur={() => blurRow(row)}'));
  assert.ok(source.includes("if (event.nativeEvent.isComposing || event.keyCode === 229) return;"));
  assert.ok(source.includes("if (event.key === 'Escape')"));
  assert.ok(source.includes('cancelRow(row)'));
  assert.ok(source.includes("if (event.key === 'Enter')"));
  assert.ok(source.includes('void submitRow(row);'));
  assert.ok(source.includes('disabled={view.pending}'));
  assert.ok(source.includes("view.pending ? 'is-pending' : ''"));
  assert.ok(source.includes('aria-busy={view.pending ? true : undefined}'));
  assert.ok(source.includes('aria-invalid={view.error !== null ? true : undefined}'));
  assert.ok(source.includes('aria-describedby={errorId}'));
  assert.ok(source.includes('id={errorId}'));
  assert.ok(source.includes('role="alert"'));
  assert.ok(source.includes('title={message.code}'));
  assert.ok(source.includes('propertyEditMessage(view.error, t)'));
  assert.ok(source.includes('row.mixed ? \'\' : row.value ?? \'\''));
  assert.ok(source.includes('setSelectedProperty(invoke, check.key, check.value)'));
  assert.ok(source.includes("check.reason === 'unchanged' || check.reason === 'read_only'"));
  assert.ok(source.includes('if (view.pending) return;'));
  assert.ok(source.includes('if (view.pending || view.error !== null) return;'));
});

test('the draft scope follows the selection identity and ignores host value echo', () => {
  const status = { documentLabel: 'doc.ymodel', selectionKey: 'sel-1' };
  const selection = { count: 1, rows: [{ key: 'bim.pset.0.0' }] };
  const scope = bimPropertyScope(status, selection);
  const editable = propertyRow({ kind: 'text', value: 'old' });
  const state = setBimPropertyEdit(
    EMPTY_BIM_PROPERTY_EDITS,
    editable.key,
    bimPropertyDraftEntry(scope, editable, 'new'),
  );
  assert.deepEqual(bimPropertyEditView(state, editable, scope, null),
    { draft: 'new', pending: false, error: null });
  assert.deepEqual(bimPropertyEditView(state, editable, 'other-scope', null),
    { draft: null, pending: false, error: null });
  assert.deepEqual(bimPropertyEditView(state, { ...editable, value: 'host2' }, scope, null),
    { draft: null, pending: false, error: null });
  assert.notEqual(bimPropertyScope({ ...status, selectionKey: 'sel-2' }, selection), scope);
  assert.notEqual(bimPropertyScope({ ...status, documentLabel: 'other' }, selection), scope);
  assert.notEqual(
    bimPropertyScope(status, { count: 2, rows: selection.rows }),
    scope,
  );
  assert.equal(typeof bimPropertyScope(null, null), 'string');
  // Only property-channel status errors attach to a row.
  assert.equal(bimPropertyStatusError('property.invalid_value: x'), 'property.invalid_value');
  assert.equal(bimPropertyStatusError('popup.modal_open'), 'popup.modal_open');
  assert.equal(bimPropertyStatusError('param.unknown_name'), 'param.unknown_name');
  assert.equal(bimPropertyStatusError('command failed'), null);
  assert.equal(bimPropertyStatusError(null), null);
});

test('Type Selector covers no type, mixed, no options and admission-gated SETTYPE', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  const options = typeSelectorOptions([
    { name: 'Walls', types: [{ name: 'Type 1' }, { name: 'Type 2' }] },
  ]);
  assert.equal(options.length, 2);
  // No type / mixed selection (the component passes null): empty placeholder.
  assert.equal(typeSelectorCurrentValue(null, options), '');
  assert.equal(typeSelectorCurrentValue('', options), '');
  assert.equal(typeSelectorCurrentValue('Unknown', options), '');
  assert.equal(typeSelectorCurrentValue('Type 1', options), typeSelectorValue('Walls', 'Type 1'));
  assert.equal(typeSelectorSelection('', options), null);
  assert.equal(typeSelectorCommand('', 'Type 1'), null);
  assert.deepEqual(typeSelectorOptions(undefined), []);

  // The select is disabled when empty, when no options exist, or when no
  // option's real SETTYPE line is admitted; a pick always re-validates.
  assert.ok(source.includes('const typeDisabled = empty'));
  assert.ok(source.includes('|| options.length === 0'));
  assert.ok(source.includes('|| !options.some(option => {'));
  assert.ok(source.includes('command !== null && shell.canCommand(command)'));
  assert.ok(source.includes('if (disabled) return;'));
  assert.ok(source.includes('const selection = typeSelectorSelection(event.currentTarget.value, options);'));
  assert.ok(source.includes('if (selection === null) return;'));
  assert.ok(source.includes('const command = typeSelectorCommand(selection.family, selection.type);'));
  assert.ok(source.includes('if (command === null) return;'));
  assert.ok(source.includes('shell.runCommand(command);'));
  assert.ok(source.includes('const value = typeSelectorCurrentValue(currentTypeLabel, options);'));
  assert.ok(source.includes('value={value}'));
  assert.ok(source.includes('disabled={disabled}'));
  assert.ok(source.includes('aria-describedby="bim-dock-type-pending"'));
  assert.ok(source.includes('id="bim-dock-type-pending"'));
  assert.ok(source.includes('typeSelectorOptions(bimFamiliesOf(shell.status))'));
  assert.ok(source.includes('&& !typeRow.mixed'));
});

test('type parameter edits dispatch only admitted FAMILYTYPEEDIT, mark invalid input and clear stale drafts', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  const info = typePropertyInfo(
    [{ name: 'Fam', types: [{ name: 'T', parameters: [{ group: 'P', name: 'Width', value: '10' }] }] }],
    'T',
    { empty: false, mixed: false },
  );
  assert.ok(info !== null);
  const width = info.parameters[0];
  const height = { group: 'P', name: 'Height', value: '20' };

  // Input/update/invalid via the real FAMILYTYPEEDIT command builder.
  assert.deepEqual(typeParameterEdit(info, width, undefined),
    { value: '10', command: null, invalid: false });
  assert.equal(typeParameterEdit(info, width, '12').command, 'FAMILYTYPEEDIT Fam T Width 12');
  assert.equal(typeParameterEdit(info, width, '12').invalid, false);
  assert.equal(typeParameterEditCommand(info, width, '10'), null);
  const bad = typeParameterEdit(info, width, 'bad\u0000');
  assert.equal(bad.command, null);
  assert.equal(bad.invalid, true);

  // Typing exactly the host value drops the draft instead of storing a no-op
  // override; any other value is stored in the current type scope.
  const key = typePropertyKey(info);
  let drafts = EMPTY_TYPE_PARAMETER_DRAFTS;
  drafts = typeParameterDraftInput(drafts, key, width, '10');
  assert.equal(typeParameterDraft(drafts, key, 'Width'), undefined);
  drafts = typeParameterDraftInput(drafts, key, width, '12');
  assert.equal(typeParameterDraft(drafts, key, 'Width'), '12');
  drafts = typeParameterDraftInput(drafts, key, height, '25');
  assert.equal(typeParameterDraft(drafts, key, 'Width'), '12');
  assert.equal(typeParameterDraft(drafts, key, 'Height'), '25');
  drafts = typeParameterDraftInput(drafts, key, width, '10');
  assert.equal(typeParameterDraft(drafts, key, 'Width'), undefined);
  assert.equal(typeParameterDraft(drafts, key, 'Height'), '25');
  // Another selected type never sees the old drafts and resets the map.
  const other = typeParameterDraftInput(drafts, 'other-type', height, '30');
  assert.equal(typeParameterDraft(other, 'other-type', 'Height'), '30');
  assert.equal(typeParameterDraft(other, key, 'Height'), undefined);

  // The component gates Update on admission, keeps the draft on refusal,
  // supports Enter/Escape, and shows the invalid value alert.
  assert.match(
    source,
    /const canApply = edit\.command !== null\s*&& shell\.canCommand\(edit\.command\);/,
  );
  assert.ok(source.includes('disabled={!canApply}'));
  assert.ok(source.includes('if (edit.command === null || !shell.canCommand(edit.command)) return;'));
  assert.ok(source.includes('shell.runCommand(edit.command)'));
  assert.ok(source.includes('setDraftState(current => typeParameterDraftInput('));
  assert.ok(source.includes('setDraftState(current => clearTypeParameterDraft('));
  assert.ok(source.includes('if (event.key === \'Escape\')'));
  assert.ok(source.includes('if (event.key === \'Enter\')'));
  assert.ok(source.includes('apply();'));
  assert.ok(source.includes('aria-invalid={edit.invalid}'));
  assert.ok(source.includes('t(TYPE_PARAMETER_INVALID_KEY)'));
  assert.ok(source.includes('className="bim-dock__type-param-error"'));
  assert.ok(source.includes('const typeParameterInvalid = typeInfo !== null && typeInfo.parameters.some(parameter => {'));
  assert.ok(source.includes('const draft = typeParameterDraft(draftState, typeKey, parameter.name)'));
});

test('empty selection, empty rows and a missing document stay honest fallbacks', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  assert.ok(source.includes('const selection = (shell.status?.selection ?? null) as CadSelection | null;'));
  assert.ok(source.includes('const empty = selection === null || selection.empty || selection.count === 0;'));
  assert.ok(source.includes('const groups = empty ? [] : groupBimPsetRows(groupSelectionRows(selection.rows));'));
  assert.ok(source.includes("t('bim.dock.properties.no_selection')"));
  assert.ok(source.includes("t('bim.dock.properties.no_rows')"));
  assert.ok(source.includes("t('bim.dock.properties.type_pending')"));
  assert.ok(source.includes('const typeInfo = typePropertyInfo('));
  assert.ok(source.includes('{ empty, mixed: typeRow?.mixed === true },'));
  assert.ok(source.includes('bimFamiliesOf(shell.status)'));
  assert.ok(source.includes('const typeDisabled = empty'));

  // The pure models tolerate absent status/selection/families.
  assert.equal(typePropertyInfo(undefined, null, { empty: true, mixed: false }), null);
  assert.equal(typePropertyInfo([], 'T', { empty: false, mixed: true }), null);
  assert.deepEqual(typeSelectorOptions(undefined), []);
  assert.equal(typeof bimPropertyScope(null, null), 'string');
  assert.equal(typeof bimPropertyScope({}, {}), 'string');
  assert.deepEqual(bimPropertyEditView(EMPTY_BIM_PROPERTY_EDITS, propertyRow(), 'scope', null),
    { draft: null, pending: false, error: null });
});

test('no status write, no I/O, no CJK and no product names in the property sources', async () => {
  const files = [
    'domains/bim/properties-body.tsx',
    'domains/bim/properties-groups.ts',
    'domains/bim/bim-properties-edit.ts',
    'domains/bim/properties-type-model.ts',
    'domains/bim/type-selector-model.ts',
  ];
  for (const file of files) {
    const text = await readModule(file);
    assert.doesNotMatch(text, CJK, `${file} has no CJK`);
    assert.doesNotMatch(text, PRODUCT, `${file} names no vendor product`);
    assert.doesNotMatch(text, /shell\.status\s*=/, `${file} writes no status`);
    assert.doesNotMatch(text, /localStorage|sessionStorage/, `${file} persists nothing`);
    assert.doesNotMatch(text, /fetch\(|XMLHttpRequest|readFile\(|writeFile\(/, `${file} does no I/O`);
    assert.doesNotMatch(text, /document\.|window\./, `${file} touches no DOM`);
  }
  const body = await readModule('domains/bim/properties-body.tsx');
  assert.equal(body.includes('cad_set_selected_property'), false);
  assert.doesNotMatch(body, /invoke\(/);
  assert.doesNotMatch(body, /useEffect|useReducer/);
  assert.ok(body.includes('setSelectedProperty(invoke, check.key, check.value)'));
  const edit = await readModule('domains/bim/bim-properties-edit.ts');
  assert.equal(edit.includes('cad_set_selected_property'), false);
  assert.doesNotMatch(edit, /invoke\s*\(|setSelectedProperty\(/);
  const typeModel = await readModule('domains/bim/properties-type-model.ts');
  assert.doesNotMatch(typeModel, /invoke\s*\(|from ['"]react['"]/);
});

test('CSS keeps the properties block scoped, bounds the narrow tray and gives controls touch-action', async () => {
  const css = await readModule('domains/bim/dock.css');
  const props = propertiesBlock(css);

  // Every selector stays on the property palette scope (same allowlist as the
  // sibling style test) and there is no media/import or remote resource.
  const allowed = /^\.bim-dock__(?:properties|type(?:-[a-z]+)*|caption|hint|count|section-title|group|group-title|group-label|pset(?:-[a-z]+)*|rows|row|row-label|row-value|row-edit(?:-[a-z]+)*|pending|action)(?![\w-])/;
  const list = selectorList(props);
  assert.ok(list.length > 20);
  for (const selector of list) {
    assert.ok(selector.startsWith('.bim-dock__'), `property-owned selector: ${selector}`);
    assert.ok(allowed.test(selector), `property palette scope: ${selector}`);
    assert.equal(/^(?:\*|html|body|:root)\b/.test(selector), false, `no global leak: ${selector}`);
  }
  assert.equal(/@media|@import/.test(props), false);
  assert.equal(PRODUCT.test(props), false);
  assert.doesNotMatch(props, CJK);
  assert.equal(/url\(\s*["']?https?:/.test(props), false);

  // Flex/grid constraints that keep long pset/type/row text inside a narrow tray.
  assert.equal(declarations(props, '.bim-dock__properties')['min-width'], '0');
  assert.equal(declarations(props, '.bim-dock__type')['min-width'], '0');
  const typeField = declarations(props, '.bim-dock__type-field');
  assert.equal(typeField.width, '100%');
  assert.equal(typeField['min-width'], '0');
  assert.equal(typeField['touch-action'], 'manipulation');
  assert.equal(
    declarations(props, '.bim-dock__type-field:focus-visible').outline,
    '2px solid var(--focus)',
  );
  assert.equal(declarations(props, '.bim-dock__caption')['overflow-wrap'], 'anywhere');
  assert.equal(declarations(props, '.bim-dock__properties .bim-dock__hint')['overflow-wrap'], 'anywhere');
  const psetLabel = declarations(props, '.bim-dock__pset-label');
  assert.equal(psetLabel['min-width'], '0');
  assert.equal(psetLabel['text-overflow'], 'ellipsis');
  const rowEdit = declarations(props, '.bim-dock__row-edit');
  assert.equal(rowEdit['min-width'], '0');
  const rowField = declarations(props, '.bim-dock__row-edit-field');
  assert.equal(rowField.width, '100%');
  assert.equal(rowField['min-width'], '0');
  assert.equal(rowField['touch-action'], 'manipulation');
  const pending = declarations(props, '.bim-dock__pending');
  assert.equal(pending['overflow-wrap'], 'anywhere');
  const paramEdit = declarations(props, '.bim-dock__type-param-edit');
  assert.equal(paramEdit['min-width'], '0');
  const paramValue = declarations(props, '.bim-dock__type-param-value');
  assert.equal(paramValue.width, '100%');
  assert.equal(paramValue['min-width'], '0');
  assert.equal(paramValue['touch-action'], 'manipulation');
  const apply = declarations(props, '.bim-dock__type-param-apply');
  assert.equal(apply['max-width'], '100%');
  assert.equal(apply['min-width'], '0');
  assert.equal(apply.overflow, 'hidden');
  assert.equal(apply['text-overflow'], 'ellipsis');
  assert.equal(apply['white-space'], 'nowrap');
  assert.equal(apply['touch-action'], 'manipulation');
  assert.equal(declarations(props, '.bim-dock__type-param-error')['overflow-wrap'], 'anywhere');

  // Touch rows: the pset toggle fills the band with a >=22px hit area and the
  // footer action keeps its >=24px height, both with manipulation touch-action.
  const toggle = declarations(props, '.bim-dock__pset-toggle');
  assert.equal(toggle.width, '100%');
  assert.equal(toggle['min-height'], '22px');
  assert.equal(toggle['touch-action'], 'manipulation');
  const action = declarations(props, '.bim-dock__action');
  assert.equal(action['min-height'], '24px');
  assert.equal(action['max-width'], '100%');
  assert.equal(action['touch-action'], 'manipulation');

  // The palette body remains the one bounded vertical scroll region.
  const paletteBody = declarations(css, '.bim-dock__palette-body');
  assert.equal(paletteBody['min-height'], '0');
  assert.equal(paletteBody['overflow-y'], 'auto');
  assert.equal(paletteBody['overscroll-behavior'], 'contain');
});

test('all property panel catalog keys exist in both locales without pinning a count', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  const keys = new Set(
    [...source.matchAll(/t\('([^']+)'/g)].map(match => match[1]),
  );
  keys.add(TYPE_PARAMETER_INVALID_KEY);
  assert.ok(keys.size > 0);
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} keeps ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is not empty`);
    }
  }
  // The panel adds no pset/type-parameter catalog namespace of its own.
  const dynamicKeys = [...keys].filter(key => key.includes('pset') || key.includes('no_parameters'));
  assert.deepEqual(dynamicKeys, []);
});
