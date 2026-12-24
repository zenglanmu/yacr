// Concept Components panel row arrow/Home/End focus navigation contract (round 162).
//
// A focused real component row moves focus between the currently rendered,
// focusable rows: ArrowUp/ArrowDown step one row, Home/End jump to the
// first/last row and every edge clamps (no wrap). The pure helper works over
// the visible rows only; the focus glue reads each rendered row's live
// `tabIndex` at key time so disabled/unavailable rows are skipped without
// leaving the list. Focus navigation never inserts, replaces, double-clicks,
// selects, opens a command, calls IPC or writes storage; Enter/Space keep the
// existing single insert path, IME and modifier chords stay inert, and row
// action buttons keep their own keys (the handler requires target ===
// currentTarget).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  COMPONENT_ROW_NAVIGATION_KEYS,
  componentsRowNavigation,
  isComponentRowNavigationKey,
} from '../src/domains/concept/components.ts';
import { componentRowFocusByKey } from '../src/domains/concept/components-row-focus.ts';

const baseModifiers = { ctrl: false, alt: false, meta: false, shift: false };

function nav(rows, current, key, options = {}) {
  return componentsRowNavigation(
    rows,
    current,
    key,
    options.composing ?? false,
    { ...baseModifiers, ...(options.modifiers ?? {}) },
  );
}

function focusKey(rows, current, key, options = {}) {
  return componentRowFocusByKey(
    rows,
    current,
    key,
    options.composing ?? false,
    { ...baseModifiers, ...(options.modifiers ?? {}) },
  );
}

function fakeRow(position, tabIndex = 0) {
  const calls = [];
  return {
    dataset: position === undefined ? {} : { componentRow: String(position) },
    tabIndex,
    focus() { calls.push(position); },
    calls,
  };
}

test('only ArrowUp, ArrowDown, Home and End are component-row navigation keys', () => {
  assert.deepEqual([...COMPONENT_ROW_NAVIGATION_KEYS], ['ArrowUp', 'ArrowDown', 'Home', 'End']);
  for (const key of COMPONENT_ROW_NAVIGATION_KEYS) {
    assert.equal(isComponentRowNavigationKey(key), true, key);
  }
  for (const key of ['ArrowLeft', 'ArrowRight', 'Enter', ' ', 'F2', 'Delete', 'Tab', 'Helm', 'a']) {
    assert.equal(isComponentRowNavigationKey(key), false, key);
    assert.deepEqual(nav([0, 1, 2], 1, key), { handled: false, target: null }, key);
  }
});

test('ArrowUp/ArrowDown step one focusable row and clamp at the ends without wrapping', () => {
  const rows = [0, 1, 2];
  assert.deepEqual(nav(rows, 0, 'ArrowDown'), { handled: true, target: 1 });
  assert.deepEqual(nav(rows, 1, 'ArrowDown'), { handled: true, target: 2 });
  assert.deepEqual(nav(rows, 1, 'ArrowUp'), { handled: true, target: 0 });
  assert.deepEqual(nav(rows, 2, 'ArrowUp'), { handled: true, target: 1 });
  assert.deepEqual(nav(rows, 0, 'ArrowUp'), { handled: true, target: null });
  assert.deepEqual(nav(rows, 2, 'ArrowDown'), { handled: true, target: null });
  assert.deepEqual(nav(rows, 1, 'Home'), { handled: true, target: 0 });
  assert.deepEqual(nav(rows, 1, 'End'), { handled: true, target: 2 });
  assert.deepEqual(nav(rows, 0, 'Home'), { handled: true, target: null });
  assert.deepEqual(nav(rows, 2, 'End'), { handled: true, target: null });
});

test('disabled rows are absent from the visible list and are skipped by every key', () => {
  // Row 1 is not focusable (unnamed/unavailable insert); the DOM glue passes
  // only focusable render positions in list order.
  const visible = [0, 2, 3];
  assert.deepEqual(nav(visible, 0, 'ArrowDown'), { handled: true, target: 2 });
  assert.deepEqual(nav(visible, 2, 'ArrowUp'), { handled: true, target: 0 });
  assert.deepEqual(nav(visible, 2, 'ArrowDown'), { handled: true, target: 3 });
  assert.deepEqual(nav(visible, 3, 'ArrowUp'), { handled: true, target: 2 });
  assert.deepEqual(nav(visible, 0, 'ArrowUp'), { handled: true, target: null });
  assert.deepEqual(nav(visible, 3, 'ArrowDown'), { handled: true, target: null });
  assert.deepEqual(nav(visible, 2, 'Home'), { handled: true, target: 0 });
  assert.deepEqual(nav(visible, 0, 'End'), { handled: true, target: 3 });
  // A current position that is not focusable (was disabled) never guesses.
  for (const key of COMPONENT_ROW_NAVIGATION_KEYS) {
    assert.deepEqual(nav(visible, 1, key), { handled: true, target: null }, `non-focusable ${key}`);
  }
});

test('empty, single-row, search-filtered and unknown-current lists stay safe', () => {
  for (const key of COMPONENT_ROW_NAVIGATION_KEYS) {
    assert.deepEqual(nav([], 0, key), { handled: true, target: null }, `empty ${key}`);
    assert.deepEqual(nav([5], 5, key), { handled: true, target: null }, `single ${key}`);
    assert.deepEqual(nav([0, 1], 9, key), { handled: true, target: null }, `unknown ${key}`);
    // After search filtering only the visible row position remains.
    assert.deepEqual(nav([2], 2, key), { handled: true, target: null }, `filtered ${key}`);
  }
});

test('IME, modifier chords and activation keys keep navigation inert', () => {
  for (const key of COMPONENT_ROW_NAVIGATION_KEYS) {
    assert.deepEqual(nav([0, 1, 2], 0, key, { composing: true }),
      { handled: false, target: null }, `${key} composing`);
    for (const modifier of ['ctrl', 'alt', 'meta', 'shift']) {
      assert.deepEqual(nav([0, 1, 2], 0, key, { modifiers: { [modifier]: true } }),
        { handled: false, target: null }, `${key} ${modifier}`);
    }
  }
  // Enter/Space remain activation keys: never handled by navigation.
  assert.deepEqual(nav([0, 1], 0, 'Enter'), { handled: false, target: null });
  assert.deepEqual(nav([0, 1], 0, ' '), { handled: false, target: null });
});

test('the focus glue moves focus only to focusable rows and never clicks or activates', () => {
  {
    const rows = [fakeRow(0), fakeRow(1, -1), fakeRow(2)];
    assert.deepEqual(focusKey(rows, 0, 'ArrowDown'), { handled: true, target: 2 });
    assert.deepEqual(rows[2].calls, [2]);
    assert.deepEqual(rows[0].calls, []);
    assert.deepEqual(rows[1].calls, [], 'the disabled row never receives focus');
  }
  {
    const rows = [fakeRow(0), fakeRow(1, -1), fakeRow(2)];
    assert.deepEqual(focusKey(rows, 2, 'ArrowUp'), { handled: true, target: 0 });
    assert.deepEqual(rows[0].calls, [0]);
    assert.deepEqual(rows[1].calls, []);
  }
  {
    const rows = [fakeRow(0), fakeRow(1, -1), fakeRow(2)];
    assert.deepEqual(focusKey(rows, 0, 'End'), { handled: true, target: 2 });
    assert.deepEqual(rows[2].calls, [2]);
    assert.deepEqual(focusKey(rows, 2, 'Home'), { handled: true, target: 0 });
    assert.deepEqual(rows[0].calls, [0]);
  }
  // At the edges there is no target and no focus call.
  {
    const rows = [fakeRow(0), fakeRow(1, -1), fakeRow(2)];
    assert.deepEqual(focusKey(rows, 0, 'ArrowUp'), { handled: true, target: null });
    assert.deepEqual(focusKey(rows, 2, 'ArrowDown'), { handled: true, target: null });
    assert.deepEqual(rows.flatMap(row => row.calls), []);
  }
  // Unknown current, no rows, all rows disabled and rows without a position
  // are all safe and never move focus.
  {
    const rows = [fakeRow(0), fakeRow(1)];
    assert.deepEqual(focusKey(rows, 9, 'ArrowDown'), { handled: true, target: null });
    assert.deepEqual(focusKey([], 0, 'ArrowDown'), { handled: true, target: null });
    assert.deepEqual(rows.flatMap(row => row.calls), []);
  }
  {
    const rows = [fakeRow(0, -1), fakeRow(1, -1)];
    assert.deepEqual(focusKey(rows, 0, 'ArrowDown'), { handled: true, target: null });
    assert.deepEqual(rows.flatMap(row => row.calls), []);
  }
  {
    const rows = [fakeRow(0), fakeRow(undefined)];
    assert.deepEqual(focusKey(rows, 0, 'ArrowDown'), { handled: true, target: null });
    assert.deepEqual(rows[0].calls, []);
    assert.deepEqual(rows[1].calls, []);
  }
  // Enter/Space/stray keys and IME/modifier events are not consumed.
  for (const key of ['Enter', ' ', 'ArrowLeft', 'ArrowRight', 'F2', 'Delete', 'Tab']) {
    const rows = [fakeRow(0), fakeRow(1)];
    assert.deepEqual(focusKey(rows, 0, key), { handled: false, target: null }, key);
    assert.deepEqual(rows.flatMap(row => row.calls), [], key);
  }
  for (const options of [
    { composing: true },
    { modifiers: { ctrl: true } },
    { modifiers: { alt: true } },
    { modifiers: { meta: true } },
    { modifiers: { shift: true } },
  ]) {
    const rows = [fakeRow(0), fakeRow(1)];
    assert.deepEqual(focusKey(rows, 0, 'ArrowDown', options), { handled: false, target: null },
      JSON.stringify(options));
    assert.deepEqual(rows.flatMap(row => row.calls), []);
  }
  // Focus navigation never hand-clicks or activates a row.
  const untouched = [fakeRow(0), fakeRow(1)];
  for (const row of untouched) assert.equal('click' in row, false);
});

test('the panel wires navigation to the currently rendered row list only', async () => {
  const source = await readModule('domains/concept/ComponentsPanel.tsx');
  const focus = await readModule('domains/concept/components-row-focus.ts');

  assert.ok(source.includes("import { componentRowFocusByKey } from './components-row-focus.ts';"));

  const navStart = source.indexOf('const navigateRow =');
  const navEnd = source.indexOf('return (', navStart);
  assert.ok(navStart > 0 && navEnd > navStart, 'navigateRow handler exists before the JSX');
  const handler = source.slice(navStart, navEnd);
  assert.ok(handler.includes('if (event.defaultPrevented || event.target !== event.currentTarget) return false;'));
  assert.ok(handler.includes("event.currentTarget.closest('.concept-components__list')"));
  assert.ok(handler.includes("scope.querySelectorAll<HTMLElement>('.concept-components__row')"));
  assert.ok(handler.includes('componentRowFocusByKey('));
  assert.ok(handler.includes('Number(event.currentTarget.dataset.componentRow)'));
  assert.ok(handler.includes('event.nativeEvent.isComposing || event.keyCode === 229'));
  assert.ok(handler.includes('{ ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey }'));
  assert.ok(handler.includes('if (!handled) return false;'));
  assert.ok(handler.includes('event.preventDefault();'));
  assert.ok(handler.includes('event.stopPropagation();'));
  assert.ok(handler.indexOf('if (!handled) return false;') < handler.indexOf('event.preventDefault();'),
    'unhandled or guarded keys never default-prevent');
  // Navigation is pure focus: no insert/replace/select, command, IPC or state.
  for (const forbidden of [
    'insertComponent', 'replaceSelected', 'submitCommand', 'runCommand', 'invoke',
    'shell.', 'setName', 'setQuery', 'setInsertError', 'setReplaceError', 'setExplodeError',
    'localStorage', 'sessionStorage', 'fetch(', 'cad_command', 'useState', 'useRef',
  ]) {
    assert.ok(!handler.includes(forbidden), `navigateRow must not ${forbidden}`);
  }
  assert.ok(!/\.click\s*\(/.test(handler), 'never hand-writes a click');
  assert.ok(!handler.includes("'Enter'"));
  assert.ok(!handler.includes("' '"));
  assert.ok(!handler.includes("event.key === 'Enter'"));

  // The focus glue reads the live rows, asks the pure helper, consumes only
  // handled keys and focuses only an existing focusable target.
  assert.ok(focus.includes('componentsRowNavigation(positions, current, key, composing, modifiers)'));
  assert.ok(focus.includes('const focusable = rows.filter(row => {'));
  assert.ok(focus.includes('const position = Number(row.dataset.componentRow);'));
  assert.ok(focus.includes('return row.tabIndex === 0 && Number.isInteger(position);'));
  assert.ok(focus.includes('const positions = focusable.map(row => Number(row.dataset.componentRow));'));
  assert.ok(focus.includes('if (!navigation.handled) return { handled: false, target: null };'));
  assert.ok(focus.includes('if (navigation.target === null) return { handled: true, target: null };'));
  assert.ok(focus.includes('const next = focusable.find(row => Number(row.dataset.componentRow) === navigation.target);'));
  assert.ok(focus.includes('if (next === undefined) return { handled: true, target: null };'));
  assert.ok(focus.includes('next.focus();'));
  assert.ok(focus.indexOf('if (!navigation.handled) return { handled: false, target: null };')
    < focus.indexOf('next.focus()'), 'guarded keys never move focus');
  assert.ok(focus.indexOf('event.preventDefault') < 0, 'the panel consumes the key, not the glue');
  for (const forbidden of [
    'insertComponent', 'replaceSelected', 'submitCommand', 'runCommand', 'invoke', 'shell.',
    'setName', 'setQuery', 'setInsertError', 'setReplaceError', 'setExplodeError',
    'localStorage', 'sessionStorage', 'addEventListener', 'cad_command', 'fetch(',
    'useState', 'useRef', 'document.', 'window.',
  ]) {
    assert.ok(!focus.includes(forbidden), `focus glue must not ${forbidden}`);
  }
  assert.ok(!/\.click\s*\(/.test(focus), 'never hand-writes a click');
  assert.ok(!focus.includes("'Enter'"));
  assert.ok(!focus.includes("' '"));

  // The row's key handler runs navigation first, keeps Enter/Space on the one
  // insert path and never intercepts inner action buttons.
  assert.ok(source.includes('data-component-row={index}'));
  assert.ok(source.includes('tabIndex={insertDisabled ? undefined : 0}'));
  assert.ok(source.includes('className="concept-components__row"'));
  const keyStart = source.indexOf('onKeyDown={event => {');
  const keyEnd = source.indexOf('<span className="concept-components__thumb"', keyStart);
  assert.ok(keyStart > 0 && keyEnd > keyStart, 'row key handler exists');
  const rowKey = source.slice(keyStart, keyEnd);
  assert.ok(rowKey.includes('if (event.target !== event.currentTarget) return;'));
  assert.ok(rowKey.includes('if (navigateRow(event)) return;'));
  assert.ok(rowKey.includes("if (event.key !== 'Enter' && event.key !== ' ') return;"));
  assert.ok(rowKey.includes('if (event.repeat) return;'));
  assert.ok(rowKey.includes('event.preventDefault();'));
  assert.ok(rowKey.includes('insertComponent(insertCommand);'));
  assert.ok(rowKey.indexOf('event.target !== event.currentTarget') < rowKey.indexOf('navigateRow(event)'));
  assert.ok(rowKey.indexOf('navigateRow(event)') < rowKey.indexOf("event.key !== 'Enter'"));
  assert.ok(rowKey.indexOf("event.key !== 'Enter'") < rowKey.indexOf('event.repeat'));
  assert.ok(rowKey.indexOf('event.repeat') < rowKey.indexOf('event.preventDefault();'));
  assert.ok(rowKey.indexOf('event.preventDefault();') < rowKey.indexOf('insertComponent(insertCommand);'));
  assert.equal(rowKey.split('insertComponent(insertCommand)').length - 1, 1,
    'Enter/Space inserts once through the shared handler');
  assert.equal(rowKey.split('navigateRow(event)').length - 1, 1);
  assert.ok(!rowKey.includes('stopPropagation'), 'Enter/Space keep their existing handler untouched');
  assert.equal(source.split('onKeyDown=').length - 1, 1, 'only the row carries a key handler');
  assert.equal(source.split('navigateRow').length - 1, 2,
    'handler definition plus one call from the row key handler');
  assert.equal(source.split('insertComponent(insertCommand)').length - 1, 3,
    'the Insert button, double-click and Enter/Space call the same handler');
  assert.equal(source.split('shell.submitCommand(command)').length - 1, 1);
  assert.equal((source.match(/invoke\('cad_command'/g) ?? []).length, 1);
  assert.equal((source.match(/\buseState[<(]/g) ?? []).length, 5);
  assert.equal((source.match(/\buseRef[<(]/g) ?? []).length, 1,
    'the document identity guard is the only ref');
  assert.ok(source.includes('const documentRef = useRef<string | null>(documentLabel);'));
  assert.ok(!source.includes('localStorage'));
  assert.ok(!source.includes('sessionStorage'));
  assert.ok(!source.includes('queueCadCommand'));

  // Existing insert/replace/double-click/search/create/unique/explode/aria
  // behavior stays on the page.
  for (const needle of [
    'const insertComponent = (command: string | null) => {',
    'componentRowInsertCommand(block.name, {',
    'componentReplaceCommand(block.name)',
    'componentDefineCommand(name)',
    'componentMakeUniqueCommand()',
    'componentExplodeCommand()',
    "shell.canCommand('INSERT')",
    "shell.canCommand('BLOCK')",
    "shell.canCommand('MAKEUNIQUE')",
    "shell.canCommand('REPLACECOMPONENT')",
    "shell.canCommand('EXPLODE')",
    'disabled={insertDisabled}',
    'disabled={replaceDisabled}',
    'disabled={!gates.canCreate}',
    'disabled={!gates.canMakeUnique}',
    'disabled={!gates.canExplode}',
    "title={rowTitle}",
    'role="alert"',
    'role="search"',
    'componentPanelRows(blocks, query)',
    "t('concept.components.row_nav_hint')",
    "t('concept.components.hint')",
  ]) {
    assert.ok(source.includes(needle), needle);
  }
  assert.ok(source.includes('onDoubleClick={event => {'));
  assert.ok(source.includes("target.closest('button') !== null"));
  assert.ok(source.includes('onClick={() => insertComponent(insertCommand)}'));
});

test('the navigation hint is bilingual, neutral and the row focus ring stays scoped', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.components.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.components.')).sort();
  assert.deepEqual(zhKeys, enKeys);

  const forbidden = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bhost\b|宿主|pending|stub/i;
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    for (const key of Object.keys(catalog).filter(item => item.startsWith('concept.components.'))) {
      assert.doesNotMatch(catalog[key], forbidden, `${locale} ${key}`);
    }
    const hint = catalog['concept.components.row_nav_hint'];
    assert.equal(typeof hint, 'string', `${locale} missing key`);
    assert.ok(hint.trim().length > 0);
    assert.doesNotMatch(hint, forbidden, `${locale} row_nav_hint`);
  }
  assert.match(zh['concept.components.row_nav_hint'], /方向键/);
  assert.match(zh['concept.components.row_nav_hint'], /Home\/End/);
  assert.match(en['concept.components.row_nav_hint'], /Arrow keys/);
  assert.match(en['concept.components.row_nav_hint'], /Home and End/);

  const css = await readModule('domains/concept/concept-components.css');
  const cssCode = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.ok(css.includes('.concept-components__row:focus-visible'));
  assert.match(css, /\.concept-components__row:focus-visible \{[^}]*outline: 2px solid var\(--focus\)/);
  assert.doesNotMatch(cssCode, /SketchUp|Trimble|2026|2027/i);
});
