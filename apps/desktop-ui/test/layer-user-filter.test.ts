// Session user layer filter model: LayerRow property vocabulary, wildcard /
// boolean / number / color matching, line AND vs line OR semantics, local
// validation, preview counts and the in-memory session store CRUD rules.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  LAYER_FILTER_OPERATORS,
  LAYER_USER_FILTER_PROPERTIES,
  createLayerUserFilterStore,
  filterLayersByUserFilter,
  layerColorToken,
  layerFilterOperatorSpec,
  layerFilterPropertySpec,
  matchesUserFilter,
  matchesUserFilterCondition,
  matchesUserFilterRow,
  matchesWildcard,
  parseBooleanValue,
  previewUserFilter,
  sharedUserFilterStore,
  userFilterErrorKey,
  validateUserFilterCondition,
  validateUserFilterDefinition,
  validateUserFilterInput,
  validateUserFilterName,
  wildcardRegExp,
} from '../src/layers/layer-user-filter.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function row(name, overrides = {}) {
  return {
    name,
    visible: true,
    databaseVisible: true,
    overridden: false,
    current: false,
    color: { aci: 7, rgb: '#ffffff' },
    linetype: 'Continuous',
    lineweight: '35',
    transparency: '0',
    locked: false,
    frozen: false,
    off: false,
    plottable: true,
    ...overrides,
  };
}

const ROWS = [
  row('WALLS'),
  row('WALL_LOCKED', { locked: true }),
  row('WALL_OFF', { off: true, visible: false, databaseVisible: false }),
  row('FLOOR_ANY', { used: true }),
  row('DASHED_HIDDEN', {
    frozen: true,
    visible: false,
    databaseVisible: false,
    color: { aci: null, rgb: '#00ff00' },
    linetype: 'DASHED',
    lineweight: 'ByLayer',
    transparency: '40',
    plottable: false,
  }),
  row('OPACITY_TOKEN', { transparency: 'opacity:1.2', lineweight: 'Default' }),
];

let conditionSequence = 0;
function condition(property, operator, value) {
  conditionSequence += 1;
  return { id: `condition-${conditionSequence}`, property, operator, value };
}

let lineSequence = 0;
function line(conditions) {
  lineSequence += 1;
  return { id: `line-${lineSequence}`, conditions };
}

function definition(lines) {
  return { rows: lines };
}

function matchesOne(property, operator, value, target) {
  return matchesUserFilterCondition(target, condition(property, operator, value));
}

const filter = (property, operator, value) => definition([line([condition(property, operator, value)])]);

test('the property vocabulary follows the real LayerRow fields with honest operators', () => {
  assert.deepEqual(LAYER_USER_FILTER_PROPERTIES.map(property => property.id), [
    'name', 'on', 'freeze', 'lock', 'plot', 'color', 'linetype', 'lineweight', 'transparency', 'used',
  ]);
  assert.deepEqual(LAYER_USER_FILTER_PROPERTIES.map(property => property.kind), [
    'text', 'boolean', 'boolean', 'boolean', 'boolean', 'color', 'text', 'number', 'number', 'boolean',
  ]);
  assert.deepEqual(LAYER_FILTER_OPERATORS.map(operator => operator.id), [
    'equals', 'not_equals', 'lt', 'lte', 'gt', 'gte',
  ]);
  assert.deepEqual(LAYER_FILTER_OPERATORS.map(operator => operator.symbol), ['=', '<>', '<', '<=', '>', '>=']);
  const allowed = Object.fromEntries(LAYER_USER_FILTER_PROPERTIES.map(property => [property.id, [...property.operators]]));
  assert.deepEqual(allowed.name, ['equals', 'not_equals']);
  assert.deepEqual(allowed.on, ['equals', 'not_equals']);
  assert.deepEqual(allowed.color, ['equals', 'not_equals']);
  assert.deepEqual(allowed.lineweight, ['equals', 'not_equals', 'lt', 'lte', 'gt', 'gte']);
  assert.deepEqual(allowed.transparency, ['equals', 'not_equals', 'lt', 'lte', 'gt', 'gte']);
  assert.equal(layerFilterPropertySpec('used').extension, true);
  assert.equal(layerFilterPropertySpec('used').kind, 'boolean');
  assert.equal(layerFilterPropertySpec('future'), undefined);
  assert.equal(layerFilterOperatorSpec('gte').symbol, '>=');
  assert.equal(layerFilterOperatorSpec('future'), undefined);
  for (const property of LAYER_USER_FILTER_PROPERTIES) {
    assert.equal(typeof zh[property.labelKey], 'string', `zh-CN ${property.labelKey}`);
    assert.equal(typeof en[property.labelKey], 'string', `en ${property.labelKey}`);
  }
  for (const operator of LAYER_FILTER_OPERATORS) {
    assert.equal(typeof zh[operator.labelKey], 'string', `zh-CN ${operator.labelKey}`);
    assert.equal(typeof en[operator.labelKey], 'string', `en ${operator.labelKey}`);
  }
});

test('boolean value tokens accept the true/false domain words the dialog and user can type', () => {
  for (const token of ['True', 'true', 'ON', 'On', 'yes', '1', 'frozen', 'locked', 'plotted']) {
    assert.equal(parseBooleanValue(token), true, token);
  }
  for (const token of ['False', 'false', 'OFF', 'Off', 'no', '0', 'thawed', 'unlocked', 'not plotted', 'not_plotted']) {
    assert.equal(parseBooleanValue(token), false, token);
  }
  assert.equal(parseBooleanValue('maybe'), null);
  assert.equal(parseBooleanValue(''), null);
});

test('wildcards support * and ? case-insensitively and escape regex characters', () => {
  assert.equal(matchesWildcard('WALLS', 'wall*'), true);
  assert.equal(matchesWildcard('WALLS', 'WALL?'), true);
  assert.equal(matchesWildcard('WALLS', 'WAL?'), false);
  assert.equal(matchesWildcard('WALL1', 'WALL?'), true);
  assert.equal(matchesWildcard('WALL1', '*ALL*'), true);
  assert.equal(matchesWildcard('A+B', 'a+b'), true);
  assert.equal(matchesWildcard('A+B', 'a.*'), false, 'a literal dot is not regex');
  assert.ok(wildcardRegExp('*mech*') instanceof RegExp);
  assert.equal(wildcardRegExp('TB Text*').test('tb text7'), true);
});

test('string, boolean, color, linetype and used conditions match real LayerRow values', () => {
  assert.equal(matchesOne('name', 'equals', 'walls', ROWS[0]), true, 'names are case-insensitive');
  assert.equal(matchesOne('name', 'equals', 'wall*', ROWS[0]), true);
  assert.equal(matchesOne('name', 'not_equals', 'wall*', ROWS[3]), true);
  assert.equal(matchesOne('name', 'not_equals', 'wall*', ROWS[0]), false);

  assert.equal(matchesOne('on', 'equals', 'True', ROWS[0]), true);
  assert.equal(matchesOne('on', 'equals', 'False', ROWS[2]), true);
  assert.equal(matchesOne('on', 'not_equals', 'True', ROWS[2]), true);
  assert.equal(matchesOne('freeze', 'equals', 'Thawed', ROWS[0]), true);
  assert.equal(matchesOne('freeze', 'equals', 'Frozen', ROWS[4]), true);
  assert.equal(matchesOne('lock', 'equals', 'True', ROWS[1]), true);
  assert.equal(matchesOne('lock', 'equals', 'True', ROWS[0]), false);
  assert.equal(matchesOne('plot', 'equals', 'False', ROWS[4]), true);
  assert.equal(matchesOne('plot', 'equals', 'True', ROWS[0]), true);
  assert.equal(matchesOne('used', 'equals', 'True', ROWS[3]), true);
  assert.equal(matchesOne('used', 'equals', 'True', ROWS[0]), false);

  assert.equal(matchesOne('color', 'equals', '7', ROWS[0]), true, 'ACI index');
  assert.equal(matchesOne('color', 'equals', '#FFFFFF', ROWS[0]), true, 'rgb is case-insensitive');
  assert.equal(matchesOne('color', 'equals', '#00ff00', ROWS[4]), true);
  assert.equal(matchesOne('color', 'equals', '7', ROWS[4]), false);
  assert.equal(matchesOne('color', 'not_equals', '#00ff00', ROWS[0]), true);
  assert.equal(layerColorToken(ROWS[0]), '7');
  assert.equal(layerColorToken(ROWS[4]), '#00ff00');

  assert.equal(matchesOne('linetype', 'equals', 'cont*', ROWS[0]), true);
  assert.equal(matchesOne('linetype', 'equals', 'DASHED', ROWS[4]), true);
  assert.equal(matchesOne('linetype', 'not_equals', 'cont*', ROWS[4]), true);
});

test('lineweight compares millimetres numerically and symbolic tokens exactly', () => {
  assert.equal(matchesOne('lineweight', 'equals', '0.35', ROWS[0]), true, "layer '35' is 0.35 mm");
  assert.equal(matchesOne('lineweight', 'gt', '0.10', ROWS[0]), true);
  assert.equal(matchesOne('lineweight', 'lt', '0.10', ROWS[0]), false);
  assert.equal(matchesOne('lineweight', 'gte', '0.35', ROWS[0]), true);
  assert.equal(matchesOne('lineweight', 'lte', '0.35', ROWS[0]), true);
  assert.equal(matchesOne('lineweight', 'not_equals', '0.25', ROWS[0]), true);
  assert.equal(matchesOne('lineweight', 'equals', 'ByLayer', ROWS[4]), true);
  assert.equal(matchesOne('lineweight', 'equals', 'Default', ROWS[5]), true);
  assert.equal(matchesOne('lineweight', 'not_equals', 'ByLayer', ROWS[0]), true);
  assert.equal(matchesOne('lineweight', 'gt', '0.10', ROWS[4]), false, 'a symbolic row is not numerically comparable');
  assert.equal(validateUserFilterCondition(condition('lineweight', 'gt', 'ByLayer')), 'value_invalid');
});

test('transparency compares percent transparent numerically and token rows only by <>', () => {
  assert.equal(matchesOne('transparency', 'equals', '0', ROWS[0]), true);
  assert.equal(matchesOne('transparency', 'gt', '10', ROWS[4]), true);
  assert.equal(matchesOne('transparency', 'lte', '40', ROWS[4]), true);
  assert.equal(matchesOne('transparency', 'not_equals', '40', ROWS[0]), true);
  assert.equal(matchesOne('transparency', 'equals', '0', ROWS[5]), false, 'opacity:<raw> is not percent');
  assert.equal(matchesOne('transparency', 'not_equals', '0', ROWS[5]), true);
  assert.equal(matchesOne('transparency', 'lt', '100', ROWS[5]), false);
});

test('conditions in one definition line are ANDed and separate lines are ORed', () => {
  const lockedWallsOrFloors = definition([
    line([
      condition('lock', 'equals', 'True'),
      condition('name', 'equals', 'WALL*'),
    ]),
    line([condition('name', 'equals', 'FLOOR*')]),
  ]);
  assert.deepEqual(
    filterLayersByUserFilter(ROWS, lockedWallsOrFloors).map(entry => entry.name),
    ['WALL_LOCKED', 'FLOOR_ANY'],
  );
  assert.equal(matchesUserFilter(ROWS[0], lockedWallsOrFloors), false, 'WALLS is a wall but not locked');
  assert.equal(matchesUserFilter(ROWS[1], lockedWallsOrFloors), true);
  assert.equal(matchesUserFilter(ROWS[3], lockedWallsOrFloors), true, 'second line matches on its own');
  assert.equal(matchesUserFilter(ROWS[2], lockedWallsOrFloors), false);

  // A row with several conditions requires every one of them.
  const both = line([
    condition('on', 'equals', 'True'),
    condition('lock', 'equals', 'True'),
  ]);
  assert.equal(matchesUserFilterRow(ROWS[1], both), true);
  assert.equal(matchesUserFilterRow(ROWS[0], both), false);
  assert.equal(matchesUserFilterRow(ROWS[1], line([])), false, 'an empty line matches nothing');
  assert.equal(matchesUserFilter(ROWS[1], definition([])), false, 'an empty definition matches nothing');
  assert.equal(matchesUserFilter(ROWS[1], null), false);
  assert.equal(matchesUserFilterRow(ROWS[0], line([condition('name', 'lt', 'x')])), false, 'invalid conditions never match');
});

test('validation catches empty names, duplicates, empty definitions, bad operators and bad values', () => {
  const valid = definition([line([condition('name', 'equals', '*mech*')])]);
  assert.equal(validateUserFilterDefinition(valid.rows), null);
  assert.equal(validateUserFilterDefinition([]), 'definition_empty');
  assert.equal(validateUserFilterDefinition([line([])]), 'row_empty');
  assert.equal(validateUserFilterCondition(condition('future', 'equals', 'x')), 'property_unknown');
  assert.equal(validateUserFilterCondition(condition('name', 'lt', 'x')), 'operator_not_allowed');
  assert.equal(validateUserFilterCondition(condition('name', 'equals', '   ')), 'value_invalid');
  assert.equal(validateUserFilterCondition(condition('on', 'equals', 'maybe')), 'value_invalid');
  assert.equal(validateUserFilterCondition(condition('color', 'equals', '#123')), 'value_invalid');
  assert.equal(validateUserFilterCondition(condition('color', 'equals', '256')), 'value_invalid');
  assert.equal(validateUserFilterCondition(condition('color', 'equals', '#a1b2c3')), null);
  assert.equal(validateUserFilterCondition(condition('color', 'equals', '#ab*')), null, 'wildcards are accepted');
  assert.equal(validateUserFilterCondition(condition('color', 'equals', '12')), null);
  assert.equal(validateUserFilterCondition(condition('lineweight', 'equals', '2.5')), 'value_invalid');
  assert.equal(validateUserFilterCondition(condition('lineweight', 'equals', '0.35')), null);
  assert.equal(validateUserFilterCondition(condition('transparency', 'equals', '101')), 'value_invalid');
  assert.equal(validateUserFilterCondition(condition('transparency', 'equals', '-1')), 'value_invalid');
  assert.equal(validateUserFilterCondition(condition('transparency', 'equals', '90')), null);

  const existing = [{ id: 'user-filter-1', name: 'Walls', rows: valid.rows }];
  assert.equal(validateUserFilterName('  ', existing), 'name_empty');
  assert.equal(validateUserFilterName('walls', existing), 'name_duplicate');
  assert.equal(validateUserFilterName('walls', existing, 'user-filter-1'), null, 'updating itself keeps its name');
  assert.equal(validateUserFilterName('Floors', existing), null);
  assert.equal(validateUserFilterInput('', valid.rows, existing), 'name_empty');
  assert.equal(validateUserFilterInput('New filter', [], existing), 'definition_empty');
  for (const code of [
    'name_empty', 'name_duplicate', 'definition_empty', 'row_empty',
    'property_unknown', 'operator_not_allowed', 'value_invalid', 'not_found',
  ]) {
    const key = userFilterErrorKey(code);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
});

test('preview reports validity, real match counts, bounded rows and truncation', () => {
  const invalid = previewUserFilter(ROWS, definition([line([condition('name', 'equals', '')])]));
  assert.equal(invalid.valid, false);
  assert.equal(invalid.matched, 0);
  assert.equal(invalid.matchedRows.length, 0);
  assert.equal(invalid.total, ROWS.length);

  const walls = definition([line([condition('name', 'equals', 'WALL*')])]);
  const preview = previewUserFilter(ROWS, walls, 2);
  assert.equal(preview.valid, true);
  assert.equal(preview.matched, 3);
  assert.equal(preview.total, ROWS.length);
  assert.equal(preview.limit, 2);
  assert.equal(preview.truncated, true);
  assert.deepEqual(preview.matchedRows.map(entry => entry.name), ['WALLS', 'WALL_LOCKED']);

  const none = previewUserFilter(ROWS, definition([line([condition('name', 'equals', 'NOTHING')])]));
  assert.equal(none.valid, true);
  assert.equal(none.matched, 0);
  assert.equal(none.truncated, false);
});

test('the session store creates, updates, renames, removes and rejects duplicate names', () => {
  const store = createLayerUserFilterStore();
  const rows = [line([condition('name', 'equals', '*mech*')])];
  let notifications = 0;
  const unsubscribe = store.subscribe(() => { notifications += 1; });
  assert.deepEqual(store.getState().filters, []);

  const created = store.create({ name: '  Mechanical  ', rows });
  assert.equal(created.kind, 'ok');
  assert.equal(created.filter.name, 'Mechanical');
  assert.equal(created.filter.id.startsWith('user-filter-'), true);
  assert.equal(created.filter.rows[0].conditions[0].value, '*mech*');
  assert.equal(store.getState().filters.length, 1);
  assert.equal(notifications, 1);
  assert.notEqual(created.filter.rows, rows, 'the store keeps its own row copy');
  assert.notEqual(created.filter.rows[0], rows[0]);
  const snapshot = store.getState();
  assert.equal(store.getState(), snapshot, 'getState returns a stable snapshot between mutations');

  const duplicate = store.create({ name: 'mechanical', rows });
  assert.deepEqual(duplicate, { kind: 'error', code: 'name_duplicate' });
  const emptyName = store.create({ name: '   ', rows });
  assert.deepEqual(emptyName, { kind: 'error', code: 'name_empty' });
  const emptyDefinition = store.create({ name: 'Empty', rows: [] });
  assert.deepEqual(emptyDefinition, { kind: 'error', code: 'definition_empty' });
  assert.equal(store.getState().filters.length, 1, 'refused creates do not change the list');

  const second = store.create({ name: 'Floors', rows: [line([condition('lock', 'equals', 'True')])] });
  assert.equal(second.kind, 'ok');
  assert.equal(notifications, 2);

  const updateOwn = store.update(created.filter.id, {
    name: 'Mechanical 2',
    rows: [line([condition('used', 'equals', 'True')])],
  });
  assert.equal(updateOwn.kind, 'ok');
  assert.equal(updateOwn.filter.name, 'Mechanical 2');
  assert.equal(updateOwn.filter.rows[0].conditions[0].property, 'used');
  assert.deepEqual(store.update(created.filter.id, { name: 'floors', rows }, ), { kind: 'error', code: 'name_duplicate' });
  assert.deepEqual(store.update('missing', { name: 'Other', rows }), { kind: 'error', code: 'not_found' });

  const renamed = store.rename(second.filter.id, 'Lower floors');
  assert.equal(renamed.kind, 'ok');
  assert.equal(store.getState().filters.find(entry => entry.id === second.filter.id).name, 'Lower floors');
  assert.deepEqual(store.rename(second.filter.id, 'mechanical 2'), { kind: 'error', code: 'name_duplicate' });
  assert.deepEqual(store.rename(second.filter.id, ''), { kind: 'error', code: 'name_empty' });
  assert.deepEqual(store.rename('missing', 'X'), { kind: 'error', code: 'not_found' });

  assert.equal(store.remove('missing'), false);
  assert.equal(store.remove(created.filter.id), true);
  assert.equal(store.getState().filters.length, 1);
  unsubscribe();
  const before = notifications;
  store.reset();
  assert.equal(notifications, before, 'an unsubscribed listener is not called');
  assert.deepEqual(store.getState().filters, []);
  assert.equal(sharedUserFilterStore(), sharedUserFilterStore(), 'the chrome shares one session store');
});

test('the model and hook are pure/session-only with no host, storage or CJK copy', async () => {
  const model = await readModule('layers/layer-user-filter.ts');
  const hook = await readModule('layers/use-layer-view-filters.ts');
  for (const source of [model, hook]) {
    assert.equal(source.includes('invoke('), false, 'no host IPC');
    assert.equal(source.includes('@tauri-apps/api'), false, 'no Tauri import');
    assert.equal(source.includes('localStorage'), false, 'session memory only');
    assert.equal(source.includes('sessionStorage'), false, 'session memory only');
    assert.equal(source.includes('fetch('), false, 'no host/network read');
    assert.equal(/[\u3400-\u9fff]/.test(source), false, 'no hardcoded CJK');
  }
  assert.ok(en['layers.filter_props.session_note'].toLowerCase().includes('session'));
  assert.ok(zh['layers.filter_props.session_note'].includes('会话'));
  assert.ok(en['layers.filters.user_group'].toLowerCase().includes('session'));
  assert.ok(zh['layers.filters.user_group'].includes('会话'));
});
