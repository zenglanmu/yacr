// Concept top-chrome parity (round 121): the Getting Started top bar, the
// Large Tool Set column and the SketchUp-style menu chrome.
//
// The fixture data is the shipped `CONCEPT_TOOLBAR` itself: the top bar is a
// presentation order over those real rows, so every button is checked against
// the same admission funnel its click goes through. CSS assertions lock the
// measured metrics (34px bar, 70px column, 31px cells, pale blue selection,
// white dropdown, hidden captions / command tokens).
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readCss, readModule } from './helpers.ts';
import {
  CONCEPT_TOOLBAR,
  CONCEPT_EXTENSION_WAREHOUSE_ID,
  CONCEPT_LAYOUT_APP_ID,
  CONCEPT_TOOL_ICON_PX,
  CONCEPT_TOOL_ICON_PX_LARGE,
  CONCEPT_TOP_TOOLBAR,
  CONCEPT_TOP_SEARCH_ID,
  CONCEPT_TOP_EXTENSIONS_ID,
  CONCEPT_WAREHOUSE_3D_ID,
  conceptToolbarGroupHidden,
} from '../src/domains/concept/toolbar.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARGUMENT_COMMANDS, LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { admitCommandText, setCommandCatalog, splitCommandText } from '../src/commands/commands.ts';

setCommandCatalog(HOST_NAMES);

const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 3, empty: false, rows: [], mixedKeys: [] },
};

const ORBIT_REFUSAL = Object.freeze({
  kind: 'unsupported',
  command: 'ORBIT',
  reasonKey: 'view.orbit.gesture',
});

const TOOLBAR_ITEMS = CONCEPT_TOOLBAR.flatMap(group => [...group.items]);
const TOP_ITEMS = CONCEPT_TOP_TOOLBAR.flatMap(group => [...group.items]);
// Top-bar-only rows: Search and Extension Manager are chrome actions with no
// toolbar cell, and the service rows hold reference positions. Zoom Window is
// no longer top-bar-only: it is the same shared View navigate item the View
// menu and the Large Tool Set camera group now carry, so its left-column cell
// is checked like any other real row.
const TOP_ONLY_IDS = new Set([
  CONCEPT_TOP_SEARCH_ID,
  CONCEPT_TOP_EXTENSIONS_ID,
  CONCEPT_WAREHOUSE_3D_ID,
  CONCEPT_EXTENSION_WAREHOUSE_ID,
  CONCEPT_LAYOUT_APP_ID,
]);

function rule(css, selector) {
  const at = css.indexOf(`${selector} {`);
  assert.ok(at !== -1, `expected a rule for ${selector}`);
  const end = css.indexOf('}', at);
  assert.ok(end !== -1, `unterminated rule for ${selector}`);
  return css.slice(at + selector.length, end);
}

test('the Getting Started top bar is the documented order over real toolbar rows', () => {
  assert.deepEqual(CONCEPT_TOP_TOOLBAR.map(group => group.id), [
    'search', 'select', 'draw', 'edit', 'measure', 'navigate', 'services', 'extensions',
  ]);
  assert.deepEqual(TOP_ITEMS.map(item => item.id), [
    CONCEPT_TOP_SEARCH_ID,
    'concept.select',
    'ERASE', 'LINE', 'ARC', 'RECTANG',
    'PRESSPULL', 'OFFSET', 'MOVE', 'ROTATE', 'SCALE', 'MIRROR',
    'DIST', 'MATERIALS',
    'ORBIT', 'PAN', 'ZOOMIN', 'ZOOMOUT', 'ZOOM WINDOW', 'FIT',
    CONCEPT_WAREHOUSE_3D_ID, CONCEPT_EXTENSION_WAREHOUSE_ID, CONCEPT_LAYOUT_APP_ID,
    CONCEPT_TOP_EXTENSIONS_ID,
  ]);
  assert.equal(CONCEPT_TOP_TOOLBAR.at(-1).id, 'extensions', 'Extension Manager is the rightmost group');
  assert.equal(new Set(TOP_ITEMS.map(item => item.id)).size, TOP_ITEMS.length, 'duplicate top-bar ids');
  for (const group of CONCEPT_TOP_TOOLBAR) {
    assert.ok(group.items.length > 0, `${group.id} must not be empty`);
    for (const item of group.items) {
      if (TOP_ONLY_IDS.has(item.id)) {
        // Search and Extension Manager are the top-only rows: Search focuses
        // the InfoCenter field and Extension Manager opens the real Plugins
        // page, and neither may enter the left tool column.
        assert.equal(TOOLBAR_ITEMS.includes(item), false, `${item.id} must stay out of the left tool column`);
      } else {
        assert.ok(TOOLBAR_ITEMS.includes(item), `${item.id} must be the registered toolbar item`);
      }
    }
  }
  // The icon sizes measured from the reference cells: 20px default, 24px when
  // the large-icon preference is on.
  assert.equal(CONCEPT_TOOL_ICON_PX, 20);
  assert.equal(CONCEPT_TOOL_ICON_PX_LARGE, 24);
});

test('every top-bar item is a real dispatch except the three known disabled service rows', () => {
  const knownCommands = new Set(COMMAND_CATALOG.map(command => command.id));
  for (const id of ['CUTCLIP', 'COPYCLIP', 'PASTECLIP']) knownCommands.add(id);
  const local = new Set(LOCAL_CHROME_COMMANDS);
  const actions = new Set(Object.values(SHELL_ACTIONS));
  const allowedPending = new Set([
    CONCEPT_WAREHOUSE_3D_ID,
    CONCEPT_EXTENSION_WAREHOUSE_ID,
    CONCEPT_LAYOUT_APP_ID,
  ]);
  const pendingSeen = [];
  const layout = TOP_ITEMS.find(item => item.id === CONCEPT_LAYOUT_APP_ID);
  assert.ok(layout, 'the Getting Started top bar keeps the layout delivery row');
  assert.equal(layout.labelKey, 'concept.tool.layout_app');
  assert.equal(layout.icon, 'drawing');
  assert.equal(layout.pendingKey, 'concept.pending.kernel');
  for (const item of TOP_ITEMS) {
    const tokens = [
      typeof item.command === 'string' ? item.command : null,
      typeof item.standardView === 'string' ? item.standardView : null,
      typeof item.action === 'string' ? item.action : null,
    ].filter(value => value !== null);
    if (item.pendingKey !== undefined) {
      assert.ok(allowedPending.has(item.id), `${item.id} is not one of the three known disabled service rows`);
      assert.equal(item.pendingKey, 'concept.pending.kernel', `${item.id} carries the shared neutral sentence`);
      assert.equal(tokens.length, 0, `${item.id} must not pretend to dispatch`);
      assert.equal(item.variants, undefined, `${item.id} carries no dropdown`);
      pendingSeen.push(item.id);
      continue;
    }
    assert.equal(tokens.length, 1, `${item.id} must carry exactly one dispatch token`);
    if (typeof item.command === 'string') {
      // A typed argument form (`ZOOM WINDOW`) carries no catalog row of its
      // own; accept the whole canonical token, its base selector, or a base
      // selector that owns the typed-argument grammar, but still reject a
      // token whose base is unknown.
      const split = splitCommandText(item.command);
      const known = knownCommands.has(split.text)
        || local.has(split.text)
        || knownCommands.has(split.name)
        || local.has(split.name)
        || (split.argument !== null && ARGUMENT_COMMANDS[split.name] !== undefined);
      assert.ok(known, `${item.id}: unknown command ${item.command}`);
      if (item.command === 'ORBIT') {
        assert.deepEqual(admitCommandText('ORBIT', { status: LOADED }), ORBIT_REFUSAL);
      } else {
        assert.deepEqual(
          admitCommandText(item.command, { status: LOADED }),
          { kind: 'admitted', command: item.command, reasonKey: null },
          `${item.id} is visible in the top bar but chrome admission refuses ${item.command}`,
        );
      }
    }
    if (typeof item.action === 'string') {
      assert.ok(actions.has(item.action), `${item.id}: unknown shell action ${item.action}`);
    }
  }
  assert.deepEqual(
    [...new Set(pendingSeen)].sort(),
    [CONCEPT_EXTENSION_WAREHOUSE_ID, CONCEPT_LAYOUT_APP_ID, CONCEPT_WAREHOUSE_3D_ID].sort(),
    'only the three known service rows are disabled in the top bar',
  );
});

test('toolbar preference hide rules map each column group and gettingStarted', () => {
  assert.equal(conceptToolbarGroupHidden('concept.getting_started', []), false);
  for (const id of [
    'concept.drawing', 'concept.edit', 'concept.construction', 'concept.camera',
    'concept.views', 'concept.solid', 'concept.standard',
  ]) {
    assert.equal(conceptToolbarGroupHidden(id, []), false, `${id} is shown by default`);
    assert.equal(conceptToolbarGroupHidden(id, [id]), true, `${id} follows its own pref id`);
    assert.equal(conceptToolbarGroupHidden(id, ['gettingStarted', 'largeToolSet']), false);
  }
  assert.equal(conceptToolbarGroupHidden('concept.getting_started', ['gettingStarted']), true);
  assert.equal(conceptToolbarGroupHidden('concept.getting_started', ['concept.drawing']), false);
});

test('the top bar and left column subscribe to the shared toolbar prefs store', async () => {
  const top = await readModule('domains/concept/ConceptTopToolbar.tsx');
  assert.ok(top.includes("from './toolbar-prefs.ts'"));
  assert.ok(top.includes('useSyncExternalStore('));
  assert.ok(top.includes('subscribeConceptToolbarPrefs'));
  assert.ok(top.includes('conceptToolbarPrefsSnapshot'));
  assert.ok(top.includes("prefs.hidden.includes('gettingStarted')"));
  assert.ok(top.includes('prefs.largeIcons ? CONCEPT_TOOL_ICON_PX_LARGE : CONCEPT_TOOL_ICON_PX'));
  assert.ok(top.includes('prefs.tooltips'));
  // The tooltip gate drops the title only; the accessible name stays.
  assert.ok(top.includes('title={tooltips ? title : undefined}'));
  assert.ok(top.includes('aria-label={label}'));
  assert.ok(top.includes('aria-pressed={active ? true : select ? false : undefined}'));
  assert.ok(top.includes('conceptItemActive(item, shell.status?.tool)'));
  assert.ok(top.includes('subscribeConceptShortcuts'));
  assert.ok(top.includes('activeShortcutForCommandIn'));
  assert.ok(top.includes('conceptToolTooltip'));
  // Shared admission/dispatch helpers, never a second command gate.
  assert.ok(top.includes('itemEnabled(shell, item)'));
  assert.ok(top.includes('unavailable(t, item, shell)'));
  assert.ok(top.includes('runItem(shell, item)'));
  assert.ok(top.includes('itemLabel(t, item)'));
  assert.ok(top.includes('CONCEPT_TOP_TOOLBAR.map'));
  assert.ok(top.includes('<Icon name={item.icon as IconName} size={iconSize} />'));
  assert.ok(top.includes("concept.toolbar.getting_started"));
  assert.ok(top.includes("currentDomain(shell.status) !== 'concept'"));
  assert.equal(top.includes('canCommand('), false, 'the top bar must not re-derive admission');

  const toolbar = await readModule('domains/ui/DomainToolbar.tsx');
  assert.ok(toolbar.includes("from '../concept/toolbar-prefs.ts'"));
  assert.ok(toolbar.includes('useSyncExternalStore('));
  assert.ok(toolbar.includes("prefs.hidden.includes('largeToolSet')"));
  assert.ok(toolbar.includes('conceptToolbarGroupHidden(group.id, prefs.hidden)'));
  assert.ok(toolbar.includes('prefs.largeIcons ? CONCEPT_TOOL_ICON_PX_LARGE : CONCEPT_TOOL_ICON_PX'));
  assert.ok(toolbar.includes('title={tooltips ? title : undefined}'));
  assert.ok(toolbar.includes('size={iconSize}'));
  assert.ok(toolbar.includes('const tooltips = concept ? prefs.tooltips : true;'));
  assert.ok(toolbar.includes('conceptItemActive(item, shell.status?.tool)'));
  assert.ok(toolbar.includes('subscribeConceptShortcuts'));
  assert.ok(toolbar.includes('activeShortcutForCommandIn'));
  assert.ok(toolbar.includes('conceptToolTooltip'));

  // The menu-surface branch mounts the bar under the menubar, in flow, before
  // the document tab strip rendered by ShellChrome.
  const chrome = await readModule('domains/chrome.tsx');
  assert.ok(chrome.includes("import { ConceptTopToolbar } from './concept/ConceptTopToolbar.tsx';"));
  assert.ok(chrome.includes("import { ConceptCustomToolbars } from './concept/ConceptCustomToolbars.tsx';"));
  assert.ok(chrome.includes("if (profile.surface === 'menu') {"));
  assert.ok(chrome.includes("return <><DomainMenuBar /><ConceptTopToolbar /><ConceptCustomToolbars /></>;"));
});

test('the concept menubar keeps the shared renderer and scopes caption hiding', async () => {
  const menu = await readModule('domains/ui/DomainMenuBar.tsx');
  assert.ok(menu.includes('className="domain-menubar" data-domain-menu={domain}'));
  assert.match(menu, /<RibbonMenuBar[\s\S]*tabs=\{layout\.menu\}[\s\S]*showExpand=\{false\}[\s\S]*labelKey="domain\.menu_label"/);
  // The dropdown itself is the shared renderer; only the concept scope hides
  // the section captions and the command-token column.
  const css = await readCss();
  const captionHides = css.match(/\.ribbon-menu__caption\s*\{\s*display:\s*none/g) ?? [];
  assert.equal(captionHides.length, 1, 'caption hiding must exist only in the concept scope');
  assert.ok(css.includes('.domain-menubar[data-domain-menu="concept"] .ribbon-menu__caption { display: none; }'));
  const commandHides = css.match(/\.ribbon-menu__command\s*\{\s*display:\s*none/g) ?? [];
  assert.equal(commandHides.length, 1, 'command-token hiding must exist only in the concept scope');
  assert.ok(css.includes('.domain-menubar[data-domain-menu="concept"] .ribbon-menu__command { display: none; }'));
});

test('the measured SketchUp chrome metrics are locked in the concept stylesheet', async () => {
  const css = await readCss();
  const tokens = rule(css, ':root[data-domain="concept"]');
  assert.match(tokens, /--chrome:\s*#f1f1f7/);
  assert.match(tokens, /--chrome-2:\s*#e0e1ea/);
  assert.match(tokens, /--text:\s*#252a2e/);
  assert.match(tokens, /--accent:\s*#007ec0/);
  assert.match(tokens, /--accent-text:\s*#0061a3/);

  // Menubar: 26px row, pale grey fill, light divider, 12.5px ink.
  const menubar = rule(css, '.domain-menubar[data-domain-menu="concept"]');
  assert.match(menubar, /background:\s*#f1f1f7/);
  assert.match(menubar, /border-bottom:\s*1px solid #e0e1ea/);
  const menubarRow = rule(css, '.domain-menubar[data-domain-menu="concept"] .ribbon__menubar');
  assert.match(menubarRow, /height:\s*var\(--ribbon-bar-h\)/);
  const menubarItem = rule(css, '.domain-menubar[data-domain-menu="concept"] .ribbon-menubar__item');
  assert.match(menubarItem, /color:\s*#252a2e/);
  assert.match(menubarItem, /font-size:\s*12\.5px/);
  assert.match(menubarItem, /padding:\s*0 9px/);

  // Dropdown: white, framed, shadowed, 24px rows, captions and command tokens hidden.
  const dropdown = rule(css, '.domain-menubar[data-domain-menu="concept"] .ribbon-menu');
  assert.match(dropdown, /padding:\s*4px/);
  assert.match(dropdown, /background-color:\s*#ffffff/);
  assert.match(dropdown, /background-image:\s*none/);
  assert.match(dropdown, /border:\s*1px solid #9a9da3/);
  assert.match(dropdown, /box-shadow:\s*0 6px 18px rgba\(var\(--shadow-rgb\), \.24\)/);
  const dropdownRow = rule(css, '.domain-menubar[data-domain-menu="concept"] .ribbon-menu__row');
  assert.match(dropdownRow, /min-height:\s*24px/);
  assert.match(dropdownRow, /padding:\s*3px 8px 3px 10px/);
  assert.match(dropdownRow, /font-size:\s*12\.5px/);
  assert.match(rule(css, '.domain-menubar[data-domain-menu="concept"] .ribbon-menu__caption'), /display:\s*none/);
  assert.match(rule(css, '.domain-menubar[data-domain-menu="concept"] .ribbon-menu__command'), /display:\s*none/);
  const separator = rule(css, '.domain-menubar[data-domain-menu="concept"] .ribbon-menu__separator');
  assert.match(separator, /height:\s*1px/);
  assert.match(separator, /background:\s*#dfe1e6/);
  assert.match(
    rule(css, '.domain-menubar[data-domain-menu="concept"] .ribbon-menu__row .icon'),
    /color:\s*#1b6a9e/,
  );

  // Top bar: 34px tall, 31px buttons, 1px gutters and separators.
  const topbar = rule(css, '.concept-topbar');
  assert.match(topbar, /align-items:\s*center/);
  assert.match(topbar, /height:\s*34px/);
  assert.match(topbar, /background:\s*#f1f1f7/);
  assert.match(topbar, /border-bottom:\s*1px solid #e0e1ea/);
  const topgroup = rule(css, '.concept-topbar__group');
  assert.match(topgroup, /gap:\s*1px/);
  const topsep = rule(css, '.concept-topbar__separator');
  assert.match(topsep, /width:\s*1px/);
  assert.match(topsep, /background:\s*#a6a6a6/);
  assert.match(topsep, /margin:\s*0 6px/);
  const topbutton = rule(css, '.concept-topbar__button');
  assert.match(topbutton, /width:\s*31px/);
  assert.match(topbutton, /height:\s*31px/);
  assert.match(topbutton, /border:\s*1px solid transparent/);
  assert.match(topbutton, /border-radius:\s*3px/);
  const topActive = rule(css, '.concept-topbar__button.is-active');
  assert.match(topActive, /background:\s*#d8eefb/);
  assert.match(topActive, /border-color:\s*#007ec0/);
  const topDisabled = rule(css, '.concept-topbar__button.is-disabled');
  assert.match(topDisabled, /cursor:\s*default/);
  assert.match(topDisabled, /opacity:\s*\.65/);

  // Left Large Tool Set: 70px column, two 31px cells, 1px gutter, thin group rule.
  const column = rule(css, '.concept-toolbar');
  assert.match(column, /flex:\s*0 0 70px/);
  assert.match(column, /width:\s*70px/);
  assert.match(column, /background:\s*var\(--chrome\)/);
  assert.match(column, /border-right:\s*1px solid var\(--chrome-2\)/);
  const group = rule(css, '.concept-toolgroup');
  assert.match(group, /border-bottom:\s*1px solid #a6a6a6/);
  const grid = rule(css, '.concept-toolgrid');
  assert.match(grid, /grid-template-columns:\s*repeat\(2, 31px\)/);
  assert.match(grid, /gap:\s*1px/);
  const cell = rule(css, '.concept-tool');
  assert.match(cell, /width:\s*31px/);
  assert.match(cell, /height:\s*31px/);
  assert.match(cell, /color:\s*var\(--accent-text\)/);
  const active = rule(css, '.concept-tool.is-active');
  assert.match(active, /background:\s*#d8eefb/);
  assert.match(active, /border-color:\s*#007ec0/);
  const disabled = rule(css, '.concept-tool.is-disabled');
  assert.match(disabled, /color:\s*var\(--text-disabled\)/);
  assert.match(disabled, /cursor:\s*default/);
});

test('top-bar labels resolve in both catalogs without developer copy', async () => {
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const item of TOP_ITEMS) {
      const label = catalog[item.labelKey];
      assert.ok(label, `${locale} is missing ${item.labelKey}`);
      assert.doesNotMatch(
        label,
        /SketchUp|Trimble|not implemented|pending|not modeled|未建模|reference/,
        `${locale} ${item.labelKey} leaks developer copy`,
      );
    }
  }
});
