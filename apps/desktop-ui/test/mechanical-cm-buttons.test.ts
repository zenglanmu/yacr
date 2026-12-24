// Mechanical CommandManager large-button display mode.
//
// SolidWorks 2026's CommandManager help describes right-clicking the
// CommandManager and toggling "Use Large Buttons with Text". The band keeps
// that choice as session presentation state: it is not a document property,
// not a command and not stored anywhere. The pure row helper is imported
// directly; the TSX wiring and stylesheet are source-level contracts because
// the Node test runner has no JSX loader.
import test, { beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  ribbonDisplaySnapshot,
  resetRibbonDisplayState,
  toggleLargeButtons,
} from '../src/domains/ui/ribbon-display-store.ts';
import {
  RIBBON_LARGE_BUTTONS_ITEM_ID,
  RIBBON_LARGE_BUTTONS_KEY,
  RIBBON_SHOW_ALL_TABS_ITEM_ID,
  ribbonLargeButtonsItem,
  ribbonShowAllTabsItem,
} from '../src/domains/ui/ribbon-tab-visibility.ts';

const BAND_TSX = 'domains/ui/DomainRibbonBand.tsx';
const VISIBILITY = 'domains/ui/ribbon-tab-visibility.ts';
const STORE = 'domains/ui/ribbon-display-store.ts';
const CSS = 'domains/mechanical/mechanical-chrome.css';
const SCOPE = ':root[data-domain="mechanical"]';
const BELOW = `${SCOPE} .domain-ribbon--tabs-below`;
const COMPACT = `${BELOW}.domain-ribbon--compact-buttons`;
const BANNED = /SolidWorks|SOLIDWORKS|Dassault|3DS|help\.solidworks\.com|url\(|data:image|@import|未实现|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|\bTODO\b|\bplaceholder\b|2026|2027/i;

function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function rules(css) {
  const text = stripComments(css);
  const out = [];
  for (const chunk of text.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

function blockFor(css, selector) {
  const found = rules(css).find(rule => rule.selector === selector);
  assert.ok(found, `missing rule: ${selector}`);
  return found.body;
}

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

beforeEach(() => resetRibbonDisplayState());

test('large buttons with text are the default and the compact class is below-only', async () => {
  const source = await readModule(BAND_TSX);
  const store = await readModule(STORE);
  assert.equal(
    ribbonDisplaySnapshot().largeButtonsWithText,
    true,
    'the official mode starts checked (large buttons with text)',
  );
  assert.ok(
    store.includes('largeButtonsWithText: true'),
    'the shared session store defaults to the large button + label layout',
  );
  assert.ok(
    source.includes('const ribbonDisplay = useSyncExternalStore(subscribeRibbonDisplay, ribbonDisplaySnapshot, ribbonDisplaySnapshot);'),
    'the band reads the shared session store through useSyncExternalStore',
  );
  assert.ok(
    source.includes('const largeButtonsWithText = ribbonDisplay.largeButtonsWithText;'),
    'the large-button mode is derived from the store snapshot',
  );
  assert.equal(
    source.includes('const [largeButtonsWithText, setLargeButtonsWithText] = useState(true);'),
    false,
    'the band keeps no local large-button state',
  );
  assert.ok(
    source.includes("below && !largeButtonsWithText ? 'domain-ribbon--compact-buttons' : ''"),
    'the compact class is added only when the below placement is in compact mode',
  );
  assert.ok(
    source.includes("'domain-ribbon--tabs-below' : ''"),
    'the below placement class itself is untouched',
  );
  assert.ok(
    source.includes("'region', 'region--ribbon', 'ribbon', 'domain-ribbon', 'app-region'"),
    'the shared root classes are untouched',
  );
});

test('the tab menu adds a button-display section with one checkable large-buttons toggle', async () => {
  const source = await readModule(BAND_TSX);
  assert.ok(source.includes("id: 'ribbon-tab-visibility'"));
  assert.ok(
    source.includes("id: 'ribbon-button-display', items: [ribbonLargeButtonsItem(largeButtonsWithText)]"),
    'the button-display section carries exactly the toggle row',
  );
  assert.ok(
    source.indexOf("id: 'ribbon-tab-visibility'") < source.indexOf("id: 'ribbon-button-display'"),
    'the visibility section stays first and the button-display section precedes reset',
  );
  assert.ok(
    source.indexOf("id: 'ribbon-button-display'") < source.indexOf("id: 'ribbon-tab-reset'"),
    'the reset section follows button display',
  );

  const on = ribbonLargeButtonsItem(true);
  assert.equal(on.id, 'ribbon-large-buttons');
  assert.equal(on.id, RIBBON_LARGE_BUTTONS_ITEM_ID);
  assert.equal(on.key, 'ribbon.use_large_buttons_text');
  assert.equal(on.key, RIBBON_LARGE_BUTTONS_KEY);
  assert.equal(on.command, null, 'the toggle is not a command');
  assert.equal(on.enabled, true);
  assert.equal(on.checked, true, 'checked mirrors the default mode');
  assert.equal(on.pendingKey, undefined);

  const off = ribbonLargeButtonsItem(false);
  assert.equal(off.id, on.id, 'stable row id across states');
  assert.equal(off.key, on.key, 'stable catalog key across states');
  assert.equal(off.command, null);
  assert.equal(off.enabled, true, 'clearing the check is always allowed');
  assert.equal(off.checked, false, 'an unchecked row means compact icon-only buttons');
  assert.notEqual(off, on, 'each menu build gets a fresh row');
});

test('the visibility section appends the show-all recovery row after the real tabs', async () => {
  const source = await readModule(BAND_TSX);
  assert.ok(
    source.includes("items: [...ribbonTabVisibilityItems(realTabs, hiddenIds), ribbonShowAllTabsItem(hiddenIds)]"),
    'the tab rows stay in order and show all is appended to the same section',
  );
  assert.ok(
    source.indexOf('ribbonTabVisibilityItems(realTabs, hiddenIds)') < source.indexOf('ribbonShowAllTabsItem(hiddenIds)'),
    'show all follows the tab rows',
  );
  assert.ok(
    source.indexOf("id: 'ribbon-tab-visibility'") < source.indexOf("id: 'ribbon-button-display'"),
    'the visibility section (now with show all) still precedes the button-display section',
  );
  assert.ok(
    source.indexOf("id: 'ribbon-button-display'") < source.indexOf("id: 'ribbon-tab-reset'"),
    'the reset section follows button display',
  );
  const menu = between(source, 'menu={{', 'anchor={tabMenu}');
  assert.equal((menu.match(/\{ id: '/g) ?? []).length, 6, 'show all adds no section of its own; enable, customize and reset add sections');

  const run = between(source, 'onRun={item => {', 'onDismiss=');
  assert.ok(run.includes('if (item.id === RIBBON_SHOW_ALL_TABS_ITEM_ID) {'));
  const showAll = between(run, 'if (item.id === RIBBON_SHOW_ALL_TABS_ITEM_ID) {', 'return;');
  assert.ok(showAll.includes('setHiddenIds(new Set<string>());'), 'show all clears the shared hidden set');
  assert.ok(showAll.includes('setTabMenu(null);'), 'show all closes the menu');
  assert.equal(showAll.includes('toggleLargeButtons'), false, 'show all never changes the button display mode');

  const row = ribbonShowAllTabsItem(new Set(['some-tab']));
  assert.equal(row.id, RIBBON_SHOW_ALL_TABS_ITEM_ID);
  assert.equal(row.key, 'ribbon.show_all_tabs');
  assert.equal(row.command, null);
  assert.equal(row.enabled, true);
  assert.equal(row.checked, false);
  assert.equal(ribbonShowAllTabsItem(new Set()).enabled, false, 'nothing to restore when no tab is hidden');
});

test('running the toggle flips session state, closes the menu and keeps visibility working', async () => {
  const source = await readModule(BAND_TSX);
  const run = between(source, 'onRun={item => {', 'onDismiss=');
  assert.ok(run.includes('if (item.id === RIBBON_LARGE_BUTTONS_ITEM_ID) {'));
  assert.ok(run.includes('toggleLargeButtons();'), 'the toggle writes the shared session store');
  assert.equal(run.includes('setLargeButtonsWithText'), false, 'the toggle no longer writes component-local state');
  assert.ok(run.includes('setTabMenu(null);'), 'the menu closes after the toggle');
  assert.ok(run.includes('return;'), 'the toggle does not fall through to visibility');
  assert.ok(run.includes('const id = ribbonTabIdFromVisibilityItemId(item.id);'), 'visibility rows still map by prefix');
  assert.ok(run.includes('const next = toggleRibbonTabVisibility(realTabs, hiddenIds, id);'));
  assert.ok(run.includes('if (next !== null) setHiddenIds(next);'));
  assert.ok(run.includes('if (item.id === RIBBON_SHOW_ALL_TABS_ITEM_ID) {'), 'the show-all action has its own branch');
  assert.ok(
    run.indexOf('RIBBON_SHOW_ALL_TABS_ITEM_ID') < run.indexOf('const id = ribbonTabIdFromVisibilityItemId(item.id);'),
    'show all is handled before a tab-id parse and never falls through to the toggle',
  );
  assert.ok(source.includes('onDismiss={() => setTabMenu(null)}'));
  assert.equal(
    run.includes('toggleLargeButtons(true)'),
    false,
    'closing the menu never resets the chosen display mode',
  );
  const resetBranch = between(run, 'if (item.id === RIBBON_TAB_RESET_ITEM_ID) {', 'return;');
  assert.ok(resetBranch.includes('resetRibbonDisplayState();'), 'the reset row restores the session display state');
  assert.ok(resetBranch.includes('setTabMenu(null);'), 'the reset row closes the menu');
  assert.equal(resetBranch.includes('setActiveId'), false, 'reset keeps the active tab');
  assert.equal(source.split('resetRibbonDisplayState()').length - 1, 1, 'the band calls reset exactly once, from the reset row');
  assert.equal(between(source, 'onDismiss=', '/>').includes('resetRibbonDisplayState'), false, 'closing the menu never resets');
  // The menu row and the root class read the same state, so reopening the menu
  // shows the current check state and the band keeps the current layout.
  assert.ok(source.includes('ribbonLargeButtonsItem(largeButtonsWithText)'));
  assert.ok(source.includes('below && !largeButtonsWithText ?'));
});

test('the large-buttons choice survives a band remount through the shared session store', () => {
  assert.equal(ribbonDisplaySnapshot().largeButtonsWithText, true);
  toggleLargeButtons();
  // A newly mounted band re-reads the store snapshot instead of initialising
  // component-local state, so the session choice is still compact.
  const remounted = ribbonDisplaySnapshot();
  assert.equal(remounted.largeButtonsWithText, false);
  assert.equal(ribbonLargeButtonsItem(remounted.largeButtonsWithText).checked, false);
  assert.equal(ribbonLargeButtonsItem(remounted.largeButtonsWithText).command, null);
  // A later toggle publishes a fresh snapshot and leaves the old one alone.
  toggleLargeButtons();
  assert.equal(remounted.largeButtonsWithText, false, 'the earlier snapshot is unchanged');
  assert.equal(ribbonDisplaySnapshot().largeButtonsWithText, true);
});

test('the toggle is reachable only from the below-placed CommandManager', async () => {
  const source = await readModule(BAND_TSX);
  assert.ok(source.includes('{below && tabMenu ? ('), 'the shared menu renders only for the below placement');
  const handler = between(source, 'onContextMenu={event => {', '}}');
  assert.ok(handler.includes('if (!below) return;'), 'above placements keep their native context menu');
  assert.ok(handler.includes('event.preventDefault();'));
  assert.equal(handler.includes('setActiveId'), false, 'right-click does not change the active tab');

  const css = await readModule(CSS);
  const compact = rules(css).filter(rule => rule.selector.includes('domain-ribbon--compact-buttons'));
  assert.ok(compact.length >= 4, `expected compact rules, got ${compact.length}`);
  for (const rule of compact) {
    assert.ok(
      rule.selector.startsWith(`${COMPACT} `),
      `compact rule must require the mechanical below-band scope: ${rule.selector}`,
    );
  }
});

test('compact mode hides the large label and tightens large buttons inside the mechanical scope', async () => {
  const css = await readModule(CSS);

  const label = blockFor(css, `${COMPACT} .ribbon-panel__group.is-large .ribbon-button__label`);
  assert.equal(label.trim(), 'display: none;', 'only the large button label is hidden');

  const button = blockFor(css, `${COMPACT} .ribbon-panel__group.is-large .ribbon-button`);
  assert.ok(button.includes('min-width: 36px;'));
  assert.ok(button.includes('max-width: 44px;'));
  assert.ok(button.includes('padding: 3px 4px;'));
  assert.ok(button.includes('gap: 0;'));

  const icon = blockFor(css, `${COMPACT} .ribbon-panel__group.is-large .ribbon-button .icon`);
  assert.ok(icon.includes('width: 24px;'));
  assert.ok(icon.includes('height: 24px;'));
  assert.equal(/display:\s*none/.test(icon), false, 'the glyph stays visible');

  // The shared small rows keep their visible label; compact mode only gives up
  // a little horizontal room.
  const smallLabel = blockFor(css, `${BELOW} .ribbon-panel__group.is-small .ribbon-button__label`);
  assert.ok(smallLabel.includes('display: block;'));
  const small = blockFor(css, `${COMPACT} .ribbon-panel__group.is-small .ribbon-button`);
  assert.ok(small.includes('padding: 0 3px;'));
  assert.ok(small.includes('max-width: 120px;'));

  // Focus/hover/disabled states are not overridden away, and the button keeps
  // its shared element (clickable, title and aria-label come from the renderer).
  blockFor(css, `${BELOW} .ribbon-button:hover:not(:disabled)`);
  blockFor(css, `${BELOW} .ribbon-button:focus-visible`);
  blockFor(css, `${BELOW} .ribbon-button:disabled`);
  const clean = stripComments(css);
  assert.ok(!clean.includes('aria-label'), 'the stylesheet does not remove the shared accessible name');
  const tsx = await readModule(BAND_TSX);
  assert.ok(tsx.includes('<RibbonPanelView key={panel.id} panel={panel} openMenu={openMenu} setOpenMenu={setOpenMenu} />'),
    'buttons still render through the shared panel renderer');

  // Compact rules never touch the panel/tab heights or shared ribbon geometry.
  const compact = rules(css).filter(rule => rule.selector.startsWith(`${COMPACT} `));
  assert.ok(compact.length >= 4, `expected compact rules, got ${compact.length}`);
  for (const rule of compact) {
    assert.ok(!rule.selector.includes('.ribbon__tabs'), 'compact mode does not target the tab strip');
    assert.ok(!rule.selector.includes('.ribbon__band'), 'compact mode does not target the band box');
    // The glyph keeps a compact 24px size; every other box keeps its height.
    if (!rule.selector.endsWith(' .icon')) {
      assert.ok(!/(^|[;{\s])height\s*:/.test(rule.body), `compact rule changes a box height: ${rule.selector}`);
    }
  }
  assert.ok(!/--ribbon-[a-z0-9-]+\s*:/.test(clean), 'no shared ribbon token is redefined');
  assert.ok(!/--navrail-w\s*:/.test(clean), 'no shared navrail token is redefined');
});

test('compact mode stays presentation-only with no brand, asset, command or storage', async () => {
  const css = await readModule(CSS);
  const clean = stripComments(css);
  assert.doesNotMatch(css, BANNED, 'no brand copy, external asset, data image, or working note');
  assert.ok(!/https?:|@import|url\(|data:image/i.test(clean), 'no external resource references');
  assert.ok(
    !/\b(cad_|runCommand|dispatchEvent|addEventListener|onclick|invoke|fetch|window\.|document\.|@tauri-apps)\b/.test(clean),
    'no command, IPC or script hook',
  );
  assert.ok(!/@(media|supports|import|font-face|keyframes|layer)\b/.test(clean), 'no at-rules that escape the scope');

  const band = await readModule(BAND_TSX);
  const visibility = await readModule(VISIBILITY);
  const store = await readModule(STORE);
  for (const [label, source] of [['band', band], ['visibility', visibility], ['store', store]]) {
    for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_', 'cad_command']) {
      assert.equal(source.includes(token), false, `${label} must not add ${token}`);
    }
  }
  assert.equal(band.includes('cad_set_'), false, 'the display mode writes no document property');
});

test('the toggle label exists in both catalogs and the menu stays command-free', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [locale, catalog, expected] of [
    ['zh-CN', zh, '使用大按钮带文字'],
    ['en', en, 'Use Large Buttons with Text'],
  ]) {
    const value = catalog['ribbon.use_large_buttons_text'];
    assert.equal(typeof value, 'string', `${locale} is missing the toggle label`);
    assert.equal(value, expected, `${locale} label text`);
    assert.ok(value.trim().length > 0);
  }
  assert.equal(zh[RIBBON_LARGE_BUTTONS_KEY], zh['ribbon.use_large_buttons_text']);

  const visibility = await readModule(VISIBILITY);
  const items = [...visibility.matchAll(/command:\s*null/g)];
  assert.ok(items.length >= 2, 'both the visibility rows and the display toggle carry command: null');
  assert.ok(visibility.includes('checked: largeButtonsWithText'), 'the toggle is checkable');
});

test('the stylesheet, band, visibility rules and this suite stay within the file-size gate', async () => {
  const css = await readModule(CSS);
  const band = await readModule(BAND_TSX);
  const visibility = await readModule(VISIBILITY);
  const store = await readModule(STORE);
  const suite = await readFile(new URL(import.meta.url), 'utf8');
  for (const [label, text] of [
    ['mechanical-chrome.css', css],
    ['DomainRibbonBand.tsx', band],
    ['ribbon-tab-visibility.ts', visibility],
    ['ribbon-display-store.ts', store],
    ['this suite', suite],
  ]) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
