// Concept Preferences > Shortcuts command list arrow/Home/End focus navigation
// (round 160).
//
// A focused command row button moves focus between the currently painted,
// enabled row buttons: ArrowUp/ArrowDown step one row, Home/End jump to the
// first/last row and every edge clamps (no wrap). The pure helper returns a
// target id; the page reads the enabled list buttons from the DOM at key time.
// Focus navigation never selects a row, opens capture, clears or resets a
// shortcut, writes state or calls IPC; Enter/Space keep native row activation
// and the existing search/capture handlers stay untouched. Plain Node: no DOM,
// source checks are text scans.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  SHORTCUT_LIST_NAVIGATION_KEYS,
  isShortcutListNavigationKey,
  shortcutListNavigation,
} from '../src/domains/concept/preferences-shortcuts.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function nav(ids, current, key, options = {}) {
  return shortcutListNavigation(ids, current, key, options);
}

test('only ArrowUp, ArrowDown, Home and End are command-list navigation keys', () => {
  assert.deepEqual([...SHORTCUT_LIST_NAVIGATION_KEYS], ['ArrowUp', 'ArrowDown', 'Home', 'End']);
  for (const key of SHORTCUT_LIST_NAVIGATION_KEYS) {
    assert.equal(isShortcutListNavigationKey(key), true, key);
  }
  for (const key of ['ArrowLeft', 'ArrowRight', 'Enter', ' ', 'F2', 'Delete', 'Tab', 'a']) {
    assert.equal(isShortcutListNavigationKey(key), false, key);
    assert.deepEqual(nav(['l', 'e', 'c'], 'e', key), { handled: false, target: null }, key);
  }
});

test('ArrowUp/ArrowDown step one visible row and clamp at the ends without wrapping', () => {
  const ids = ['select', 'b', 'e'];
  assert.deepEqual(nav(ids, 'select', 'ArrowDown'), { handled: true, target: 'b' });
  assert.deepEqual(nav(ids, 'b', 'ArrowDown'), { handled: true, target: 'e' });
  assert.deepEqual(nav(ids, 'b', 'ArrowUp'), { handled: true, target: 'select' });
  assert.deepEqual(nav(ids, 'e', 'ArrowUp'), { handled: true, target: 'b' });
  assert.deepEqual(nav(ids, 'select', 'ArrowUp'), { handled: true, target: null });
  assert.deepEqual(nav(ids, 'e', 'ArrowDown'), { handled: true, target: null });
  assert.deepEqual(nav(ids, 'b', 'Home'), { handled: true, target: 'select' });
  assert.deepEqual(nav(ids, 'b', 'End'), { handled: true, target: 'e' });
  assert.deepEqual(nav(ids, 'select', 'Home'), { handled: true, target: null });
  assert.deepEqual(nav(ids, 'e', 'End'), { handled: true, target: null });
});

test('empty, single-row, unknown-current and filtered lists stay safe', () => {
  for (const key of SHORTCUT_LIST_NAVIGATION_KEYS) {
    assert.deepEqual(nav([], '', key), { handled: true, target: null }, `empty ${key}`);
    assert.deepEqual(nav(['l'], 'l', key), { handled: true, target: null }, `single ${key}`);
    assert.deepEqual(nav(['l', 'e'], 'missing', key), { handled: true, target: null }, `unknown ${key}`);
  }
  // The page passes only the visible, enabled row ids in paint order, so a
  // search filter that removed the current row or disabled rows are absent.
  const filtered = ['e', 'cmd:ZOOMOUT'];
  assert.deepEqual(nav(filtered, 'e', 'ArrowDown'), { handled: true, target: 'cmd:ZOOMOUT' });
  assert.deepEqual(nav(filtered, 'cmd:ZOOMOUT', 'ArrowUp'), { handled: true, target: 'e' });
  assert.deepEqual(nav(filtered, 'cmd:ZOOMOUT', 'End'), { handled: true, target: null });
  assert.deepEqual(nav(filtered, 'l', 'ArrowDown'), { handled: true, target: null });
  assert.deepEqual(nav([], 'e', 'ArrowDown'), { handled: true, target: null });
  assert.deepEqual(nav([], 'e', 'End'), { handled: true, target: null });
});

test('IME, modifier chords, active capture and activation keys keep navigation inert', () => {
  for (const key of SHORTCUT_LIST_NAVIGATION_KEYS) {
    assert.deepEqual(nav(['l', 'e'], 'l', key, { composing: true }),
      { handled: false, target: null }, `${key} composing`);
    assert.deepEqual(nav(['l', 'e'], 'l', key, { capturing: true }),
      { handled: false, target: null }, `${key} capturing`);
    for (const modifier of ['ctrl', 'alt', 'meta', 'shift']) {
      assert.deepEqual(nav(['l', 'e'], 'l', key, { modifiers: { [modifier]: true } }),
        { handled: false, target: null }, `${key} ${modifier}`);
    }
    // Explicit `false` modifiers do not block navigation.
    assert.deepEqual(nav(['l', 'e'], 'l', key, {
      modifiers: { ctrl: false, alt: false, meta: false, shift: false },
    }).handled, true, `${key} plain`);
  }
  // Unknown keys and native activation keys are never handled, even with
  // plausible rows and no guards.
  for (const key of ['Enter', ' ', 'ArrowLeft', 'ArrowRight', 'Tab', 'x']) {
    assert.deepEqual(nav(['l', 'e'], 'l', key), { handled: false, target: null }, key);
  }
  assert.deepEqual(nav(['l', 'e'], 'l', 'Enter', { capturing: true }),
    { handled: false, target: null });
});

test('the page wires navigation to the enabled command list buttons only', async () => {
  const source = await readModule('domains/concept/ConceptShortcutsPage.tsx');
  const list = await readModule('domains/concept/ShortcutsCommandList.tsx');
  const side = await readModule('domains/concept/ShortcutsSidePanel.tsx');
  const helper = await readModule('domains/concept/preferences-shortcuts.ts');

  assert.ok(source.includes(
    "import {\n  CONCEPT_SHORTCUT_FUNCTIONS,\n  shortcutListNavigation,\n} from './preferences-shortcuts.ts';",
  ));

  const handlerStart = source.indexOf('function onRowKeyDown');
  const handlerEnd = source.indexOf('function beginCapture', handlerStart);
  assert.ok(handlerStart > 0 && handlerEnd > handlerStart, 'row key handler exists');
  const handler = source.slice(handlerStart, handlerEnd);
  assert.ok(handler.includes('if (capturing) return;'));
  assert.ok(handler.includes('event.defaultPrevented || event.target !== event.currentTarget'));
  assert.ok(handler.includes("event.currentTarget.closest('.concept-preferences__list')"));
  assert.ok(handler.includes("'button.concept-preferences__list-button:not(:disabled)'"));
  assert.ok(handler.includes('Array.from(list.querySelectorAll<HTMLButtonElement>('));
  assert.ok(handler.includes("event.currentTarget.dataset.shortcutRow ?? ''"));
  assert.ok(handler.includes('shortcutListNavigation('));
  assert.ok(handler.includes("buttons.map(button => button.dataset.shortcutRow ?? '')"));
  assert.ok(handler.includes('event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229'));
  assert.ok(handler.includes('{ ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey }'));
  assert.ok(handler.includes('capturing,'));
  assert.ok(handler.includes('if (!navigation.handled) return;'));
  assert.ok(handler.indexOf('if (!navigation.handled) return;') < handler.indexOf('event.preventDefault();'),
    'unhandled or guarded keys never default-prevent');
  assert.ok(handler.includes('event.preventDefault();'));
  assert.ok(handler.includes('event.stopPropagation();'));
  assert.ok(handler.includes('if (navigation.target === null) return;'));
  assert.ok(handler.includes("buttons.find(button => (button.dataset.shortcutRow ?? '') === navigation.target)"));
  assert.ok(handler.includes('if (next !== undefined && !next.disabled) next.focus();'));
  assert.ok(handler.indexOf('if (!navigation.handled) return;') < handler.indexOf('next.focus()'),
    'guarded keys never move focus');
  // Navigation only moves focus: no selection, capture, error, click, command
  // or IPC/state change happens from a focus key.
  for (const forbidden of [
    'selectRow', 'setSelectedId', 'setCapturing', 'setError', 'submitCommand',
    'runCommand', 'invoke', 'shell.', 'localStorage', 'sessionStorage',
    'fetch(', 'addEventListener', 'cad_command', 'cad_set_',
  ]) {
    assert.ok(!handler.includes(forbidden), `row key handler must not use ${forbidden}`);
  }
  assert.ok(!/\.click\s*\(/.test(handler), 'never hand-writes a click');
  assert.ok(!handler.includes("'Enter'"));
  assert.ok(!handler.includes("' '"));
  assert.ok(!handler.includes("'ArrowLeft'"));
  assert.ok(!handler.includes("'ArrowRight'"));

  // Only the command list row button binds the navigation handler; the search
  // input and capture input keep their own handlers.
  assert.equal(source.split('function onRowKeyDown').length - 1, 1,
    'one row navigation handler definition');
  assert.equal(list.split('onKeyDown={onRowKeyDown}').length - 1, 1,
    'one binding on the command row button');
  assert.equal(source.split('onKeyDown={onAddKeyDown}').length - 1, 0,
    'the page forwards the capture handler instead of binding it');
  assert.equal(side.split('onKeyDown={onAddKeyDown}').length - 1, 1,
    'capture input keeps its own key handler');
  assert.equal(source.split('onKeyDown={onRowKeyDown}').length - 1, 0);
  const searchStart = source.indexOf('className="concept-preferences__search-input"');
  const searchEnd = source.indexOf('/>', searchStart);
  assert.ok(searchStart > 0 && searchEnd > searchStart);
  const search = source.slice(searchStart, searchEnd);
  assert.ok(!search.includes('onKeyDown'));
  assert.ok(search.includes('onChange={event => setFilter(event.target.value)}'));

  const buttonStart = list.indexOf('className={`concept-preferences__list-button');
  const buttonEnd = list.indexOf('</button>', buttonStart);
  assert.ok(buttonStart > 0 && buttonEnd > buttonStart);
  const button = list.slice(buttonStart, buttonEnd);
  assert.ok(button.includes('data-shortcut-row={row.id}'));
  assert.ok(button.includes('aria-keyshortcuts="ArrowUp ArrowDown Home End"'));
  assert.ok(button.includes('onKeyDown={onRowKeyDown}'));
  assert.ok(button.includes('onClick={() => onSelectRow(row.id)}'));
  assert.equal(button.split('onClick=').length - 1, 1);
  assert.equal(button.split('onKeyDown=').length - 1, 1);
  assert.ok(!button.includes('.click('));

  // The list container and row wrapper never intercept keys; the existing
  // search, selection, capture, clear, reset, error and aria behavior stays.
  const listAt = list.indexOf('className="concept-preferences__list"');
  const listOpen = list.slice(list.lastIndexOf('<ul', listAt), list.indexOf('>', listAt) + 1);
  assert.ok(!listOpen.includes('onKeyDown'));
  const rowAt = list.indexOf('className="concept-preferences__list-row"');
  const rowOpen = list.slice(list.lastIndexOf('<li', rowAt), list.indexOf('>', rowAt) + 1);
  assert.ok(!rowOpen.includes('onKeyDown'));
  for (const needle of [
    "const [filter, setFilter] = useState('');",
    "const [selectedId, setSelectedId] = useState<string | null>(null);",
    'const [capturing, setCapturing] = useState(false);',
    'const [error, setError] = useState<ShortcutEditError | null>(null);',
    'CONCEPT_SHORTCUT_FUNCTIONS.filter(row => {',
    'if (needle === \'\') return true;',
    'name.includes(needle) || keys.includes(needle)',
    'function selectRow(id: string): void {',
    'setSelectedId(id);',
    'function onAddKeyDown(event: React.KeyboardEvent<HTMLInputElement>): void {',
    "if (event.key === 'Enter' && selectedCommand !== null) {",
    'event.preventDefault();',
    'beginCapture();',
    'event.stopPropagation();',
    "if (event.key === 'Escape') {",
    "if (event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229) return;",
    'shortcutKeyFromEvent(event.nativeEvent)',
    'setShortcut(selectedCommand, key)',
    'clearShortcut(selectedCommand, activeKey)',
    'resetAllShortcuts()',
    'setError(result.error)',
    'hasOverride',
    'function blurCapture(): void {',
  ]) {
    assert.ok(source.includes(needle), needle);
  }
  for (const needle of [
    'role="alert"',
    'data-shortcut-capture={capturing ? \'true\' : undefined}',
    'capture_hint',
    'onBlur={onCaptureBlur}',
  ]) {
    assert.ok(side.includes(needle), needle);
  }
  for (const needle of [
    'aria-label={t(\'concept.preferences.shortcuts.function\')}',
    'no_results',
  ]) {
    assert.ok(list.includes(needle), needle);
  }
  assert.ok(!source.includes("invoke('"));
  assert.ok(!source.includes('cad_command'));
  assert.ok(!source.includes('cad_set_'));
  assert.ok(!source.includes('localStorage'));
  assert.ok(!source.includes('sessionStorage'));
  assert.equal((source.match(/\buseState[<(]/g) ?? []).length, 6,
    'search/selection/capture/edit error/import error/busy state');
  assert.equal((source.match(/\buseRef[<(]/g) ?? []).length, 2,
    'capture input and hidden file input refs');
  const pageLines = source.split('\n').length;
  assert.ok(pageLines >= 280 && pageLines <= 380, `page stays concise (${pageLines})`);

  // The helper itself carries the pure navigation rules and no side effects.
  for (const needle of [
    'export const SHORTCUT_LIST_NAVIGATION_KEYS = Object.freeze([',
    'export function isShortcutListNavigationKey(key: string): key is ShortcutListNavigationKey {',
    'export function shortcutListNavigation(',
    'if (!isShortcutListNavigationKey(key)) return { handled: false, target: null };',
    'if (options.composing === true) return { handled: false, target: null };',
    'if (options.capturing === true) return { handled: false, target: null };',
    'if (count === 0 || index < 0) return { handled: true, target: null };',
    "if (key === 'ArrowUp') {",
    "if (index > 0) next = index - 1;",
    "if (index + 1 < count) next = index + 1;",
    "} else if (key === 'Home') {",
    "} else if (key === 'End') {",
    'return { handled: true, target: next === index ? null : ids[next] };',
  ]) {
    assert.ok(helper.includes(needle), needle);
  }
  for (const forbidden of [
    'document.', 'window.', 'addEventListener', 'localStorage', 'sessionStorage',
    '.click(', 'invoke', 'submitCommand', 'runCommand', 'setState',
  ]) {
    assert.ok(!helper.includes(forbidden), `helper must not use ${forbidden}`);
  }
});

test('the Shortcuts page keeps focusing its command rows without branding or development wording', async () => {
  const css = await readModule('domains/concept/concept-preferences.css');
  assert.match(css, /\.concept-preferences__list-button \{[\s\S]*?height:\s*17px/);
  assert.match(css, /\.concept-preferences__list-button:focus-visible \{[^}]*outline:\s*1px dotted #005fb8/);
  const cssCode = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.doesNotMatch(cssCode, BANNED);

  for (const file of [
    'domains/concept/ConceptShortcutsPage.tsx',
    'domains/concept/ShortcutsCommandList.tsx',
    'domains/concept/ShortcutsSidePanel.tsx',
    'domains/concept/preferences-shortcuts.ts',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains forbidden wording`);
  }
});

test('the Shortcuts catalogs stay paired and unbranded after the navigation change', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.preferences.shortcuts.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.preferences.shortcuts.')).sort();
  assert.deepEqual(zhKeys, enKeys);
  for (const key of zhKeys) {
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
