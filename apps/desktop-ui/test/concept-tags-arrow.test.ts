// Concept Tags row arrow/Home/End focus navigation contract (round 158).
//
// A focused tag name button moves focus between the currently painted row name
// buttons: ArrowUp/ArrowDown step one row, Home/End jump to the first/last row
// and every edge clamps (no wrap). The helper only returns a target name; the
// panel reads the enabled name buttons from the DOM at key time, so search
// filtering, a rename input replacing its name button and disabled rows are
// already reflected. Navigation never clicks a row, changes the current tag,
// opens a rename/delete, writes the store or calls IPC; Enter/Space and the
// existing F2/Delete row keys stay untouched.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONCEPT_TAG_NAME_NAVIGATION_KEYS,
  conceptTagNameNavigation,
  conceptTagRowKeyAction,
  conceptTagsFilterRows,
  isConceptTagNameNavigationKey,
} from '../src/domains/concept/tags.ts';

const baseModifiers = { ctrl: false, alt: false, meta: false, shift: false };
const baseGuards = { busy: false, renaming: false, confirming: false, colorEditing: false };

function nav(names, current, key, options = {}) {
  return conceptTagNameNavigation(
    names,
    current,
    key,
    options.composing ?? false,
    { ...baseModifiers, ...(options.modifiers ?? {}) },
    { ...baseGuards, ...(options.guards ?? {}) },
  );
}

test('only ArrowUp, ArrowDown, Home and End are tag-name navigation keys', () => {
  assert.deepEqual([...CONCEPT_TAG_NAME_NAVIGATION_KEYS], ['ArrowUp', 'ArrowDown', 'Home', 'End']);
  for (const key of CONCEPT_TAG_NAME_NAVIGATION_KEYS) {
    assert.equal(isConceptTagNameNavigationKey(key), true, key);
  }
  for (const key of ['ArrowLeft', 'ArrowRight', 'Enter', ' ', 'F2', 'Delete', 'Tab', 'a', 'Home ']) {
    assert.equal(isConceptTagNameNavigationKey(key), false, key);
    assert.deepEqual(nav(['A', 'B', 'C'], 'B', key), { handled: false, target: null }, key);
  }
  // Enter/Space stay native button activation; F2/Delete stay row actions.
  assert.equal(conceptTagRowKeyAction(
    'F2', false, baseModifiers, baseGuards,
  ), 'rename');
  assert.equal(conceptTagRowKeyAction(
    'Delete', false, baseModifiers, baseGuards,
  ), 'remove');
});

test('ArrowUp/ArrowDown step one row and cancel at the ends without wrapping', () => {
  const names = ['0', 'Walls', 'Doors'];
  assert.deepEqual(nav(names, '0', 'ArrowDown'), { handled: true, target: 'Walls' });
  assert.deepEqual(nav(names, 'Walls', 'ArrowDown'), { handled: true, target: 'Doors' });
  assert.deepEqual(nav(names, 'Walls', 'ArrowUp'), { handled: true, target: '0' });
  assert.deepEqual(nav(names, 'Doors', 'ArrowUp'), { handled: true, target: 'Walls' });
  // Edge clamp: focus stays where it is.
  assert.deepEqual(nav(names, '0', 'ArrowUp'), { handled: true, target: null });
  assert.deepEqual(nav(names, 'Doors', 'ArrowDown'), { handled: true, target: null });
  // Home/End jump to the ends and also stay put when already there.
  assert.deepEqual(nav(names, 'Walls', 'Home'), { handled: true, target: '0' });
  assert.deepEqual(nav(names, 'Walls', 'End'), { handled: true, target: 'Doors' });
  assert.deepEqual(nav(names, '0', 'Home'), { handled: true, target: null });
  assert.deepEqual(nav(names, 'Doors', 'End'), { handled: true, target: null });
});

test('empty, single-row, unknown-current and filtered lists stay safe', () => {
  for (const key of CONCEPT_TAG_NAME_NAVIGATION_KEYS) {
    assert.deepEqual(nav([], '', key), { handled: true, target: null }, `empty ${key}`);
    assert.deepEqual(nav(['Only'], 'Only', key), { handled: true, target: null }, `single ${key}`);
    assert.deepEqual(nav(['A', 'B'], 'Missing', key), { handled: true, target: null }, `unknown ${key}`);
  }
  // The panel passes the names of the painted rows only.
  const rows = [{ name: 'Walls' }, { name: 'Doors' }, { name: 'Wall trim' }];
  const filtered = conceptTagsFilterRows(rows, 'wall').map(row => row.name);
  assert.deepEqual(filtered, ['Walls', 'Wall trim']);
  assert.deepEqual(nav(filtered, 'Walls', 'ArrowDown'), { handled: true, target: 'Wall trim' });
  assert.deepEqual(nav(filtered, 'Walls', 'End'), { handled: true, target: 'Wall trim' });
  assert.deepEqual(nav(filtered, 'Wall trim', 'ArrowDown'), { handled: true, target: null });
  // A row whose name button was replaced by the rename input is absent too.
  assert.deepEqual(nav(['Walls', 'Wall trim'], 'Walls', 'ArrowDown'),
    { handled: true, target: 'Wall trim' });
});

test('IME, modifier chords and open editors or confirmations keep navigation inert', () => {
  for (const key of CONCEPT_TAG_NAME_NAVIGATION_KEYS) {
    assert.deepEqual(nav(['A', 'B'], 'A', key, { composing: true }),
      { handled: false, target: null }, `${key} composing`);
    for (const modifier of ['ctrl', 'alt', 'meta', 'shift']) {
      assert.deepEqual(nav(['A', 'B'], 'A', key, { modifiers: { [modifier]: true } }),
        { handled: false, target: null }, `${key} ${modifier}`);
    }
    for (const guard of ['busy', 'renaming', 'confirming', 'colorEditing']) {
      assert.deepEqual(nav(['A', 'B'], 'A', key, { guards: { [guard]: true } }),
        { handled: false, target: null }, `${key} ${guard}`);
    }
  }
});

test('the panel wires navigation to the enabled row name buttons only', async () => {
  const source = await readModule('domains/concept/ConceptTagsPanel.tsx');
  const list = await readModule('domains/concept/TagsPanelList.tsx');
  const row = await readModule('domains/concept/TagsPanelRow.tsx');
  const editor = await readModule('domains/concept/TagsColorEditor.tsx');

  assert.ok(source.includes('conceptTagNameNavigation,'));
  assert.ok(source.includes('function composing(event: React.KeyboardEvent<Element>): boolean {'));
  assert.ok(source.includes('event.nativeEvent.isComposing || event.keyCode === 229'));

  const navStart = source.indexOf('const navigateRowName');
  const navEnd = source.indexOf('const rowNameKeyDown', navStart);
  assert.ok(navStart > 0 && navEnd > navStart, 'navigateRowName handler exists');
  const handler = source.slice(navStart, navEnd);
  assert.ok(handler.includes('event.defaultPrevented || event.target !== event.currentTarget'));
  assert.ok(handler.includes("event.currentTarget.closest('.concept-tags__list')"));
  assert.ok(handler.includes(
    "scope.querySelectorAll<HTMLButtonElement>('button.concept-tags__name:not(:disabled)')",
  ));
  assert.ok(handler.includes('button.dataset.tagName ?? button.textContent'));
  assert.ok(handler.includes('const focusedName = event.currentTarget.dataset.tagName'));
  assert.ok(handler.includes('conceptTagNameNavigation('));
  assert.ok(handler.includes('composing(event)'));
  assert.ok(handler.includes('busy: state.busy'));
  assert.ok(handler.includes('renaming: form.rename !== null'));
  assert.ok(handler.includes('confirming: form.remove !== null'));
  assert.ok(handler.includes('colorEditing: colorDraft !== null'));
  assert.ok(handler.includes('if (!navigation.handled) return false;'));
  assert.ok(handler.includes('event.preventDefault();'));
  assert.ok(handler.includes('event.stopPropagation();'));
  assert.ok(handler.indexOf('if (!navigation.handled) return false;') < handler.indexOf('event.preventDefault();'),
    'unhandled or guarded keys never default-prevent');
  assert.ok(handler.indexOf('event.stopPropagation();') < handler.indexOf('next.focus()'),
    'focus movement happens after the key is consumed');
  assert.ok(handler.includes('if (navigation.target === null) return true;'));
  assert.ok(handler.includes('if (next !== undefined && !next.disabled) next.focus();'));
  // Pure local focus movement: no write, IPC, command, click or state update.
  assert.ok(!/\bstore\./.test(handler), 'no store write in navigation');
  assert.ok(!handler.includes('invoke'));
  assert.ok(!handler.includes('runCommand'));
  assert.ok(!handler.includes('setForm'));
  assert.ok(!handler.includes('setColorDraft'));
  assert.ok(!handler.includes('setQuery'));
  assert.ok(!/\.click\s*\(/.test(handler), 'never hand-writes a click');
  assert.ok(!handler.includes('addEventListener'));

  // The existing row handler runs navigation first and keeps F2/Delete.
  const rowStart = source.indexOf('const rowNameKeyDown');
  const rowEnd = source.indexOf('return (', rowStart);
  const rowHandler = source.slice(rowStart, rowEnd);
  assert.ok(rowHandler.includes('if (navigateRowName(event)) return;'));
  assert.ok(rowHandler.includes('conceptTagRowKeyAction('));
  assert.ok(rowHandler.indexOf('navigateRowName(event)') < rowHandler.indexOf('conceptTagRowKeyAction('));
  assert.ok(rowHandler.includes('if (action === null) return;'));
  assert.ok(rowHandler.includes('conceptTagsBeginRename(previous, layer.name)'));
  assert.ok(rowHandler.includes('conceptTagsRequestRemove(previous, layer.name)'));
  assert.ok(!rowHandler.includes('conceptTagNameNavigation'));

  assert.equal(source.split('navigateRowName').length - 1, 2,
    'handler definition plus one call from the names handler');

  // The name button carries the desktop-only data attribute, title hint, the
  // existing shortcut list and the same single key binding; native activation
  // stays untouched (no onClick, no click dispatch).
  const nameAt = row.indexOf('className="concept-tags__name"');
  assert.ok(nameAt > 0);
  const nameStart = row.lastIndexOf('<button', nameAt);
  const nameEnd = row.indexOf('</button>', nameAt);
  const nameButton = row.slice(nameStart, nameEnd);
  assert.ok(nameButton.includes('data-tag-name={layer.name}'));
  assert.ok(nameButton.includes('aria-keyshortcuts="F2 Delete"'));
  assert.ok(nameButton.includes('onKeyDown={onNameKeyDown}'));
  assert.ok(source.includes('onNameKeyDown={rowNameKeyDown}'));
  assert.ok(list.includes('onNameKeyDown={event => onNameKeyDown(layer, event)}'));
  assert.ok(nameButton.includes("t('concept.tags.name_nav_hint')"));
  assert.ok(nameButton.includes("t('concept.tags.row_keys_hint')"));
  assert.ok(nameButton.includes('onDoubleClick={onNameDoubleClick}'));
  assert.ok(nameButton.includes('disabled={busy}'));
  assert.ok(!nameButton.includes('onClick'), 'Enter/Space keep the native button behavior');
  assert.ok(!nameButton.includes('.click('));

  // The list/table/row and the other row controls stay without this handler.
  const listAt = list.indexOf('className="concept-tags__list"');
  const listOpen = list.slice(list.lastIndexOf('<div', listAt), list.indexOf('>', listAt) + 1);
  assert.ok(!listOpen.includes('onKeyDown'));
  const rowAt = row.indexOf('className="concept-tags__row"');
  assert.ok(rowAt > 0);
  const rowOpen = row.slice(row.lastIndexOf('<div', rowAt), row.indexOf('>', rowAt) + 1);
  assert.ok(!rowOpen.includes('onKeyDown'));
  assert.equal(source.split('onKeyDown={event => rowNameKeyDown(layer, event)}').length - 1, 0);
  assert.equal(source.split('onNameKeyDown={event => rowNameKeyDown(layer, event)}').length - 1, 0);
  assert.equal(source.split('onNameKeyDown={rowNameKeyDown}').length - 1, 1);
  assert.equal(list.split('onKeyDown={event => rowNameKeyDown(layer, event)}').length - 1, 0);
  assert.equal(list.split('onNameKeyDown={event => onNameKeyDown(layer, event)}').length - 1, 1);
  assert.equal(row.split('onKeyDown={onNameKeyDown}').length - 1, 1);
  assert.ok(!source.includes('cad_command'), 'no new host command or IPC name');
  assert.ok(!source.includes('runCommand'), 'no command dispatch from navigation');

  // No new state or ref was added for navigation.
  assert.equal((source.match(/\buseState[<(]/g) ?? []).length, 3);
  assert.equal((source.match(/\buseRef[<(]/g) ?? []).length, 7,
    'six original refs plus the document identity guard');

  // Existing search, store writes, colour, linetype, current and confirmation
  // controls remain in place.
  for (const needle of [
    'conceptTagsFilterRows(state.layers, query)',
    'conceptTagsHiddenEditors(state.layers, text,',
    'store.createLayer(name)',
    'store.renameLayer(rename.layer, name)',
    'store.deleteLayer(name)',
    'store.setActive(layer.name)',
    'store.setVisible(layer.name, toggledVisibility(layer))',
    "store.setProperty(plan.layer, 'color', plan.value)",
    "store.setProperty(plan.layer, 'linetype', plan.value)",
    'conceptTagsColorPlan(colorDraft)',
    'conceptTagLinetypePlan(layer.name, field, value)',
    'conceptTagsRequestRemove(previous, layer.name)',
    'conceptTagsCancelRemove',
    'conceptTagsBeginRename',
    'conceptTagsEndRename',
  ]) {
    assert.ok(source.includes(needle), needle);
  }
  assert.ok(row.includes("aria-current={layer.name === current ? 'true' : undefined}"));
  assert.ok(list.includes('className="concept-tags__confirm"'));
  assert.ok(list.includes('<TagsColorEditor'));
  assert.ok(editor.includes('className="concept-tags__color"'));
  assert.ok(list.includes('role="table"'));
});

test('the navigation hint is bilingual and names no product or development term', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.tags.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.tags.')).sort();
  assert.deepEqual(zhKeys, enKeys);

  const forbidden = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bhost\b|宿主|pending|stub/i;
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    const hint = catalog['concept.tags.name_nav_hint'];
    assert.equal(typeof hint, 'string', `${locale} missing key`);
    assert.ok(hint.trim().length > 0);
    assert.doesNotMatch(hint, forbidden, `${locale} name_nav_hint`);
  }
  assert.match(zh['concept.tags.name_nav_hint'], /方向键/);
  assert.match(zh['concept.tags.name_nav_hint'], /Home\/End/);
  assert.match(en['concept.tags.name_nav_hint'], /Arrow keys/);
  assert.match(en['concept.tags.name_nav_hint'], /Home and End/);

  const css = await readModule('domains/concept/concept-tags.css');
  const cssCode = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.ok(css.includes('.concept-tags__name:focus-visible'));
  assert.match(css, /\.concept-tags__name:focus-visible \{[^}]*outline: 2px solid var\(--focus\)/);
  assert.doesNotMatch(cssCode, /SketchUp|Trimble|2026|2027/i);
});
