// Concept Tags row keyboard contract (round 151).
//
// A focused tag name is the keyboard handle for its own row: F2 opens the
// existing inline rename and Delete opens the existing delete confirmation.
// Both reuse the same form transitions, store writes and refusal copy as the
// pointer controls; the keyboard never writes the host directly and never fires
// while another editor, confirmation, colour draft or write is active.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { conceptTagRowKeyAction } from '../src/domains/concept/tags.ts';

const baseModifiers = { ctrl: false, alt: false, meta: false, shift: false };
const baseGuards = { busy: false, renaming: false, confirming: false, colorEditing: false };

function action(key, options = {}) {
  return conceptTagRowKeyAction(
    key,
    options.composing ?? false,
    { ...baseModifiers, ...(options.modifiers ?? {}) },
    { ...baseGuards, ...(options.guards ?? {}) },
  );
}

test('only bare F2 and Delete map to the row rename and remove actions', () => {
  assert.equal(action('F2'), 'rename');
  assert.equal(action('Delete'), 'remove');
  // Backspace and every other key stay with the browser/button.
  for (const key of ['Backspace', 'Enter', 'Escape', ' ', 'F3', 'F2 ', 'delete', 'Del']) {
    assert.equal(action(key), null, key);
  }
});

test('an IME composition or any held modifier keeps the row keys inert', () => {
  for (const key of ['F2', 'Delete']) {
    assert.equal(action(key, { composing: true }), null, `${key} composing`);
    for (const modifier of ['ctrl', 'alt', 'meta', 'shift']) {
      assert.equal(action(key, { modifiers: { [modifier]: true } }), null, `${key} ${modifier}`);
    }
  }
});

test('a busy store or any open editor, confirmation or colour draft blocks the keys', () => {
  for (const key of ['F2', 'Delete']) {
    for (const guard of ['busy', 'renaming', 'confirming', 'colorEditing']) {
      assert.equal(action(key, { guards: { [guard]: true } }), null, `${key} ${guard}`);
    }
  }
  assert.equal(action('F2', { composing: false, modifiers: {}, guards: {} }), 'rename');
  assert.equal(action('Delete', { composing: false, modifiers: {}, guards: {} }), 'remove');
});

test('the panel binds the keys to the row name button only and reuses the existing form transitions', async () => {
  const source = await readModule('domains/concept/ConceptTagsPanel.tsx');
  const list = await readModule('domains/concept/TagsPanelList.tsx');
  const row = await readModule('domains/concept/TagsPanelRow.tsx');

  // The helper is imported from the tags module and called once.
  assert.ok(source.includes('conceptTagRowKeyAction,'));
  assert.ok(source.includes('function composing(event: React.KeyboardEvent<Element>): boolean {'));
  assert.ok(source.includes('event.nativeEvent.isComposing || event.keyCode === 229'));

  // The handler sits after the existing colour handlers, before the JSX return.
  const handlerStart = source.indexOf('const rowNameKeyDown');
  const handlerEnd = source.indexOf('return (', handlerStart);
  assert.ok(handlerStart > 0 && handlerEnd > handlerStart, 'rowNameKeyDown handler exists');
  const handler = source.slice(handlerStart, handlerEnd);

  assert.ok(handler.includes('conceptTagRowKeyAction('));
  assert.ok(handler.includes('composing(event)'));
  assert.ok(handler.includes('busy: state.busy'));
  assert.ok(handler.includes('renaming: form.rename !== null'));
  assert.ok(handler.includes('confirming: form.remove !== null'));
  assert.ok(handler.includes('colorEditing: colorDraft !== null'));
  assert.ok(handler.includes('event.preventDefault();'));
  assert.ok(handler.includes('event.stopPropagation();'));
  assert.ok(handler.indexOf('if (action === null) return;') < handler.indexOf('event.preventDefault();'),
    'unhandled or guarded keys never default-prevent');
  assert.ok(handler.indexOf('event.stopPropagation();') < handler.indexOf('conceptTagsBeginRename'));
  assert.ok(handler.includes('conceptTagsBeginRename(previous, layer.name)'));
  assert.ok(handler.includes('conceptTagsRequestRemove(previous, layer.name)'));

  // The keyboard handler never writes the store or invokes IPC; the existing
  // submit/confirm handlers keep the only real writes.
  assert.ok(!handler.includes('store.'), 'no store write in the key handler');
  assert.ok(!handler.includes('invoke('), 'no IPC in the key handler');
  assert.ok(!handler.includes('invoke ('));
  assert.ok(!handler.includes('window.confirm'));
  assert.ok(!handler.includes('deleteLayer'));
  assert.ok(!handler.includes('renameLayer'));
  assert.equal(source.split('rowNameKeyDown').length - 1, 2,
    'handler definition plus one pass to the row name button');
  assert.ok(source.includes('onNameKeyDown={rowNameKeyDown}'));
  assert.ok(list.includes('onNameKeyDown={event => onNameKeyDown(layer, event)}'));

  // The binding lives on the name button, not on the row or its other controls.
  assert.ok(row.includes('onKeyDown={onNameKeyDown}'));
  const nameAt = row.indexOf('className="concept-tags__name"');
  assert.ok(nameAt > 0);
  const nameStart = row.lastIndexOf('<button', nameAt);
  const nameEnd = row.indexOf('</button>', nameAt);
  const nameButton = row.slice(nameStart, nameEnd);
  assert.ok(nameButton.includes('aria-keyshortcuts="F2 Delete"'));
  assert.ok(nameButton.includes('onKeyDown={onNameKeyDown}'));
  assert.ok(nameButton.includes("t('concept.tags.row_keys_hint')"));
  assert.ok(nameButton.includes("t('concept.tags.rename_hint', { name: layer.name })"));
  assert.ok(nameButton.includes('onDoubleClick={onNameDoubleClick}'));
  assert.ok(nameButton.includes('disabled={busy}'));
  assert.ok(source.includes('conceptTagsBeginRename(previous, layer.name)'));
  assert.ok(list.includes('onNameDoubleClick={() => {'));

  const rowAt = row.indexOf('className="concept-tags__row"');
  assert.ok(rowAt > 0);
  const rowOpen = row.slice(row.lastIndexOf('<div', rowAt), row.indexOf('>', rowAt) + 1);
  assert.ok(!rowOpen.includes('onKeyDown'), 'the row itself carries no key handler');
  // The eye, swatch, linetype select and action buttons stay untouched.
  for (const marker of [
    'className="concept-tags__eye"',
    'className="concept-tags__swatch"',
    'className="concept-tags__linetype"',
    'className="concept-tags__action"',
  ]) {
    const at = row.indexOf(marker);
    assert.ok(at > 0, marker);
    assert.notEqual(at, nameAt);
  }
  assert.ok(!row.includes('onKeyDown={rowNameKeyDown'));

  // Only the rows the search leaves visible reach the name button.
  const rowsAt = list.indexOf('rows.map(layer =>');
  const rowComponentAt = list.indexOf('<TagsPanelRow');
  assert.ok(rowsAt > 0 && rowComponentAt > rowsAt, 'filtered rows feed the row component');
  assert.ok(source.indexOf('const rows = conceptTagsFilterRows(state.layers, query);') > 0);
  assert.ok(row.includes('data-tag-name={layer.name}'));

  // A rename or confirmation opened from the keyboard is still the one open
  // draft: the existing transitions close the other editor.
  assert.ok(source.includes('conceptTagsRequestRemove(previous, layer.name)'));
  assert.ok(source.includes('conceptTagsBeginRename(previous, layer.name)'));
  assert.ok(source.includes('void confirmRemove(removing)'));
  assert.equal(source.split('store.deleteLayer').length - 1, 1,
    'Delete only opens the confirmation; the single delete stays in confirmRemove');
  assert.equal(source.split('store.renameLayer').length - 1, 1);
  assert.equal(source.split('store.setProperty').length - 1, 2,
    'colour and linetype writes are unchanged');
  assert.ok(!/\binvoke\s*\(/.test(source), 'the panel still only passes invoke to createLayersStore');
  assert.ok(!source.includes('window.confirm'));
  assert.ok(!source.includes('concept.tags.folder'));
});

test('the existing pointer, search, colour, linetype and confirmation controls stay intact', async () => {
  const source = await readModule('domains/concept/ConceptTagsPanel.tsx');
  const list = await readModule('domains/concept/TagsPanelList.tsx');
  const row = await readModule('domains/concept/TagsPanelRow.tsx');
  const toolbar = await readModule('domains/concept/TagsPanelToolbar.tsx');
  for (const needle of [
    "import './concept-tags.css';",
    'store.createLayer(name)',
    'store.renameLayer(rename.layer, name)',
    'store.deleteLayer(name)',
    'store.setActive(layer.name)',
    'store.setVisible(layer.name, toggledVisibility(layer))',
    'store.setProperty(plan.layer, \'color\', plan.value)',
    'store.setProperty(plan.layer, \'linetype\', plan.value)',
    'conceptTagsColorPlan(colorDraft)',
    'conceptTagLinetypePlan(layer.name, field, value)',
    'conceptTagsFilterRows(state.layers, query)',
    'conceptTagsHiddenEditors(state.layers, text,',
    'conceptTagsRequestRemove(previous, layer.name)',
    'conceptTagsCancelRemove',
    'conceptTagsBeginRename',
    'conceptTagsEndRename',
  ]) assert.ok(source.includes(needle), needle);
  for (const needle of [
    'role="table"',
    "t('concept.tags.delete_confirm', { name: removing })",
    "t('concept.tags.delete_yes')",
    "t('concept.tags.delete_no')",
  ]) assert.ok(list.includes(needle), needle);
  assert.ok(toolbar.includes('type="search"'));
  assert.ok(toolbar.includes('className="concept-tags__search-input"'));
  assert.ok(toolbar.includes('value={query}'));
  for (const needle of [
    'className="concept-tags__linetype"',
    'className="concept-tags__swatch"',
    'className="concept-tags__eye"',
    'aria-current={layer.name === current ? \'true\' : undefined}',
    'onDoubleClick={onNameDoubleClick}',
  ]) assert.ok(row.includes(needle), needle);

  // The confirmation bar keeps its own buttons and never becomes an immediate
  // delete; the trash button still opens it.
  assert.ok(source.includes('void confirmRemove(removing)'));
  assert.ok(source.indexOf('store.deleteLayer') > source.indexOf('const confirmRemove'));
});

test('the row keyboard copy is bilingual, matches key sets and names no product or dev term', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.tags.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.tags.')).sort();
  assert.deepEqual(zhKeys, enKeys);

  const forbidden = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bhost\b|宿主|pending|stub/i;
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    assert.equal(typeof catalog['concept.tags.row_keys_hint'], 'string', `${locale} missing key`);
    assert.ok(catalog['concept.tags.row_keys_hint'].trim().length > 0);
    assert.doesNotMatch(catalog['concept.tags.row_keys_hint'], forbidden, `${locale} row_keys_hint`);
  }
  assert.match(zh['concept.tags.row_keys_hint'], /F2/);
  assert.match(zh['concept.tags.row_keys_hint'], /Delete/);
  assert.match(zh['concept.tags.row_keys_hint'], /重命名/);
  assert.match(zh['concept.tags.row_keys_hint'], /删除/);
  assert.match(en['concept.tags.row_keys_hint'], /F2/);
  assert.match(en['concept.tags.row_keys_hint'], /Delete/);
});

test('the name control keeps its scoped focus-visible state for keyboard use', async () => {
  const css = await readModule('domains/concept/concept-tags.css');
  assert.ok(css.includes('.concept-tags__name {'));
  assert.ok(css.includes('.concept-tags__name:focus-visible'));
  assert.match(css, /\.concept-tags__name:focus-visible \{[^}]*outline: 2px solid var\(--focus\)/);
  assert.ok(!/^\s*button\b/m.test(css), 'focus rules stay scoped under the panel class');
});
