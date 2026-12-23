// Concept tray drag-reorder and floating panel contract (Lane 4).
//
// The store half is exercised directly: initial order, before/after reorder,
// keyboard-style movement boundaries, unknown-id rejection, float/dock/hide/
// show interactions, viewport positions, menu/Manage Trays ordering and reset.
// The component/CSS/i18n half is source-checked because these suites run plain
// Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import { manageTraysPanelRows } from '../src/domains/concept/manage-trays-dialog.ts';
import {
  closeConceptTrayFloatingPanel,
  conceptTrayLayoutSnapshot,
  conceptTrayMenuRows,
  conceptTrayPanelIds,
  dockConceptTrayPanel,
  floatConceptTrayPanel,
  floatingConceptTrayPanelIds,
  floatingConceptTrayPanelPosition,
  isConceptTrayPanelFloating,
  isConceptTrayPanelVisible,
  moveConceptTrayPanel,
  raiseConceptTrayFloatingPanel,
  reorderConceptTrayPanel,
  resetConceptTrayPanels,
  setConceptTrayFloatingPanelPosition,
  setConceptTrayPanelVisible,
  subscribeConceptTrayLayout,
  visibleConceptTrayPanels,
} from '../src/domains/concept/tray-layout.ts';
import {
  CONCEPT_FLOATING_TRAY_EDGE,
  CONCEPT_FLOATING_TRAY_MIN_VISIBLE,
  CONCEPT_FLOATING_TRAY_WIDTH,
  clampConceptFloatingTrayPosition,
  defaultConceptFloatingTrayPosition,
} from '../src/domains/concept/floating-panels.ts';

const FIXTURE = new URL('./fixtures/concept-tray-drag-panel.json', import.meta.url);
const DEFAULT_IDS = CONCEPT_TRAY.map(panel => panel.id);
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function restoreDefaults() {
  resetConceptTrayPanels();
}

function visibleIds() {
  return visibleConceptTrayPanels(CONCEPT_TRAY).map(panel => panel.id);
}

test('the session order starts as CONCEPT_TRAY and the snapshot is frozen', () => {
  restoreDefaults();
  const snapshot = conceptTrayLayoutSnapshot();
  assert.deepEqual([...snapshot.order], DEFAULT_IDS);
  assert.deepEqual([...snapshot.floating], []);
  assert.deepEqual(snapshot.positions, {});
  assert.deepEqual([...snapshot.hidden], []);
  assert.deepEqual([...conceptTrayPanelIds()], DEFAULT_IDS);
  assert.ok(Object.isFrozen(snapshot));
  assert.ok(Object.isFrozen(snapshot.order));
  assert.ok(Object.isFrozen(snapshot.floating));
  assert.ok(Object.isFrozen(snapshot.positions));
  for (const id of DEFAULT_IDS) {
    assert.equal(isConceptTrayPanelVisible(id), true, id);
    assert.equal(isConceptTrayPanelFloating(id), false, id);
  }
});

test('reordering lands before/after the target and rejects unknown ids', () => {
  restoreDefaults();
  let calls = 0;
  const off = subscribeConceptTrayLayout(() => { calls += 1; });

  assert.equal(reorderConceptTrayPanel('concept.outliner', 'concept.entity_info', 'before'), true);
  assert.deepEqual([...conceptTrayPanelIds()], ['concept.outliner', ...DEFAULT_IDS.filter(id => id !== 'concept.outliner')]);
  assert.equal(calls, 1);

  // Dropping onto the slot the panel already occupies keeps the snapshot.
  const settled = conceptTrayLayoutSnapshot();
  assert.equal(reorderConceptTrayPanel('concept.outliner', 'concept.entity_info', 'before'), false);
  assert.equal(conceptTrayLayoutSnapshot(), settled);
  assert.equal(calls, 1);

  // `after` puts the dragged panel on the other side of the target.
  assert.equal(reorderConceptTrayPanel('concept.outliner', 'concept.entity_info', 'after'), true);
  assert.deepEqual([...conceptTrayPanelIds()], ['concept.entity_info', 'concept.outliner', ...DEFAULT_IDS.filter(id => id !== 'concept.outliner' && id !== 'concept.entity_info')]);
  assert.equal(calls, 2);

  // Unknown ids, empty input and self-targets are refused without publishing.
  const beforeReject = conceptTrayLayoutSnapshot();
  assert.equal(reorderConceptTrayPanel('concept.unknown', 'concept.materials', 'before'), false);
  assert.equal(reorderConceptTrayPanel('concept.entity_info', 'concept.unknown', 'before'), false);
  assert.equal(reorderConceptTrayPanel('concept.materials', 'concept.materials', 'after'), false);
  assert.equal(reorderConceptTrayPanel('', 'concept.materials'), false);
  assert.equal(conceptTrayLayoutSnapshot(), beforeReject);
  assert.equal(calls, 2);

  off();
  restoreDefaults();
});

test('moveConceptTrayPanel moves one slot and clamps at the ends', () => {
  restoreDefaults();
  assert.equal(moveConceptTrayPanel('concept.entity_info', -1), false, 'top boundary');
  assert.equal(moveConceptTrayPanel('concept.outliner', 1), false, 'bottom boundary');
  assert.equal(moveConceptTrayPanel('concept.unknown', 1), false);
  assert.equal(moveConceptTrayPanel('concept.entity_info', 0), false);

  assert.equal(moveConceptTrayPanel('concept.fog', -1), true);
  const afterUp = [...conceptTrayPanelIds()];
  assert.equal(afterUp.indexOf('concept.fog'), afterUp.indexOf('concept.shadows') - 1);
  assert.equal(moveConceptTrayPanel('concept.fog', 1), true);
  assert.deepEqual([...conceptTrayPanelIds()], DEFAULT_IDS);

  // fog is not the last panel: it can move down again and back up.
  assert.equal(moveConceptTrayPanel('concept.fog', 1), true);
  assert.equal(moveConceptTrayPanel('concept.fog', -1), true);
  assert.deepEqual([...conceptTrayPanelIds()], DEFAULT_IDS);

  const settled = conceptTrayLayoutSnapshot();
  assert.equal(moveConceptTrayPanel('concept.outliner', 1), false);
  assert.equal(moveConceptTrayPanel('concept.entity_info', -1), false);
  assert.equal(conceptTrayLayoutSnapshot(), settled);
  restoreDefaults();
});

test('floating removes a panel from the tray view but keeps its order slot, and dock restores it', () => {
  restoreDefaults();
  const orderBefore = [...conceptTrayPanelIds()];

  floatConceptTrayPanel('concept.materials', { x: 120, y: 80 });
  assert.deepEqual([...floatingConceptTrayPanelIds()], ['concept.materials']);
  assert.equal(isConceptTrayPanelFloating('concept.materials'), true);
  assert.equal(isConceptTrayPanelVisible('concept.materials'), true, 'floating still counts as visible');
  assert.deepEqual([...conceptTrayPanelIds()], orderBefore, 'the order slot is kept while floating');
  assert.equal(visibleIds().includes('concept.materials'), false, 'the floating panel leaves the tray list');
  assert.deepEqual(floatingConceptTrayPanelPosition('concept.materials'), { x: 120, y: 80 });

  // Repeating the float without a position is stable; a new position updates it.
  const settled = conceptTrayLayoutSnapshot();
  floatConceptTrayPanel('concept.materials');
  assert.equal(conceptTrayLayoutSnapshot(), settled);
  floatConceptTrayPanel('concept.materials', { x: 200, y: 140 });
  assert.deepEqual(floatingConceptTrayPanelPosition('concept.materials'), { x: 200, y: 140 });

  // Unknown panels cannot float.
  floatConceptTrayPanel('concept.unknown', { x: 1, y: 1 });
  assert.deepEqual([...floatingConceptTrayPanelIds()], ['concept.materials']);

  assert.equal(dockConceptTrayPanel('concept.materials'), true);
  assert.deepEqual([...floatingConceptTrayPanelIds()], []);
  assert.equal(isConceptTrayPanelFloating('concept.materials'), false);
  assert.equal(floatingConceptTrayPanelPosition('concept.materials'), null);
  assert.deepEqual(visibleIds(), orderBefore, 'docking returns the panel to its original slot');
  const afterDock = conceptTrayLayoutSnapshot();
  assert.equal(dockConceptTrayPanel('concept.materials'), false);
  assert.equal(conceptTrayLayoutSnapshot(), afterDock);
});

test('hiding a floating panel closes it; showing again returns it to the default tray', () => {
  restoreDefaults();
  floatConceptTrayPanel('concept.scenes', { x: 10, y: 20 });
  setConceptTrayPanelVisible('concept.scenes', false);
  assert.equal(isConceptTrayPanelVisible('concept.scenes'), false);
  assert.equal(isConceptTrayPanelFloating('concept.scenes'), false);
  assert.deepEqual([...floatingConceptTrayPanelIds()], []);
  assert.equal(floatingConceptTrayPanelPosition('concept.scenes'), null);
  assert.equal(visibleIds().includes('concept.scenes'), false);

  setConceptTrayPanelVisible('concept.scenes', true);
  assert.equal(isConceptTrayPanelVisible('concept.scenes'), true);
  assert.equal(isConceptTrayPanelFloating('concept.scenes'), false);
  assert.deepEqual(visibleIds(), DEFAULT_IDS, 'restored panel is back in its slot, not floating');
  assert.deepEqual([...conceptTrayPanelIds()], DEFAULT_IDS);

  // Hidden panels cannot be floated.
  setConceptTrayPanelVisible('concept.fog', false);
  floatConceptTrayPanel('concept.fog', { x: 5, y: 5 });
  assert.equal(isConceptTrayPanelFloating('concept.fog'), false);
  setConceptTrayPanelVisible('concept.fog', true);
});

test('closing a floating window hides the panel; closing a non-floating panel is a no-op', () => {
  restoreDefaults();
  floatConceptTrayPanel('concept.outliner', { x: 9, y: 9 });
  closeConceptTrayFloatingPanel('concept.outliner');
  assert.equal(isConceptTrayPanelFloating('concept.outliner'), false);
  assert.equal(isConceptTrayPanelVisible('concept.outliner'), false);
  assert.equal(visibleIds().includes('concept.outliner'), false);

  const hidden = conceptTrayLayoutSnapshot();
  closeConceptTrayFloatingPanel('concept.outliner');
  assert.equal(conceptTrayLayoutSnapshot(), hidden);
  assert.equal(isConceptTrayPanelVisible('concept.outliner'), false);

  setConceptTrayPanelVisible('concept.outliner', true);
  assert.deepEqual(visibleIds(), DEFAULT_IDS);
});

test('floating positions are finite, non-negative and only tracked while floating', () => {
  restoreDefaults();
  floatConceptTrayPanel('concept.tags', { x: -5, y: -9 });
  assert.deepEqual(floatingConceptTrayPanelPosition('concept.tags'), { x: 0, y: 0 });
  assert.equal(setConceptTrayFloatingPanelPosition('concept.tags', { x: 55, y: 66 }), true);
  assert.deepEqual(floatingConceptTrayPanelPosition('concept.tags'), { x: 55, y: 66 });
  assert.equal(setConceptTrayFloatingPanelPosition('concept.tags', { x: Number.NaN, y: 66 }), false);
  assert.equal(setConceptTrayFloatingPanelPosition('concept.materials', { x: 1, y: 1 }), false, 'not floating');
  assert.deepEqual(floatingConceptTrayPanelPosition('concept.materials'), null);
  assert.deepEqual(floatingConceptTrayPanelPosition('concept.tags'), { x: 55, y: 66 });
});

test('raising a floating panel changes stacking order and is stable at the top', () => {
  restoreDefaults();
  floatConceptTrayPanel('concept.tags', { x: 10, y: 20 });
  floatConceptTrayPanel('concept.scenes', { x: 30, y: 40 });
  assert.deepEqual([...floatingConceptTrayPanelIds()], ['concept.tags', 'concept.scenes']);
  assert.equal(raiseConceptTrayFloatingPanel('concept.tags'), true);
  assert.deepEqual([...floatingConceptTrayPanelIds()], ['concept.scenes', 'concept.tags']);
  const top = conceptTrayLayoutSnapshot();
  assert.equal(raiseConceptTrayFloatingPanel('concept.tags'), false);
  assert.equal(raiseConceptTrayFloatingPanel('concept.materials'), false);
  assert.equal(conceptTrayLayoutSnapshot(), top);
});

test('panel-list and Manage Trays rows follow the session order and floating visibility', () => {
  restoreDefaults();
  assert.equal(reorderConceptTrayPanel('concept.outliner', 'concept.entity_info', 'before'), true);
  floatConceptTrayPanel('concept.outliner', { x: 4, y: 4 });
  const rows = conceptTrayMenuRows(CONCEPT_TRAY);
  assert.deepEqual(rows.map(row => row.id), [...conceptTrayPanelIds()]);
  assert.equal(rows[0].id, 'concept.outliner');
  assert.equal(rows[0].visible, true, 'floating stays checked');
  assert.equal(rows[0].floating, true);

  const manage = manageTraysPanelRows();
  assert.deepEqual(manage.map(row => row.id), rows.map(row => row.id));
  assert.deepEqual(manage.map(row => row.floating), rows.map(row => row.floating));
  assert.equal(manage[0].visible, true);

  // Unchecking a floating panel hides it and closes the floating window.
  setConceptTrayPanelVisible('concept.outliner', false);
  const hiddenRows = manageTraysPanelRows();
  assert.equal(hiddenRows[0].visible, false);
  assert.equal(hiddenRows[0].floating, false);
  assert.deepEqual(hiddenRows.map(row => row.id), rows.map(row => row.id), 'row order is unchanged by hiding');

  setConceptTrayPanelVisible('concept.outliner', true);
  assert.equal(manageTraysPanelRows()[0].visible, true);
  assert.equal(manageTraysPanelRows()[0].floating, false, 'restored panel is docked in the tray');
  restoreDefaults();
});

test('reset restores order, visibility, floating windows and positions', () => {
  restoreDefaults();
  reorderConceptTrayPanel('concept.outliner', 'concept.entity_info', 'before');
  floatConceptTrayPanel('concept.tags', { x: 12, y: 34 });
  setConceptTrayPanelVisible('concept.fog', false);
  assert.notDeepEqual([...conceptTrayPanelIds()], DEFAULT_IDS);
  assert.equal(conceptTrayLayoutSnapshot().floating.length, 1);
  assert.equal(conceptTrayLayoutSnapshot().hidden.length, 1);

  resetConceptTrayPanels();
  const snapshot = conceptTrayLayoutSnapshot();
  assert.deepEqual([...snapshot.order], DEFAULT_IDS);
  assert.deepEqual([...snapshot.floating], []);
  assert.deepEqual([...snapshot.hidden], []);
  assert.deepEqual(snapshot.positions, {});
  assert.equal(snapshot.hidden.includes('concept.fog'), false);
  const settled = snapshot;
  resetConceptTrayPanels();
  assert.equal(conceptTrayLayoutSnapshot(), settled, 'a second reset is stable');
});

test('viewport clamping keeps the floating window inside the viewport', () => {
  assert.equal(CONCEPT_FLOATING_TRAY_WIDTH, 340);
  assert.equal(CONCEPT_FLOATING_TRAY_EDGE, 8);
  assert.equal(CONCEPT_FLOATING_TRAY_MIN_VISIBLE, 48);
  const viewport = { width: 1000, height: 800 };

  const floored = clampConceptFloatingTrayPosition({ x: -50, y: 2000 }, viewport, 340, 400);
  assert.deepEqual(floored, { x: 8, y: 392 });
  const ceiling = clampConceptFloatingTrayPosition({ x: 900, y: 500 }, viewport, 340, 400);
  assert.deepEqual(ceiling, { x: 652, y: 392 });
  const inside = clampConceptFloatingTrayPosition({ x: 100, y: 100 }, viewport, 340, 400);
  assert.deepEqual(inside, { x: 100, y: 100 });

  const narrow = clampConceptFloatingTrayPosition({ x: 500, y: 100 }, { width: 300, height: 300 }, 340, 200);
  assert.deepEqual(narrow, { x: 8, y: 92 });

  const fallback = defaultConceptFloatingTrayPosition({ width: 1280, height: 800 }, 340);
  assert.ok(fallback.x >= 8 && fallback.x <= 1280 - 340 - 8, `x=${fallback.x}`);
  assert.ok(fallback.y >= 8 && fallback.y <= 800 - 48 - 8, `y=${fallback.y}`);
  const tiny = defaultConceptFloatingTrayPosition({ width: 200, height: 120 }, 340);
  assert.ok(Number.isFinite(tiny.x) && Number.isFinite(tiny.y));
});

test('ConceptTray wires drag reorder, drag-out floating and keyboard movement', async () => {
  const source = await readModule('domains/concept/ConceptTray.tsx');
  const hook = await readModule('domains/concept/useDefaultTrayMenu.ts');
  const panel = await readModule('domains/concept/ConceptTrayPanel.tsx');
  const list = await readModule('domains/concept/DefaultTrayPanelList.tsx');
  const shell = await readModule('domains/concept/DefaultTrayShell.tsx');
  assert.match(source, /import '\.\/concept-tray-drag\.css';/);
  assert.match(source, /reorderConceptTrayPanel\(dragId, id, position\)/);
  assert.match(source, /floatConceptTrayPanel\(id, \{ x, y \}\)/);
  assert.match(source, /moveConceptTrayPanel\(id, event\.key === 'ArrowUp' \? -1 : 1\)/);
  assert.match(source, /raiseConceptTrayFloatingPanel\(panel\.id\)/);
  assert.match(source, /event\.dataTransfer\.setData\('text\/plain', id\)/);
  assert.match(source, /event\.dataTransfer\.effectAllowed = 'move'/);
  assert.match(panel, /draggable=\{draggable\}/);
  assert.match(panel, /onDragStart=\{event => onDragStart\(event, panel\.id\)\}/);
  assert.match(panel, /onDragOver=\{event => onDragOver\(event, panel\.id\)\}/);
  assert.match(panel, /onDrop=\{event => onDrop\(event, panel\.id\)\}/);
  assert.match(panel, /onDragEnd=\{event => onDragEnd\(event, panel\.id\)\}/);
  assert.match(panel, /onDrag=\{onDrag\}/);
  assert.match(source, /const reported = event\.clientX !== 0 \|\| event\.clientY !== 0;/);
  assert.match(panel, /onKeyDown=\{event => onMoveKey\(event, panel\.id\)\}/);
  assert.match(source, /dropHandled\.current = true/);
  assert.match(source, /const inside = rect !== undefined/);
  assert.match(source, /if \(x === 0 && y === 0\) return;/);
  assert.match(panel, /aria-keyshortcuts="Alt\+ArrowUp Alt\+ArrowDown"/);
  assert.match(source, /event\.altKey/);
  assert.match(panel, /concept\.tray\.drag_hint/);
  assert.match(panel, /data-dragging=\{dragging \? 'true' : undefined\}/);
  assert.match(panel, /data-drop=\{dropPosition \?\? undefined\}/);
  assert.match(panel, /concept-traymanager__drag-source/);
  assert.match(panel, /concept-traymanager__drop-before/);
  assert.match(panel, /concept-traymanager__drop-after/);
  assert.match(list, /draggable=\{order\.includes\(panel\.id\)\}/);
  assert.match(shell, /order=\{order\}/);
  assert.ok(source.includes('order={layout.order}'), 'the tray passes the session order to the shell');
  // Reordering still flows through the shared renderer and panel bodies.
  assert.match(source, /visibleConceptTrayPanels\(panels, layout\.hidden\)/);
  assert.match(hook, /conceptTrayMenuRows\(panels, layout\.hidden\)/);
  assert.match(panel, /<Body panel=\{panel\} \/>/);
});

test('ConceptFloatingTrays renders shared bodies in a real fixed window with dock/close/Escape', async () => {
  const source = await readModule('domains/concept/ConceptFloatingTrays.tsx');
  const hook = await readModule('domains/concept/useFloatingTrayMenu.ts');
  assert.match(source, /export function ConceptFloatingTrays\(\)/);
  assert.match(source, /import \{ Body \} from '\.\.\/ui\/tray-body\.tsx';/);
  assert.match(source, /<Body panel=\{panel\} \/>/);
  assert.match(source, /className="concept-tray--default concept-floating-tray"/);
  assert.match(source, /className="concept-tray__body concept-floating-tray__body"/);
  assert.match(source, /role="dialog"/);
  assert.match(source, /aria-modal="false"/);
  assert.match(source, /aria-labelledby=\{titleId\}/);
  assert.match(source, /tabIndex=\{-1\}/);
  assert.match(source, /trayRef\.current\?\.focus\(\{ preventScroll: true \}\)/);
  assert.match(source, /onKeyDown=\{onKeyDown\}/);
  assert.match(source, /event\.key !== 'Escape'/);
  assert.match(source, /tag === 'INPUT' \|\| tag === 'TEXTAREA' \|\| tag === 'SELECT' \|\| target\.isContentEditable/);
  assert.match(source, /dockConceptTrayPanel\(panel\.id\)/);
  assert.match(source, /setTrayHidden\(false\)/);
  assert.match(source, /closeConceptTrayFloatingPanel\(panel\.id\)/);
  assert.match(source, /onDoubleClick=/);
  assert.match(source, /onPointerDown=\{onPointerDown\}/);
  assert.match(source, /onPointerMove=\{onPointerMove\}/);
  assert.match(source, /onPointerUp=\{endPointer\}/);
  assert.match(source, /onPointerCancel=\{endPointer\}/);
  assert.match(source, /setPointerCapture\(event\.pointerId\)/);
  assert.match(source, /setConceptTrayFloatingPanelPosition\(panel\.id, next\)/);
  assert.match(source, /clampConceptFloatingTrayPosition\(/);
  assert.match(source, /defaultConceptFloatingTrayPosition\(/);
  assert.match(source, /CONCEPT_FLOATING_TRAY_WIDTH/);
  assert.match(source, /style=\{\{ left: `\$\{position\.x\}px`, top: `\$\{position\.y\}px` \}\}/);
  assert.match(source, /concept\.floating\.dock_name/);
  assert.match(source, /concept\.tray\.close_panel/);
  assert.match(source, /currentDomain\(status\)/);
  assert.match(source, /domain !== 'concept'/);
  // The floating temporary tray owns a real Make Tray context-menu row.
  assert.match(hook, /import \{ placeContextMenu \} from '\.\.\/\.\.\/commands\/context-menu\.ts';/);
  assert.match(hook, /makeConceptTrayFromPanel/);
  assert.match(hook, /suggestConceptTrayName\(t\)/);
  assert.match(source, /onContextMenu=\{openMenu\}/);
  assert.match(hook, /conceptFloatingTrayMenuModel\(panelId\)/);
  assert.match(source, /role="menuitem"/);
  assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/);
  for (const file of [
    'domains/concept/tray-layout.ts',
    'domains/concept/floating-panels.ts',
    'domains/concept/ConceptFloatingTrays.tsx',
    'domains/concept/useFloatingTrayMenu.ts',
    'domains/concept/concept-tray-drag.css',
  ]) {
    assert.doesNotMatch(await readModule(file), BANNED, `${file} contains wording that must stay out of the UI`);
  }
});

test('ConceptDialogs mounts the floating tray host beside the other windows', async () => {
  const host = await readModule('domains/concept/ConceptToolbarsDialog.tsx');
  assert.match(host, /import \{ ConceptFloatingTrays \} from '\.\/ConceptFloatingTrays\.tsx';/);
  assert.match(host, /<ConceptFloatingTrays \/>/);
  assert.match(host, /<ManageTraysDialog \/>/);
  assert.match(host, /<ConceptPreferencesDialog \/>/);
  assert.match(host, /<ConceptModelInfoDialog \/>/);
  assert.match(host, /createPortal\(\s*<>[\s\S]*document\.body,/);
});

test('the drag/floating stylesheet carries the measured metrics and stays scoped', async () => {
  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  const css = await readModule('domains/concept/concept-tray-drag.css');

  assert.match(css, new RegExp(`--concept-floating-tray-w:\\s*${fixture.floating.width}px;`));
  assert.match(css, new RegExp(`--concept-floating-tray-title-h:\\s*${fixture.floating.titleHeight}px;`));
  assert.match(css, /width:\s*min\(var\(--concept-floating-tray-w\), calc\(100vw - 16px\)\);/);
  assert.match(css, /max-height:\s*calc\(100vh - 16px\);/);
  assert.match(css, /position:\s*fixed;/);
  assert.match(css, new RegExp(`z-index:\\s*${fixture.floating.zIndex};`));
  assert.match(css, /inset:\s*0;/);
  assert.match(css, /pointer-events:\s*none;/);
  assert.match(css, /pointer-events:\s*auto;/);
  assert.match(css, new RegExp(`background:\\s*${fixture.floating.background};`));
  assert.match(css, new RegExp(`border:\\s*1px solid ${fixture.floating.border};`));
  assert.match(css, new RegExp(`height:\\s*var\\(--concept-floating-tray-title-h\\);`));
  assert.match(css, /overflow-y:\s*auto;/);
  assert.match(css, /overscroll-behavior:\s*contain;/);
  assert.match(css, /touch-action:\s*none;/);
  assert.match(css, new RegExp(`width:\\s*${fixture.floating.closeSize}px;`));
  assert.match(css, new RegExp(`height:\\s*${fixture.floating.closeSize}px;`));
  // Drag feedback is scoped to the default tray and uses the measured indicator.
  assert.match(css, /\.concept-tray--default \.concept-traymanager__drag-source \{\s*opacity:\s*0\.55;/);
  assert.match(css, new RegExp(`\\.concept-tray--default \\.concept-traymanager__drop-before \\{\\s*box-shadow:\\s*inset 0 ${fixture.drop.indicatorWidth}px 0 0 ${fixture.drop.indicatorColor};`));
  assert.match(css, new RegExp(`\\.concept-tray--default \\.concept-traymanager__drop-after \\{\\s*box-shadow:\\s*inset 0 -${fixture.drop.indicatorWidth}px 0 0 ${fixture.drop.indicatorColor};`));
  assert.match(css, /\.concept-tray--default \.concept-tray__panel-head\[draggable='true'\]/);
  assert.match(css, /\.concept-floating-tray__titlebar \{[^}]*cursor:\s*move;/);
});

test('the drag/floating copy is bilingual, key-consistent and free of branding', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.floating.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.floating.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'the two catalogs carry the same floating keys');
  assert.deepEqual(zhKeys, [
    'concept.floating.dock',
    'concept.floating.dock_name',
    'concept.floating.make_tray_failed',
  ]);
  for (const key of [...zhKeys, 'concept.tray.drag_hint']) {
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} uses development wording`);
    const zhPlaceholders = [...zh[key].matchAll(/\{(\w+)\}/g)].map(match => match[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{(\w+)\}/g)].map(match => match[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }
  assert.match(zh['concept.floating.dock_name'], /\{name\}/);
  assert.match(en['concept.floating.dock_name'], /\{name\}/);
  assert.equal(zh['concept.floating.dock'], '停靠到默认面板');
  assert.equal(en['concept.floating.dock'], 'Dock in Default Tray');
});
