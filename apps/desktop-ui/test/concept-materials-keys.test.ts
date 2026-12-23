// The Materials panel tile grid keyboard navigation: geometric focus movement
// in the real column count, edge clamping, Home/End, native Enter/Space, tile
// only handling, and no new state/command/IPC path.
import test from 'node:test';
import assert from 'node:assert/strict';

import {
  MATERIAL_GRID_COLUMNS,
  isMaterialGridKey,
  materialGridColumnCount,
  materialGridFocus,
} from '../src/domains/concept/materials-panel.ts';
import { readCatalog, readModule } from './helpers.ts';

test('the material grid helper owns only the six focus keys', () => {
  assert.equal(MATERIAL_GRID_COLUMNS, 5);
  for (const key of ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End']) {
    assert.equal(isMaterialGridKey(key), true, key);
  }
  for (const key of ['Enter', ' ', 'Space', 'Escape', 'Tab', 'Delete', 'Backspace', 'PageDown', 'a', '']) {
    assert.equal(isMaterialGridKey(key), false, JSON.stringify(key));
  }
});

test('materialGridFocus moves in space, clamps edges and handles partial rows', () => {
  // 13 tiles in 5 columns: rows 0..4, 5..9, 10..12.
  assert.equal(materialGridFocus(0, 'ArrowLeft', 13), 0, 'left edge stays put');
  assert.equal(materialGridFocus(0, 'ArrowRight', 13), 1);
  assert.equal(materialGridFocus(4, 'ArrowRight', 13), 4, 'right edge never wraps to the next row');
  assert.equal(materialGridFocus(5, 'ArrowLeft', 13), 5, 'left edge of a later row never wraps back');
  assert.equal(materialGridFocus(6, 'ArrowLeft', 13), 5);
  assert.equal(materialGridFocus(4, 'ArrowDown', 13), 9);
  assert.equal(materialGridFocus(8, 'ArrowDown', 13), 8, 'no tile below row 1 column 3');
  assert.equal(materialGridFocus(7, 'ArrowDown', 13), 12, 'down from column 2 reaches the last tile');
  assert.equal(materialGridFocus(2, 'ArrowDown', 13), 7);
  assert.equal(materialGridFocus(11, 'ArrowDown', 13), 11);
  assert.equal(materialGridFocus(0, 'ArrowUp', 13), 0, 'top row stays put');
  assert.equal(materialGridFocus(9, 'ArrowUp', 13), 4);
  assert.equal(materialGridFocus(7, 'ArrowUp', 13), 2);
  assert.equal(materialGridFocus(12, 'ArrowRight', 13), 12, 'partial last row right edge');
  assert.equal(materialGridFocus(10, 'ArrowLeft', 13), 10);
  assert.equal(materialGridFocus(7, 'Home', 13), 0);
  assert.equal(materialGridFocus(7, 'End', 13), 12);
  assert.equal(materialGridFocus(0, 'Home', 13), 0);
  // A partial last row must never target a tile that does not exist.
  assert.equal(materialGridFocus(7, 'ArrowDown', 12), 7);
  assert.equal(materialGridFocus(6, 'ArrowDown', 12), 11);
  assert.equal(materialGridFocus(11, 'ArrowRight', 12), 11);
});

test('materialGridFocus uses the real column count and falls back safely', () => {
  // 3 columns: 9 tiles in a 3x3 grid.
  assert.equal(materialGridFocus(2, 'ArrowRight', 9, 3), 2);
  assert.equal(materialGridFocus(1, 'ArrowRight', 9, 3), 2);
  assert.equal(materialGridFocus(4, 'ArrowRight', 9, 3), 5);
  assert.equal(materialGridFocus(4, 'ArrowDown', 9, 3), 7);
  assert.equal(materialGridFocus(7, 'ArrowDown', 9, 3), 7);
  assert.equal(materialGridFocus(4, 'ArrowUp', 9, 3), 1);
  // Non-positive or non-integer columns fall back to the 5-column default.
  assert.equal(materialGridFocus(4, 'ArrowDown', 13, 0), 9);
  assert.equal(materialGridFocus(4, 'ArrowDown', 13, -3), 9);
  assert.equal(materialGridFocus(4, 'ArrowDown', 13, Number.NaN), 9);
  // An empty grid has nothing to focus.
  assert.equal(materialGridFocus(0, 'ArrowDown', 0), -1);
  assert.equal(materialGridFocus(0, 'Home', 0), -1);
  assert.equal(materialGridFocus(0, 'End', -4), -1);
  // An invalid starting index starts from the first tile.
  assert.equal(materialGridFocus(-1, 'ArrowRight', 13), 1);
  assert.equal(materialGridFocus(99, 'ArrowDown', 13), 5);
  assert.equal(materialGridFocus(Number.NaN, 'End', 13), 12);
  assert.equal(materialGridFocus(-5, 'ArrowLeft', 13), 0);
});

test('materialGridColumnCount reads computed track lists and repeat() syntax', () => {
  assert.equal(materialGridColumnCount('80px 80px 80px 80px 80px'), 5);
  assert.equal(materialGridColumnCount(' 80px  80px  80px '), 3);
  assert.equal(materialGridColumnCount('120px'), 1);
  assert.equal(materialGridColumnCount('repeat(5, minmax(0, 1fr))'), 5);
  assert.equal(materialGridColumnCount('repeat(3, 1fr)'), 3);
  assert.equal(materialGridColumnCount('repeat(0, 1fr)'), 0);
  assert.equal(materialGridColumnCount(''), 0);
  assert.equal(materialGridColumnCount('   '), 0);
  assert.equal(materialGridColumnCount('none'), 0);
  assert.equal(materialGridColumnCount(null), 0);
  assert.equal(materialGridColumnCount(undefined), 0);
});

test('the tile grid handles Arrow/Home/End on real tile buttons only', async () => {
  const source = await readModule('domains/concept/MaterialsPanel.tsx');
  const gallery = await readModule('domains/concept/MaterialsGallery.tsx');
  assert.match(source, /import React, \{ useEffect, useMemo, useRef, useState, useSyncExternalStore \} from 'react';/);
  assert.match(source, /materialGridColumnCount,/);
  assert.match(source, /materialGridFocus,/);
  assert.match(source, /isMaterialGridKey,/);
  assert.equal(
    (source.match(/onKeyDown=/g) ?? []).length,
    0,
    'the body only forwards the grid key handler',
  );
  assert.match(source, /<MaterialsGallery\b[\s\S]*?onGridKeyDown=\{onGridKeyDown\}/);
  assert.equal(
    (gallery.match(/onKeyDown=/g) ?? []).length,
    1,
    'only the tile grid owns a key handler',
  );

  const gridStart = gallery.indexOf('concept-materialsPanel__grid');
  assert.ok(gridStart > 0, 'the grid is rendered');
  const gridEnd = gallery.indexOf('</ul>', gridStart);
  assert.ok(gridEnd > gridStart, 'the grid closes');
  const grid = gallery.slice(gridStart, gridEnd);
  assert.match(grid, /onKeyDown=\{onGridKeyDown\}/);
  assert.match(grid, /onContextMenu=/);
  assert.match(grid, /entries\.map\(\(entry, index\) =>/);
  assert.match(grid, /ref=\{element => \{ tileRefs\.current\[index\] = element; \}\}/);

  const handlerStart = source.indexOf('const onGridKeyDown');
  assert.ok(handlerStart > 0, 'the grid handler exists');
  const handlerEnd = source.indexOf('const noticeKind', handlerStart);
  assert.ok(handlerEnd > handlerStart, 'the handler ends before the notice derivation');
  const handler = source.slice(handlerStart, handlerEnd);
  assert.match(handler, /const key = event\.key;/);
  assert.match(handler, /if \(!isMaterialGridKey\(key\)\) return;/);
  assert.match(handler, /target instanceof HTMLButtonElement/);
  assert.match(handler, /target\.classList\.contains\('concept-materialsPanel__tile'\)/);
  assert.match(handler, /target\.disabled/);
  assert.match(handler, /const index = tileRefs\.current\.indexOf\(target\);/);
  assert.match(handler, /if \(index < 0\) return;/);
  assert.match(handler, /window\.getComputedStyle\(event\.currentTarget\)\.gridTemplateColumns/);
  assert.match(handler, /materialGridFocus\(/);
  assert.match(handler, /materialGridColumnCount\(template\)/);
  assert.match(handler, /filteredEntries\.length/);
  assert.doesNotMatch(handler, /\bentries\.length/, 'the grid navigates only the filtered tiles');
  assert.match(handler, /event\.preventDefault\(\);/);
  assert.match(handler, /event\.stopPropagation\(\);/);
  assert.match(handler, /if \(next === index\) return;/);
  assert.match(handler, /candidate === undefined \|\| candidate === null \|\| candidate\.disabled/);
  assert.match(handler, /candidate\.focus\(\);/);
  assert.doesNotMatch(
    handler,
    /Enter|Space|' '|" "|\.click\(|runCommand|paintCommand|setSelectedName|setEditor|useState|invoke\(|localStorage|sessionStorage|addEventListener/,
    'the handler never activates a tile, dispatches or stores anything',
  );
  assert.doesNotMatch(handler, /[\u4e00-\u9fff]/, 'no hardcoded copy in the handler');
});

test('tile click, paint, preview, texture, colour and aria paths stay intact', async () => {
  const source = await readModule('domains/concept/MaterialsPanel.tsx');
  const gallery = await readModule('domains/concept/MaterialsGallery.tsx');
  const preview = await readModule('domains/concept/MaterialsPreview.tsx');
  const edit = await readModule('domains/concept/MaterialsPanelEdit.tsx');
  const helper = await readModule('domains/concept/materials-panel.ts');
  assert.match(source, /readMaterials\(invoke\)/);
  assert.match(source, /shell\.runCommand\(paintCommand\(entry\.name\)\)/);
  assert.match(source, /setSelectedName\(entry\.name\);/);
  assert.match(source, /setEditor\(null\);/);
  assert.match(source, /shell\.runCommand\(paintCommand\(selectedEntry\.name\)\)/);
  assert.match(source, /materialPanelNewCommand\(knownNames\)/);
  assert.match(source, /materialPanelCopyCommand\(selectedEntry\.name, knownNames\)/);
  assert.match(source, /materialEditCommands\(material, editDraft\)/);
  assert.match(source, /materialDeleteCommand\(material\.name\)/);
  assert.match(source, /setMaterialThumbnailMode\(option\)/);
  assert.match(source, /getComputedStyle/);
  const gridStart = gallery.indexOf('concept-materialsPanel__grid');
  const grid = gallery.slice(gridStart, gallery.indexOf('</ul>', gridStart));
  assert.match(grid, /key=\{`\$\{entry\.origin\}:\$\{entry\.name\}`\}/);
  assert.match(grid, /materialThumbnailShape\(thumbnailMode, entry\)/);
  assert.match(grid, /materialCubeFaces\(entry\)/);
  assert.match(grid, /data-origin=\{entry\.origin\}/);
  assert.match(grid, /data-preview=\{shape\}/);
  assert.match(grid, /title=\{entry\.name\}/);
  assert.match(grid, /aria-pressed=\{isSelected\}/);
  assert.match(grid, /disabled=\{!available\}/);
  assert.match(grid, /renderCube\(faces, 'concept-materialsPanel__cube--tile'\)/);
  assert.match(grid, /onClick=\{\(\) => onPaintEntry\(entry\)\}/);
  assert.match(source, /const paintEntry = \(entry: MaterialPanelEntry\) => \{/);
  assert.match(source, /shell\.runCommand\(paintCommand\(entry\.name\)\)/);

  // No new state, IPC or command path: only the tile ref array is added.
  assert.equal((source.match(/\buseState(?:<|\()/g) ?? []).length, 7, 'shared state components plus the local query stay in the body');
  assert.equal(
    (source.match(/\buseState(?:<|\()/g) ?? []).length
      + (edit.match(/\buseState(?:<|\()/g) ?? []).length,
    8,
    'the body plus the moved opacity text buffer still own only seven state components and the local query',
  );
  assert.equal((edit.match(/\buseState(?:<|\()/g) ?? []).length, 1, 'only the opacity text buffer moved');
  assert.equal((source.match(/\buseRef(?:<|\()/g) ?? []).length, 1, 'only the tile ref array is new');
  assert.equal(
    (source.match(/\binvoke\b/g) ?? []).length,
    3,
    'the import name, the module path and the one read call',
  );
  assert.doesNotMatch(source, /invoke\(['"]|cad_command|cad_set_|fetch\(/);
  assert.doesNotMatch(helper, /invoke\(|cad_command|cad_set_|fetch\(/);
  assert.match(helper, /export function materialGridFocus/);
  assert.match(helper, /export function materialGridColumnCount/);
  assert.match(helper, /export function isMaterialGridKey/);
  assert.doesNotMatch(
    source + helper + gallery + preview + edit,
    /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bstub\b|\bADR\b/,
  );
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/, 'no hardcoded CJK copy');
});

test('the tile focus style stays scoped and the copy stays user-facing', async () => {
  const css = await readModule('domains/concept/concept-materials.css');
  assert.match(
    css,
    /\.concept-tray--default \.concept-tray__body \.concept-materialsPanel \.concept-materialsPanel__tile:focus-visible \{[\s\S]*?outline: 2px solid var\(--focus\);[\s\S]*?outline-offset: 1px;[\s\S]*?\}/,
  );
  assert.doesNotMatch(css, /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bstub\b|\bADR\b|url\(|data:image/);

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = Object.keys(zh).filter(key => key.startsWith('concept.materials.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.materials.')).sort();
  assert.ok(keys.length > 0);
  assert.deepEqual(keys, enKeys, 'both catalogs carry the same concept.materials keys');
  const banned = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bstub\b|\bADR\b|\bcontract\b|\bhost\b|宿主/;
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', key);
    assert.equal(typeof en[key], 'string', key);
    assert.ok(zh[key].length > 0 && en[key].length > 0, key);
    assert.doesNotMatch(zh[key], banned, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], banned, `en ${key}`);
  }
});
