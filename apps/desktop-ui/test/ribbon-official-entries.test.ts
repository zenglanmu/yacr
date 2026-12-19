// The reference (AutoCAD 2024 Help, round 11 survey) ribbon/application-menu
// entries that were still missing even though their dialogs and commands
// already existed:
//
//   UCSMAN     → View ▸ Coordinates ▸ Named UCS
//   STYLE      → Annotate ▸ Text ▸ Text Style (the gallery head is the style
//                drop-down; this button opens the same manager as bare STYLE)
//   MLEADERSTYLE → Annotate ▸ Leaders
//   DIMSTYLE   → Home ▸ Annotation ▸ Dimension Style
//   PURGE      → Application ▸ Drawing Utilities ▸ Purge (Manage ▸ Cleanup keeps
//                the reference's second path)
//   DDPTYPE    → catalog + the Point Style dialog selector (no ribbon button:
//                the reference has none)
//
// Every entry is presentation: it carries the existing selector through
// `shell.runCommand`, so admission (host vocabulary + document scope) decides
// enablement. This suite pins the placement, the dispatch token, the catalog
// row and the copy rules; the dialogs themselves are covered by their own
// suites. It also pins the two reference-alignment edits: ATTDISP left View ▸
// Display (the command stays wired) and the View state panel is named Named
// Views.
import test from 'node:test';
import assert from 'node:assert/strict';
import { RIBBON_TABS, ribbonCommandIds } from '../src/ribbon/tabs.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { admitCommandText, isSupportedCommand, setCommandCatalog } from '../src/commands/commands.ts';
import { DOCUMENT_SCOPED_COMMANDS, LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const DOC = { documentLabel: 'plan.dwg', loading: false };
const NO_DOC = { documentLabel: null, loading: false };

/** The panel `panelId` of tab `tabId`, asserted to exist. */
function panelOf(tabId, panelId) {
  const tab = RIBBON_TABS.find(entry => entry.id === tabId);
  assert.ok(tab, `missing tab ${tabId}`);
  const panel = tab.panels.find(entry => entry.id === panelId);
  assert.ok(panel, `missing panel ${tabId}/${panelId}`);
  return panel;
}

/** The item list of a panel, as ids (the panel order contract). */
function ids(panel) {
  return panel.items.map(item => item.id);
}

/** The single catalog row of `id`, asserted to exist exactly once. */
function catalogRow(id) {
  const rows = COMMAND_CATALOG.filter(command => command.id === id);
  assert.equal(rows.length, 1, `${id} must be catalogued exactly once`);
  return rows[0];
}

/** Every permanent-panel item that dispatches `command`. */
function dispatchSites(command) {
  const sites = [];
  for (const tab of RIBBON_TABS) {
    for (const panel of tab.panels) {
      for (const item of panel.items) {
        if (item.command === command) sites.push(`${tab.id}/${panel.id}/${item.id}`);
      }
    }
  }
  return sites;
}

test('View ▸ Coordinates carries the reference Named UCS manager after the icon toggle', () => {
  const panel = panelOf('view', 'coordinates');
  assert.deepEqual(ids(panel), ['UCSICON', 'UCSMAN']);
  const item = panel.items.find(entry => entry.id === 'UCSMAN');
  assert.equal(item.command, 'UCSMAN', 'the button dispatches the bare manager selector');
  assert.equal(item.labelKey, 'draw.kind.ucsman');
  assert.equal(item.hintKey, 'draw.kind.ucsman.hint');
  assert.equal(item.action, undefined, 'UCSMAN must not be a shell action');
  assert.equal(item.variants, undefined, 'no invented UCS list popover');
  const row = catalogRow('UCSMAN');
  assert.equal(row.group, 'view');
  const outside = dispatchSites('UCSMAN').filter(site => !site.startsWith('view/coordinates/'));
  assert.deepEqual(outside, [], 'only the Coordinates panel dispatches UCSMAN');
});

test('Annotate ▸ Text carries the real Text Style manager beside the style gallery', () => {
  const panel = panelOf('annotate', 'text');
  const order = ids(panel);
  // The reference style drop-down is the gallery at the panel head; the button
  // opens the manager. It sits with the reference rows, before the extension
  // `FONTS` entry (the font-resource registry, not the stored text styles).
  assert.equal(order[order.indexOf('STYLE') - 1], 'FIND');
  assert.equal(order[order.indexOf('STYLE') + 1], 'FONTS');
  assert.equal(panel.gallery.kind, 'textStyle', 'the drop-down descriptor stays the gallery');
  const item = panel.items.find(entry => entry.id === 'STYLE');
  assert.equal(item.command, 'STYLE');
  assert.equal(item.labelKey, 'draw.kind.style');
  assert.equal(item.hintKey, 'draw.kind.style.hint');
  assert.equal(item.action, undefined);
  // `FONTS` is a different surface and keeps its own token.
  const fonts = panel.items.find(entry => entry.id === 'FONTS');
  assert.equal(fonts.command, 'FONTS');
  assert.notEqual(fonts.labelKey, item.labelKey);
  assert.equal(catalogRow('STYLE').labelKey, 'draw.kind.style');
});

test('Annotate ▸ Leaders offers the real multileader manager, never a fake drop-down', () => {
  const panel = panelOf('annotate', 'leader');
  assert.deepEqual(ids(panel), ['MLEADER', 'MLEADERSTYLE']);
  assert.equal(panel.gallery, undefined, 'no leader-style list exists to fill a gallery');
  const item = panel.items.find(entry => entry.id === 'MLEADERSTYLE');
  assert.equal(item.command, 'MLEADERSTYLE');
  assert.equal(item.labelKey, 'draw.kind.mleaderstyle');
  assert.equal(item.hintKey, 'draw.kind.mleaderstyle.hint');
  assert.equal(item.action, undefined);
  assert.equal(item.variants, undefined, 'no invented style list');
  // Add Leader / Remove Leader are host selectors this build does not have, so
  // the panel must not promise them.
  for (const absent of ['MLEADERADD', 'ADDLEADER', 'REMOVELEADER', 'MLEADERREMOVE']) {
    assert.equal(ids(panel).includes(absent), false, `${absent} must not be offered`);
  }
  assert.equal(catalogRow('MLEADERSTYLE').group, 'annotate');
});

test('Home ▸ Annotation appends the Dimension Style manager and keeps the compact set', () => {
  const panel = panelOf('home', 'annotation');
  assert.deepEqual(ids(panel), ['TEXT', 'MTEXT', 'SCALETEXT', 'DIMLINEAR', 'MLEADER', 'TABLE', 'DIMSTYLE']);
  const item = panel.items.find(entry => entry.id === 'DIMSTYLE');
  assert.equal(item.command, 'DIMSTYLE');
  assert.equal(item.labelKey, 'draw.kind.dimstyle');
  assert.equal(item.hintKey, 'draw.kind.dimstyle.hint');
  assert.equal(item.action, undefined);
  // One static site: the Annotate ▸ Dimensions panel keeps its gallery (which
  // spells `DIMSTYLE SET <name>`), not a second manager tile.
  assert.deepEqual(dispatchSites('DIMSTYLE'), ['home/annotation/DIMSTYLE']);
  assert.equal(catalogRow('DIMSTYLE').group, 'annotate');
});

test('Application ▸ Drawing Utilities carries Purge while Manage ▸ Cleanup keeps its copy', () => {
  const utilities = panelOf('file', 'utilities');
  const order = ids(utilities);
  assert.equal(order[order.indexOf('PURGE') - 1], 'recover', 'Purge joins the drawing-utility rows');
  const cleanup = panelOf('manage', 'cleanup');
  assert.ok(ids(cleanup).includes('PURGE'), 'the reference Manage > Cleanup path stays wired');
  for (const panel of [utilities, cleanup]) {
    const item = panel.items.find(entry => entry.id === 'PURGE');
    assert.equal(item.command, 'PURGE', 'both paths dispatch the same bare dialog selector');
    assert.equal(item.action, undefined);
    assert.equal(item.labelKey, 'draw.kind.purge');
  }
  assert.deepEqual(dispatchSites('PURGE').sort(), ['file/utilities/PURGE', 'manage/cleanup/PURGE']);
  assert.equal(catalogRow('PURGE').group, 'file');
});

test('every new entry is enabled only through the existing admission rules', () => {
  for (const command of ['UCSMAN', 'STYLE', 'MLEADERSTYLE', 'DIMSTYLE', 'PURGE']) {
    assert.equal(HOST_NAMES.includes(command), true, `${command} is in the host vocabulary mirror`);
    assert.equal(isSupportedCommand(command), true, `${command} is admitted by the roster`);
    assert.equal(DOCUMENT_SCOPED_COMMANDS.includes(command), true, `${command} needs an open drawing`);
    assert.equal(admitCommandText(command, { status: DOC }).kind, 'admitted', command);
    assert.equal(admitCommandText(command, { status: NO_DOC }).kind, 'unavailable', command);
    assert.equal(admitCommandText(command, { status: NO_DOC }).reasonKey, 'plot.no_document', command);
    assert.equal(ribbonCommandIds().includes(command), true, `the ribbon reaches ${command}`);
  }
});

test('DDPTYPE is catalogued as the Point Style dialog selector, with no ribbon button', () => {
  const row = catalogRow('DDPTYPE');
  assert.equal(row.labelKey, 'draw.kind.ddptype');
  assert.equal(row.icon, 'point');
  assert.equal(row.group, 'properties');
  // The bare word is answered by the chrome (the dialog), so it is supported
  // without being a router name; the argument form is refused locally because
  // the write grammar belongs to `PTYPE <code> [<size>]`.
  assert.equal(LOCAL_CHROME_COMMANDS.includes('DDPTYPE'), true);
  assert.equal(isSupportedCommand('DDPTYPE'), true);
  assert.equal(admitCommandText('DDPTYPE', { status: null }).kind, 'admitted');
  assert.equal(admitCommandText('DDPTYPE 35', { status: DOC }).kind, 'unsupported');
  // No ribbon surface: the reference has no DDPTYPE button, and the catalog row
  // must not smuggle one in.
  assert.deepEqual(dispatchSites('DDPTYPE'), []);
  for (const tab of RIBBON_TABS) {
    for (const panel of tab.panels) {
      assert.equal(panel.items.some(item => item.id === 'DDPTYPE'), false, `${tab.id}/${panel.id}`);
    }
  }
});

test('ATTDISP left View ▸ Display while the command stays fully wired', () => {
  const display = panelOf('view', 'display');
  assert.deepEqual(ids(display), ['GRID', 'SNAP', 'ORTHO']);
  assert.deepEqual(dispatchSites('ATTDISP'), [], 'no permanent ribbon slot invents the reference tile');
  // The command itself is catalogued and its typed form is admitted.
  assert.equal(catalogRow('ATTDISP').labelKey, 'draw.kind.attdisp');
  assert.equal(admitCommandText('ATTDISP NORMAL', { status: DOC }).kind, 'admitted');
  assert.equal(admitCommandText('ATTDISP MAYBE', { status: DOC }).kind, 'unsupported');
});

test('the View state panel uses the reference panel name without new catalog keys', async () => {
  const panel = panelOf('view', 'viewstate');
  assert.equal(panel.titleKey, 'ribbon.panel.viewstate');
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.equal(en['ribbon.panel.viewstate'], 'Named Views');
  assert.equal(zh['ribbon.panel.viewstate'], '命名视图');
});

test('every new entry labels itself from the catalog and avoids the reference brand', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'draw.kind.ucsman', 'draw.kind.ucsman.hint',
    'draw.kind.style', 'draw.kind.style.hint',
    'draw.kind.mleaderstyle', 'draw.kind.mleaderstyle.hint',
    'draw.kind.dimstyle', 'draw.kind.dimstyle.hint',
    'draw.kind.purge',
    'draw.kind.ddptype', 'draw.kind.ddptype.hint',
    'ribbon.panel.viewstate',
  ];
  for (const key of keys) {
    for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
      const value = catalog[key];
      assert.equal(typeof value, 'string', `${locale} missing ${key}`);
      assert.ok(value.trim().length > 0, `${locale} ${key} is empty`);
      // Copy names the function, never the reference application or its year.
      assert.doesNotMatch(value, /AutoCAD|2024/i, `${locale} ${key}: ${value}`);
    }
    assert.notEqual(en[key], zh[key], `${key} is translated`);
  }
  // The new items carry catalog keys, not inline literals (host panels never
  // ship finished copy; only plugin contributions may).
  for (const [tabId, panelId] of [
    ['view', 'coordinates'], ['annotate', 'text'], ['annotate', 'leader'],
    ['home', 'annotation'], ['file', 'utilities'],
  ]) {
    for (const item of panelOf(tabId, panelId).items) {
      assert.equal(item.label, undefined, `${tabId}/${panelId}/${item.id} ships inline copy`);
      assert.equal(typeof item.labelKey, 'string', `${tabId}/${panelId}/${item.id} has no key`);
      assert.equal(typeof en[item.labelKey], 'string', `en missing ${item.labelKey}`);
      assert.equal(typeof zh[item.labelKey], 'string', `zh missing ${item.labelKey}`);
    }
  }
});

test('the renderer keeps one dispatch funnel for command items', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes('if (item.command) return shell.runCommand(item.command);'),
    'a command item dispatches through the shell funnel, never an action');
  assert.ok(ribbon.includes(': item.command ? shell.canCommand(item.command)'),
    'a command item is enabled only through admission');
});
