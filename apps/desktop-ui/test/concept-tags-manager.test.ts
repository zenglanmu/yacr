// Concept Tags manager contract (round 122).
//
// The Tags panel is a real manager over the host's layer table: create, inline
// rename, confirmed delete, make current and visibility all ride the existing
// `LayersStore` writes (`cad_create_layer`, `cad_rename_layer`,
// `cad_delete_layer`, `cad_set_active_layer`, `cad_set_layer_visible`) and the
// panel only shows what the host reads back. The local helpers decide names,
// the open row draft and the confirmation, never a row.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  EMPTY_CONCEPT_TAGS_FORM,
  conceptTagNameErrorKey,
  conceptTagNameProblem,
  conceptTagsBeginRename,
  conceptTagsCancelRemove,
  conceptTagsClearCreate,
  conceptTagsCreateText,
  conceptTagsDraftError,
  conceptTagsEndRename,
  conceptTagsMessage,
  conceptTagsRenameText,
  conceptTagsRequestRemove,
} from '../src/domains/concept/tags.ts';
import {
  CREATE_LAYER_COMMAND,
  DELETE_LAYER_COMMAND,
  LAYERS_COMMAND,
  RENAME_LAYER_COMMAND,
  SET_ACTIVE_LAYER_COMMAND,
  createLayersStore,
} from '../src/layers/layers.ts';
import { createTranslator } from '../src/i18n.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ en }, 'en');

function row(name, overrides = {}) {
  return {
    name,
    visible: true,
    databaseVisible: true,
    overridden: false,
    current: false,
    used: true,
    color: { aci: 7, rgb: '#00a0a0' },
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

test('tag name validation refuses only blanks, quotes and control characters locally', () => {
  assert.equal(conceptTagNameProblem(''), 'empty');
  assert.equal(conceptTagNameProblem('   '), 'empty');
  assert.equal(conceptTagNameProblem('Walls'), null);
  assert.equal(conceptTagNameProblem('  Walls  '), null);
  assert.equal(conceptTagNameProblem('Wall "A"'), 'illegal');
  assert.equal(conceptTagNameProblem('Wall\nA'), 'illegal');
  assert.equal(conceptTagNameProblem('Wall\u0000A'), 'illegal');
  // Uniqueness, case folding and the rest stay the host's refusals.
  assert.equal(conceptTagNameProblem('walls'), null);
  assert.equal(conceptTagNameErrorKey('empty'), 'concept.tags.name_empty');
  assert.equal(conceptTagNameErrorKey('illegal'), 'concept.tags.name_illegal');
});

test('the inline draft opens one editor or one confirmation at a time', () => {
  assert.deepEqual({ ...EMPTY_CONCEPT_TAGS_FORM }, {
    createText: '', rename: null, remove: null, draftError: null,
  });
  const typed = conceptTagsCreateText(
    conceptTagsDraftError(EMPTY_CONCEPT_TAGS_FORM, 'concept.tags.name_empty'),
    'WALLS',
  );
  assert.equal(typed.createText, 'WALLS');
  assert.equal(typed.draftError, null, 'editing clears the old local refusal');

  const renaming = conceptTagsBeginRename(typed, 'WALLS');
  assert.deepEqual(renaming.rename, { layer: 'WALLS', text: 'WALLS' });
  const edited = conceptTagsRenameText(conceptTagsDraftError(renaming, 'x'), 'WALLS_2');
  assert.deepEqual(edited.rename, { layer: 'WALLS', text: 'WALLS_2' });
  assert.equal(edited.draftError, null);
  assert.equal(conceptTagsEndRename(edited).rename, null);

  const removing = conceptTagsRequestRemove(edited, 'WALLS');
  assert.equal(removing.remove, 'WALLS');
  assert.equal(removing.rename, null, 'a confirmation closes the rename editor');
  assert.equal(conceptTagsCancelRemove(removing).remove, null);
  assert.equal(conceptTagsClearCreate({ ...typed, draftError: 'x' }).createText, '');
  // A rename transition without an open editor is a no-op.
  assert.equal(conceptTagsRenameText(EMPTY_CONCEPT_TAGS_FORM, 'X'), EMPTY_CONCEPT_TAGS_FORM);
});

test('the store reaches the real create, rename, delete and active-layer writes', async () => {
  let active = '0';
  let layers = [row('0', { current: true }), row('WALLS')];
  const calls = [];
  const invoke = async (command, args) => {
    calls.push([command, args]);
    if (command === LAYERS_COMMAND) {
      return { layers: layers.map(layer => ({ ...layer, current: layer.name === active })), active, overridden: 0 };
    }
    if (command === CREATE_LAYER_COMMAND) {
      layers = [...layers, row(args.name)];
      return { accepted: true };
    }
    if (command === RENAME_LAYER_COMMAND) {
      layers = layers.map(layer => (layer.name === args.layer ? { ...layer, name: args.name } : layer));
      return { accepted: true };
    }
    if (command === DELETE_LAYER_COMMAND) {
      layers = layers.filter(layer => layer.name !== args.layer);
      return { accepted: true };
    }
    if (command === SET_ACTIVE_LAYER_COMMAND) {
      active = args.name;
      return { accepted: true };
    }
    throw new Error(`unexpected command ${command}`);
  };
  const store = createLayersStore(invoke, { wait: async () => {} });
  await store.load();

  assert.deepEqual(await store.createLayer('NEW'), { kind: 'ok' });
  assert.ok(store.getState().layers.some(layer => layer.name === 'NEW'), 'create re-read the host row');
  assert.deepEqual(await store.renameLayer('NEW', 'RENAMED'), { kind: 'ok' });
  assert.ok(store.getState().layers.some(layer => layer.name === 'RENAMED'));
  assert.ok(!store.getState().layers.some(layer => layer.name === 'NEW'));
  assert.deepEqual(await store.setActive('RENAMED'), { kind: 'ok' });
  assert.equal(store.getState().active, 'RENAMED');
  assert.deepEqual(await store.deleteLayer('WALLS'), { kind: 'ok' });
  assert.ok(!store.getState().layers.some(layer => layer.name === 'WALLS'));

  assert.deepEqual(calls.filter(([command]) => command !== LAYERS_COMMAND), [
    [CREATE_LAYER_COMMAND, { name: 'NEW' }],
    [RENAME_LAYER_COMMAND, { layer: 'NEW', name: 'RENAMED' }],
    [SET_ACTIVE_LAYER_COMMAND, { name: 'RENAMED' }],
    [DELETE_LAYER_COMMAND, { layer: 'WALLS' }],
  ]);
  assert.ok(calls.filter(([command]) => command === LAYERS_COMMAND).length >= 5,
    'every admitted write is followed by a host read-back');
});

test('a refused tag write keeps the host rows and reports the host reason', async () => {
  const store = createLayersStore(async command => {
    if (command === LAYERS_COMMAND) {
      return { layers: [row('0', { current: true }), row('WALLS')], active: '0', overridden: 0 };
    }
    if (command === DELETE_LAYER_COMMAND) throw new Error('layer.default_undeletable: 0');
    if (command === CREATE_LAYER_COMMAND) throw new Error('layer.duplicate_name: WALLS');
    if (command === RENAME_LAYER_COMMAND) throw new Error('layer.name_illegal_char: "');
    throw new Error(`unexpected command ${command}`);
  }, { wait: async () => {} });
  await store.load();

  const removed = await store.deleteLayer('0');
  assert.deepEqual(removed, { kind: 'error', reason: 'layer.default_undeletable: 0' });
  assert.ok(store.getState().layers.some(layer => layer.name === '0'),
    'a refused delete keeps the default tag row');
  assert.deepEqual(store.getState().error, { kind: 'mutation', reason: 'layer.default_undeletable: 0' });
  assert.match(
    conceptTagsMessage(tEn, store.getState().error),
    /Layer change failed: layer\.default_undeletable: 0/,
    'the alert line keeps the host reason word for word',
  );

  const created = await store.createLayer('WALLS');
  assert.equal(created.kind, 'error');
  assert.equal(store.getState().layers.filter(layer => layer.name === 'WALLS').length, 1);
  assert.equal(store.getState().layers.length, 2, 'no fabricated duplicate row');

  const renamed = await store.renameLayer('WALLS', 'WALL"');
  assert.equal(renamed.kind, 'error');
  assert.ok(store.getState().layers.some(layer => layer.name === 'WALLS'),
    'a refused rename keeps the old row');

  // An unknown code reaches the user with the host's own words.
  assert.match(
    conceptTagsMessage(tEn, { kind: 'mutation', reason: 'layer.unknown: WALLS' }),
    /Layer change failed: layer\.unknown: WALLS/,
  );
  // A local refusal is shown before a stale store error.
  assert.match(
    conceptTagsMessage(tEn, { kind: 'mutation', reason: 'layer.unknown: WALLS' }, 'concept.tags.name_illegal'),
    /double quotes/,
  );
});

test('the panel wires every real write and sends delete only after confirmation', async () => {
  const source = await readModule('domains/concept/ConceptTagsPanel.tsx');
  const list = await readModule('domains/concept/TagsPanelList.tsx');
  const row = await readModule('domains/concept/TagsPanelRow.tsx');
  const needed = [
    "import './concept-tags.css';",
    'store.createLayer(name)',
    'store.renameLayer(rename.layer, name)',
    'store.deleteLayer(name)',
    'store.setActive(layer.name)',
    'store.setVisible(layer.name, toggledVisibility(layer))',
    'conceptTagsBeginRename',
    'conceptTagsRequestRemove(previous, layer.name)',
    'conceptTagsCancelRemove',
    "event.key === 'Enter'",
    "event.key === 'Escape'",
    'composing(event)',
    'conceptTagsMessage(t, state.error, form.draftError)',
    'conceptTagsEmptyState(state)',
    'conceptTagNameProblem(name)',
  ];
  for (const needle of needed) assert.ok(source.includes(needle), needle);
  assert.ok(source.includes('busy={state.busy}'));
  assert.ok(list.includes('disabled={busy}'));
  assert.ok(list.includes('role="table"'));
  for (const needle of [
    'aria-pressed={layer.visible}',
    'layer.color.rgb',
    'onDoubleClick={onNameDoubleClick}',
    "aria-current={layer.name === current ? 'true' : undefined}",
  ]) assert.ok(row.includes(needle), needle);

  // The delete write exists exactly once and lives in the confirmed handler,
  // never in the trash button's click.
  assert.equal(source.split('store.deleteLayer').length - 1, 1);
  assert.ok(source.indexOf('store.deleteLayer') > source.indexOf('const confirmRemove'));
  assert.ok(source.includes('void confirmRemove(removing)'));
  assert.ok(list.includes("t('concept.tags.delete_confirm', { name: removing })"));
  // The folder control stays absent (the host has no folder source); search is
  // a real local filter over the host rows, not a fabricated folder tree.
  assert.ok(!source.includes('concept.tags.folder'));
  assert.ok(!source.includes("name=\"folder\""));
  assert.ok(!source.includes('window.confirm'), 'delete uses the panel confirmation, not a browser dialog');
  // The panel keeps its own store and never reuses the palette/BIM bodies.
  assert.ok(!source.includes('sharedLayersStore'));
  assert.ok(!source.includes('TagsBody'));
  assert.ok(!source.includes("runCommand('LAYER')"));
});

test('the panel keeps the honest empty, loading, waiting and alert states', async () => {
  const source = await readModule('domains/concept/ConceptTagsPanel.tsx');
  const notice = await readModule('domains/concept/TagsPanelNotice.tsx');
  for (const needle of [
    'documentLabel === null',
    "t('concept.tags.no_document')",
    'conceptTagsEmptyState(state)',
    'conceptTagsMessage(t, state.error, form.draftError)',
    'currentConceptTag(state)',
  ]) assert.ok(source.includes(needle), needle);
  for (const needle of [
    "empty === 'loading'",
    "empty === 'waiting'",
    "t('host.poll_not_ready')",
    "empty === 'empty'",
    "t('concept.tags.empty')",
    'role="alert"',
    "t('concept.tags.current_line'",
  ]) assert.ok(notice.includes(needle), needle);
});

test('the Tags copy is bilingual with the official tag term', () => {
  assert.equal(zh['concept.panel.tags'], '标记');
  assert.equal(en['concept.panel.tags'], 'Tags');
  assert.match(zh['concept.tags.current_line'], /标记/);
  assert.ok(!zh['concept.tags.current_line'].includes('标签'));

  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.tags.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.tags.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'both catalogs carry the same tag keys');

  const added = [
    'concept.tags.toolbar',
    'concept.tags.add',
    'concept.tags.new_name',
    'concept.tags.list',
    'concept.tags.col_visible',
    'concept.tags.col_name',
    'concept.tags.col_dashes',
    'concept.tags.col_actions',
    'concept.tags.rename',
    'concept.tags.rename_hint',
    'concept.tags.delete',
    'concept.tags.delete_confirm',
    'concept.tags.delete_yes',
    'concept.tags.delete_no',
    'concept.tags.make_current',
    'concept.tags.already_current',
    'concept.tags.current_mark',
    'concept.tags.name_empty',
    'concept.tags.name_illegal',
  ];
  const forbidden = /SketchUp|Trimble|2026|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bhost\b|宿主|pending/i;
  for (const key of added) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
      assert.doesNotMatch(catalog[key], forbidden, `${locale} ${key}`);
    }
  }
  for (const key of zhKeys) {
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.doesNotMatch(zh[key], forbidden, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], forbidden, `en ${key}`);
  }
});

test('the Tags stylesheet carries the measured reference metrics and stays scoped', async () => {
  const css = await readModule('domains/concept/concept-tags.css');
  const fixture = JSON.parse(await readFile(
    new URL('./fixtures/sketchup-2026-tags.json', import.meta.url),
    'utf8',
  ));
  const hex = rgb => `#${rgb.map(value => value.toString(16).padStart(2, '0')).join('')}`;
  const custom = name => {
    const match = new RegExp(`--${name}:\\s*([^;]+);`).exec(css);
    assert.ok(match, `missing --${name}`);
    return match[1].trim();
  };

  assert.equal(custom('sw-tags-row-h'), `${fixture.panel.rowHeight}px`);
  assert.equal(custom('sw-tags-header-h'), `${fixture.panel.headerHeight}px`);
  assert.equal(custom('sw-tags-toolbar-h'), `${fixture.panel.toolbarHeight}px`);
  assert.equal(custom('sw-tags-font-size'), `${fixture.panel.fontSize}px`);
  assert.equal(custom('sw-tags-eye-size'), `${fixture.panel.eyeSize}px`);
  assert.equal(custom('sw-tags-swatch-w'), `${fixture.panel.swatchWidth}px`);
  assert.equal(custom('sw-tags-swatch-h'), `${fixture.panel.swatchHeight}px`);
  assert.equal(custom('sw-tags-action-size'), `${fixture.panel.actionSize}px`);
  assert.equal(custom('sw-tags-grid'), fixture.panel.columns);
  assert.equal(custom('sw-tags-row-bg'), hex(fixture.colors.rowRgb));
  assert.equal(custom('sw-tags-select-bg'), hex(fixture.colors.selectionRgb));
  assert.equal(custom('sw-tags-row-hover'), hex(fixture.colors.rowHoverRgb));
  assert.equal(custom('sw-tags-head-bg'), hex(fixture.colors.headerRgb));
  assert.equal(custom('sw-tags-toolbar-bg'), hex(fixture.colors.toolbarRgb));
  assert.equal(custom('sw-tags-border'), hex(fixture.colors.borderRgb));
  assert.equal(custom('sw-tags-eye-color'), hex(fixture.colors.eyeRgb));

  // The rules consume those variables, and the panel's row/eye/swatch selectors
  // are scoped by the `concept-tags` class (never a bare global selector).
  assert.match(css, /\.concept-tags__row \{[^}]*height: var\(--sw-tags-row-h\)/);
  assert.match(css, /\.concept-tags__head \{[^}]*height: var\(--sw-tags-header-h\)/);
  assert.match(css, /\.concept-tags__eye \{[^}]*color: var\(--sw-tags-eye-color\)/);
  assert.match(css, /\.concept-tags__swatch \{[^}]*width: var\(--sw-tags-swatch-w\);\s*height: var\(--sw-tags-swatch-h\)/);
  assert.match(css, /\.concept-tags__action \{[^}]*width: var\(--sw-tags-action-size\)/);
  assert.match(css, /\.concept-tags__row\[aria-current='true'\]/);
  assert.match(css, /\.concept-tags__confirm/);
  assert.ok(!/^\s*\.concept-rows\b/m.test(css), 'the old readonly-list rules are not reused');
  // Nothing user-visible names the reference product.
  assert.ok(!/SketchUp|Trimble|2026/.test(css.replace(/\/\*[\s\S]*?\*\//g, '')),
    'no product name outside comments');
});
