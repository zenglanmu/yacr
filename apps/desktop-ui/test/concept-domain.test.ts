// Concept-domain contracts (ADR-0053 stage 3): the SketchUp-derived menu /
// toolbar / tray transcription, the plain-key shortcut table, and the
// domain/plugin UI slot registry.
//
// The fixture is a hand transcription of the official structure (menu order,
// toolbar groups, tray panel list, default single-key table). It is the
// contract: a rename, reorder or invented tool fails here before it ships.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readCss, readModule } from './helpers.ts';
import '../src/domains/concept/register.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import {
  CONCEPT_TOOLBAR,
  CONCEPT_TOP_TOOLBAR,
  CONCEPT_SELECT_ACTION,
} from '../src/domains/concept/toolbar.ts';
import {
  SECTION_PLANE_ITEM,
  SECTION_PLANE_VARIANTS,
} from '../src/domains/concept/section-menu.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import { CONCEPT_SHORTCUTS, conceptShortcut } from '../src/domains/concept/shortcuts.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { splitCommandText } from '../src/commands/command-text.ts';
import { ARGUMENT_COMMANDS, LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { STANDARD_VIEW_KEYS } from '../src/cad/view3d.ts';
import { DOMAIN_PROFILES } from '../src/domains/domains.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import {
  pluginUiIds,
  registerDomainUi,
  registerPluginUi,
  resetDomainUi,
  uiLayoutFor,
  unregisterPluginUi,
} from '../src/domains/ui/registry.ts';
import type { RibbonPanel, RibbonTab } from '../src/ribbon/ribbon-model.ts';

const FIXTURE = new URL('./fixtures/sketchup-2024-concept.json', import.meta.url);

async function fixture() {
  return JSON.parse(await readFile(FIXTURE, 'utf8'));
}

function allPanels(tabs: readonly RibbonTab[]): RibbonPanel[] {
  return tabs.flatMap(tab => [...tab.panels]);
}

function allItems(tabs: readonly RibbonTab[], toolbar: readonly RibbonPanel[]) {
  const rows = [];
  const visit = item => {
    rows.push(item);
    for (const variant of item.variants ?? []) visit(variant);
  };
  for (const item of [
    ...allPanels(tabs).flatMap(panel => [...panel.items]),
    ...toolbar.flatMap(group => [...group.items]),
  ]) visit(item);
  return rows;
}

test('the concept registration module installs the real layout data', () => {
  const layout = uiLayoutFor('concept');
  assert.deepEqual(layout.menu?.map(tab => tab.id), CONCEPT_MENUS.map(tab => tab.id));
  assert.deepEqual(layout.toolbar?.map(group => group.id), CONCEPT_TOOLBAR.map(group => group.id));
  assert.deepEqual(layout.tray?.map(panel => panel.id), CONCEPT_TRAY.map(panel => panel.id));
});

test('the nine menus and their panel order are the reference order', async () => {
  const expected = await fixture();
  assert.deepEqual(CONCEPT_MENUS.map(tab => tab.id), expected.menuOrder);
  for (const tab of CONCEPT_MENUS) {
    assert.deepEqual(tab.panels.map(panel => panel.id), expected.menus[tab.id], `${tab.id} panel order drifted`);
  }
});

test('Window > Default tray is the live tray toggle, not a pending row', () => {
  const item = allItems(CONCEPT_MENUS, CONCEPT_TOOLBAR).find(entry => entry.id === 'DEFAULTTRAY');
  assert.equal(item?.action, SHELL_ACTIONS.domainTray);
  assert.equal(item?.pendingKey, undefined);
});

test('Window > Panels > Outliner is the live tray panel action, not a pending row', () => {
  const item = allItems(CONCEPT_MENUS, CONCEPT_TOOLBAR).find(entry => entry.id === 'OUTLINER');
  assert.equal(item?.action, SHELL_ACTIONS.outliner);
  assert.equal(item?.pendingKey, undefined);
});

test('Camera > Match Photo opens the live tray panel action, not a pending row', () => {
  const item = allItems(CONCEPT_MENUS, CONCEPT_TOOLBAR).find(entry => entry.id === 'MATCHPHOTO');
  assert.equal(item?.action, SHELL_ACTIONS.matchPhoto);
  assert.equal(item?.pendingKey, undefined, 'Match Photo is no longer a pending menu row');
  assert.equal(item?.command, undefined, 'the panel owns the refusing MATCHPHOTO dispatch');
  resetDomainStore();
  PANEL_ACTIONS.matchPhoto();
  assert.equal(domainStoreSnapshot().focusedPanel, 'concept.match_photo');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the File menu reaches the application-domain switcher', () => {
  const file = CONCEPT_MENUS.find(tab => tab.id === 'file');
  const item = file?.panels.flatMap(panel => [...panel.items]).find(entry => entry.id === 'DOMAIN');
  assert.equal(item?.action, SHELL_ACTIONS.domainSwitcher);
  assert.equal(item?.pendingKey, undefined);
});

test('the tool column and tray carry the documented groups/panels', async () => {
  const expected = await fixture();
  assert.deepEqual(CONCEPT_TOOLBAR.map(group => group.id), expected.toolbar);
  assert.deepEqual(CONCEPT_TRAY.map(panel => panel.id), expected.tray);
  for (const group of CONCEPT_TOOLBAR) assert.ok(group.items.length > 0, `${group.id} must not be empty`);
});

test('the Large Tool Set carries the shared Section Plane item at the end of Camera', () => {
  const camera = CONCEPT_TOOLBAR.find(group => group.id === 'concept.camera');
  assert.ok(camera, 'the Camera toolbar group exists');
  assert.equal(camera.items.at(-1), SECTION_PLANE_ITEM);
  assert.equal(camera.items.filter(item => item.id === 'SECTIONPLANES').length, 1);
  assert.equal(SECTION_PLANE_ITEM.labelKey, 'concept.tool.section_plane');
  assert.equal(SECTION_PLANE_ITEM.icon, 'view');
  assert.equal(SECTION_PLANE_ITEM.command, 'SECTIONPLANE');
  assert.equal(SECTION_PLANE_ITEM.action, undefined);
  assert.equal(SECTION_PLANE_ITEM.pendingKey, undefined);
  assert.equal(SECTION_PLANE_ITEM.variants, SECTION_PLANE_VARIANTS);

  // The View > Display submenu and the tool column are one definition, so the
  // parent toggle, the typed rows and the Set action cannot drift apart.
  const view = CONCEPT_MENUS.find(tab => tab.id === 'view');
  const display = view?.panels.find(panel => panel.id === 'concept.view.display');
  const menuRow = display?.items.find(item => item.id === 'SECTIONPLANES');
  assert.equal(menuRow, SECTION_PLANE_ITEM);

  // The Getting Started top bar and the group order stay untouched.
  assert.equal(
    CONCEPT_TOP_TOOLBAR
      .flatMap(group => [...group.items])
      .some(item => item.id === 'SECTIONPLANES'),
    false,
  );
  assert.deepEqual(CONCEPT_TOOLBAR.map(group => group.id), [
    'concept.getting_started',
    'concept.drawing',
    'concept.edit',
    'concept.construction',
    'concept.camera',
    'concept.views',
    'concept.solid',
    'concept.standard',
  ]);
});

test('every item is either exactly one dispatch token or an explicit pending sentence', async () => {
  const items = allItems(CONCEPT_MENUS, CONCEPT_TOOLBAR);
  const knownCommands = new Set(COMMAND_CATALOG.map(command => command.id));
  // The clipboard family is a real host vocabulary but not a catalog row (the
  // context menu and the Ctrl chords are its only drafting entry points).
  for (const id of ['CUTCLIP', 'COPYCLIP', 'PASTECLIP']) knownCommands.add(id);
  const local = new Set(LOCAL_CHROME_COMMANDS);
  const actions = new Set(Object.values(SHELL_ACTIONS));
  for (const item of items) {
    const tokens = [
      typeof item.command === 'string' ? item.command : null,
      typeof item.standardView === 'string' ? item.standardView : null,
      typeof item.action === 'string' ? item.action : null,
    ].filter(value => value !== null);
    const pending = typeof item.pendingKey === 'string';
    assert.ok(tokens.length + (pending ? 1 : 0) === 1, `${item.id} must carry one token or one pending key`);
    if (pending) {
      assert.equal(tokens.length, 0, `${item.id} must not pretend to dispatch`);
      continue;
    }
    if (typeof item.command === 'string') {
      // A variant row may carry a typed argument of a real selector
      // (`EXPORT DXF`, `ZOOM WINDOW`, `SECTIONPLANE ON`) instead of a catalog
      // id of its own. Accept either the whole canonical token or its base
      // selector, but still reject a token whose base is unknown.
      const split = splitCommandText(item.command);
      const known = knownCommands.has(split.text)
        || local.has(split.text)
        || knownCommands.has(split.name)
        || local.has(split.name)
        || (split.argument !== null && ARGUMENT_COMMANDS[split.name] !== undefined);
      assert.ok(known, `${item.id}: unknown command ${item.command}`);
    }
    if (typeof item.standardView === 'string') {
      assert.ok(STANDARD_VIEW_KEYS.includes(item.standardView), `${item.id}: unknown standard view`);
    }
    if (typeof item.action === 'string') {
      assert.ok(
        actions.has(item.action)
          || item.action === CONCEPT_SELECT_ACTION
          || Object.prototype.hasOwnProperty.call(PANEL_ACTIONS, item.action),
        `${item.id}: unknown action ${item.action}`,
      );
    }
  }
});

test('the pending tool set is exactly the reference tools this kernel cannot run', async () => {
  const expected = await fixture();
  const pending = [...allItems(CONCEPT_MENUS, CONCEPT_TOOLBAR)]
    .filter(item => typeof item.pendingKey === 'string')
    .map(item => item.id);
  assert.deepEqual([...new Set(pending)].sort(), [...expected.pendingTools].sort());
});

test('every label, title and pending sentence resolves in both catalogs', async () => {
  const items = allItems(CONCEPT_MENUS, CONCEPT_TOOLBAR);
  const keys = new Set<string>();
  for (const tab of CONCEPT_MENUS) keys.add(tab.labelKey);
  for (const panel of [...allPanels(CONCEPT_MENUS), ...CONCEPT_TOOLBAR]) keys.add(panel.titleKey);
  for (const item of items) {
    keys.add(item.labelKey);
    if (item.hintKey) keys.add(item.hintKey);
    if (item.pendingKey) keys.add(item.pendingKey);
  }
  for (const panel of CONCEPT_TRAY) {
    keys.add(panel.titleKey);
    if (panel.pendingKey) keys.add(panel.pendingKey);
  }
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) assert.ok(catalog[key], `${locale} is missing ${key}`);
  }
});

test('the concept profile is wired and no profile is a placeholder', () => {
  assert.deepEqual(
    {
      ribbon: DOMAIN_PROFILES.concept.ribbon,
      surface: DOMAIN_PROFILES.concept.surface,
      placeholder: DOMAIN_PROFILES.concept.placeholder,
    },
    { ribbon: true, surface: 'menu', placeholder: false },
  );
  assert.equal(DOMAIN_PROFILES.mechanical.placeholder, false);
});

test('the shortcut table is the official one, including F=Offset and O=Orbit', async () => {
  const expected = await fixture();
  assert.deepEqual({ ...CONCEPT_SHORTCUTS }, expected.shortcuts);
  // The brief's O=Offset is not the reference mapping; the table must not drift.
  assert.equal(CONCEPT_SHORTCUTS.f, 'OFFSET');
  assert.equal(CONCEPT_SHORTCUTS.o, 'ORBIT');
});

test('concept shortcuts decline text entry, popups and terminal text steps', () => {
  assert.deepEqual(conceptShortcut({ key: 'l' }), { kind: 'command', command: 'LINE' });
  assert.deepEqual(conceptShortcut({ key: ' ' }), { kind: 'select' });
  assert.deepEqual(conceptShortcut({ key: 'Z', shiftKey: true }), { kind: 'command', command: 'FIT' });
  assert.deepEqual(conceptShortcut({ key: 'l', ctrlKey: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ key: 'l', metaKey: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ key: 'l', altKey: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ key: 'l' }, { typing: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ key: 'l' }, { popupOpen: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ key: 'l' }, { textStep: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ key: 'l' }, { gripDragActive: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ key: 'l', isComposing: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ key: 'l', keyCode: 229 }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ key: '1' }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ key: 'Enter' }), { kind: 'none' });
  // A plain letter still switches tools mid-capture; upper case is the same key.
  assert.deepEqual(conceptShortcut({ key: 'l' }, { toolActive: true }), { kind: 'command', command: 'LINE' });
  assert.deepEqual(conceptShortcut({ key: 'L' }), { kind: 'command', command: 'LINE' });
});

test('the Entity Info and Instructor bodies read the one shell snapshot', async () => {
  const tray = await readModule('domains/ui/tray-bodies.tsx');
  const panel = await readModule('domains/concept/EntityInfoPanel.tsx');
  const helper = await readModule('domains/concept/entity-info.ts');
  assert.match(tray, /<EntityInfoPanel \/>/);
  assert.match(panel, /selection\.empty/);
  assert.match(panel, /shell\.runAction\('properties'\)/);
  assert.match(helper, /propertyRowLabel\(t, row\.key\)/);
  assert.match(helper, /entityInfoFields\(/);
  // The Instructor body is a thin shell-snapshot wrapper: the panel takes the
  // host's one `tool` snapshot and hands it to the pure projection; it adds no
  // second state of its own.
  const instructorBody = await readModule('domains/concept/InstructorPanel.tsx');
  const instructorHelper = await readModule('domains/concept/instructor-panel.ts');
  assert.match(tray, /<InstructorPanel \/>/);
  assert.match(instructorBody, /const shell = useShell\(\);/);
  assert.match(instructorBody, /const tool = shell\.status\?\.tool \?\? null;/);
  assert.match(instructorBody, /instructorToolModel\(tool, key => t\(key\) !== key\)/);
  assert.doesNotMatch(instructorBody, /useState|useEffect|useReducer/);
  assert.match(instructorHelper, /export function instructorToolModel\(\s*tool: CadTool/);
  assert.match(instructorHelper, /toolLabelKey\(key\)/);
  assert.match(instructorHelper, /toolStepPromptKey\(canonicalTool\)/);
  // Tags is a real open action, never a local copy of the layers model.
  assert.match(tray, /shell\.canCommand\('LAYER'\)/);
  assert.match(tray, /shell\.runCommand\('LAYER'\)/);
});

test('ConceptShortcuts goes through conceptShortcut and the shared admission', async () => {
  const source = await readModule('domains/concept/ConceptShortcuts.tsx');
  assert.match(source, /currentDomain\(shell\.status\) === 'concept'/);
  assert.match(source, /conceptShortcut\(event/);
  assert.match(source, /canCommand\(result\.command\)/);
  assert.match(source, /submitCommand\(result\.command\)/);
  assert.match(source, /submitCommand\('CANCEL'\)/);
});

test('a plugin patch extends a menu, a tool group and the tray additively', () => {
  resetDomainUi();
  registerDomainUi('concept', { menu: CONCEPT_MENUS, toolbar: CONCEPT_TOOLBAR, tray: CONCEPT_TRAY });
  const before = uiLayoutFor('concept');
  registerPluginUi({
    id: 'test.extension',
    domain: '*',
    menu: [{
      id: 'tools',
      labelKey: 'concept.menu.tools',
      panels: [{
        id: 'concept.tools.other',
        titleKey: 'concept.section.other',
        items: [{ id: 'EXTRA', labelKey: 'draw.kind.line', icon: 'line', command: 'LINE' }],
      }],
    }],
    toolbar: [{
      id: 'concept.standard',
      titleKey: 'concept.toolbar.standard',
      items: [{ id: 'EXTRA', labelKey: 'draw.kind.line', icon: 'line', command: 'LINE' }],
    }],
    tray: [{ id: 'concept.extension', titleKey: 'concept.panel.outliner', kind: 'pending', pendingKey: 'concept.pending.panel' }],
  });
  const after = uiLayoutFor('concept');
  const tools = after.menu?.find(tab => tab.id === 'tools');
  const other = tools?.panels.find(panel => panel.id === 'concept.tools.other');
  assert.ok(other?.items.some(item => item.id === 'EXTRA'));
  assert.equal(after.toolbar?.find(group => group.id === 'concept.standard')?.items.at(-1)?.id, 'EXTRA');
  assert.ok(after.tray?.some(panel => panel.id === 'concept.extension'));
  assert.equal(before.menu?.find(tab => tab.id === 'tools')?.panels.find(panel => panel.id === 'concept.tools.other')?.items.length, 3);
  assert.deepEqual(pluginUiIds(), ['test.extension']);
  assert.equal(unregisterPluginUi('test.extension'), true);
  assert.equal(uiLayoutFor('concept').menu?.find(tab => tab.id === 'tools')?.panels.find(panel => panel.id === 'concept.tools.other')?.items.length, 3);
  assert.deepEqual(pluginUiIds(), []);
  resetDomainUi();
});

test('a malformed patch is refused instead of repaired', () => {
  resetDomainUi();
  assert.throws(() => registerPluginUi({ id: 'bad', domain: 'concept' }), /domain\.ui: patch bad contributes no slot/);
  assert.throws(() => registerPluginUi({ id: 'bad', domain: 'nope', tray: [] }), /domain\.ui: patch\.domain/);
  registerPluginUi({ id: 'once', domain: 'concept', tray: [{ id: 'x', titleKey: 'concept.panel.tags', kind: 'tags' }] });
  assert.throws(
    () => registerPluginUi({ id: 'once', domain: 'concept', tray: [{ id: 'y', titleKey: 'concept.panel.tags', kind: 'tags' }] }),
    /domain\.ui: duplicate patch/,
  );
  resetDomainUi();
});

test('the concept stylesheet frames the tool column, tray and measurements box', async () => {
  const css = await readCss();
  for (const selector of ['.concept-toolbar', '.concept-tray', '.domain-menubar']) {
    assert.ok(css.includes(selector), `${selector} must be styled`);
  }
  const statusBarCss = await readModule('components/ConceptStatusBar.css');
  assert.ok(statusBarCss.includes('.concept-statusbar'), '.concept-statusbar must be styled');
  assert.match(css, /\[data-domain="concept"\]/);
});

test('every concept tray kind resolves to its own body', async () => {
  const source = await readModule('domains/ui/tray-body.tsx');
  const cases = [...source.matchAll(/case '([^']+)':/g)].map(match => match[1]);
  const concept = CONCEPT_TRAY.filter(panel => panel.kind !== 'pending');
  const kinds = concept.map(panel => panel.kind);

  // No two tray panels may share a body kind by accident.
  assert.equal(new Set(kinds).size, kinds.length, `duplicate concept kind: ${kinds.join(', ')}`);

  // Each non-pending panel kind has its own dispatcher case.
  for (const kind of kinds) assert.ok(cases.includes(kind), `tray-body.tsx has no case '${kind}:'`);

  // Exactly one case per distinct concept kind: a silently missing or an extra
  // concept case fails here. (The dispatcher also carries mechanical/BIM kinds.)
  const conceptCases = cases.filter(kind => kinds.includes(kind));
  assert.equal(conceptCases.length, kinds.length);
  assert.equal(new Set(conceptCases).size, kinds.length);

  // Every pending panel names its sentence; the dispatcher's fallback owns the
  // one pending body.
  for (const panel of CONCEPT_TRAY.filter(entry => entry.kind === 'pending')) {
    assert.equal(typeof panel.pendingKey, 'string', `${panel.id} needs a pendingKey`);
    assert.ok(panel.pendingKey.length > 0, `${panel.id} needs a non-empty pendingKey`);
  }
  assert.match(source, /case 'pending':\s*default: return <PendingBody/);
});

test('the concept chrome surfaces share the one dispatch and admission path', async () => {
  // The tool column is the third renderer of the same `RibbonItem` rows (the
  // menubar and band are the others), so it must not grow a second admission
  // rule: it uses the shared helpers and the one Select state control.
  const toolbar = await readModule('domains/ui/DomainToolbar.tsx');
  assert.match(toolbar, /CONCEPT_SELECT_ID/);
  assert.match(toolbar, /itemEnabled\(shell, item\)/);
  assert.match(toolbar, /unavailable\(t, item, shell\)/);
  assert.match(toolbar, /runItem\(shell, item\)/);
  assert.doesNotMatch(toolbar, /canCommand\(/, 'the tool column must not re-derive admission');

  // The menubar wrapper only hands the registered menu model to the one menu
  // renderer; placement and refusal copy stay in `RibbonMenuBar`.
  const menu = await readModule('domains/ui/DomainMenuBar.tsx');
  assert.match(menu, /tabs=\{layout\.menu\}/);
  assert.match(menu, /labelKey="domain\.menu_label"/);
  assert.doesNotMatch(menu, /canCommand\(/, 'the menubar wrapper must not re-derive admission');

  // The tray renders the registered panel data through the one body dispatcher,
  // and its hide control runs the same store transition the menu action does.
  const tray = await readModule('domains/ui/DomainTray.tsx');
  assert.match(tray, /layout\.tray\.map\(panel =>/);
  assert.match(tray, /<Body panel=\{panel\} \/>/);
  assert.match(tray, /onClick=\{toggleTray\}/);

  // The workspace actually mounts the concept tool column and key listener.
  const workspace = await readModule('components/Workspace.tsx');
  assert.match(workspace, /<DomainToolbar \/>/);
  assert.match(workspace, /<ConceptShortcuts \/>/);
});
