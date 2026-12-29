// The mechanical FeatureManager rollback bar.
//
// Pure placement/movement helpers are exercised directly; the component,
// stylesheet and catalogs are pinned by reading the shipped source. No DOM,
// React or host is involved.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  ROLLBACK_BAR_MENU_ITEMS,
  ROLLBACK_BAR_MENU_SECTION,
  buildRollbackBarMenu,
  rollbackBarAfter,
  rollbackBarCommand,
  rollbackBarMenuCommand,
  rollbackBarMoveCommand,
  rollbackBarTargetAfter,
  rollbackBarVisibleIndex,
} from '../src/domains/mechanical/rollback-bar.ts';
import { feature, list, physicalLines, placeholders } from "./feature-rows.ts";

test('the tree exposes stable feature rows, drag feedback and the shared rollback-bar menu', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');

  assert.ok(tree.includes('data-feature-index={index}'));
  assert.ok(tree.includes("data-feature-order={row.order ?? ''}"));
  assert.ok(tree.includes("className={`sw-tree${rollbackDrag?.moved === true ? ' is-rollback-dragging' : ''}`}"));
  assert.ok(tree.includes('ref={treeListRef}'));
  assert.ok(tree.includes('onDragStart={event => event.preventDefault()}'));
  assert.ok(tree.includes('is-rollback-target'));
  assert.ok(tree.includes('is-rollback-target-end'));
  assert.doesNotMatch(tree, /\bdraggable\b/);

  const menuStart = tree.indexOf('const runRollbackMenu = async');
  const menuEnd = tree.indexOf('const moveRollbackBar = async', menuStart);
  assert.ok(menuStart > 0 && menuEnd > menuStart, 'the rollback menu runner is present');
  const runner = tree.slice(menuStart, menuEnd);
  assert.ok(runner.includes('setBarMenu(null);'));
  assert.ok(runner.includes('if (rollbackAfter === null) return;'));
  assert.ok(runner.includes('const command = rollbackBarMenuCommand(item.id, allFeatures, rollbackAfter);'));
  assert.ok(runner.includes('if (command === null) return;'));
  assert.ok(runner.includes('await dispatchRollbackCommand(command);'));

  assert.ok(tree.includes('menu={buildRollbackBarMenu(allFeatures, rollbackAfter)}'));
  assert.ok(tree.includes('anchor={{ x: barMenu.x, y: barMenu.y }}'));
  assert.ok(tree.includes('onRun={item => { void runRollbackMenu(item); }}'));
  assert.ok(tree.includes('onDismiss={() => setBarMenu(null)}'));
  assert.ok(tree.includes('setBarMenu({ x: event.clientX, y: event.clientY });'));
  assert.ok(tree.includes('if (rollbackDragRef.current !== null || barMenu !== null) return;'));
});

test('the bar wiring leaves the existing feature actions and command set intact', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');

  assert.match(tree, /onClick=\{\(\) => void selectRow\(\[row\.id\]\)\}/);
  assert.match(tree, /onDoubleClick=\{\(\) => loadFeatureIntoEdit\(row\)\}/);
  assert.match(tree, /onContextMenu=\{event => \{/);
  assert.match(tree, /title=\{statusKey === null \? row\.status : t\(statusKey\)\}/);
  assert.match(tree, /if \(item\.id === FEATURE_MENU_ITEMS\.edit\) \{/);

  const commands = [...new Set([...tree.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(commands, ['cad_command', 'cad_select_entities']);
  assert.doesNotMatch(tree, /localStorage|sessionStorage|indexedDB|fetch\(/);
  assert.doesNotMatch(tree, /@tauri-apps/);
});

test('the rollback bar stylesheet stays mechanical-scoped and self-contained', async () => {
  const css = await readModule('domains/mechanical/mechanical-manager.css');
  const shared = await readModule('style.css');
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = stripped
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);

  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  assert.ok(stripped.includes('.sw-tree__rollback'), 'the bar class is styled');
  assert.match(stripped, /--mech-rollback-bar:\s*#368dc3;/i);
  assert.match(stripped, /--mech-rollback-bar-hover:\s*#7ccef7;/i);
  const rollbackRules = stripped.slice(stripped.indexOf('.sw-tree__rollback'));
  assert.match(rollbackRules, /background:\s*var\(--mech-rollback-bar\);/);
  assert.match(rollbackRules, /background:\s*var\(--mech-rollback-bar-hover\);/);
  assert.doesNotMatch(
    rollbackRules,
    /var\(--accent\b/,
    'the bar no longer uses the red accent',
  );
  assert.match(stripped, /\.sw-tree__rollback:focus-visible/);
  assert.match(stripped, /\.sw-tree__rollback:focus-visible::before/);
  assert.match(stripped, /\.sw-tree__rollback\[aria-busy="true"\]/);
  assert.match(stripped, /\.sw-tree__rollback\.is-dragging/);
  assert.match(stripped, /\.sw-tree\.is-rollback-dragging/);
  assert.match(stripped, /\.sw-tree__row\.is-rollback-target\s*\{/);
  assert.match(stripped, /\.sw-tree__row\.is-rollback-target-end/);
  assert.match(stripped, /cursor:\s*ns-resize;/);
  assert.match(stripped, /cursor:\s*grabbing;/);
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
  assert.ok(!shared.includes('sw-tree__rollback'), 'the shared stylesheet is untouched');
});

test('both catalogs carry the rollback-bar key and keep neutral copy', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);
  const key = 'mechanical.tree.rollback_bar';

  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
  assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  assert.ok(zh[key].length > 0 && en[key].length > 0, `${key} is empty`);
  assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders differ`);
  assert.match(zh[key], /回滚/);
  assert.match(en[key], /rollback/i);
  for (const value of [zh[key], en[key]]) {
    assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    assert.doesNotMatch(value, /未实现|pending|宿主|host|not implemented/i);
  }
});

test('both catalogs carry the rollback-bar menu labels and keep neutral copy', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);

  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const key of [
    'mechanical.tree.rollback',
    'mechanical.tree.rollforward',
    'mechanical.tree.rollforward_end',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, `${key} is empty`);
    for (const value of [zh[key], en[key]]) {
      assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
      assert.doesNotMatch(value, /未实现|pending|宿主|host|not implemented/i);
    }
  }
  assert.match(zh['mechanical.tree.rollforward_end'], /前滚/);
  assert.match(en['mechanical.tree.rollforward_end'], /roll/i);
});

test('the touched rollback-bar files stay under the code-file ceiling', async () => {
  const files = [
    ['domains/mechanical/rollback-bar.ts', await readModule('domains/mechanical/rollback-bar.ts')],
    ['domains/mechanical/MechanicalTree.tsx', await readModule('domains/mechanical/MechanicalTree.tsx')],
    ['domains/mechanical/mechanical-manager.css', await readModule('domains/mechanical/mechanical-manager.css')],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
