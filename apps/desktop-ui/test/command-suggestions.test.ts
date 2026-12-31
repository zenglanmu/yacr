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



test('autocomplete prefers prefix matches, then usage, then alphabetical', () => {
  const all = filterCommandSuggestions('');
  assert.ok(all.length > 0);
  const prefix = filterCommandSuggestions('co', { limit: 64 });
  // CONSTRAINTBAR is a prefix match too and sorts before COPY alphabetically;
  // COPY must still be present in the same suggestion list.
  assert.equal(prefix[0].id, 'COLOR');
  assert.ok(prefix.some(suggestion => suggestion.id === 'COPY'));
  // Mid-string search still finds commands that do not start with the needle.
  assert.ok(filterCommandSuggestions('ine', { limit: 64 }).some(suggestion => suggestion.id === 'LINE'));
  const used = filterCommandSuggestions('c', { query: 'c', history: ['CIRCLE', 'CIRCLE'] });
  assert.equal(used[0].id, 'CIRCLE');
  const limited = filterCommandSuggestions('', { limit: 3 });
  assert.equal(limited.length, 3);
  assert.equal('score' in limited[0], false);
  assert.equal('usage' in limited[0], false);
});

test('autocomplete marks supported commands and never injects unknown ids', () => {
  const line = filterCommandSuggestions('LINE');
  assert.equal(line[0].id, 'LINE');
  assert.equal(line.find(suggestion => suggestion.id === 'LINE').supported, true);
  // The polyline/angle measurement selectors are explicit `MEASURE*` names, so
  // they neither shadow the planned P3 `PLINE` draw command nor a vague `ANGLE`.
  const measure = filterCommandSuggestions('MEASURE');
  assert.equal(measure.find(suggestion => suggestion.id === 'MEASUREPOLYLINE').supported, true);
  assert.equal(measure.find(suggestion => suggestion.id === 'MEASUREANGLE').supported, true);
  // `PLINE` is now the polyline **draw** command: it is a real suggestion
  // (catalogued + router-admitted), and it never shadows the explicit
  // `MEASUREPOLYLINE` measurement selector. `ANGLE` (not an AutoCAD command)
  // stays unbound, so it is not a suggestion at all.
  const pline = filterCommandSuggestions('PLINE');
  assert.equal(pline.some(suggestion => suggestion.id === 'PLINE'), true);
  assert.equal(pline.find(suggestion => suggestion.id === 'PLINE').supported, true);
  assert.equal(pline.some(suggestion => suggestion.id === 'MEASUREPOLYLINE'), false);
  assert.equal(filterCommandSuggestions('ANGLE').some(suggestion => suggestion.id === 'ANGLE'), false);
  // A chrome-local palette selector (`LAYER`) is offered as supported even though
  // the router has no such command: the chrome answers the word itself.
  const layer = filterCommandSuggestions('LAYER');
  assert.equal(layer.find(suggestion => suggestion.id === 'LAYER').supported, true);
  const open = filterCommandSuggestions('open');
  // Wave 17-24 adds names that contain OPEN (OPENDWFMARKUP, ...OPEN palettes);
  // the exact/prefix OPEN matches (including the BIM `OPENING` row, the
  // round-10 `OPENINGFREE`/`OPENINGPROFILE` rows and the round-11
  // `OPENINGPROFILESLAB` row) rank first alphabetically, then the mid-string
  // ...OPEN rows; the default limit of 8 cuts after ASSISTANTOPEN.
  assert.deepEqual(open.map(suggestion => suggestion.id), [
    'OPEN', 'OPENDWFMARKUP', 'OPENING', 'OPENINGFREE', 'OPENINGPROFILE',
    'OPENINGPROFILESLAB', 'ACTIVITYINSIGHTSOPEN', 'ASSISTANTOPEN',
  ]);
  assert.equal(open[0].supported, true);
  assert.deepEqual(filterCommandSuggestions('zzz'), []);
  // Before the host answers, every suggestion is unsupported — never "allowed".
  setCommandCatalog([]);
  assert.ok(filterCommandSuggestions('LINE')
    .filter(suggestion => !LOCAL_CHROME_COMMANDS.includes(suggestion.id))
    .every(suggestion => suggestion.supported === false));
  setCommandCatalog(HOST_NAMES);
});

test('default suggestion index highlights an exact match, else the first row', () => {
  const suggestions = [{ id: 'FIT' }, { id: 'FITNESS' }];
  assert.equal(defaultSuggestionIndex(suggestions, 'FITNESS'), 1);
  assert.equal(defaultSuggestionIndex(suggestions, 'FIT'), 0);
  assert.equal(defaultSuggestionIndex(suggestions, ''), 0);
  assert.equal(defaultSuggestionIndex([], ''), -1);
});

test('round-16 BIM selectors are suggested by prefix and marked supported', () => {
  for (const id of ['GLOBALPARAM', 'SECTIONBOX', 'SCOPECROP', 'ROOMTAG']) {
    const rows = filterCommandSuggestions(id);
    const row = rows.find(suggestion => suggestion.id === id);
    assert.ok(row, `${id} is suggested`);
    assert.equal(row.supported, true, `${id} is supported`);
  }
});

test('round-17 BIM selectors are suggested by prefix and marked supported', () => {
  for (const id of ['KEYNOTELEADER', 'SPOTELEVATION']) {
    const rows = filterCommandSuggestions(id);
    const row = rows.find(suggestion => suggestion.id === id);
    assert.ok(row, `${id} is suggested`);
    assert.equal(row.supported, true, `${id} is supported`);
  }
});

test('round-18 BIM selectors are suggested by prefix and marked supported', () => {
  for (const id of ['KEYNOTEKEY', 'SETTYPE', 'SPOTCOORDINATE']) {
    const rows = filterCommandSuggestions(id);
    const row = rows.find(suggestion => suggestion.id === id);
    assert.ok(row, `${id} is suggested`);
    assert.equal(row.supported, true, `${id} is supported`);
  }
});

test('round-19 DETAIL is suggested by prefix and marked supported', () => {
  for (const query of ['DE', 'DETAIL']) {
    const rows = filterCommandSuggestions(query);
    const row = rows.find(suggestion => suggestion.id === 'DETAIL');
    assert.ok(row, `DETAIL is suggested for ${query}`);
    assert.equal(row.supported, true, `DETAIL is supported for ${query}`);
  }
});

test('round-20 AREATAG and SPACETAG are suggested by prefix and marked supported', () => {
  for (const [query, id] of [
    ['AREATAG', 'AREATAG'],
    ['AREA', 'AREATAG'],
    ['AR', 'AREATAG'],
    ['SPACETAG', 'SPACETAG'],
    ['SPAC', 'SPACETAG'],
    ['SP', 'SPACETAG'],
  ]) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === id);
    assert.ok(row, `${id} is suggested for ${query}`);
    assert.equal(row.supported, true, `${id} is supported for ${query}`);
  }
});

test('round-21 SCHEDULEREFRESH is suggested by prefix and marked supported', () => {
  for (const query of ['SCHEDULEREFRESH', 'SCHEDUL', 'SCH']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'SCHEDULEREFRESH');
    assert.ok(row, `SCHEDULEREFRESH is suggested for ${query}`);
    assert.equal(row.supported, true, `SCHEDULEREFRESH is supported for ${query}`);
  }
});

test('round-22 LEGENDREFRESH is suggested by prefix and marked supported', () => {
  for (const query of ['LEGENDREFRESH', 'LEGENDR', 'LEG']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'LEGENDREFRESH');
    assert.ok(row, `LEGENDREFRESH is suggested for ${query}`);
    assert.equal(row.supported, true, `LEGENDREFRESH is supported for ${query}`);
  }
});

test('round-23 FAMILYTYPE is suggested by prefix and marked supported', () => {
  for (const query of ['FAMILYTYPE', 'FAMILY', 'FAM']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'FAMILYTYPE');
    assert.ok(row, `FAMILYTYPE is suggested for ${query}`);
    assert.equal(row.supported, true, `FAMILYTYPE is supported for ${query}`);
  }
});

test('round-25 PROJECTINFO is suggested by prefix and marked supported', () => {
  for (const query of ['PROJECTINFO', 'PROJECTINF', 'PRO', 'PROJECT']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'PROJECTINFO');
    assert.ok(row, `PROJECTINFO is suggested for ${query}`);
    assert.equal(row.supported, true, `PROJECTINFO is supported for ${query}`);
  }
});

test('round-26 ASSEMBLY is suggested by prefix and marked supported', () => {
  for (const query of ['ASSEMBLY', 'ASSEMBL', 'ASS']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'ASSEMBLY');
    assert.ok(row, `ASSEMBLY is suggested for ${query}`);
    assert.equal(row.supported, true, `ASSEMBLY is supported for ${query}`);
  }
});

test('round-27 ASSEMBLYDELETE and ASSEMBLYLIST are suggested by prefix and marked supported', () => {
  for (const query of ['ASSEMBLYDELETE', 'ASSEMBLYDEL', 'ASSEMBLY', 'ASSEMBL', 'ASS']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'ASSEMBLYDELETE');
    assert.ok(row, `ASSEMBLYDELETE is suggested for ${query}`);
    assert.equal(row.supported, true, `ASSEMBLYDELETE is supported for ${query}`);
  }
  for (const query of ['ASSEMBLYLIST', 'ASSEMBLYL', 'ASSEMBLY', 'ASSEMBL', 'ASS']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'ASSEMBLYLIST');
    assert.ok(row, `ASSEMBLYLIST is suggested for ${query}`);
    assert.equal(row.supported, true, `ASSEMBLYLIST is supported for ${query}`);
  }
});

test('round-28 ASSEMBLYRENAME is suggested by prefix and marked supported', () => {
  for (const query of ['ASSEMBLYRENAME', 'ASSEMBLYREN', 'ASSEMBLYR', 'ASSEMBLY', 'ASSEMBL', 'ASS']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'ASSEMBLYRENAME');
    assert.ok(row, `ASSEMBLYRENAME is suggested for ${query}`);
    assert.equal(row.supported, true, `ASSEMBLYRENAME is supported for ${query}`);
  }
});

test('round-31 MULLION is suggested by the MUL prefix and marked supported', () => {
  for (const query of ['MULLION', 'MULLIO', 'MULLI', 'MULL', 'MUL']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'MULLION');
    assert.ok(row, `MULLION is suggested for ${query}`);
    assert.equal(row.supported, true, `MULLION is supported for ${query}`);
  }
});

test('round-36 MULLIONH is suggested by the MULLIONH prefix and marked supported', () => {
  for (const query of ['MULLIONH', 'MULLION', 'MULLIO', 'MULLI', 'MULL', 'MUL']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'MULLIONH');
    assert.ok(row, `MULLIONH is suggested for ${query}`);
    assert.equal(row.supported, true, `MULLIONH is supported for ${query}`);
  }
});

test('round-45 CURTAINGRID is suggested by the CUR/CURTAIN prefixes and marked supported', () => {
  for (const query of ['CURTAINGRID', 'CURTAINGRI', 'CURTAING', 'CURTAIN', 'CURT', 'CUR']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'CURTAINGRID');
    assert.ok(row, `CURTAINGRID is suggested for ${query}`);
    assert.equal(row.supported, true, `CURTAINGRID is supported for ${query}`);
  }
});

test('round-52 ASSEMBLYVIEW is suggested by the ASSEMBLY prefixes and marked supported', () => {
  for (const query of ['ASSEMBLYVIEW', 'ASSEMBLYVIE', 'ASSEMBLYVI', 'ASSEMBLYV', 'ASSEMBLY', 'ASSEMBL']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'ASSEMBLYVIEW');
    assert.ok(row, `ASSEMBLYVIEW is suggested for ${query}`);
    assert.equal(row.supported, true, `ASSEMBLYVIEW is supported for ${query}`);
  }
});

test('history cursor walks older entries then returns to the draft', () => {
  const history = ['OPEN', 'FIT', 'LINE'];
  let index = null;
  index = stepHistoryCursor(history, index, -1);
  assert.equal(index, 2);
  assert.equal(historyText(history, index, ''), 'LINE');
  index = stepHistoryCursor(history, index, -1);
  assert.equal(index, 1);
  index = stepHistoryCursor(history, index, 1);
  assert.equal(index, 2);
  index = stepHistoryCursor(history, index, 1);
  assert.equal(index, null);
  assert.equal(historyText(history, index, 'draft'), 'draft');
  assert.equal(stepHistoryCursor([], null, -1), null);
  index = stepHistoryCursor(history, 0, -1);
  assert.equal(index, 0);
});

test('command history is bounded and drops adjacent duplicates', () => {
  // The string-shaped history is gone: the log lives in `commands/command-history.ts`
  // and this is its command-only projection (see `test/command-history.test.ts`
  // for the record itself, errors included).
  assert.deepEqual(commandOnly(appendCommand([], 'OPEN')), ['OPEN']);
  assert.deepEqual(commandOnly(appendCommand(appendCommand([], 'OPEN'), 'OPEN')), ['OPEN']);
  assert.deepEqual(commandOnly(appendCommand(appendCommand([], 'OPEN'), '  ')), ['OPEN']);
  let log = [];
  for (const id of ['A', 'B', 'C', 'D']) log = appendCommand(log, id, 2);
  assert.deepEqual(commandOnly(log), ['C', 'D']);
});

test('admission mirrors cad_command: unsupported never reaches IPC, capability gates apply', () => {
  assert.equal(admitCommandText('', { status: loaded }).kind, 'empty');
  // Interactive tools the router accepts are admitted; unknown names are not.
  assert.equal(admitCommandText('LINE', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('CONFIRM', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('NOT_A_COMMAND', { status: loaded }).kind, 'unsupported');
  assert.equal(admitCommandText('OPEN', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('open', { pending: true, status: loaded }).kind, 'unavailable');
  assert.equal(admitCommandText('OPEN', { status: { ...loaded, loading: true } }).kind, 'unavailable');
  assert.equal(admitCommandText('OPEN', { status: { ...loaded, canOpen: false } }).kind, 'unavailable');
  assert.equal(admitCommandText('FIT', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('FIT', { status: empty }).kind, 'unavailable');
  assert.equal(admitCommandText('FIT', { status: null }).kind, 'unavailable');
});

test('FIT needs the refit capability, not an entity count the carrier may not have', () => {
  // The browser/Android carrier releases the imported database, so it reports
  // `entityCount: null` honestly; its `canFit` is the answer to "can a refit run".
  const wasmCarrier = { ...loaded, entityCount: null, canFit: true };
  assert.equal(admitCommandText('FIT', { status: wasmCarrier }).kind, 'admitted');
  // Without the capability or without a drawing it stays refused.
  assert.equal(admitCommandText('FIT', { status: { ...wasmCarrier, canFit: false } }).kind, 'unavailable');
  assert.equal(admitCommandText('FIT', { status: { ...wasmCarrier, documentLabel: null } }).kind, 'unavailable');
});

test('Enter and Escape drive the active tool, but never while typing or without a tool', () => {
  assert.equal(toolCommandForKey('Enter', { toolActive: true }), 'CONFIRM');
  assert.equal(toolCommandForKey('Escape', { toolActive: true }), 'CANCEL');
  // A field owns its keys (the command line handles its own Enter).
  assert.equal(toolCommandForKey('Enter', { toolActive: true, typing: true }), null);
  assert.equal(toolCommandForKey('Escape', { toolActive: true, typing: true }), null);
  // IME composition and auto-repeat are not confirm/cancel.
  assert.equal(toolCommandForKey('Enter', { toolActive: true, composing: true }), null);
  assert.equal(toolCommandForKey('Enter', { toolActive: true, repeat: true }), null);
  // No active tool: Escape must not send CANCEL (it keeps closing panels).
  assert.equal(toolCommandForKey('Escape', { toolActive: false }), null);
  assert.equal(toolCommandForKey('Enter', { toolActive: false }), null);
  // Unrelated keys are never intercepted.
  assert.equal(toolCommandForKey('F2', { toolActive: true }), null);
  assert.equal(toolCommandForKey('a', { toolActive: true }), null);
});

test('an armed grip drag makes Escape cancel it and enables no other tool-only key', () => {
  // A grip drag is **not** a tool: `cad_status.tool` stays `null` while it is
  // armed, so the drag flag is the only thing that can route Escape to the host.
  assert.equal(toolCommandForKey('Escape', { gripDragActive: true }), 'CANCEL');
  assert.equal(toolCommandForKey('Escape', { toolActive: false, gripDragActive: true }), 'CANCEL');
  // Enter must stay tool-only: confirming a capture that does not exist would
  // dispatch a `CONFIRM` the host could only refuse.
  assert.equal(toolCommandForKey('Enter', { gripDragActive: true }), null);
  assert.equal(toolCommandForKey('Enter', { toolActive: false, gripDragActive: true }), null);
  // A drag does not widen any other key either.
  for (const key of ['F2', 'F3', 'F7', 'F8', 'F9', 'a', ' ', 'ArrowDown']) {
    assert.equal(toolCommandForKey(key, { gripDragActive: true }), null, key);
  }
  // The existing gates still apply to the drag case: a field, an IME
  // composition and an auto-repeat own their keys.
  assert.equal(toolCommandForKey('Escape', { gripDragActive: true, typing: true }), null);
  assert.equal(toolCommandForKey('Escape', { gripDragActive: true, composing: true }), null);
  assert.equal(toolCommandForKey('Escape', { gripDragActive: true, repeat: true }), null);
  // Idle (no tool, no drag) keeps Escape's panel-closing behaviour: no CANCEL.
  assert.equal(toolCommandForKey('Escape', { toolActive: false, gripDragActive: false }), null);
  // A tool and a drag together are still one CANCEL, never two commands.
  assert.equal(toolCommandForKey('Escape', { toolActive: true, gripDragActive: true }), 'CANCEL');
});

test('a host tool selector maps to its catalog key', () => {
  assert.equal(toolLabelKey('draw.line'), 'tool.draw.line');
  assert.equal(toolLabelKey('draw.xline'), 'tool.draw.xline');
  assert.equal(toolLabelKey('draw.ray'), 'tool.draw.ray');
  // The circle definition modes report their own machine keys, so the chip names
  // the mode rather than the plain "Circle" the bare command shows.
  assert.equal(toolLabelKey('draw.circle2p'), 'tool.draw.circle2p');
  assert.equal(toolLabelKey('draw.circle3p'), 'tool.draw.circle3p');
  assert.equal(toolLabelKey('draw.circlediameter'), 'tool.draw.circlediameter');
  assert.equal(toolLabelKey('  draw.circlediameter '), 'tool.draw.circlediameter');
  assert.equal(toolLabelKey('measure.distance'), 'tool.measure.distance');
  assert.equal(toolLabelKey('  draw.arc '), 'tool.draw.arc');
  assert.equal(toolLabelKey(''), null);
  assert.equal(toolLabelKey(null), null);
  assert.equal(toolLabelKey(undefined), null);
});

test('every ribbon command id and label key exists in the shared catalog', async () => {
  const { readCatalog } = await import('./helpers.ts');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const ids = ribbonCommandIds();
  assert.ok(ids.length >= 15, `ribbon should reference many commands, saw ${ids.length}`);
  const known = new Set(COMMAND_CATALOG.map(command => command.id));
  // The clipboard family COPYCLIP/CUTCLIP/PASTECLIP is host router vocabulary
  // with no COMMAND_CATALOG row (the same deliberate split as the contextual
  // clipboard menus); the Home > Clipboard panel still offers them as real
  // selectors, so admission — not a catalog row — is their authority.
  const hostOnly = new Set(['COPYCLIP', 'CUTCLIP', 'PASTECLIP']);
  for (const id of ids) {
    if (known.has(id)) continue;
    if (hostOnly.has(id)) {
      assert.ok(HOST_NAMES.includes(id), `${id} must be in the host router vocabulary`);
      continue;
    }
    // The one other class a ribbon token may belong to is an **argument form**
    // (`ZOOM WINDOW`, `ZOOM PREVIOUS`): the host advertises only the base
    // selector (`ZOOM`), so there is deliberately **no catalog row** and no
    // vocabulary entry for the word — a row here would be the second name list
    // the command line must not have. Its authority is the argument table, which
    // `splitCommandText` + `ARGUMENT_COMMANDS` is what this asserts.
    const split = splitCommandText(id);
    assert.notEqual(split.argument, null, `ribbon command ${id} is not in the catalog and carries no argument`);
    const spec = ARGUMENT_COMMANDS[split.name];
    assert.ok(spec, `${id}: ${split.name} takes no typed argument`);
    assert.equal(spec.parse(split.argument), true, `${id}: the argument table refuses ${split.argument}`);
  }
  for (const tab of RIBBON_TABS) {
    assert.equal(typeof zh[tab.labelKey], 'string', tab.labelKey);
    for (const panel of tab.panels) {
      assert.equal(typeof zh[panel.titleKey], 'string', panel.titleKey);
      assert.equal(typeof en[panel.titleKey], 'string', panel.titleKey);
      for (const item of panel.items) {
        assert.equal(typeof zh[item.labelKey], 'string', item.labelKey);
        assert.equal(typeof en[item.labelKey], 'string', item.labelKey);
        // A payload-carrying standard view must never also be a `command`: the
        // name-only funnel would refuse it, so the button would lie about its lane.
        if (item.standardView) assert.equal(item.command, undefined, item.id);
        for (const variant of item.variants ?? []) {
          assert.equal(typeof zh[variant.labelKey], 'string', variant.labelKey);
          assert.equal(typeof en[variant.labelKey], 'string', variant.labelKey);
        }
      }
    }
  }
  assert.equal(ribbonTab('nope').id, 'home');
});

// The chrome-local selectors are the one place where typing a word reaches no
// router command at all. This test enumerates the set so a new local selector has
// to be added deliberately (with its dispatch path) rather than by accident.
test('every chrome-local selector is admitted without the host vocabulary and has a dispatch path', async () => {
  const { readModule } = await import('./helpers.ts');
  // The set, in one place: PROPERTIES opens the docked inspector, LAYER opens the
  // docked layers palette, FONTS opens the read-only Font Manager, RESOURCES
  // opens the References panel, ABOUT opens the existing About dialog,
  // CLEANSCREENON sets the chrome's clean-screen state, CLEANSCREENOFF clears
  // that same state, PROPERTIESCLOSE closes the properties window and LAYERCLOSE
  // closes the layers palette. All nine are answered by the chrome before the
  // router and none needs a document.
  assert.deepEqual([...LOCAL_CHROME_COMMANDS].sort(), ['-TOOLBAR', 'ABOUT', 'ADCCLOSE', 'ADCENTER', 'ADCNAVIGATE', 'CLASSICGROUP', 'CLASSICIMAGE', 'CLASSICINSERT', 'CLASSICLAYER', 'CLASSICXREF', 'CLEANSCREENOFF', 'CLEANSCREENON', 'COMMANDLINE', 'COMMANDLINEHIDE', 'DDPTYPE', 'DOMAIN', 'DSETTINGS', 'DYNMODE', 'DYNPROMPT', 'EXTERNALREFERENCES', 'EXTERNALREFERENCESCLOSE', 'FILETAB', 'FILETABCLOSE', 'FONTS', 'HIDEPALETTES', 'LAYER', 'LAYERCLOSE', 'MATBROWSEROPEN', 'MATEDITOROPEN', 'OPTIONS', 'PARAMETERS', 'PARAMETERSCLOSE', 'PERFANALYZER', 'PERFANALYZERCLOSE', 'PMTOGGLE', 'PROPERTIES', 'PROPERTIESCLOSE', 'QCCLOSE', 'QUICKCALC', 'QUICKPROPERTIES', 'QVDRAWING', 'QVDRAWINGCLOSE', 'QVLAYOUT', 'QVLAYOUTCLOSE', 'RESOURCES', 'RIBBON', 'RIBBONCLOSE', 'SHEETSET', 'SHOWPALETTES', 'SQL', 'STYLESMANAGER', 'TOOLBAR', 'TOOLPALETTES', 'TOOLPALETTESCLOSE', 'TPNAVIGATE', 'UPDATETHUMBSNOW', 'WORKSPACE', 'WSSAVE', 'WSSETTINGS', 'XREF']);
  for (const id of LOCAL_CHROME_COMMANDS) {
    assert.equal(isLocalChromeCommand(id), true, id);
    assert.equal(isLocalChromeCommand(id.toLowerCase()), true, id);
    assert.equal(isSupportedCommand(id), true, id);
    assert.equal(admitCommandText(id, { status: null }).kind, 'admitted', id);
    assert.equal(admitCommandText(id, { status: null, pending: true }).kind, 'admitted', id);
    assert.equal(admitCommandText(id, { status: empty }).kind, 'admitted', id);
    // The router vocabulary is irrelevant: an empty catalog changes nothing.
    setCommandCatalog([]);
    assert.equal(admitCommandText(id, { status: loaded }).kind, 'admitted', id);
    setCommandCatalog(HOST_NAMES);
  }
  // A name that looks similar but is not in the set is never admitted locally.
  assert.equal(isLocalChromeCommand('LAYERS'), false);
  assert.equal(LOCAL_CHROME_COMMANDS.includes('LAYERSTATE'), false);
  // The app answers each selector in the command funnel, before the in-flight
  // guard, and never forwards the text to `cad_command`. The table itself lives in
  // `commands/local-selectors.ts`, so this suite reads both modules.
  // The interceptor and the in-flight guard live in the command funnel seam.
  const app = await readModule('shell/use-command-funnel.ts');
  const selectors = await readModule('commands/local-selectors.ts');
  const guard = app.indexOf('submitting.current = true');
  assert.ok(
    app.includes('if (runLocalSelector(text, options.fromInput === true)) return;'),
    'the one local-selector interceptor runs in the submit path',
  );
  assert.ok(app.indexOf('runLocalSelector(text') < guard, 'it must run before the in-flight guard');
  for (const call of ['isOptionsCommand(text)', 'isResourcesCommand(text)', 'isPropertiesCommand(text)', 'isLayersCommand(text)', 'isFontsCommand(text)', 'isAboutCommand(text)', 'isCleanScreenOnCommand(text)', 'isCleanScreenOffCommand(text)', 'isPropertiesCloseCommand(text)', 'isLayerCloseCommand(text)']) {
    assert.ok(selectors.includes(call), `${call} must be resolved by the local-selector table`);
  }
});

test('the QAT undo/redo buttons dispatch real commands, gated by admission only', async () => {
  const { readModule } = await import('./helpers.ts');
  const titlebar = await readModule('components/QuickAccessToolbar.tsx');
  // A tokenless QAT entry renders permanently disabled, so both history buttons
  // must carry a real `runCommand` action — the same funnel the command line uses.
  for (const id of ['UNDO', 'REDO']) {
    assert.ok(
      titlebar.includes(`action: () => shell.runCommand('${id}')`),
      `the QAT ${id} entry must dispatch through shell.runCommand`,
    );
    assert.equal(COMMAND_CATALOG.some(entry => entry.id === id), true, `${id} is a catalogued command`);
    assert.equal(isSupportedCommand(id), true, `${id} is a router command`);
  }
  // Availability is the shared admission, never a second local gate: the renderer
  // asks `shell.canCommand(id)` for every QAT entry and nothing else.
  assert.ok(titlebar.includes('const enabled = Boolean(item.action) && shell.canCommand(item.id);'));
  assert.equal(titlebar.includes("item.id === 'UNDO'"), false, 'no per-button local gate');
  // Both are admitted with a drawing open and (like the command line) still
  // accepted with none: they touch no document-scoped capability.
  for (const id of ['UNDO', 'REDO']) {
    assert.equal(admitCommandText(id, { status: loaded }).kind, 'admitted', id);
    assert.equal(admitCommandText(id, { status: empty }).kind, 'admitted', id);
    assert.equal(unavailableReasonKey(id, { status: loaded }), 'command.unsupported', `${id} has no special reason`);
  }
  // An empty host vocabulary is the one honest disable: the router does not know
  // the name yet, and the tooltip says so with the shared reason key.
  setCommandCatalog([]);
  assert.equal(admitCommandText('UNDO', { status: loaded }).kind, 'unsupported');
  assert.ok(titlebar.includes('unavailableReasonKey(item.id, { status: shell.status, pending: shell.pending, domain })'));
  setCommandCatalog(HOST_NAMES);
});
