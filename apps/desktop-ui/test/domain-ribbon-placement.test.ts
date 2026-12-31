// Placement contract for the domain ribbon band.
//
// The mechanical CommandManager puts its tab strip **below** the tool-panel
// band and has no File tab; File stays on the menu bar and the top quick-access
// paths. Every other domain keeps the shared drafting/Revit `above` default.
// These are source-level contracts: the Node test runner has no JSX loader, so
// the renderer's structural facts are pinned in the source and the data facts
// are imported directly.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { FILE_PANEL, FILE_UTILITIES_PANEL } from '../src/ribbon/panel-items.ts';
import { DOMAIN_PANEL } from '../src/ribbon/domain-entry.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import { DOMAIN_PROFILES } from '../src/domains/domains.ts';

const FIXTURE = new URL('./fixtures/mechanical-2024.json', import.meta.url);

/**
 * Commands the mechanical surfaces dispatch that predate the display catalog
 * (mirrored from `mechanical-domain.test.ts`). They are real host commands, not
 * display-only rows; the catalog is a presentation table.
 */
const PRE_CATALOG_COMMANDS = [
  'CUTCLIP', 'COPYCLIP', 'PASTECLIP',
  'MAKEDRAWING', 'NEWSHEET', 'DRAWVIEW', 'DRAWBOM', 'BOMROLLUP', 'DRAWMODELITEMS',
  'DRAWSMARTDIM', 'WELDSYMBOL', 'DATUMPLANE', 'DATUMAXIS', 'SECTIONPROPS',
  'INTERFERENCECHECK', 'DRAFTCHECK', 'THICKEN', 'LOFT',
];

function bandSource() {
  return readModule('domains/ui/DomainRibbonBand.tsx');
}

test('DomainRibbonBand defaults to tabs above and offers an explicit below placement', async () => {
  const source = await bandSource();
  assert.match(source, /export type DomainRibbonTabsPosition = 'above' \| 'below';/);
  assert.match(source, /readonly tabsPosition\?: DomainRibbonTabsPosition;/);
  assert.ok(source.includes("tabsPosition = 'above'"), 'the prop defaults to above');
  assert.ok(source.includes('domain-ribbon--tabs-below'), 'stable root class for the CSS owner');
});

test('DomainRibbonBand keeps one tab strip and orders it around the band by placement', async () => {
  const source = await bandSource();
  assert.equal((source.match(/role="tablist"/g) ?? []).length, 1, 'one tablist, not a copy per placement');
  // The keyboard handler's `querySelectorAll('[role="tab"]')` selector is not
  // a second tab template: count the JSX attribute occurrences only.
  assert.equal((source.match(/role="tab"(?!\])/g) ?? []).length, 1, 'one tab button template');
  assert.equal((source.match(/role="tabpanel"/g) ?? []).length, 1, 'one panel container');
  assert.ok(source.includes('const tabStrip = ('), 'the tab strip JSX is a single shared value');
  assert.ok(source.includes('const band = ('), 'the panel band JSX is a single shared value');
  assert.ok(source.includes("const below = tabsPosition === 'below';"));
  const bandFirst = source.indexOf('{below ? band : tabStrip}');
  const tabsFirst = source.indexOf('{below ? tabStrip : band}');
  assert.ok(
    bandFirst > 0 && tabsFirst > bandFirst,
    'below renders band → tab strip; above renders tab strip → band',
  );
  assert.ok(
    source.includes("below ? 'domain-ribbon--tabs-below' : ''"),
    'the class is tied to the below placement',
  );
  // The accessible and behavioural contracts stay on the shared element.
  assert.ok(source.includes('aria-selected={entry.id === active.id}'));
  assert.ok(source.includes('role="tabpanel" aria-label={tabLabel(t, active)}'));
  assert.ok(source.includes("entry.contextual ? 'is-contextual' : ''"));
  assert.ok(source.includes('realTabs.find(entry => entry.contextual)'), 'the contextual search uses the ordered real tabs');
  assert.ok(source.includes("tabs.find(entry => !entry.accent) ?? tabs[0]"), 'default tab is the first non-accent tab');
  assert.ok(source.includes('useRibbonOverflow(panelsRef'));
  assert.ok(source.includes('offeredPanels(active.panels, shell.palettesAvailable)'));
  assert.ok(source.includes('<RibbonPanelView'), 'the shared panel renderer owns the items');
});

test('only the mechanical domain asks for the below placement in the chrome wrapper', async () => {
  const chrome = await readModule('domains/chrome.tsx');
  assert.ok(
    chrome.includes("const tabsPosition = domain === 'mechanical' ? 'below' : 'above';"),
    'mechanical is below and every other domain-ribbon profile keeps above',
  );
  assert.equal((chrome.match(/tabsPosition=/g) ?? []).length, 1, 'one band call site');
  assert.ok(chrome.includes('<DomainRibbonBand key={bandKey} tabs={tabs} tabsPosition={tabsPosition} showCustomTabs={mechanical && !simplified} />'));
  assert.match(
    chrome,
    /const bandKey = mechanical\s*\?\s*simplified\s*\?\s*`mechanical-simplified-\$\{simplifiedKind\}`\s*:\s*ordinaryKind !== null\s*\?\s*`mechanical-\$\{ordinaryKind\}-band`\s*:\s*'mechanical-band'\s*:\s*'mechanical-band';/,
    'the mechanical band key follows the Simplified Interface mode and known document kind so a switch remounts the band; absent/unknown kinds and other domains keep the stable key',
  );
  assert.ok(chrome.includes("return <Ribbon />;"), 'the drafting Ribbon path is untouched');
  assert.equal(DOMAIN_PROFILES.mechanical.surface, 'domain-ribbon');
  assert.equal(DOMAIN_PROFILES.bim.surface, 'domain-ribbon');
});

test('File is not a mechanical CommandManager tab but remains on the File menu', () => {
  assert.equal(MECHANICAL_RIBBON_TABS.some(tab => tab.id === 'mechanical.file'), false);
  assert.equal(MECHANICAL_RIBBON_TABS.some(tab => tab.accent), false, 'no File/accent tab in the CommandManager');
  assert.equal(MECHANICAL_RIBBON_TABS[0].id, 'mechanical.features');
  const file = MECHANICAL_MENU.find(tab => tab.id === 'mechanical.menu.file');
  assert.ok(file, 'the menu bar keeps the File menu');
  assert.equal(MECHANICAL_MENU[0], file, 'File still leads the menu bar');
  assert.equal(file.panels[0], FILE_PANEL);
  assert.equal(file.panels[1], FILE_UTILITIES_PANEL);
  assert.equal(file.panels[2], DOMAIN_PANEL);
  assert.deepEqual(file.panels.map(panel => panel.id), ['file', 'utilities', 'domain']);
  const tokens = file.panels.flatMap(panel => [...panel.items]).map(item => item.command ?? item.action);
  for (const token of ['OPEN', 'NEW', 'SAVE', 'EXPORT', 'PLOT', 'CLOSE']) {
    assert.ok(tokens.includes(token), `the File menu keeps ${token}`);
  }
});

test('the mechanical fixture mirrors the new tab order and keeps the menu File structure', async () => {
  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  assert.deepEqual(MECHANICAL_RIBBON_TABS.map(tab => tab.id), fixture.ribbonOrder);
  assert.deepEqual(
    Object.keys(fixture.tabs).sort(),
    MECHANICAL_RIBBON_TABS.map(tab => tab.id).sort(),
    'the fixture pins exactly the CommandManager tabs',
  );
  assert.equal('mechanical.file' in fixture.tabs, false);
  assert.equal(fixture.ribbonTabsPosition, 'below');
  assert.deepEqual(fixture.menuOrder, MECHANICAL_MENU.map(tab => tab.id));
  assert.deepEqual(fixture.menus['mechanical.menu.file'], ['file', 'utilities', 'domain']);
});

test('every mechanical CommandManager row still passes the shared admission', async () => {
  const known = new Set(COMMAND_CATALOG.map(command => command.id));
  for (const command of PRE_CATALOG_COMMANDS) known.add(command);
  const local = new Set(LOCAL_CHROME_COMMANDS);
  for (const tab of MECHANICAL_RIBBON_TABS) {
    for (const panel of tab.panels) {
      for (const item of panel.items) {
        if (typeof item.command !== 'string') continue;
        const base = item.command.split(/\s+/)[0];
        assert.ok(
          known.has(item.command) || known.has(base) || local.has(item.command),
          `${item.id}: unknown command ${item.command}`,
        );
        const owners = commandOwnerDomains(item.command);
        assert.ok(
          owners.length === 0 || owners.includes('mechanical'),
          `${item.id}: ${item.command} is owned by ${owners.join(', ')} and refused in mechanical`,
        );
      }
    }
  }
  const source = await bandSource();
  assert.ok(source.includes("from '../../components/Ribbon.tsx'"), 'the shared ribbon renderer is imported');
  assert.ok(source.includes('RibbonPanelView'), 'rows dispatch through the shared panel admission');
});
