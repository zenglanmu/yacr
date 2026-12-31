// BIM ribbon audit: tabs, panels, rows, large/small buttons, variant dropdowns,
// the contextual Modify tab and the overflow strip.
//
// This is a source/pure-model audit, like the other BIM panel audits: the Node
// test runner has no JSX loader, so the renderer wiring is pinned as text while
// the tab/key rules, the model admission vocabulary and the shared overflow
// predicate are imported and exercised directly. It also pins the repairs this
// round made: horizontal tab keyboard navigation with a roving tabindex, the
// selected-tab ARIA state following the resolved tab (not a stale shell id),
// panel-title and tab titles for truncated labels, and the 22px touch floor for
// the launcher, small rows, tab cells, menu rows and caret hit area.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  BIM_RIBBON_CSS,
  BIM_SCOPE,
  bimRibbonMetrics,
  bimTabRibbonMetrics,
  bodyOf,
  declarations,
  panelsWidth,
  px,
  rules,
  stripComments,
} from './helpers-bim-ribbon.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import {
  BIM_CONTEXTUAL_TAB_ID,
  bimContextualTab,
  withBimContextualTab,
} from '../src/domains/bim/contextual.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { BIM_ACTION } from '../src/ribbon/bim-panel.ts';
import {
  itemLabel,
  offeredPanels,
  panelItems,
  panelLauncherCommand,
  panelTitle,
  ribbonTabStep,
  tabLabel,
} from '../src/ribbon/ribbon-model.ts';
import { STANDARD_VIEW_KEYS } from '../src/cad/view3d.ts';
import { SET_VIEW_PRESETS } from '../src/cad/set-view.ts';
import {
  RIBBON_CUE_WIDTH,
  ribbonBandOverflow,
  ribbonCueReserve,
} from '../src/ribbon/ribbon-overflow.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|Autodesk|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|\bqueueCadCommand\b/;

const RIBBON_FILES = [
  'components/Ribbon.tsx',
  'components/item-unavailable.tsx',
  'components/primitives.tsx',
  'domains/ui/DomainRibbonBand.tsx',
  'domains/bim/ribbon.ts',
  'domains/bim/bim-tabs.ts',
  'domains/bim/contextual.ts',
  'domains/bim/ribbon.css',
  'ribbon/ribbon-model.ts',
  'ribbon/ribbon-overflow.ts',
  'domains/ui/ribbon-tab-cycle.ts',
];

const LITERAL_KEYS = [
  'command.badge.unwired',
  'ribbon.collapse',
  'ribbon.move_commandmanager',
  'ribbon.panel_pending',
  'ribbon.panel_settings',
  'ribbon.scroll_left',
  'ribbon.scroll_right',
  'ribbon.tabs_label',
  'ribbon.variants',
];

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from + start.length);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

function codeOf(source) {
  return stripComments(source)
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function allAuditedTabs() {
  const contextual = bimContextualTab({ count: 1, empty: false });
  assert.ok(contextual, 'the contextual Modify tab exists for a selection');
  return [...BIM_RIBBON_TABS, contextual];
}

test('every BIM ribbon row carries one real dispatch token or one explicit pending sentence', () => {
  const knownCommands = new Set(COMMAND_CATALOG.map(command => command.id));
  for (const id of LOCAL_CHROME_COMMANDS) knownCommands.add(id);
  for (const id of ['CUTCLIP', 'COPYCLIP', 'PASTECLIP']) knownCommands.add(id);
  const actions = new Set([...Object.values(SHELL_ACTIONS), BIM_ACTION]);
  for (const tab of allAuditedTabs()) {
    for (const panel of tab.panels) {
      assert.ok(typeof panel.titleKey === 'string' && panel.titleKey.length > 0,
        `${tab.id}/${panel.id} has a title key`);
      for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
        assert.equal(typeof catalog[panel.titleKey], 'string',
          `${tab.id}/${panel.id} ${locale} panel title resolves`);
        assert.ok(catalog[panel.titleKey].trim().length > 0,
          `${tab.id}/${panel.id} ${locale} panel title is non-empty`);
      }
      const launcher = panelLauncherCommand(panel);
      assert.ok(launcher === null || (typeof launcher === 'string' && launcher.length > 0),
        `${tab.id}/${panel.id} launcher target is a non-empty command or absent`);
      if (launcher !== null) {
        assert.ok(knownCommands.has(launcher) || launcher === 'LAYER' || launcher === 'PROPERTIES',
          `${tab.id}/${panel.id} launcher ${launcher} names a real selector`);
      }
      for (const item of panelItems(panel)) {
        const tokens = [
          typeof item.command === 'string' ? item.command : null,
          typeof item.standardView === 'string' ? item.standardView : null,
          typeof item.viewPreset === 'string' ? item.viewPreset : null,
          typeof item.action === 'string' ? item.action : null,
        ].filter(token => token !== null);
        const pending = typeof item.pendingKey === 'string';
        assert.equal(tokens.length + (pending ? 1 : 0), 1,
          `${item.id} must carry one token or one pending key`);
        for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
          const label = itemLabel(key => catalog[key], item);
          assert.equal(typeof label, 'string', `${item.id} ${locale} label resolves`);
          assert.ok(label.trim().length > 0, `${item.id} ${locale} label is non-empty`);
          if (item.hintKey) assert.equal(typeof catalog[item.hintKey], 'string', `${item.id} ${locale} hint resolves`);
          if (item.pendingKey) assert.equal(typeof catalog[item.pendingKey], 'string', `${item.id} ${locale} pending sentence resolves`);
        }
        if (pending) {
          assert.equal(tokens.length, 0, `${item.id} pending row has no dispatch token`);
          continue;
        }
        if (typeof item.command === 'string') {
          assert.ok(knownCommands.has(item.command), `${item.id}: unknown command ${item.command}`);
        }
        if (typeof item.standardView === 'string') {
          assert.ok(STANDARD_VIEW_KEYS.includes(item.standardView), `${item.id}: unknown standard view`);
        }
        if (typeof item.viewPreset === 'string') {
          assert.ok(SET_VIEW_PRESETS.includes(item.viewPreset), `${item.id}: unknown view preset`);
        }
        if (typeof item.action === 'string') {
          assert.ok(actions.has(item.action), `${item.id}: unknown action ${item.action}`);
        }
      }
    }
  }
});

test('row admission is shared and disabled rows expose the refusal sentence as their title', async () => {
  const dispatcher = await readModule('components/item-unavailable.tsx');
  const primitives = await readModule('components/primitives.tsx');

  assert.ok(dispatcher.includes('const enabled = itemEnabled(shell, item);'));
  const disabled = between(dispatcher, '  if (!enabled) {', '  // Enabled: the tooltip');
  assert.ok(disabled.includes('<RibbonButton'), 'a disabled row renders the shared RibbonButton');
  assert.ok(disabled.includes('disabled hint={unavailable(t, item, shell)}'),
    'a disabled row shows the shared refusal reason');
  assert.equal(disabled.includes('onClick'), false, 'a disabled row has no click handler');

  const enabled = between(dispatcher, '  // Enabled: the tooltip', '/** One item cell');
  assert.ok(enabled.includes('hint={item.hintKey ? t(item.hintKey) : undefined}'),
    'a live row shows its own limit, never a refusal sentence');
  assert.ok(enabled.includes('onClick={() => runItem(shell, item)}'),
    'a live row dispatches through the one runItem funnel');
  assert.equal(enabled.includes('unavailable('), false, 'a live row never borrows refusal copy');

  const gates = between(dispatcher, 'export function itemEnabled', 'function ItemButton');
  assert.ok(gates.includes('item.action ? true'), 'a shell action is always admitted');
  assert.ok(gates.includes('item.standardView ? standardViewAvailable(shell, item.standardView)'));
  assert.ok(gates.includes('item.viewPreset ? setViewAvailable(shell, item.viewPreset)'));
  assert.ok(gates.includes('item.command ? shell.canCommand(item.command)'));
  assert.ok(gates.includes(': false'), 'an item with no dispatch token is never enabled');

  const refusal = between(dispatcher, 'export function unavailable', 'export function itemEnabled');
  assert.ok(refusal.indexOf('if (item.pendingKey !== undefined)') < refusal.indexOf('if (item.standardView)'),
    'the pending capability sentence wins before every generic branch');
  assert.ok(refusal.includes('DOCUMENT_SCOPED_COMMANDS.includes(item.command)'));
  assert.ok(refusal.includes('NO_DOCUMENT_KEY'), 'document-scoped rows word the no-document reason');
  assert.ok(refusal.includes('unavailableReasonKey(item.command'), 'router refusal uses the shared catalog reason');
  assert.ok(refusal.includes('standardViewUnavailableReasonKey'), 'standard views word their own carrier refusal');
  assert.ok(refusal.includes('setViewUnavailableReasonKey'), 'view presets word their own carrier refusal');

  const dispatch = between(dispatcher, 'export function runItem', '/**\n * Why `item` cannot run');
  for (const token of [
    'if (item.action === HATCH_PATTERN_PALETTE_ACTION) {',
    "if (item.action === 'select')",
    'if (item.action) return shell.runAction(item.action);',
    'if (item.viewPreset) return shell.runSetView(item.viewPreset);',
    'if (item.standardView) return shell.runStandardView(item.standardView);',
    'if (item.command) return shell.runCommand(item.command);',
  ]) {
    assert.ok(dispatch.includes(token), `runItem keeps ${token}`);
  }
  assert.ok(dispatch.indexOf('if (item.viewPreset)') < dispatch.indexOf('if (item.command)'),
    'payload-bearing branches run before the name-only command funnel');

  const button = between(primitives, 'export function RibbonButton', '/** A status-bar chip');
  for (const token of [
    'disabled={disabled}',
    'title={hint ?? label}',
    'aria-label={label}',
    'aria-pressed={toggle ? pressed : undefined}',
    'aria-disabled={disabled || undefined}',
    'onClick={disabled ? undefined : onClick}',
  ]) {
    assert.ok(button.includes(token), `RibbonButton keeps ${token}`);
  }
});

test('variant menus and panel launchers reuse the same admission, disabled state and refusal titles', async () => {
  const dispatcher = await readModule('components/item-unavailable.tsx');

  const caret = between(dispatcher, '          className="ribbon-item__caret"', '        >');
  assert.ok(caret.includes('aria-haspopup="menu"'));
  assert.ok(caret.includes('aria-expanded={menuOpen}'));
  assert.ok(caret.includes("aria-label={t('ribbon.variants', { name: itemLabel(t, item) })}"));
  assert.ok(caret.includes("title={t('ribbon.variants', { name: itemLabel(t, item) })}"));
  assert.ok(caret.includes('onClick={() => setOpenMenu(menuOpen ? null : item.id)}'));

  const menu = between(dispatcher, 'function VariantMenu', '/**\n * The dialog-launcher');
  assert.ok(menu.includes('className="ribbon-panel__menu" role="menu"'));
  assert.ok(menu.includes('aria-label={t(\'ribbon.variants\', { name: itemLabel(t, item) })}'));
  assert.ok(menu.includes('const enabled = itemEnabled(shell, variant);'));
  assert.ok(menu.includes('role="menuitem"'));
  assert.ok(menu.includes('disabled={!enabled}'));
  assert.ok(menu.includes('title={enabled'), 'disabled variants show a title');
  assert.ok(menu.includes('(variant.hintKey ? t(variant.hintKey) : undefined)'),
    'enabled variants keep their own limit tooltip');
  assert.ok(menu.includes(': unavailable(t, variant, shell)}'),
    'disabled variants word the shared refusal reason');
  assert.ok(menu.includes('onClick={() => { runItem(shell, variant); onClose(); }}'),
    'a variant dispatches through runItem and closes its menu');
  assert.ok(menu.includes("t('command.badge.unwired')"), 'the unwired badge names the existing catalog key');

  const launcher = between(dispatcher, 'function PanelLauncher', '/** One panel body');
  assert.ok(launcher.includes('const command = panelLauncherCommand(panel);'));
  assert.ok(launcher.includes('disabled'));
  assert.ok(launcher.includes('title={t(PANEL_DIALOG_MISSING_KEY, { panel: panelTitle(t, panel) })}'),
    'a launcher with no dialog says so instead of claiming unsupported');
  assert.ok(launcher.includes('const enabled = shell.canCommand(command);'),
    'a launcher command passes the shared admission');
  assert.ok(launcher.includes('disabled={!enabled}'));
  assert.ok(launcher.includes('unavailable(t, { command, labelKey: panel.titleKey,'),
    'an unadmitted launcher words the shared refusal reason');
  assert.ok(launcher.includes('onClick={enabled ? () => shell.runCommand(command) : undefined}'),
    'only an admitted launcher gets a click handler');
  assert.equal(launcher.includes('panel.id ==='), false, 'the launcher never hardcodes a panel id');
});

test('horizontal tab keys wrap, jump to the ends and leave every other key alone', () => {
  assert.equal(ribbonTabStep(0, 0, 'ArrowRight'), null);
  assert.equal(ribbonTabStep(3, -1, 'ArrowRight'), null);
  assert.equal(ribbonTabStep(3, 3, 'ArrowRight'), null);
  assert.equal(ribbonTabStep(1, 0, 'ArrowRight'), 0);
  assert.equal(ribbonTabStep(1, 0, 'ArrowLeft'), 0);
  assert.equal(ribbonTabStep(3, 0, 'ArrowRight'), 1);
  assert.equal(ribbonTabStep(3, 2, 'ArrowRight'), 0);
  assert.equal(ribbonTabStep(3, 0, 'ArrowLeft'), 2);
  assert.equal(ribbonTabStep(3, 2, 'ArrowLeft'), 1);
  assert.equal(ribbonTabStep(3, 2, 'Home'), 0);
  assert.equal(ribbonTabStep(3, 0, 'End'), 2);
  for (const key of ['ArrowDown', 'ArrowUp', 'Enter', ' ', 'Tab', 'a', '']) {
    assert.equal(ribbonTabStep(3, 1, key), null, `${JSON.stringify(key)} is not a tab strip key`);
  }

  const tabs = withBimContextualTab(BIM_RIBBON_TABS, { count: 1, empty: false });
  const ids = tabs.map(tab => tab.id);
  assert.equal(ids[0], 'bim.file');
  assert.equal(ids.at(-1), BIM_CONTEXTUAL_TAB_ID);
  const second = ribbonTabStep(ids.length, 0, 'ArrowRight');
  assert.equal(ids[second], ids[1]);
  const last = ribbonTabStep(ids.length, 0, 'ArrowLeft');
  assert.equal(ids[last], BIM_CONTEXTUAL_TAB_ID, 'ArrowLeft from the first tab wraps to the contextual tail');
  assert.equal(ids[ribbonTabStep(ids.length, last, 'Home')], 'bim.file');
  assert.equal(ids[ribbonTabStep(ids.length, 0, 'End')], BIM_CONTEXTUAL_TAB_ID);
});

test('both ribbon strips rove aria-selected/tabIndex and move focus with arrow keys', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  const band = await readModule('domains/ui/DomainRibbonBand.tsx');

  assert.ok(ribbon.includes('ribbonTabStep'), 'the drafting strip uses the shared tab-key helper');
  assert.ok(ribbon.includes('aria-selected={entry.id === tab.id}'),
    'aria-selected follows the resolved tab rather than a stale shell id');
  assert.ok(ribbon.includes("entry.id === tab.id ? 'is-active' : ''"));
  assert.ok(ribbon.includes('tabIndex={entry.id === tab.id ? 0 : -1}'));
  assert.ok(ribbon.includes('title={tabLabel(t, entry)}'));
  assert.ok(ribbon.includes('onKeyDown={event => onTabKeyDown(event, index)}'));
  const ribbonKeys = between(ribbon, 'const onTabKeyDown', 'return (');
  assert.ok(ribbonKeys.includes('if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;'),
    'modified chords stay with the shell');
  assert.ok(ribbonKeys.includes('const next = ribbonTabStep(tabs.length, index, event.key);'));
  assert.ok(ribbonKeys.includes('if (next === null) return;'));
  assert.ok(ribbonKeys.indexOf('if (next === null) return;') < ribbonKeys.indexOf('event.preventDefault();'),
    'unrelated keys keep their default action');
  assert.ok(ribbonKeys.includes('shell.setRibbonTab(tabs[next].id);'));
  assert.ok(ribbonKeys.includes("Array.from(strip.querySelectorAll<HTMLButtonElement>('[role=\"tab\"]'))[next] ?? null"));
  assert.ok(ribbonKeys.includes('nextButton?.focus();'), 'focus moves to the newly selected tab');
  // The arrow-key handler's `[role="tab"]` selector is not a second template.
  assert.equal((ribbon.match(/role="tab"(?!\])/g) ?? []).length, 1, 'one tab template');

  assert.ok(band.includes('ribbonTabStep'), 'the domain band uses the same tab-key helper');
  assert.ok(band.includes('aria-selected={entry.id === active.id}'));
  assert.ok(band.includes('tabIndex={entry.id === active.id ? 0 : -1}'));
  assert.ok(band.includes('title={tabLabel(t, entry)}'));
  assert.ok(band.includes('onKeyDown={onTabKeyDown}'));
  const bandKeys = between(band, 'const onTabKeyDown', '  // One tab strip');
  assert.ok(bandKeys.includes('if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;'));
  assert.ok(bandKeys.includes('const buttons = Array.from(strip.querySelectorAll<HTMLButtonElement>(\'[role="tab"]\'));'));
  assert.ok(bandKeys.includes('const next = ribbonTabStep(buttons.length, buttons.indexOf(event.currentTarget), event.key);'));
  assert.ok(bandKeys.includes('if (next === null) return;'));
  assert.ok(bandKeys.indexOf('if (next === null) return;') < bandKeys.indexOf('event.preventDefault();'));
  assert.ok(bandKeys.includes('target.focus();'));
  assert.ok(bandKeys.includes('target.click();'),
    'activation goes through the existing click path (BIM File backstage stays single-path)');
  assert.equal(bandKeys.includes('shell.setRibbonTab'), false, 'the band never writes the drafting tab state');
  assert.ok(band.includes("onClickCapture={event => {"), 'the BIM File click capture remains');
  assert.ok(band.includes("onClick={() => { setOpenMenu(null); setActiveId(entry.id); }}"));
});

test('panel captions, tabs and row controls keep full labels in titles and ARIA names', async () => {
  const dispatcher = await readModule('components/item-unavailable.tsx');
  const ribbon = await readModule('components/Ribbon.tsx');
  const band = await readModule('domains/ui/DomainRibbonBand.tsx');
  const primitives = await readModule('components/primitives.tsx');

  assert.ok(dispatcher.includes('const title = panelTitle(t, panel);'));
  assert.ok(dispatcher.includes('<section className="ribbon-panel" aria-label={title}>'));
  assert.ok(dispatcher.includes('<span title={title}>{title}</span>'),
    'a truncated panel caption exposes its full title');
  assert.ok(dispatcher.includes('className="ribbon-panel__subgroup" role="group" aria-label={t(group.titleKey)}'),
    'subgroup labels sit on a real group role');
  assert.ok(dispatcher.includes('className="ribbon-panel__subgroup-title" title={t(group.titleKey)}'));
  assert.ok(dispatcher.includes('className="ribbon-panel__title"'));

  assert.ok(ribbon.includes('title={tabLabel(t, entry)}'));
  assert.ok(band.includes('title={tabLabel(t, entry)}'));

  const button = between(primitives, 'export function RibbonButton', '/** A status-bar chip');
  assert.ok(button.includes('aria-label={label}'), 'every ribbon button names its full label');
  assert.ok(button.includes('title={hint ?? label}'), 'the tooltip is the refusal/limit/label, never empty');
  assert.ok(button.includes('aria-pressed={toggle ? pressed : undefined}'),
    'one-shot commands never claim a pressed state');

  const itemName = dispatcher.includes('label={itemLabel(t, item)}');
  assert.ok(itemName, 'row buttons and variants use the resolved catalog label');
  assert.ok(dispatcher.includes('aria-label={t(\'ribbon.variants\', { name: itemLabel(t, item) })}'));
  assert.ok(dispatcher.includes('aria-label={label}'), 'the launcher and overflow buttons use IconButton labels');
});

test('the BIM ribbon CSS ellipsizes long labels and keeps titles available', async () => {
  const css = await readModule(BIM_RIBBON_CSS);

  const title = declarations(bodyOf(css, `${BIM_SCOPE} .domain-ribbon .ribbon-panel__title > span`));
  assert.equal(title.get('min-width'), '0');
  assert.equal(title.get('overflow'), 'hidden');
  assert.equal(title.get('text-overflow'), 'ellipsis');
  assert.equal(title.get('white-space'), 'nowrap');

  const large = declarations(bodyOf(css, `${BIM_SCOPE} .domain-ribbon .ribbon-panel__group.is-large .ribbon-button__label`));
  assert.equal(large.get('overflow'), 'hidden');
  assert.equal(large.get('-webkit-line-clamp'), '2');
  assert.equal(large.get('overflow-wrap'), 'break-word');

  const small = declarations(bodyOf(css, `${BIM_SCOPE} .domain-ribbon .ribbon-panel__group.is-small .ribbon-button__label`));
  assert.equal(small.get('min-width'), '0');
  assert.equal(small.get('overflow'), 'hidden');
  assert.equal(small.get('text-overflow'), 'ellipsis');
  assert.equal(small.get('white-space'), 'nowrap');

  const menuLabel = declarations(bodyOf(css, `${BIM_SCOPE} .domain-ribbon .ribbon-panel__menu .ribbon-menu-item > span`));
  assert.equal(menuLabel.get('min-width'), '0');
  assert.equal(menuLabel.get('overflow'), 'hidden');
  assert.equal(menuLabel.get('text-overflow'), 'ellipsis');
  assert.equal(menuLabel.get('white-space'), 'nowrap');
});

test('every interactive BIM ribbon control meets the 22px touch floor', async () => {
  const css = await readModule(BIM_RIBBON_CSS);
  const m = await bimRibbonMetrics();
  const vars = declarations(bodyOf(css, BIM_SCOPE));

  assert.ok(px(vars.get('--ribbon-bar-h')) >= 22, 'the tab strip itself is a 22px bar');
  assert.ok(px(vars.get('--ribbon-h')) >= 22, 'the panel band exceeds the touch floor');
  assert.ok(m.smallRowHeight >= 22, 'small rows are 22px tall');
  assert.ok(m.smallButtonMin >= 22 && m.smallColumn >= 22);
  assert.ok(m.largeMin >= 22 && m.largeMax >= 22 && m.largeIcon >= 22);
  assert.ok(m.ribbonH - m.panelsPad.top - m.titleMinHeight >= 22, 'the large tile body stays a tall target');

  const smallButton = declarations(bodyOf(css, `${BIM_SCOPE} .domain-ribbon .ribbon-panel__group.is-small .ribbon-button`));
  assert.equal(smallButton.get('height'), '100%', 'the small button fills its 22px row');

  const launcher = declarations(bodyOf(css, `${BIM_SCOPE} .domain-ribbon .ribbon-panel__title .ui-icon-button`));
  assert.ok(px(launcher.get('width')) >= 22, 'the panel launcher is 22px wide');
  assert.ok(px(launcher.get('height')) >= 22, 'the panel launcher is 22px tall');

  const menuItem = declarations(bodyOf(css, `${BIM_SCOPE} .domain-ribbon .ribbon-panel__menu .ribbon-menu-item`));
  assert.ok(px(menuItem.get('min-height')) >= 22, 'each variant menu row meets the floor');

  const caret = declarations(bodyOf(css, `${BIM_SCOPE} .domain-ribbon .ribbon-item__caret`));
  const caretHit = declarations(bodyOf(css, `${BIM_SCOPE} .domain-ribbon .ribbon-item__caret::before`));
  const caretWidth = px(caret.get('width')) - px(caretHit.get('left')) - px(caretHit.get('right'));
  const caretHeight = px(caret.get('height')) - px(caretHit.get('top')) - px(caretHit.get('bottom'));
  assert.ok(caretWidth >= 22, `the caret hit box is ${caretWidth}px wide`);
  assert.ok(caretHeight >= 22, `the caret hit box is ${caretHeight}px tall`);
  assert.equal(caret.get('position'), 'relative', 'the caret anchors its invisible hit area');

  const strip = declarations(bodyOf(css, `${BIM_SCOPE} .domain-ribbon .ribbon__tabs`));
  const air = px(strip.get('padding').split(/\s+/)[0]);
  const tab = declarations(bodyOf(css, `${BIM_SCOPE} .domain-ribbon .ribbon-tab`));
  assert.equal(tab.get('height'), '100%');
  const tabHit = declarations(bodyOf(css, `${BIM_SCOPE} .domain-ribbon .ribbon-tab::before`));
  assert.equal(tabHit.get('top'), '-2px');
  assert.equal(tabHit.get('height'), '2px');
  const tabHeight = px(vars.get('--ribbon-bar-h')) - air + px(tabHit.get('height'));
  assert.ok(tabHeight >= 22, `the tab cell plus its air-line hit area is ${tabHeight}px`);

  assert.ok(RIBBON_CUE_WIDTH >= 22, `the overflow cue is ${RIBBON_CUE_WIDTH}px wide`);
  const cue = declarations(bodyOf(css, `${BIM_SCOPE} .domain-ribbon .ribbon__overflow`));
  assert.equal(cue.get('background'), 'var(--bim-band-bg)');
  const baseCue = declarations(bodyOf(await readCss(), '.ribbon__overflow'));
  assert.equal(baseCue.get('position'), 'absolute');
  assert.equal(baseCue.get('top'), '0');
  assert.equal(baseCue.get('bottom'), '0');
});

test('every BIM tab fits 1920px and narrow windows still page through the shared cues', async () => {
  for (const tab of BIM_RIBBON_TABS) {
    const m = await bimTabRibbonMetrics(tab.id);
    const panels = offeredPanels(tab.panels, true);
    assert.ok(panels.length > 0, `${tab.id} offers at least one panel`);
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      const { total } = panelsWidth(panels, catalog, m);
      assert.ok(total <= 1920, `${tab.id} ${locale} needs ${total}px at 1920`);
      assert.ok(1920 - total >= 100, `${tab.id} ${locale} keeps only ${1920 - total}px of margin`);
      const at1920 = ribbonBandOverflow({ scrollWidth: total, bandWidth: 1920, scrollLeft: 0 });
      assert.equal(at1920.overflowing, false, `${tab.id} ${locale} shows no cue at 1920`);
      assert.equal(at1920.start, false);
      assert.equal(at1920.end, false);
    }
  }

  const m = await bimRibbonMetrics();
  const architecture = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.architecture');
  assert.ok(architecture, 'the Architecture tab exists');
  const { total } = panelsWidth(offeredPanels(architecture.panels, true), zh, m);
  for (const band of [1366, 960, 800]) {
    const narrow = ribbonBandOverflow({ scrollWidth: total, bandWidth: band, scrollLeft: 0 });
    assert.equal(narrow.overflowing, true, `${band}px hides panels`);
    assert.equal(narrow.start, false);
    assert.equal(narrow.end, true);
    assert.deepEqual(ribbonCueReserve(narrow), { start: 0, end: RIBBON_CUE_WIDTH });
    const paged = ribbonBandOverflow({ scrollWidth: total, bandWidth: band, scrollLeft: total - band });
    assert.equal(paged.start, true);
    assert.equal(paged.end, false);
    assert.deepEqual(ribbonCueReserve(paged), { start: RIBBON_CUE_WIDTH, end: 0 });
  }
  const base = await readCss();
  assert.match(base, /\.ribbon__panels\s*\{[^}]*overflow-x:\s*auto;/);
  assert.equal(declarations(bodyOf(m.css, `${BIM_SCOPE} .domain-ribbon .ribbon__panels`)).has('overflow-x'), false,
    'the BIM scope keeps the shared scroller instead of disabling overflow');
});

test('both ribbons measure the band, reset scroll on tab/locale change and wire real cue buttons', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  const band = await readModule('domains/ui/DomainRibbonBand.tsx');
  const overflow = await readModule('ribbon/ribbon-overflow.ts');

  for (const [label, source] of [['Ribbon.tsx', ribbon], ['DomainRibbonBand.tsx', band]]) {
    assert.ok(source.includes('ribbonCueReserve(overflow)'), `${label} reserves cue width`);
    assert.ok(source.includes("'--ribbon-cue-start': `${reserve.start}px`"), `${label} writes the start reserve`);
    assert.ok(source.includes("'--ribbon-cue-end': `${reserve.end}px`"), `${label} writes the end reserve`);
    assert.ok(source.includes('overflow.start ? <OverflowCue side="start"'), `${label} renders only a real start cue`);
    assert.ok(source.includes('overflow.end ? <OverflowCue side="end"'), `${label} renders only a real end cue`);
    assert.ok(source.includes("pageRibbon(panelsRef.current, 'start')"));
    assert.ok(source.includes("pageRibbon(panelsRef.current, 'end')"));
    assert.ok(source.includes('useRibbonOverflow(panelsRef'));
  }
  assert.ok(ribbon.includes('`${shell.ribbonTab}/${locale}`'), 'the drafting strip re-homes on tab or locale change');
  assert.ok(band.includes("`${active?.id ?? ''}/${locale}/"),
    'the domain strip re-homes on active tab or locale change');
  assert.ok(band.includes('data-tab={active.id}'));

  const hook = between(ribbon, 'export function useRibbonOverflow', '/** Page the panel strip');
  assert.ok(hook.includes('node.scrollLeft = 0;'), 'a tab switch starts at the left edge');
  assert.ok(hook.includes('const band = node.parentElement;'), 'overflow is measured against the band');
  assert.ok(hook.includes('ribbonBandOverflow({'));
  assert.ok(hook.includes('const frame = typeof requestAnimationFrame === \'function\''),
    'late layout/font metrics are re-measured');
  assert.ok(hook.includes("node.addEventListener('scroll', measure, { passive: true })"));
  assert.ok(hook.includes("window.addEventListener('resize', measure)"));
  assert.ok(hook.includes('observer?.observe(node)'));
  assert.ok(hook.includes("node.removeEventListener('scroll', measure)"));
  assert.ok(hook.includes("window.removeEventListener('resize', measure)"));
  assert.ok(hook.includes('observer?.disconnect()'));
  assert.ok(hook.includes('sameOverflow(previous, next) ? previous : next'),
    'a sub-pixel scroll nudge does not re-render every panel');

  const page = between(ribbon, 'export function pageRibbon', '/**\n * One edge cue');
  assert.ok(page.includes('const left = ribbonScrollTarget(node, direction);'));
  assert.ok(page.includes("node.scrollTo({ left, behavior: 'smooth' })"));
  assert.ok(page.includes('else node.scrollLeft = left;'));

  const dispatcher = await readModule('components/item-unavailable.tsx');
  const cue = between(dispatcher, 'export function OverflowCue', 'export { ItemButton');
  assert.ok(cue.includes('type="button"'));
  assert.ok(cue.includes('className={`ribbon__overflow is-${side}`}'));
  assert.ok(cue.includes('aria-label={label}'));
  assert.ok(cue.includes('title={label}'));
  assert.ok(cue.includes('onClick={onPage}'));
  assert.ok(overflow.includes('export const RIBBON_CUE_WIDTH = 30;'));
});

test('the contextual Modify tab appears only with a selection, appends last and styles as contextual', async () => {
  assert.equal(bimContextualTab(null), null);
  assert.equal(bimContextualTab({ count: 0, empty: true }), null);
  const contextual = bimContextualTab({ count: 1, empty: false });
  assert.ok(contextual);
  assert.equal(contextual.id, BIM_CONTEXTUAL_TAB_ID);
  assert.equal(contextual.contextual, true);
  assert.equal(contextual.label, undefined);
  assert.equal(typeof contextual.labelKey, 'string');
  const withTab = withBimContextualTab(BIM_RIBBON_TABS, { count: 1, empty: false });
  assert.equal(withTab.at(-1)?.id, BIM_CONTEXTUAL_TAB_ID, 'the contextual tab is appended at the tail');
  assert.equal(withTab.at(-1)?.contextual, true);
  assert.equal(withBimContextualTab(BIM_RIBBON_TABS, { count: 0, empty: true }), BIM_RIBBON_TABS);
  assert.equal(BIM_RIBBON_TABS.some(tab => tab.id === BIM_CONTEXTUAL_TAB_ID), false,
    'the context tab is never a permanent tab');
  for (const item of contextual.panels.flatMap(panel => panelItems(panel))) {
    assert.ok(typeof item.command === 'string' || typeof item.action === 'string',
      `${item.id} carries a real dispatch token`);
  }

  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes('[...RIBBON_TABS, contextualTab]'));
  assert.ok(ribbon.includes("entry.contextual ? 'is-contextual' : ''"));
  assert.ok(ribbon.includes('lastPermanentTab.current'));
  assert.ok(ribbon.includes('shell.setRibbonTab(contextualId)'));
  assert.ok(ribbon.includes('shell.setRibbonTab(previous === wasContextual.current || !previous ? \'home\' : previous)'),
    'leaving the selection restores the previous permanent tab or home');

  const band = await readModule('domains/ui/DomainRibbonBand.tsx');
  assert.ok(band.includes('const contextual = realTabs.find(entry => entry.contextual);'));
  assert.ok(band.includes('const previousContextual = useRef<string | null>(null);'));
  assert.ok(band.includes('if (next !== null && next !== previousContextual.current) setActiveId(next);'));
  assert.ok(band.includes('setActiveId((visibleTabs.find(entry => !entry.contextual) ?? visibleTabs[0])?.id ?? \'\');'));
  assert.ok(band.includes("entry.contextual ? 'is-contextual' : ''"));
  const css = await readModule(BIM_RIBBON_CSS);
  assert.ok(css.includes(`${BIM_SCOPE} .domain-ribbon .ribbon-tab.is-contextual {`));
});

test('the audited ribbon files carry no hardcoded CJK, product names, dev notes or new keys', async () => {
  for (const file of RIBBON_FILES) {
    const source = await readModule(file);
    assert.equal(CJK.test(source), false, `${file}: hardcoded CJK`);
    assert.equal(PRODUCT.test(codeOf(source)), false, `${file}: product name in shipped code`);
    assert.equal(DEV_NOTE.test(source), false, `${file}: development note marker`);
    if (file.endsWith('.css')) {
      const cssCode = stripComments(source);
      assert.equal(/@import|url\(|https?:|@media|@font-face|@keyframes/i.test(cssCode), false,
        `${file}: no escaping at-rule or external asset`);
    }
  }

  const sources = [];
  for (const file of ['components/Ribbon.tsx', 'components/item-unavailable.tsx', 'domains/ui/DomainRibbonBand.tsx']) {
    sources.push(await readModule(file));
  }
  const keys = new Set();
  for (const source of sources) {
    const code = codeOf(source);
    for (const match of code.matchAll(/\bt\(\s*'([^']+)'/g)) keys.add(match[1]);
    for (const match of code.matchAll(/'(ribbon\.[A-Za-z0-9_.]+)'/g)) keys.add(match[1]);
  }
  assert.deepEqual([...keys].sort(), LITERAL_KEYS, 'no new catalog key is invented in the ribbon renderer');
  for (const key of LITERAL_KEYS) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
    }
  }
  assert.deepEqual(Object.keys(en).sort(), Object.keys(zh).sort(), 'both catalogs keep the same key set');

  // Model keys used by the BIM ribbon and its contextual tab also resolve.
  const modelKeys = new Set();
  for (const tab of allAuditedTabs()) {
    modelKeys.add(tab.labelKey);
    for (const panel of tab.panels) {
      modelKeys.add(panel.titleKey);
      for (const item of panelItems(panel)) {
        modelKeys.add(item.labelKey);
        if (item.hintKey) modelKeys.add(item.hintKey);
        if (item.pendingKey) modelKeys.add(item.pendingKey);
      }
    }
  }
  for (const key of modelKeys) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing model key ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty model key ${key}`);
    }
  }
});

test('the ribbon renderer performs no direct I/O or host-status write outside the shared shell funnels', async () => {
  for (const file of [
    'components/Ribbon.tsx',
    'components/item-unavailable.tsx',
    'domains/ui/DomainRibbonBand.tsx',
    'ribbon/ribbon-model.ts',
    'ribbon/ribbon-overflow.ts',
  ]) {
    const code = codeOf(await readModule(file));
    assert.equal(DIRECT_IO.test(code), false, `${file}: direct I/O`);
    assert.equal(/cad_/.test(code), false, `${file}: direct protocol token`);
    assert.equal(/shell\.status\s*=/.test(code), false, `${file}: status write`);
    assert.equal(/setStatus\s*\(/.test(code), false, `${file}: status setter`);
  }

  const dispatcher = await readModule('components/item-unavailable.tsx');
  const code = codeOf(dispatcher);
  assert.ok(code.includes('shell.runAction(item.action)'));
  assert.ok(code.includes('shell.runCommand(item.command)'));
  assert.ok(code.includes('shell.runSetView(item.viewPreset)'));
  assert.ok(code.includes('shell.runStandardView(item.standardView)'));
  assert.ok(code.includes('shell.canCommand(item.command)'));
  assert.ok(code.includes("shell.submitCommand('CANCEL')"));
  assert.equal(code.includes('shell.setRibbonTab'), false, 'the panel renderer never switches tabs itself');

  const band = await readModule('domains/ui/DomainRibbonBand.tsx');
  const bandCode = codeOf(band);
  assert.equal(bandCode.includes('shell.runCommand'), false, 'band rows dispatch through RibbonPanelView only');
  assert.equal(bandCode.includes('shell.runAction'), false, 'band rows dispatch through RibbonPanelView only');
});

test('every BIM ribbon CSS rule stays in the BIM scope and leaves the shared chrome intact', async () => {
  const css = await readModule(BIM_RIBBON_CSS);
  const rulesList = rules(css);
  assert.ok(rulesList.length > 40, 'the BIM stylesheet is present');
  for (const rule of rulesList) {
    assert.ok(rule.selector.includes(':root[data-domain="bim"]'),
      `rule escaped the BIM scope: ${rule.selector}`);
  }
  const base = await readCss();
  assert.match(base, /--ribbon-bar-h:\s*26px;/);
  assert.match(base, /--ribbon-h:\s*92px;/);
  assert.match(base, /\.ribbon__panels\s*\{[^}]*scrollbar-width:\s*none;/);
  assert.match(base, /\.ribbon-panel__title\s*\{[^}]*min-height:\s*18px;/);
  const vars = declarations(bodyOf(css, BIM_SCOPE));
  assert.equal(vars.get('--ribbon-h'), '97px', 'the BIM band keeps its one fixed 97px height');
  assert.equal(vars.get('--ribbon-bar-h'), '22px', 'the BIM tab strip keeps its 22px height');
});
