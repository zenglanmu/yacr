import test from 'node:test';
import assert from 'node:assert/strict';
import {
  admitCommandText,
  commandCatalog,
  defaultSuggestionIndex,
  filterCommandSuggestions,
  historyText,
  isLocalChromeCommand,
  isSupportedCommand,
  normalizeCommandText,
  setCommandCatalog,
  splitCommandText,
  stepHistoryCursor,
  toolCommandForKey,
  toolLabelKey,
  unavailableReasonKey,
} from '../src/commands/commands.ts';
import { appendCommand, commandOnly } from '../src/commands/command-history.ts';
import {
  ARGUMENT_COMMANDS,
  CAPABILITY_GATES,
  GESTURE_ONLY_COMMANDS,
  LOCAL_CHROME_COMMANDS,
} from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { RIBBON_TABS, ribbonCommandIds, ribbonTab } from '../src/ribbon/ribbon-model.ts';
import { HOST_NAMES } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

// The frozen `cad_status` capability shape: the three new booleans
// (`canNew`/`canSave`/`canPlot`) always travel with `canOpen`/`canFit`.
const loaded = { documentLabel: 'fixture.dwg', entityCount: 3, loading: false, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false, snapSpacing: 10, orthoEnabled: false, canSave: true, canPlot: true, canFit: true };
const empty = { documentLabel: null, entityCount: null, loading: false, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false, snapSpacing: 10, orthoEnabled: false, canSave: false, canPlot: false, canFit: false };

test('admission is the loaded host catalog: empty before load, capability gates stay explicit', () => {
  // Before the host answers, nothing is supported (explicitly, not by default).
  setCommandCatalog([]);
  assert.deepEqual(commandCatalog(), []);
  assert.equal(isSupportedCommand('OPEN'), false);
  assert.equal(isSupportedCommand('LINE'), false);
  assert.equal(admitCommandText('OPEN', { status: loaded }).kind, 'unsupported');

  setCommandCatalog(HOST_NAMES);
  assert.equal(isSupportedCommand('open'), true);
  assert.equal(isSupportedCommand(' fit '), true);
  assert.equal(isSupportedCommand('LINE'), true);
  assert.equal(isSupportedCommand('MOVE'), true);
  assert.equal(isSupportedCommand('UNDO'), true);
  assert.equal(isSupportedCommand('CONFIRM'), true);
  // The object-snap toggle and grid snap are both part of the host vocabulary and
  // are **different** selectors: `OSNAP` is object snap (F3), `SNAP` is grid snap
  // (F9) with the typed `SNAPUNIT` spacing sysvar.
  assert.equal(isSupportedCommand('OSNAP'), true);
  assert.equal(isSupportedCommand('snap'), true);
  assert.equal(isSupportedCommand('SNAPUNIT'), true);
  // The file-level selectors are real router commands. They are **no longer**
  // excluded for being "host-owned": the capability booleans gate them.
  for (const name of Object.keys(CAPABILITY_GATES)) assert.equal(isSupportedCommand(name), true, name);
  assert.deepEqual(
    { ...CAPABILITY_GATES },
    { NEW: 'canNew', SAVE: 'canSave', SAVEAS: 'canSave', QSAVE: 'canSave', PLOT: 'canPlot', CAPTURE: 'canPlot', EXPORT: 'canSave', PRINT: 'canPlot' },
  );
  // Unknown names are never admitted.
  assert.equal(isSupportedCommand('NOT_A_COMMAND'), false);
  assert.equal(isSupportedCommand(''), false);
  assert.equal(normalizeCommandText('  fit '), 'FIT');
  // The setter normalizes and dedupes; then restore the canonical list.
  assert.deepEqual(setCommandCatalog(['line', 'LINE', ' circle ', '']), ['LINE', 'CIRCLE']);
  setCommandCatalog(HOST_NAMES);
});

test('the grid-snap affordance is a real admitted toggle next to GRID and ORTHO', async () => {
  const { readModule } = await import('./helpers.ts');
  // The View tab's display panel keeps GRID/SNAP/ORTHO on screen (the reference
  // panel's three drafting switches; IBL sits in View > Visualize beside them).
  // All of them are real router commands: GRID is the display grid (F7), SNAP is
  // grid snap (F9, with the typed `SNAPUNIT` spacing), ORTHO is the
  // orthographic constraint (F8) and IBL switches the renderer's image-based
  // lighting. ATTDISP is deliberately not here — the reference's View > Display
  // panel has no attribute-visibility tile (the command stays wired).
  const view = RIBBON_TABS.find(tab => tab.id === 'view');
  const display = view.panels.find(panel => panel.id === 'display');
  assert.ok(display, 'the View tab must keep its display panel');
  assert.deepEqual(display.items.map(item => item.id), ['GRID', 'SNAP', 'ORTHO']);
  const visualize = view.panels.find(panel => panel.id === 'view3d');
  assert.ok(visualize.items.some(item => item.id === 'IBL'), 'IBL stays in View > Visualize');
  const snap = display.items.find(item => item.id === 'SNAP');
  assert.equal(snap.command, 'SNAP');
  assert.equal(snap.labelKey, 'status.toggle.snap');
  // Router admission is the enable mechanism: all three drafting switches are
  // admitted, and SNAP is a different selector from OSNAP/GRID/ORTHO.
  assert.equal(admitCommandText('SNAP', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('GRID', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('OSNAP', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('ORTHO', { status: loaded }).kind, 'admitted');
  // A typed spacing line is admitted by its base selector; a bad value is refused
  // locally (the host validates it too, and never clamps).
  assert.equal(admitCommandText('SNAPUNIT 5', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('SNAPUNIT 5', { status: loaded }).command, 'SNAPUNIT 5');
  assert.equal(admitCommandText('SNAPUNIT 0', { status: loaded }).kind, 'unsupported');
  // Autocomplete keeps the same split: `SNAP` and `OSNAP` are both supported and
  // are distinct rows.
  const typedSnap = filterCommandSuggestions('SNAP');
  assert.equal(typedSnap.find(suggestion => suggestion.id === 'SNAP').supported, true);
  assert.equal(typedSnap.find(suggestion => suggestion.id === 'OSNAP').supported, true);
  // The ribbon renderer enables every command item the router admits (the same
  // gate GRID/ORTHO use).
  // The gate is per dispatch token: a command takes router admission, a typed
  // standard view takes the CAD-session gate, and nothing is locally enabled.
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(
    ribbon.includes(': item.command ? shell.canCommand(item.command)'),
    'a command ribbon item must be enabled only through router admission (`canCommand`)',
  );
  assert.ok(
    ribbon.includes('item.standardView ? standardViewAvailable(shell, item.standardView)'),
    'a standard-view item must be enabled only through the typed-IPC session gate, per view',
  );
  assert.ok(ribbon.includes('disabled hint={unavailable(t, item, shell)}'), 'an unadmitted item renders disabled with the unsupported hint');
});

// Chrome catalog entries the router does not accept: they stay **visible but
// permanently disabled** (never deleted, never locally enabled). This is the
// audited dead set; a future edit that adds or restores an affordance must move
// its id out of this list.
//
// **Empty as of the `SNAP`/`SNAPUNIT` work**: every remaining drafting aid got a
// real selector.
//  - SNAP left this set: `SNAP` is a real router selector now (grid snap, F9,
//    `CommandId::ToggleSnapGrid`), with the typed `SNAPUNIT` spacing sysvar. It is
//    still a different feature from object snap (`OSNAP`) and from the
//    display-grid toggle (`GRID`), and it must never alias either.
//  - GRID left this set earlier: `GRID` is a real router selector (the display-grid
//    session switch, F7), so it is admitted like `OSNAP`.
//  - ORTHO left this set earlier: `ORTHO` is a real router selector (the orthographic
//    drafting constraint, F8), so it is admitted like `GRID`/`OSNAP`.
// The four measurement kinds (DIST/MEASUREPOLYLINE/MEASUREANGLE/AREA) and the
// fixed zoom steps (ZOOMIN/ZOOMOUT) were fixed: they are router-admitted
// selectors now and moved into HOST_NAMES. `PLINE` is now the polyline **draw**
// selector (a router-admitted `COMMAND_TABLE` entry → `BeginDraw(Polyline)`), so
// it is a real affordance, not reserved. `ANGLE` (not an AutoCAD command) is
// deliberately **not** in this set: it is an unbound name, not a dead
// affordance. `ORBIT` is **gesture-only** (router-admitted, click-disabled
// with an explicit reason) and is asserted separately via GESTURE_ONLY_COMMANDS,
// not lumped into this router-refused set. `PROPERTIES` and `LAYER` are
// **chrome-local**: the command line and ribbon open the docked inspector and the
// docked layers palette without the router (`LAYER` is not a router name at all —
// the layer *operations* are), so they are asserted separately below rather than
// counted as dead affordances.
const ROUTER_REFUSED_AFFORDANCES = [];

test('the command catalog lists exactly the router-refused dead affordances, and ERASE is not one', () => {
  const refused = COMMAND_CATALOG
    .filter(command => !GESTURE_ONLY_COMMANDS.includes(command.id)
      && !isSupportedCommand(command.id))
    .map(command => command.id)
    .sort();
  assert.deepEqual(refused, [...ROUTER_REFUSED_AFFORDANCES].sort());
  for (const id of ROUTER_REFUSED_AFFORDANCES) {
    assert.equal(isSupportedCommand(id), false, id);
    assert.equal(admitCommandText(id, { status: loaded }).kind, 'unsupported', id);
  }
  assert.equal(ROUTER_REFUSED_AFFORDANCES.includes('ERASE'), false, 'ERASE must be reachable');
  // `PROPERTIES` left this set: the chrome answers it locally (docked palette).
  assert.equal(ROUTER_REFUSED_AFFORDANCES.includes('PROPERTIES'), false, 'PROPERTIES is chrome-local');
  assert.equal(isSupportedCommand('PROPERTIES'), true, 'PROPERTIES is admitted by the chrome');
  assert.equal(admitCommandText('PROPERTIES', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('PROPERTIES', { status: null, pending: true }).kind, 'admitted');
  // `LAYER` left this set too: it opens the docked layers palette through the
  // chrome's own selector path, with no router command and no document needed.
  assert.equal(ROUTER_REFUSED_AFFORDANCES.includes('LAYER'), false, 'LAYER is chrome-local');
  assert.equal(isSupportedCommand('LAYER'), true, 'LAYER is admitted by the chrome');
  assert.equal(admitCommandText('LAYER', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('LAYER', { status: null, pending: true }).kind, 'admitted');
  assert.equal(isLocalChromeCommand('layer'), true, 'the selector is case-insensitive');
  // `STYLESMANAGER` opens the read-only Plot Style Table inspector through the
  // chrome's own selector path: it is admitted locally, needs no document and
  // is no longer a router-refused dead affordance (nor a DOCUMENT_SCOPED one).
  assert.equal(ROUTER_REFUSED_AFFORDANCES.includes('STYLESMANAGER'), false, 'STYLESMANAGER is chrome-local');
  assert.equal(isLocalChromeCommand('stylesmanager'), true, 'the selector is case-insensitive');
  assert.equal(isSupportedCommand('STYLESMANAGER'), true, 'STYLESMANAGER is admitted by the chrome');
  assert.equal(admitCommandText('STYLESMANAGER', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('STYLESMANAGER', { status: null, pending: true }).kind, 'admitted');
  // `SHEETSET` opens the read-only Sheet Set (DST) inspector through the
  // chrome's own selector path: it is admitted locally, needs no document and
  // is not a router-refused dead affordance. Only the bare word is local.
  assert.equal(ROUTER_REFUSED_AFFORDANCES.includes('SHEETSET'), false, 'SHEETSET is chrome-local');
  assert.equal(isLocalChromeCommand('sheetset'), true, 'the selector is case-insensitive');
  assert.equal(isSupportedCommand('SHEETSET'), true, 'SHEETSET is admitted by the chrome');
  assert.equal(admitCommandText('SHEETSET', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('SHEETSET', { status: null, pending: true }).kind, 'admitted');
  assert.equal(isLocalChromeCommand('OPENSHEETSET'), false, 'OPENSHEETSET stays a router line');
  assert.equal(isLocalChromeCommand('NEWSHEETSET'), false, 'NEWSHEETSET stays a router line');
  assert.equal(isLocalChromeCommand('SHEETSETHIDE'), false, 'SHEETSETHIDE stays a router line');
  // `RESOURCES` opens the References panel from the status rows, so it is a
  // chrome-local selector too (it sends no second host report). `FONTS` opens the
  // read-only Font Manager and owns its report (`cad_fonts`), never a router line.
  assert.equal(isLocalChromeCommand('resources'), true, 'the selector is case-insensitive');
  assert.equal(isLocalChromeCommand('fonts'), true, 'the selector is case-insensitive');
  assert.deepEqual([...LOCAL_CHROME_COMMANDS].sort(), ['-TOOLBAR', 'ABOUT', 'ADCCLOSE', 'ADCENTER', 'ADCNAVIGATE', 'CLASSICGROUP', 'CLASSICIMAGE', 'CLASSICINSERT', 'CLASSICLAYER', 'CLASSICXREF', 'CLEANSCREENOFF', 'CLEANSCREENON', 'COMMANDLINE', 'COMMANDLINEHIDE', 'DDPTYPE', 'DOMAIN', 'DSETTINGS', 'DYNMODE', 'DYNPROMPT', 'EXTERNALREFERENCES', 'EXTERNALREFERENCESCLOSE', 'FILETAB', 'FILETABCLOSE', 'FONTS', 'HIDEPALETTES', 'LAYER', 'LAYERCLOSE', 'MATBROWSEROPEN', 'MATEDITOROPEN', 'OPTIONS', 'PARAMETERS', 'PARAMETERSCLOSE', 'PERFANALYZER', 'PERFANALYZERCLOSE', 'PMTOGGLE', 'PROPERTIES', 'PROPERTIESCLOSE', 'QCCLOSE', 'QUICKCALC', 'QUICKPROPERTIES', 'QVDRAWING', 'QVDRAWINGCLOSE', 'QVLAYOUT', 'QVLAYOUTCLOSE', 'RESOURCES', 'RIBBON', 'RIBBONCLOSE', 'SHEETSET', 'SHOWPALETTES', 'SQL', 'STYLESMANAGER', 'TOOLBAR', 'TOOLPALETTES', 'TOOLPALETTESCLOSE', 'TPNAVIGATE', 'UPDATETHUMBSNOW', 'WORKSPACE', 'WSSAVE', 'WSSETTINGS', 'XREF']);
  // `PLINE` is now a real (draw) selector, so it is neither reserved nor dead:
  // `ANGLE` (not an AutoCAD command) stays absent from the catalog and refused.
  assert.equal(ROUTER_REFUSED_AFFORDANCES.includes('ANGLE'), false, 'ANGLE');
  assert.equal(COMMAND_CATALOG.some(command => command.id === 'ANGLE'), false, 'ANGLE');
  assert.equal(isSupportedCommand('ANGLE'), false, 'ANGLE');
  assert.equal(isSupportedCommand('PLINE'), true, 'PLINE is a router-admitted draw selector');
  assert.equal(COMMAND_CATALOG.some(command => command.id === 'PLINE'), true, 'PLINE is catalogued');
  // XLINE / RAY (2026-11-01) are the two construction captures: two picks each,
  // one **finite bounded segment** clipped to the model bounds, with the
  // construction type key kept on the entity. They are catalogued directly after
  // ARC, so no shipped row moves, and they are admitted by the same router
  // vocabulary (never as aliases of LINE).
  for (const entry of [
    { id: 'XLINE', labelKey: 'draw.kind.xline', icon: 'xline', group: 'draw' },
    { id: 'RAY', labelKey: 'draw.kind.ray', icon: 'ray', group: 'draw' },
  ]) {
    assert.deepEqual({ ...COMMAND_CATALOG.find(command => command.id === entry.id) }, entry);
    assert.equal(isSupportedCommand(entry.id), true, `${entry.id} is a router-admitted draw selector`);
    assert.equal(admitCommandText(entry.id, { status: loaded }).kind, 'admitted', entry.id);
    assert.equal(ROUTER_REFUSED_AFFORDANCES.includes(entry.id), false, `${entry.id} is reachable`);
  }
  const catalogOrder = COMMAND_CATALOG.map(command => command.id);
  assert.equal(catalogOrder.indexOf('XLINE'), catalogOrder.indexOf('ARC') + 1);
  assert.equal(catalogOrder.indexOf('RAY'), catalogOrder.indexOf('XLINE') + 1);
  assert.ok(catalogOrder.indexOf('RAY') < catalogOrder.indexOf('PLINE'), 'the construction pair still precedes PLINE');
  // BLOCK (2026-11-01) is the block **definition** selector: catalogued in the
  // draw group beside INSERT and admitted by the same router vocabulary, never as
  // an alias of INSERT (which consumes a block that already exists).
  assert.equal(isSupportedCommand('BLOCK'), true, 'BLOCK is a router-admitted draw selector');
  assert.equal(admitCommandText('BLOCK', { status: loaded }).kind, 'admitted');
  assert.deepEqual(
    { ...COMMAND_CATALOG.find(command => command.id === 'BLOCK') },
    { id: 'BLOCK', labelKey: 'draw.kind.blockdefine', icon: 'copy', group: 'draw' },
  );
  assert.equal(ROUTER_REFUSED_AFFORDANCES.includes('BLOCK'), false, 'BLOCK is reachable');
  // PASTEBLOCK (2026-11-01) is the clipboard's "paste as block" selector: one
  // insertion point, an auto-named block plus a reference, clipboard kept. It is
  // catalogued beside the other clipboard selectors and admitted by the router
  // vocabulary, never as an alias of PASTECLIP (a block reference is not loose
  // geometry). `HOST_NAMES` mirrors the Rust lane that adds the selector.
  assert.equal(isSupportedCommand('PASTEBLOCK'), true, 'PASTEBLOCK is a router-admitted clipboard selector');
  assert.equal(admitCommandText('PASTEBLOCK', { status: loaded }).kind, 'admitted');
  assert.deepEqual(
    { ...COMMAND_CATALOG.find(command => command.id === 'PASTEBLOCK') },
    { id: 'PASTEBLOCK', labelKey: 'draw.kind.pasteblock', icon: 'copy', group: 'modify' },
  );
  assert.equal(ROUTER_REFUSED_AFFORDANCES.includes('PASTEBLOCK'), false, 'PASTEBLOCK is reachable');
  // The fixed affordances are no longer dead.
  for (const id of ['DIST', 'MEASUREPOLYLINE', 'MEASUREANGLE', 'AREA', 'ZOOMIN', 'ZOOMOUT']) {
    assert.equal(ROUTER_REFUSED_AFFORDANCES.includes(id), false, id);
    assert.equal(isSupportedCommand(id), true, id);
  }
});

test('the measurement buttons dispatch their own admitted kind selectors', async () => {
  const { readModule } = await import('./helpers.ts');
  const measure = RIBBON_TABS.find(tab => tab.id === 'home');
  const panel = measure.panels.find(candidate => candidate.id === 'utilities');
  assert.ok(panel, 'the Measure tab keeps its measurement panel');
  // Each button dispatches its own selector; none collapses onto
  // `MEASURE`/Distance. The internal ids keep the familiar words, but the
  // **dispatched selectors** are explicit: `PLINE` stays reserved for the P3
  // polyline draw command and `ANGLE` is deliberately unbound. ID (2026-10-26) is
  // the point-coordinate readout, appended as the fifth kind so no shipped button
  // moved. MEASUREGEOM (2026-11-07) is the inquiry router's split button: its
  // parent sends the full typed line, and the six options live in its variants.
  const dispatched = panel.items.map(item => item.command);
  assert.deepEqual(dispatched, [
    'DIST',
    'MEASUREPOLYLINE',
    'MEASUREANGLE',
    'AREA',
    'ID',
    'MEASUREGEOM DISTANCE',
    'STATUS',
  ]);
  const idToSelector = Object.fromEntries(panel.items.map(item => [item.id, item.command]));
  assert.deepEqual(idToSelector, {
    DIST: 'DIST',
    PLINE: 'MEASUREPOLYLINE',
    ANGLE: 'MEASUREANGLE',
    AREA: 'AREA',
    ID: 'ID',
    MEASUREGEOM: 'MEASUREGEOM DISTANCE',
    STATUS: 'STATUS',
  });
  for (const id of dispatched) {
    assert.equal(admitCommandText(id, { status: loaded }).kind, 'admitted', id);
  }
  // The old words are not selectors at all (neither shadows the measurement),
  // except `PLINE`, which is now the polyline **draw** selector: it is admitted
  // but never a measurement selector (it must not collapse onto MEASUREPOLYLINE).
  assert.equal(isSupportedCommand('PLINE'), true, 'PLINE is the draw selector');
  assert.equal(admitCommandText('PLINE', { status: loaded }).kind, 'admitted');
  assert.equal(dispatched.includes('PLINE'), false, 'PLINE is not a measurement selector');
  assert.equal(isSupportedCommand('ANGLE'), false, 'ANGLE');
  assert.equal(admitCommandText('ANGLE', { status: loaded }).kind, 'unsupported', 'ANGLE');
  // Distinct labels: the five measurement kinds, the MEASUREGEOM router and the
  // STATUS report that shares the reference Utilities panel.
  assert.equal(new Set(panel.items.map(item => item.labelKey)).size, 7);
  // The renderer dispatches each selector through the single command funnel.
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes('if (item.command) return shell.runCommand(item.command);'));
});

test('PAN is an admitted router command, not a local action', () => {
  assert.equal(isSupportedCommand('PAN'), true);
  assert.equal(admitCommandText('PAN', { status: loaded }).kind, 'admitted');
  for (const tabId of ['view']) {
    const navigate = RIBBON_TABS.find(tab => tab.id === tabId).panels.find(panel => panel.id === 'navigate');
    const pan = navigate.items.find(item => item.id === 'PAN');
    assert.ok(pan, `${tabId} keeps its PAN affordance`);
    assert.equal(pan.command, 'PAN');
    assert.equal(pan.action, undefined, 'PAN must dispatch through the router');
  }
});

test('ZOOMIN and ZOOMOUT dispatch admitted fixed zoom steps', () => {
  for (const id of ['ZOOMIN', 'ZOOMOUT']) {
    assert.equal(isSupportedCommand(id), true, id);
    assert.equal(admitCommandText(id, { status: loaded }).kind, 'admitted', id);
  }
  const zoomIn = COMMAND_CATALOG.find(command => command.id === 'ZOOMIN');
  const zoomOut = COMMAND_CATALOG.find(command => command.id === 'ZOOMOUT');
  assert.equal(zoomIn.labelKey, 'toolbar.zoom_in');
  assert.equal(zoomOut.labelKey, 'toolbar.zoom_out');
  // The View tab exposes both as router commands.
  const navigate = RIBBON_TABS.find(tab => tab.id === 'view').panels.find(panel => panel.id === 'navigate');
  for (const id of ['ZOOMIN', 'ZOOMOUT']) {
    assert.equal(navigate.items.find(item => item.id === id).command, id);
  }
});

// `PLOT` and `RESETVIEW` are host-implemented router selectors that only lacked
// a chrome entry: `PLOT` is the SVG/PDF output command (the `EXPORT`/`PRINT`
// aliases normalise onto it) and `RESETVIEW` restores the drawing's saved view.
// This test locks the three surfaces they now share with every other entry —
// the display catalog, the loaded vocabulary that actually enables them, and the
// ribbon that offers them — so a display row cannot drift from the host.
test('PLOT and RESETVIEW are catalogued and offered by their tabs', async () => {
  const { readCatalog } = await import('./helpers.ts');
  const plot = COMMAND_CATALOG.find(command => command.id === 'PLOT');
  const reset = COMMAND_CATALOG.find(command => command.id === 'RESETVIEW');
  assert.ok(plot, 'PLOT must be a catalogued display entry');
  assert.ok(reset, 'RESETVIEW must be a catalogued display entry');
  // Catalog ordering: PLOT sits in the file group next to SAVE, RESETVIEW in the
  // view group with the other navigation selectors.
  assert.deepEqual({ ...plot }, { id: 'PLOT', labelKey: 'file.plot', icon: 'save', group: 'file' });
  assert.deepEqual({ ...reset }, { id: 'RESETVIEW', labelKey: 'view.reset', icon: 'view', group: 'view' });
  // `commandCatalog()` is the **host** vocabulary (`cad_commands`), which is what
  // enables a row: both names must be on it, and admission follows from that.
  for (const id of ['PLOT', 'RESETVIEW']) {
    assert.equal(commandCatalog().includes(id), true, `${id} is in the loaded host vocabulary`);
    assert.equal(isSupportedCommand(id), true, id);
    assert.equal(isSupportedCommand(id.toLowerCase()), true, `${id} is case-insensitive`);
    assert.equal(admitCommandText(id, { status: loaded }).kind, 'admitted', id);
    assert.equal(admitCommandText(id.toLowerCase(), { status: loaded }).kind, 'admitted', id);
  }
  // PLOT keeps the same capability gate as its aliases (`canPlot`): with no
  // drawing open the honest sentence is "open a drawing first", never
  // "unsupported". RESETVIEW has no gate, so the same status admits it.
  assert.equal(CAPABILITY_GATES.PLOT, 'canPlot');
  assert.deepEqual(admitCommandText('PLOT', { status: empty }), {
    kind: 'unavailable',
    command: 'PLOT',
    reasonKey: 'plot.no_document',
  });
  assert.equal(CAPABILITY_GATES.RESETVIEW, undefined, 'RESETVIEW has no capability gate');
  assert.equal(unavailableReasonKey('RESETVIEW', { status: loaded }), 'command.unsupported');
  // The ribbon actually offers both selectors (a catalog row nothing renders is
  // not an affordance), each exactly once in its own tab.
  const ids = ribbonCommandIds();
  assert.equal(ids.includes('PLOT'), true, 'PLOT is offered by the File tab');
  assert.equal(ids.includes('RESETVIEW'), true, 'RESETVIEW is offered by the View tab');
  const tabItems = tabId => RIBBON_TABS.find(tab => tab.id === tabId).panels.flatMap(panel => panel.items);
  assert.deepEqual(tabItems('file').filter(item => item.id === 'PLOT').map(item => item.command), ['PLOT']);
  assert.deepEqual(tabItems('view').filter(item => item.id === 'RESETVIEW').map(item => item.command), ['RESETVIEW']);
  // Both are router tokens, never a local action: the renderer's `canCommand`
  // admission stays the only switch (no second, local enable path).
  const resetItem = tabItems('view').find(item => item.id === 'RESETVIEW');
  assert.equal(resetItem.action, undefined, 'RESETVIEW must dispatch through the router');
  // Both label keys resolve in both catalogs — no new copy is invented here.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [id, key] of [['PLOT', 'file.plot'], ['RESETVIEW', 'view.reset']]) {
    assert.equal(typeof zh[key], 'string', `${id}: ${key} (zh-CN)`);
    assert.equal(typeof en[key], 'string', `${id}: ${key} (en)`);
  }
});

test('ORBIT stays visible but gesture-disabled with an explicit orbit reason', async () => {
  const { readModule, readCatalog } = await import('./helpers.ts');
  // The router knows ORBIT, but a click cannot supply yaw/pitch; the chrome
  // disables it with a gesture hint (drag in a 3D view) instead of fabricating
  // an orbit. This is an explicit disable, never a local enable.
  assert.equal(isSupportedCommand('ORBIT'), false);
  assert.equal(admitCommandText('ORBIT', { status: loaded }).kind, 'unsupported');
  assert.deepEqual([...GESTURE_ONLY_COMMANDS], ['ORBIT']);
  assert.equal(unavailableReasonKey('ORBIT'), 'view.orbit.gesture');
  assert.equal(unavailableReasonKey('GRID'), 'command.unsupported');
  // It stays in the ribbon (visible, never silently deleted) as a command.
  const navigate = RIBBON_TABS.find(tab => tab.id === 'view').panels.find(panel => panel.id === 'navigate');
  const orbit = navigate.items.find(item => item.id === 'ORBIT');
  assert.ok(orbit, 'ORBIT must stay visible');
  assert.equal(orbit.command, 'ORBIT');
  assert.equal(orbit.labelKey, 'view.orbit_label');
  // The ribbon renders the explicit reason, and the catalog defines it.
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes('unavailableReasonKey(item.command, { status: shell.status, pending: shell.pending })'), 'the ribbon must use the explicit reason key');
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.equal(typeof en['view.orbit.gesture'], 'string');
  assert.equal(typeof zh['view.orbit.gesture'], 'string');
});
