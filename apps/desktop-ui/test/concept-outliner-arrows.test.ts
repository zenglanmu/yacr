// Concept Outliner row name arrow/Home/End focus navigation contract (round 159).
//
// A focused selectable row name button moves focus between the currently
// painted selectable row name buttons: ArrowUp/ArrowDown step one row, Home/End
// jump to the first/last row and every edge clamps (no wrap). The helper only
// returns a target row key; the panel reads the enabled name buttons from the
// DOM at key time, so search filtering, collapsed children, a rename input
// replacing its name button and disabled rows are already reflected. Navigation
// never clicks a row, changes selection/collapse/drag data, opens a
// rename/erase, writes storage or calls IPC; Enter/Space stay native button
// activation and the existing F2/Delete row keys stay untouched.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  OUTLINER_ROW_NAME_NAVIGATION_KEYS,
  isOutlinerRowNameNavigationKey,
  outlinerPanelRows,
  outlinerRowKey,
  outlinerRowNameNavigation,
  parseOutlinerAnswer,
} from '../src/domains/concept/outliner.ts';

const baseModifiers = { ctrl: false, alt: false, meta: false, shift: false };
const baseGuards = { renaming: false, rowMenu: false };

function nav(keys, current, key, options = {}) {
  return outlinerRowNameNavigation(
    keys,
    current,
    key,
    options.composing ?? false,
    { ...baseModifiers, ...(options.modifiers ?? {}) },
    { ...baseGuards, ...(options.guards ?? {}) },
  );
}

const ROWS = parseOutlinerAnswer({ rows: [
  {
    kind: 'group', id: 1, label: 'Walls', depth: 0, hasChildren: true,
    selectable: true, selectIds: [10, 11],
  },
  {
    kind: 'entity', id: 10, label: 'AcDbLine #10', depth: 1, parentGroup: 'Walls',
    selectable: true, selectIds: [10],
  },
  {
    kind: 'group', id: 2, label: 'Roof Group', depth: 1, parentGroup: 'Walls',
    hasChildren: true, selectable: true, selectIds: [11],
  },
  {
    kind: 'entity', id: 11, label: 'Roof Panel', depth: 2, parentGroup: 'Roof Group',
    selectable: true, selectIds: [11],
  },
  {
    kind: 'insert', id: 4, label: 'Widget #4', depth: 0, hasChildren: true,
    selectable: true, selectIds: [4],
  },
  {
    kind: 'member', id: 5, label: 'AcDbCircle #5', depth: 1, parentGroup: 'Widget',
    selectable: false, selectIds: [],
  },
] }).rows;

// The DOM query only sees rendered selectable name buttons; member rows render
// spans and never take part in navigation.
function paintedNameKeys(rows) {
  return rows.filter(row => row.selectable).map(outlinerRowKey);
}

test('only ArrowUp, ArrowDown, Home and End are Outliner row name navigation keys', () => {
  assert.deepEqual([...OUTLINER_ROW_NAME_NAVIGATION_KEYS], ['ArrowUp', 'ArrowDown', 'Home', 'End']);
  for (const key of OUTLINER_ROW_NAME_NAVIGATION_KEYS) {
    assert.equal(isOutlinerRowNameNavigationKey(key), true, key);
  }
  for (const key of ['ArrowLeft', 'ArrowRight', 'Enter', ' ', 'F2', 'Delete', 'Tab', 'a', 'Home ']) {
    assert.equal(isOutlinerRowNameNavigationKey(key), false, key);
    assert.deepEqual(nav(['group:1', 'entity:10'], 'group:1', key), { handled: false, target: null }, key);
  }
});

test('ArrowUp/ArrowDown step one rendered row and clamp without wrapping', () => {
  const keys = ['group:1', 'entity:10', 'entity:11'];
  assert.deepEqual(nav(keys, 'group:1', 'ArrowDown'), { handled: true, target: 'entity:10' });
  assert.deepEqual(nav(keys, 'entity:10', 'ArrowDown'), { handled: true, target: 'entity:11' });
  assert.deepEqual(nav(keys, 'entity:10', 'ArrowUp'), { handled: true, target: 'group:1' });
  assert.deepEqual(nav(keys, 'entity:11', 'ArrowUp'), { handled: true, target: 'entity:10' });
  // Edge clamp: focus stays where it is, no wrap.
  assert.deepEqual(nav(keys, 'group:1', 'ArrowUp'), { handled: true, target: null });
  assert.deepEqual(nav(keys, 'entity:11', 'ArrowDown'), { handled: true, target: null });
  // Home/End jump to the ends and also stay put when already there.
  assert.deepEqual(nav(keys, 'entity:10', 'Home'), { handled: true, target: 'group:1' });
  assert.deepEqual(nav(keys, 'entity:10', 'End'), { handled: true, target: 'entity:11' });
  assert.deepEqual(nav(keys, 'group:1', 'Home'), { handled: true, target: null });
  assert.deepEqual(nav(keys, 'entity:11', 'End'), { handled: true, target: null });
});

test('empty, single-row, unknown-current and disabled lists stay safe', () => {
  for (const key of OUTLINER_ROW_NAME_NAVIGATION_KEYS) {
    assert.deepEqual(nav([], '', key), { handled: true, target: null }, `empty ${key}`);
    assert.deepEqual(nav(['group:1'], 'group:1', key), { handled: true, target: null }, `single ${key}`);
    assert.deepEqual(nav(['group:1', 'entity:10'], 'missing', key),
      { handled: true, target: null }, `unknown ${key}`);
  }
  // A disabled row is excluded from the painted list upstream, so stepping
  // skips it and never focuses it.
  assert.deepEqual(nav(['group:1', 'entity:11'], 'group:1', 'ArrowDown'),
    { handled: true, target: 'entity:11' });
});

test('collapsed and search-filtered views navigate only currently rendered rows', () => {
  // Collapsed Walls hides its children; the non-selectable member row renders a
  // span and is excluded from the selectable name buttons.
  const collapsed = new Set(['group:1']);
  const collapsedRows = outlinerPanelRows(ROWS, collapsed, '').rows;
  const collapsedKeys = paintedNameKeys(collapsedRows);
  assert.deepEqual(collapsedKeys, ['group:1', 'insert:4']);
  assert.deepEqual(nav(collapsedKeys, 'group:1', 'ArrowDown'), { handled: true, target: 'insert:4' });
  assert.deepEqual(nav(collapsedKeys, 'insert:4', 'ArrowDown'), { handled: true, target: null });
  assert.deepEqual(nav(collapsedKeys, 'insert:4', 'Home'), { handled: true, target: 'group:1' });

  // A query shows only matches and their ancestors, ignoring collapse.
  const filteredRows = outlinerPanelRows(ROWS, collapsed, 'roof').rows;
  const filteredKeys = paintedNameKeys(filteredRows);
  assert.deepEqual(filteredKeys, ['group:1', 'group:2', 'entity:11']);
  assert.deepEqual(nav(filteredKeys, 'group:1', 'ArrowDown'), { handled: true, target: 'group:2' });
  assert.deepEqual(nav(filteredKeys, 'group:2', 'End'), { handled: true, target: 'entity:11' });
  assert.deepEqual(nav(filteredKeys, 'entity:11', 'ArrowDown'), { handled: true, target: null });

  // No match means no painted name buttons; every navigation key is a no-op.
  assert.deepEqual(paintedNameKeys(outlinerPanelRows(ROWS, collapsed, 'no-such-object').rows), []);
});

test('IME, modifier chords and an open rename editor or row menu keep navigation inert', () => {
  for (const key of OUTLINER_ROW_NAME_NAVIGATION_KEYS) {
    assert.deepEqual(nav(['group:1', 'entity:10'], 'group:1', key, { composing: true }),
      { handled: false, target: null }, `${key} composing`);
    for (const modifier of ['ctrl', 'alt', 'meta', 'shift']) {
      assert.deepEqual(nav(['group:1', 'entity:10'], 'group:1', key, {
        modifiers: { [modifier]: true },
      }), { handled: false, target: null }, `${key} ${modifier}`);
    }
    for (const guard of ['renaming', 'rowMenu']) {
      assert.deepEqual(nav(['group:1', 'entity:10'], 'group:1', key, {
        guards: { [guard]: true },
      }), { handled: false, target: null }, `${key} ${guard}`);
    }
  }
});

test('the panel wires navigation to the enabled selectable row name buttons only', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  const rowSource = await readModule('domains/ui/outliner-row.tsx');
  const toolbarSource = await readModule('domains/ui/outliner-toolbar.tsx');

  assert.ok(source.includes('outlinerRowNameNavigation,'));

  const handlerStart = source.indexOf('const outlinerRowNameKeyDown');
  const handlerEnd = source.indexOf('const rowDeleteKeyDown', handlerStart);
  assert.ok(handlerStart > 0 && handlerEnd > handlerStart, 'row name handler exists');
  const handler = source.slice(handlerStart, handlerEnd);
  assert.ok(handler.includes('event.defaultPrevented || event.target !== event.currentTarget'));
  assert.ok(handler.includes("event.currentTarget.closest('.concept-outliner')"));
  assert.ok(handler.includes(
    "scope.querySelectorAll<HTMLButtonElement>(\n        'button.concept-outlinerpanel__name:not(:disabled)',\n      )",
  ));
  assert.ok(handler.includes("button.dataset.outlinerKey ?? ''"));
  assert.ok(handler.includes('outlinerRowNameNavigation('));
  assert.ok(handler.includes('event.nativeEvent.isComposing || event.keyCode === 229'));
  for (const modifier of ['event.ctrlKey', 'event.altKey', 'event.metaKey', 'event.shiftKey']) {
    assert.ok(handler.includes(modifier), modifier);
  }
  assert.ok(handler.includes('renaming: renaming !== null'));
  assert.ok(handler.includes('rowMenu: rowMenu !== null'));
  assert.ok(handler.includes('if (!navigation.handled) return;'));
  assert.ok(handler.includes('event.preventDefault();'));
  assert.ok(handler.includes('event.stopPropagation();'));
  assert.ok(handler.indexOf('if (!navigation.handled) return;') < handler.indexOf('event.preventDefault();'),
    'unhandled or guarded keys never default-prevent');
  assert.ok(handler.indexOf('event.stopPropagation();') < handler.indexOf('next.focus()'),
    'focus movement happens after the key is consumed');
  assert.ok(handler.includes('if (navigation.target === null) return;'));
  assert.ok(handler.includes('if (next !== undefined && !next.disabled) next.focus();'));
  // Pure local focus movement: no write, IPC, command, click or state update.
  for (const forbidden of [
    'invoke', 'runCommand', 'submitCommand', 'setSelected', 'setRenaming', 'setRenameValue',
    'setCollapsed', 'setRowMenu', 'setState', 'setNonce', 'setDragKeys', 'beginRename',
    'eraseSelection', 'select(', 'shell.', 'localStorage', 'sessionStorage', 'addEventListener',
  ]) {
    assert.ok(!handler.includes(forbidden), forbidden);
  }
  assert.ok(!/\.click\s*\(/.test(handler), 'never hand-writes a click');

  // The name button carries the key attribute and the one navigation binding;
  // Enter/Space keep native activation (no click hand-written).
  const nameAt = rowSource.indexOf('className="concept-rows__label concept-outliner__name concept-outlinerpanel__name"');
  assert.ok(nameAt > 0);
  const nameStart = rowSource.lastIndexOf('<button', nameAt);
  const nameEnd = rowSource.indexOf('</button>', nameAt);
  const nameButton = rowSource.slice(nameStart, nameEnd);
  assert.ok(nameButton.includes('data-outliner-key={rowKey}'));
  assert.ok(nameButton.includes('onKeyDown={event => onNameKeyDown(rowKey, event)}'));
  assert.ok(nameButton.includes("t('concept.outliner.name_nav_hint')"));
  assert.ok(nameButton.includes('aria-keyshortcuts={rowShortcuts'));
  assert.ok(nameButton.includes('onDoubleClick'));
  assert.ok(!nameButton.includes('.click('));
  assert.equal(
    rowSource.split('onKeyDown={event => onNameKeyDown(rowKey, event)}').length - 1,
    1,
    'one navigation binding on the selectable name button',
  );
  assert.ok(source.includes('onNameKeyDown={outlinerRowNameKeyDown}'));

  // The non-selectable member span stays out of navigation.
  const memberAt = rowSource.indexOf('className="concept-outliner__name concept-outliner__member concept-outlinerpanel__name"');
  const memberStart = rowSource.lastIndexOf('<span', memberAt);
  const memberEnd = rowSource.indexOf('</span>', memberAt);
  const memberSpan = rowSource.slice(memberStart, memberEnd);
  assert.ok(!memberSpan.includes('onKeyDown'));
  assert.ok(!memberSpan.includes('data-outliner-key'));
  assert.ok(!memberSpan.includes('onNameKeyDown'));
  assert.ok(!memberSpan.includes('onRowKeyDown'));

  // The row keeps its single F2/Delete handler and the name key still bubbles
  // to it, because the navigation handler only consumes its own keys.
  assert.ok(source.includes('onRowKeyDown={rowRenameKeyDown}'));
  assert.match(rowSource, /onKeyDown=\{event => onRowKeyDown\(row, event\)\}/);
  assert.equal((rowSource.match(/onKeyDown=\{event => onRowKeyDown\(row, event\)\}/g) ?? []).length, 1);
  assert.ok(source.includes("if (event.key === 'Delete')"));
  assert.ok(source.includes('rowDeleteKeyDown(row, event);'));
  assert.ok(source.includes("event.key !== 'F2'"));
  assert.ok(source.includes('onNameDoubleClick={rowRenameDoubleClick}'));
  assert.ok(rowSource.includes('onDoubleClick={event => onNameDoubleClick(row, event)}'));
  assert.ok(rowSource.includes('onClick={() => onToggle(row)}'));
  assert.ok(rowSource.includes('onClick={() => onBeginRename(row)}'));
  assert.ok(rowSource.includes('onClick={() => onRemoveFromGroup(row)}'));
  assert.ok(rowSource.includes('onContextMenu={event => onOpenMenu(row, event)}'));
  assert.ok(rowSource.includes("draggable={!filtering && row.kind !== 'group' && row.selectable}"));

  // No new state, IPC, storage or command path was added for navigation; the
  // second ref is the document identity guard for late async completions.
  assert.equal((source.match(/\buseState[<(]/g) ?? []).length, 13);
  assert.equal((source.match(/\buseRef[<(]/g) ?? []).length, 2);
  assert.equal((rowSource.match(/\buseState[<(]/g) ?? []).length, 0);
  assert.equal((rowSource.match(/\buseRef[<(]/g) ?? []).length, 0);
  assert.doesNotMatch(source, /invoke\(\s*['"]/);
  assert.ok(!source.includes('cad_command'));
  assert.ok(!source.includes('localStorage'));
  assert.ok(!source.includes('sessionStorage'));
  assert.ok(rowSource.includes('onSelect(row, event.ctrlKey || event.metaKey || event.shiftKey)'));

  // Existing Outliner behavior stays wired: selection, multi-select, collapse,
  // bulk expand/collapse, search, grouping, hide/show, reorder and erase.
  for (const needle of [
    'outlinerPanelRows(rows, collapsed, query)',
    'expandAllOutlinerRows(previous)',
    'collapseAllOutlinerRows(rows, previous)',
    'collapseAllOutlinerRows',
    'outlinerCollapsibleKeys(rows)',
    'select(row, false)',
    'groupCreateCommand(groupName)',
    'groupEditCommand(',
    'ungroupCommands(rows, dragKeys)',
    'selectedOutlinerIds(rows, selected)',
    "shell.runCommand('HIDEOBJECTS')",
    "shell.runCommand('SHOWOBJECTS')",
    "shell.runCommand('UNISOLATEOBJECTS')",
    'void shell.submitCommand(eraseCommand)',
    'void shell.submitCommand(zoomCommand)',
  ]) {
    assert.ok(source.includes(needle), needle);
  }
  // The search field keeps its Escape clear and writes the query through the
  // body's setter; the toolbar holds the field, the body owns the state.
  assert.ok(toolbarSource.includes("if (event.key === 'Escape' && query !== '')"));
  assert.ok(toolbarSource.includes('onQueryChange(event.currentTarget.value)'));
  assert.ok(source.includes('onQueryChange={setQuery}'));
});

test('the navigation hint is bilingual and names no product or development term', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.outliner.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.outliner.')).sort();
  assert.deepEqual(zhKeys, enKeys);

  const forbidden = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bhost\b|宿主|pending|stub/i;
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    const hint = catalog['concept.outliner.name_nav_hint'];
    assert.equal(typeof hint, 'string', `${locale} missing key`);
    assert.ok(hint.trim().length > 0);
    assert.doesNotMatch(hint, forbidden, `${locale} name_nav_hint`);
  }
  assert.match(zh['concept.outliner.name_nav_hint'], /方向键/);
  assert.match(zh['concept.outliner.name_nav_hint'], /Home\/End/);
  assert.match(en['concept.outliner.name_nav_hint'], /Arrow keys/);
  assert.match(en['concept.outliner.name_nav_hint'], /Home and End/);

  const css = await readModule('domains/concept/concept-outliner-panel.css');
  const cssCode = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.ok(css.includes('.concept-outlinerpanel__name:focus-visible'));
  assert.match(css, /\.concept-outlinerpanel__name:focus-visible \{[^}]*outline: 2px solid #3b8cd6/);
  assert.doesNotMatch(cssCode, /SketchUp|Trimble|2026|2027/i);
});
