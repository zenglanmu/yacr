// SketchUp 2026 Default Tray parity for the concept profile (Lane 2).
//
// Two halves:
//   * the chrome-local panel-visibility store (defaults, hide/show/toggle,
//     subscribe stability, reset) and the panel filtering/menu helpers;
//   * the rendered tray's contract: concept-right only, every panel collapsed
//     by default, focusedPanel opens/scrollers, per-panel close hides, the
//     right-click panel menu toggles visibility, and the measured 2026 metrics
//     and colours in `fixtures/sketchup-2026-tray.json`.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import {
  conceptTrayLayoutSnapshot,
  conceptTrayMenuRows,
  conceptTrayPanelIds,
  hideConceptTrayPanel,
  isConceptTrayPanelVisible,
  resetConceptTrayPanels,
  setConceptTrayPanelVisible,
  subscribeConceptTrayLayout,
  toggleConceptTrayPanel,
  visibleConceptTrayPanels,
} from '../src/domains/concept/tray-layout.ts';

const FIXTURE = new URL('./fixtures/sketchup-2026-tray.json', import.meta.url);

function hex(rgb) {
  return `#${rgb.map(value => value.toString(16).padStart(2, '0')).join('')}`;
}

test('the concept tray layout store starts with every panel visible', () => {
  resetConceptTrayPanels();
  assert.deepEqual([...conceptTrayLayoutSnapshot().hidden], []);
  assert.deepEqual([...conceptTrayPanelIds()], CONCEPT_TRAY.map(panel => panel.id));
  for (const panel of CONCEPT_TRAY) {
    assert.equal(isConceptTrayPanelVisible(panel.id), true, panel.id);
  }
  assert.deepEqual(
    visibleConceptTrayPanels(CONCEPT_TRAY).map(panel => panel.id),
    CONCEPT_TRAY.map(panel => panel.id),
  );
  assert.ok(Object.isFrozen(conceptTrayLayoutSnapshot()));
  assert.ok(Object.isFrozen(conceptTrayLayoutSnapshot().hidden));
});

test('hiding, showing, toggling and resetting publish stable snapshots', () => {
  resetConceptTrayPanels();
  const initial = conceptTrayLayoutSnapshot();
  let calls = 0;
  const off = subscribeConceptTrayLayout(() => { calls += 1; });

  hideConceptTrayPanel('concept.materials');
  assert.equal(isConceptTrayPanelVisible('concept.materials'), false);
  assert.equal(isConceptTrayPanelVisible('concept.entity_info'), true);
  assert.notEqual(conceptTrayLayoutSnapshot(), initial);
  assert.deepEqual([...conceptTrayLayoutSnapshot().hidden], ['concept.materials']);
  assert.equal(calls, 1);

  // Repeating the same write keeps the snapshot identity (no redundant render).
  const hidden = conceptTrayLayoutSnapshot();
  setConceptTrayPanelVisible('concept.materials', false);
  assert.equal(conceptTrayLayoutSnapshot(), hidden);
  assert.equal(calls, 1);

  setConceptTrayPanelVisible('concept.materials', true);
  assert.equal(isConceptTrayPanelVisible('concept.materials'), true);
  assert.deepEqual([...conceptTrayLayoutSnapshot().hidden], []);
  assert.equal(calls, 2);

  toggleConceptTrayPanel('concept.fog');
  assert.equal(isConceptTrayPanelVisible('concept.fog'), false);
  toggleConceptTrayPanel('concept.fog');
  assert.equal(isConceptTrayPanelVisible('concept.fog'), true);
  assert.equal(calls, 4);

  hideConceptTrayPanel('concept.styles');
  hideConceptTrayPanel('concept.scenes');
  resetConceptTrayPanels();
  assert.deepEqual([...conceptTrayLayoutSnapshot().hidden], []);
  assert.equal(isConceptTrayPanelVisible('concept.styles'), true);
  assert.equal(isConceptTrayPanelVisible('concept.scenes'), true);
  assert.equal(calls, 7);

  off();
  hideConceptTrayPanel('concept.fog');
  assert.equal(calls, 7, 'unsubscribed listeners are not called');
  resetConceptTrayPanels();
});

test('empty ids are ignored and plugin panels are tracked like built-ins', () => {
  resetConceptTrayPanels();
  setConceptTrayPanelVisible('', false);
  hideConceptTrayPanel('   ');
  assert.deepEqual([...conceptTrayLayoutSnapshot().hidden], []);
  assert.equal(isConceptTrayPanelVisible(''), false);
  hideConceptTrayPanel('plugin.extra');
  assert.equal(isConceptTrayPanelVisible('plugin.extra'), false);
  assert.equal(isConceptTrayPanelVisible('concept.tags'), true);
  resetConceptTrayPanels();
});

test('visible filtering keeps order and the menu lists every panel with its check', () => {
  resetConceptTrayPanels();
  hideConceptTrayPanel('concept.materials');
  hideConceptTrayPanel('concept.outliner');
  const visible = visibleConceptTrayPanels(CONCEPT_TRAY).map(panel => panel.id);
  assert.equal(visible.includes('concept.materials'), false);
  assert.equal(visible.includes('concept.outliner'), false);
  assert.deepEqual(
    visible,
    CONCEPT_TRAY.map(panel => panel.id).filter(id => id !== 'concept.materials' && id !== 'concept.outliner'),
  );
  const rows = conceptTrayMenuRows(CONCEPT_TRAY);
  assert.deepEqual(rows.map(row => row.id), CONCEPT_TRAY.map(panel => panel.id));
  for (const row of rows) {
    assert.equal(row.visible, !['concept.materials', 'concept.outliner'].includes(row.id), row.id);
    assert.equal(typeof row.titleKey, 'string');
  }
  resetConceptTrayPanels();
  assert.equal(conceptTrayMenuRows(CONCEPT_TRAY).every(row => row.visible), true);
});

test('the concept tray mounts the default component on either edge; other profiles keep theirs', async () => {
  const source = await readModule('domains/ui/DomainTray.tsx');
  assert.match(source, /import \{ ConceptTray \} from '\.\.\/concept\/ConceptTray\.tsx'/);
  assert.match(source, /if \(domain === 'concept'\) \{/);
  assert.match(source, /<ConceptTray panels=\{layout\.tray\} focusedPanel=\{focusedPanel\} side=\{side\} \/>/);
  // BIM and mechanical left docks still render their own branches.
  assert.match(source, /if \(domain === 'bim' && side === 'left'\) \{/);
  assert.match(source, /if \(domain === 'mechanical' && side === 'left'\) \{/);
  assert.match(source, /<BimDock panels=\{rest\}/);
  // The generic fallback and the one hide-tray store transition remain.
  assert.match(source, /layout\.tray\.map\(panel =>/);
  assert.match(source, /onClick=\{toggleTray\}/);
  const css = await readCss();
  const base = css.slice(css.indexOf('.concept-tray {'), css.indexOf('.concept-tray__section {'));
  assert.match(base, /flex: 0 0 calc\(286px \+ var\(--navrail-w\)\)/);
  assert.match(base, /width: calc\(286px \+ var\(--navrail-w\)\)/);
  assert.match(css, /\.concept-tray--left \{[^}]*width: 286px;/);
});

test('ConceptTray defaults to collapsed headers and renders only visible panels', async () => {
  const source = await readModule('domains/concept/ConceptTray.tsx');
  const hook = await readModule('domains/concept/useDefaultTrayMenu.ts');
  const list = await readModule('domains/concept/DefaultTrayPanelList.tsx');
  const shell = await readModule('domains/concept/DefaultTrayShell.tsx');
  const panel = await readModule('domains/concept/ConceptTrayPanel.tsx');
  const menu = await readModule('domains/concept/ConceptTrayMenu.tsx');
  // All panels start collapsed; there is no always-open body.
  assert.match(source, /useState<readonly string\[\]>\(\[\]\)/);
  assert.match(source, /visibleConceptTrayPanels\(panels, layout\.hidden\)/);
  assert.match(hook, /conceptTrayMenuRows\(panels, layout\.hidden\)/);
  assert.match(panel, /'concept-tray__panel'/);
  assert.match(panel, /'concept-tray__section'/);
  assert.match(panel, /className=\{className\}/);
  assert.match(panel, /data-kind=\{panel\.kind\}/);
  assert.match(panel, /aria-expanded=\{open\}/);
  assert.match(panel, /name=\{open \? 'chevronDown' : 'chevronRight'\}/);
  assert.match(list, /open=\{openIds\.includes\(panel\.id\)\}/);
  assert.match(panel, /\{open \? \(/);
  assert.match(panel, /<Body panel=\{panel\} \/>/);
  // Each panel header has its own real close control that hides the panel.
  assert.match(panel, /className="concept-tray__panel-close"/);
  assert.match(panel, /onClick=\{\(\) => onClosePanel\(panel\.id\)\}/);
  assert.match(source, /onClosePanel=\{hidePanel\}/);
  assert.match(source, /hideConceptTrayPanel\(id\)/);
  assert.match(panel, /concept\.tray\.close_panel/);
  // The tray title row still carries the real hide-whole-tray control.
  assert.match(shell, /onClick=\{toggleTray\}/);
  assert.match(source, /toggleTray=\{toggleTray\}/);
  assert.match(shell, /t\('concept\.tray\.title'\)/);
  assert.match(shell, /t\('domain\.tray_hide'\)/);
  // No invented controls from the reference that this build cannot perform.
  assert.doesNotMatch(`${source}\n${list}\n${shell}\n${panel}\n${menu}`, /Make Tray|Manage Trays?|New Tray/);
  // The pin is the real dock control of the floating window, not a docked copy.
  assert.match(shell, /<Icon name="pin" size=\{12\} \/>/);
  assert.match(source, /dockConceptDefaultTray\('right'\)/);
});

test('a focusedPanel request shows, expands and scrolls to the panel, then consumes it', async () => {
  const source = await readModule('domains/concept/ConceptTray.tsx');
  const focusEffect = source.slice(
    source.indexOf('if (focusedPanel === null) return;'),
    source.indexOf('const id = pendingScroll.current;'),
  );
  assert.match(focusEffect, /setConceptTrayPanelVisible\(panel\.id, true\)/);
  assert.match(focusEffect, /setOpenIds\(current => current\.includes\(panel\.id\) \? current : \[\.\.\.current, panel\.id\]\)/);
  assert.match(focusEffect, /pendingScroll\.current = panel\.id/);
  assert.match(focusEffect, /clearFocusedTrayPanel\(\)/);
  assert.match(source, /node\.scrollIntoView\(\{ block: 'nearest' \}\)/);
  assert.match(source, /\[focusedPanel, panels\]/);
});

test('the title row and panel headers open the keyboard-accessible panel list menu', async () => {
  const source = await readModule('domains/concept/ConceptTray.tsx');
  const hook = await readModule('domains/concept/useDefaultTrayMenu.ts');
  const shell = await readModule('domains/concept/DefaultTrayShell.tsx');
  const panel = await readModule('domains/concept/ConceptTrayPanel.tsx');
  const menu = await readModule('domains/concept/ConceptTrayMenu.tsx');
  // Both the tray title row and every panel header own the right-click entry.
  assert.match(shell, /className="concept-tray__head" onContextMenu=\{onOpenMenu\}/);
  assert.match(source, /onOpenMenu=\{openMenu\}/);
  assert.match(panel, /className="concept-tray__panel-head" onContextMenu=\{onOpenMenu\}/);
  assert.match(hook, /event\.preventDefault\(\);/);
  // The menu renders role=menu and checkable rows for every panel.
  assert.match(menu, /role="menu"/);
  assert.match(menu, /role="menuitemcheckbox"/);
  assert.match(menu, /aria-checked=\{row\.visible\}/);
  assert.match(menu, /row\.visible \? '✓' : ''/);
  assert.match(menu, /onClick=\{\(\) => onTogglePanel\(row\.id\)\}/);
  assert.match(hook, /toggleConceptTrayPanel\(id\)/);
  // Escape and outside presses dismiss it; arrow/Home/End move focus.
  assert.match(hook, /event\.key !== 'Escape'/);
  assert.match(hook, /document\.addEventListener\('pointerdown', onPointerDown, true\)/);
  assert.match(hook, /window\.addEventListener\('keydown', onKeyDown, true\)/);
  assert.match(hook, /event\.key === 'ArrowDown'/);
  assert.match(hook, /event\.key === 'ArrowUp'/);
  assert.match(hook, /event\.key === 'Home'/);
  assert.match(hook, /event\.key === 'End'/);
  // Placement uses the shared viewport-clamped helper.
  assert.match(hook, /placeContextMenu\(/);
});

test('the concept tray stylesheet carries the measured 2026 metrics and colours', async () => {
  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  const css = await readCss();
  const start = css.indexOf('.concept-tray--default {');
  assert.ok(start >= 0, 'the concept-only tray block exists');
  const end = css.indexOf('\n}', start);
  const block = css.slice(start, end);
  const declarations = new Map();
  for (const match of block.matchAll(/--([a-z0-9-]+):\s*([^;]+);/g)) {
    declarations.set(match[1], match[2].trim());
  }
  const expect = (name, value) => assert.equal(declarations.get(name), value, `--${name}`);

  // Tray: 359px column, 29px title row, 14px title, rgb(241,241,246) background.
  expect('sw-tray-w', `${fixture.tray.width}px`);
  expect('sw-tray-title-h', `${fixture.tray.titleHeight}px`);
  expect('sw-tray-title-size', `${fixture.tray.titleFontSize}px`);
  expect('sw-tray-title-color', hex(fixture.tray.titleColorRgb));
  expect('sw-tray-bg', hex(fixture.tray.backgroundRgb));
  expect('sw-tray-border', hex(fixture.tray.borderRgb));

  // Panel: 26px header rgb(224,225,233), 13px title, rgb(244,247,252) body,
  // 24px/16px body padding, 21px close button with 1px rgb(174,176,180) border.
  expect('sw-tray-panel-h', `${fixture.panel.headerHeight}px`);
  expect('sw-tray-panel-bg', hex(fixture.panel.headerBackgroundRgb));
  expect('sw-tray-panel-title-size', `${fixture.panel.titleFontSize}px`);
  expect('sw-tray-body-bg', hex(fixture.panel.bodyBackgroundRgb));
  expect('sw-tray-body-pad-x', `${fixture.panel.bodyPaddingX}px`);
  expect('sw-tray-body-pad-top', `${fixture.panel.bodyPaddingTop}px`);
  expect('sw-tray-close-size', `${fixture.panel.closeSize}px`);
  expect('sw-tray-close-border', hex(fixture.panel.closeBorderRgb));
  expect('sw-tray-close-bg', hex(fixture.panel.closeBackgroundRgb));
  expect('sw-tray-close-glyph', hex(fixture.panel.closeGlyphRgb));
  assert.equal(hex(fixture.panel.separatorRgb), hex(fixture.panel.bodyBackgroundRgb));

  // Menu: white, 1px rgb(151,151,154) border, 129px wide, 25px rows, 12px text.
  expect('sw-tray-menu-bg', hex(fixture.menu.backgroundRgb));
  expect('sw-tray-menu-border', hex(fixture.menu.borderRgb));
  expect('sw-tray-menu-text', hex(fixture.menu.textRgb));
  expect('sw-tray-menu-min-w', `${fixture.menu.minWidth}px`);
  expect('sw-tray-menu-row-h', `${fixture.menu.rowHeight}px`);
  expect('sw-tray-menu-size', `${fixture.menu.fontSize}px`);

  // The scoped rules use those variables (so the fixture actually drives the UI)
  // and keep the shared controls inside the concept tray only.
  assert.match(css, /\.concept-tray--default \.concept-tray__head \{[^}]*height: var\(--sw-tray-title-h\)/);
  assert.match(css, /\.concept-tray--default \.concept-tray__panel-head \{[^}]*height: var\(--sw-tray-panel-h\)/);
  assert.match(css, /\.concept-tray--default \.concept-tray__panel-close \{[^}]*width: var\(--sw-tray-close-size\); height: var\(--sw-tray-close-size\)/);
  assert.match(css, /\.concept-tray--default \.concept-tray__body \{[^}]*background: var\(--sw-tray-body-bg\)/);
  assert.match(css, /\.concept-tray--default \.concept-tray__menu \{[^}]*background: var\(--sw-tray-menu-bg\)/);
  assert.match(css, /\.concept-tray--default \.concept-panel__action \{/);
  assert.match(css, /\.concept-tray--default \.concept-scenes__name/);
  assert.match(css, /\.concept-tray--default \.concept-rows li \{/);
  assert.match(css, /\.concept-tray--default \.concept-materials__tab/);
  assert.match(css, /\.concept-tray--default \.concept-materials__swatch \{/);
  assert.match(css, /\.concept-tray--default \.concept-tray__body input\[type='checkbox'\]/);
  assert.match(css, /\.concept-tray--default \.concept-tray__body input\[type='range'\]/);
  assert.match(css, /\.concept-tray--default \.concept-outliner li \{/);
  assert.match(css, /\.concept-tray--default \.make2d__select \{/);
  assert.match(css, /\.concept-tray--default \.concept-tray__menu-item:focus-visible/);
});

test('the panel list copy is bilingual and user-facing', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of ['concept.tray.title', 'concept.tray.menu', 'concept.tray.close_panel', 'concept.materials.select']) {
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, key);
  }
  assert.equal(zh['concept.tray.title'], '默认面板');
  assert.equal(en['concept.tray.title'], 'Default Tray');
  assert.match(zh['concept.tray.close_panel'], /\{name\}/);
  assert.match(en['concept.tray.close_panel'], /\{name\}/);
  // Removed reference-only / development sentences.
  assert.equal(zh['concept.styles.boundary'], undefined);
  assert.equal(en['concept.styles.boundary'], undefined);
  assert.equal(zh['concept.pending.scenes'], undefined);
  assert.equal(en['concept.pending.scenes'], undefined);
  const devCopy = /未建模|尚未建模|not modelled|not modeled|\bhost\b|宿主|SketchUp|Trimble|reference implementation|\bADR\b|\bcontract\b|\btoken\b|pending/i;
  const prefixes = [
    'concept.panel.', 'concept.tray.', 'concept.materials.', 'concept.styles.',
    'concept.scenes.', 'concept.shadows.', 'concept.fog.', 'concept.soften.',
    'concept.components.', 'concept.tags.', 'concept.entity_info.', 'concept.instructor.',
    'concept.panels.', 'concept.match_photo.', 'concept.overlays.', 'concept.make2d.',
  ];
  for (const key of Object.keys(zh)) {
    if (!prefixes.some(prefix => key.startsWith(prefix))) continue;
    assert.doesNotMatch(zh[key], devCopy, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], devCopy, `en ${key}`);
  }
});
