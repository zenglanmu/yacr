// The Plot dialog's `Page setup` group against the drawing's **named library**
// (`cad_page_setups`) and the `PAGESETUP SAVE|RENAME|DELETE` frontend admission.
//
// Three contracts are pinned here:
//
// 1. the three named-library forms are *locally admitted* (they used to be
//    refused by `argument-command-predicates.ts` before reaching the host), while
//    the record form (`PAGESETUP <layout> <paper> …`) keeps its own grammar and a
//    quoted `"SAVE"` stays a layout name;
// 2. the Plot dialog's list is the **real** library: `<None>` plus the drawing's
//    entries, unavailable ≠ empty, a stale selection degrades to `<None>`, and
//    selecting an entry only *loads* values — the write stays the ordinary
//    `PAGESETUP <layout> <paper> …` line on Apply to Layout / OK;
// 3. `Add...` is one real `PAGESETUP SAVE <name> <layout>` for the current
//    layout, and the Page Setup Manager keeps reading/writing the same store.
//
// The Plot dialog's own record write still authors the layout freely and drops
// its named-setup binding (the selection resets after a write, see
// `PlotDialogModel.pageSetupName`); the Manager's named `Set Current` is the
// binding form (`PAGESETUP APPLY`), pinned in `page-setup-binding.test.ts`.
import test from 'node:test';
import assert from 'node:assert/strict';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import {
  plotApplyCommand,
  plotDialogModel,
  plotPageSetupDraft,
  plotPageSetupModel,
  plotPageSetupSaveCommand,
} from '../src/cad/plot-dialog.ts';
import {
  PLOT_PAPER_STORED_VALUE,
  plotPaperSelectState,
} from '../src/cad/plot-paper-catalog.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

const PAPER_A4 = {
  name: 'ISO A4', width: 210, height: 297,
  scaleNumerator: 1, scaleDenominator: 1, rotation: 0, provenance: 'default',
};
const DOC_STATUS = {
  documentLabel: 'fixture.dwg', loading: false,
  layouts: [{ id: 1, name: 'Sheet1', supported: true, reason: null, viewportCount: 1, paper: PAPER_A4 }],
  activeSpace: { kind: 'paper', id: 1 },
};

const ENTRY_A3 = {
  name: 'Plot A3',
  paperName: 'ISO A3 (420.00 x 297.00 MM)',
  width: 420, height: 297,
  marginLeft: 5, marginBottom: 5, marginRight: 5, marginTop: 5,
  rotation: 90, scaleNumerator: 1, scaleDenominator: 2,
  plotType: 'extents', paperUnits: 'mm',
};
const ENTRY_B5 = {
  ...ENTRY_A3, name: 'Draft B5', width: 182, height: 257, rotation: 0,
  scaleNumerator: 2, scaleDenominator: 1,
};
const LIBRARY = { setups: [ENTRY_A3, ENTRY_B5], cap: 32 };

test('PAGESETUP admits SAVE / RENAME / DELETE as well as the record form', () => {
  const parse = ARGUMENT_COMMANDS.PAGESETUP.parse;
  const dash = ARGUMENT_COMMANDS['-PAGESETUP'].parse;

  // The three named-library forms (`crates/cad-ui-core/src/session/commands/
  // layout/layout_selector.rs` `parse_page_setup_library_argument`).
  for (const text of [
    'SAVE Plot A3',
    'SAVE "Plot A3" Sheet1',
    'SAVE "Plot A3" "Sheet One"',
    'save Plot "Sheet One"',
    'RENAME Old New',
    'RENAME "Old Name" New',
    'DELETE Plot',
    'DELETE "Plot A3"',
    'APPLY "Plot A3" Sheet1',
    'apply Plot Sheet1',
    'APPLY "Plot A3" "Sheet One"',
    'MODIFY "Plot A3" "ISO A4" 210 297',
    'MODIFY Plot A3 420 297 1:2 90',
    'modify "Plot A3" "ISO A4 (210.00 x 297.00 MM)" 210 297 1:1 0',
  ]) {
    assert.equal(parse(text), true, text);
    assert.equal(dash(text), true, `-PAGESETUP ${text}`);
  }
  // A verb without its names, an extra token or an unclosed quote is refused
  // locally instead of being sent half-parsed.
  for (const text of [
    'SAVE', 'SAVE Plot', 'SAVE Plot A3 extra', 'SAVE "Plot A3',
    'RENAME', 'RENAME Old', 'RENAME A B C', 'RENAME "Old B',
    'DELETE', 'DELETE A B', 'DELETE "A B', 'DELETE ""',
    'APPLY', 'APPLY Plot', 'APPLY A B C', 'APPLY "Plot A3',
    'MODIFY', 'MODIFY Plot', 'MODIFY Plot A3', 'MODIFY Plot A3 210',
    'MODIFY Plot A3 0 297', 'MODIFY Plot A3 210 297 1:1 90 extra',
    'MODIFY Plot A3 210 297 45',
  ]) {
    assert.equal(parse(text), false, text);
  }
  // The record form is unchanged, and a layout literally named `SAVE` is still
  // addressable by quoting it — the host's own "quote it" boundary.
  for (const text of [
    'Sheet1 A4 210 297',
    'SheetOne A4 210 297 1:2',
    'SheetOne A4 210 297 1:2 90',
    'SheetOne A4 210 297 1:2 180',
    'SheetOne A4 210 297 270',
    '"Sheet One" "ISO A4" 210 297 1:2 90',
    '"SAVE" "ISO A4" 210 297',
    'SheetOne A4 210 297 AREA extents',
    'SheetOne A4 210 297 1:2 90 AREA display',
    'SheetOne A4 210 297 area layout',
    'SheetOne A4 210 297 90 AREA limits',
  ]) {
    assert.equal(parse(text), true, text);
  }
  for (const text of [
    'Sheet1 A4 0 297', 'SheetOne A4 210 297 45', 'SheetOne A4 210', '"" A4 210 297',
    'SheetOne A4 210 297 AREA', 'SheetOne A4 210 297 AREA nope',
    'SheetOne A4 210 297 AREA extents AREA layout',
    'SheetOne A4 210 297 AREA extents 90',
    'MODIFY Plot A3 210 297 AREA extents',
  ]) {
    assert.equal(parse(text), false, text);
  }
});

test('the admitted library lines really reach the host funnel as admitted', () => {
  for (const text of [
    'PAGESETUP SAVE "Plot A3" Sheet1',
    'PAGESETUP APPLY "Plot A3" Sheet1',
    'PAGESETUP MODIFY "Plot A3" "ISO A4" 210 297 1:1 0',
    'PAGESETUP RENAME Old New',
    'PAGESETUP DELETE "Plot A3"',
    'PAGESETUP Sheet1 "ISO A4" 210 297 1:1 0',
    'PAGESETUP Sheet1 "ISO A4" 210 297 1:1 180',
    'PAGESETUP Sheet1 "ISO A4" 210 297 1:1 270',
    'PAGESETUP Sheet1 "ISO A4" 210 297 1:1 0 AREA extents',
    '-PAGESETUP Sheet1 "ISO A4" 210 297 AREA display',
  ]) {
    assert.equal(admitCommandText(text, { status: DOC_STATUS }).kind, 'admitted', text);
  }
  // Malformed lines stay local refusals (never an IPC round trip).
  for (const text of [
    'PAGESETUP SAVE', 'PAGESETUP SAVE A', 'PAGESETUP BOGUS A B', 'PAGESETUP DELETE A B',
    'PAGESETUP APPLY', 'PAGESETUP MODIFY A B',
  ]) {
    assert.deepEqual(admitCommandText(text, { status: DOC_STATUS }), {
      kind: 'unsupported', command: text.toUpperCase(), reasonKey: 'command.unsupported',
    }, text);
  }
});

test('the Plot Page setup list is the real library, not an invented one', () => {
  const model = plotDialogModel(DOC_STATUS);

  // Before the read answers (or when the carrier has no lane) the list is
  // disabled with a reason — never an empty list that reads as "none stored".
  const pending = plotPageSetupModel(model, null);
  assert.equal(pending.available, false);
  assert.equal(pending.pendingKey, 'plot_dialog.page_setup.unavailable');
  assert.equal(pending.selectPendingKey, 'plot_dialog.page_setup.unavailable');
  assert.equal(pending.selectEnabled, false);
  assert.equal(pending.emptyKey, null);
  assert.equal(pending.selected, '');
  assert.equal(pending.entry, null);
  assert.deepEqual(pending.options.map(option => option.value), ['']);
  assert.equal(pending.options[0].labelKey, 'plot_dialog.value.page_setup_none');
  assert.equal(pending.options[0].entry, null);

  // An answer with no rows is a real empty library: `<None>` only, with its own
  // "this drawing stores none" sentence.
  const empty = plotPageSetupModel(model, { setups: [], cap: 32 });
  assert.equal(empty.available, true);
  assert.equal(empty.pendingKey, null);
  assert.equal(empty.emptyKey, 'plot_dialog.page_setup.empty');
  assert.equal(empty.selectEnabled, false);
  assert.deepEqual(empty.options.map(option => option.value), ['']);

  // `<None>` first, then the host's save order.
  const loaded = plotPageSetupModel(model, LIBRARY);
  assert.deepEqual(loaded.options.map(option => option.value), ['', 'Plot A3', 'Draft B5']);
  assert.equal(loaded.options[1].label, 'Plot A3');
  assert.equal(loaded.options[1].entry.name, 'Plot A3');
  assert.equal(loaded.emptyKey, null);
  assert.equal(loaded.selectEnabled, true);
  assert.equal(loaded.selectPendingKey, null);
  assert.equal(loaded.add.enabled, true);
  assert.equal(loaded.add.pendingKey, null);

  // A selection resolves the entry (exact first, then the one
  // case-insensitive match) and reports its stored values.
  const selected = plotPageSetupModel(model, LIBRARY, 'plot a3');
  assert.equal(selected.selected, 'Plot A3');
  assert.equal(selected.label, 'ISO A3 (420.00 x 297.00 MM) (420 x 297 mm) 1:2 90°');
  // A stale name (renamed/deleted behind this dialog's back) is `<None>`, never
  // a name the drawing no longer stores.
  const stale = plotPageSetupModel(model, LIBRARY, 'Gone');
  assert.equal(stale.selected, '');
  assert.equal(stale.entry, null);
  assert.equal(stale.label, null);

  // No editable target: the list names why it cannot load values, and `Add...`
  // needs a reported page setup on the current layout tab.
  const modelSpace = plotDialogModel({ ...DOC_STATUS, activeSpace: { kind: 'model' } });
  const modelSpaceSetup = plotPageSetupModel(modelSpace, LIBRARY);
  assert.equal(modelSpaceSetup.selectEnabled, false);
  assert.equal(modelSpaceSetup.selectPendingKey, 'plot_dialog.pending.no_page_setup');
  assert.equal(modelSpaceSetup.add.enabled, false, 'no layout is current, so nothing is captured');
  assert.equal(modelSpaceSetup.add.pendingKey, 'plot_dialog.page_setup.add_pending');
  const noPaper = plotDialogModel({
    ...DOC_STATUS,
    layouts: [{ id: 1, name: 'Sheet1', supported: true, reason: null, viewportCount: 1, paper: null }],
  });
  assert.equal(plotPageSetupModel(noPaper, LIBRARY).selectEnabled, false);
  const noDocument = plotPageSetupModel(plotDialogModel(null), LIBRARY);
  assert.equal(noDocument.selectEnabled, false);
  assert.equal(noDocument.add.enabled, false);
  assert.equal(noDocument.add.pendingKey, 'plot_dialog.page_setup.add_pending');
});

test('selecting an entry loads its values; the write is the ordinary record line', () => {
  const model = plotDialogModel(DOC_STATUS);
  const setup = plotPageSetupModel(model, LIBRARY, 'Plot A3');
  const draft = plotPageSetupDraft(setup.entry);
  assert.deepEqual(draft, {
    paperName: 'ISO A3 (420.00 x 297.00 MM)',
    width: '420', height: '297', scale: '1:2', rotation: '90',
  });
  // Loading is not writing: the draft becomes the real `PAGESETUP` record write
  // of the **current layout**, whose names are quoted for their spaces.
  const apply = plotApplyCommand(model, draft);
  assert.equal(apply, 'PAGESETUP Sheet1 "ISO A3 (420.00 x 297.00 MM)" 420 297 1:2 90');
  assert.equal(admitCommandText(apply, { status: DOC_STATUS }).kind, 'admitted');
  // The loaded entry's printed paper name/dimensions are not a catalog match:
  // the Paper size select keeps them as the stored extra option and the three
  // fields, so loading a library entry never reshapes the paper.
  const paperChoice = plotPaperSelectState({
    name: draft.paperName, width: draft.width, height: draft.height,
  }, 'Custom...');
  assert.equal(paperChoice.match, null);
  assert.equal(paperChoice.selected, PLOT_PAPER_STORED_VALUE);
  assert.equal(paperChoice.showInputs, true);
  assert.equal(
    paperChoice.options.find(option => option.value === PLOT_PAPER_STORED_VALUE)?.label,
    'ISO A3 (420.00 x 297.00 MM) (420.00 x 297.00 MM)',
  );
  // A library entry stored with an upside-down turn loads and writes the exact
  // 180°/270° quarter turn through the same record line.
  const turned = { ...ENTRY_A3, name: 'Upside Down', rotation: 270 };
  const turnedSetup = plotPageSetupModel(model, { setups: [turned], cap: 32 }, 'Upside Down');
  const turnedDraft = plotPageSetupDraft(turnedSetup.entry);
  assert.equal(turnedDraft.rotation, '270');
  assert.equal(
    plotApplyCommand(model, turnedDraft),
    'PAGESETUP Sheet1 "ISO A3 (420.00 x 297.00 MM)" 420 297 1:2 270',
  );
  // `<None>` seeds nothing, so the dialog falls back to the layout's own record.
  assert.equal(plotPageSetupDraft(null), null);
  // A layout name that cannot be represented refuses both writes locally.
  const quotedLayout = plotDialogModel({
    ...DOC_STATUS,
    layouts: [{ id: 1, name: 'Sheet "1"', supported: true, reason: null, viewportCount: 1, paper: PAPER_A4 }],
  });
  assert.equal(plotApplyCommand(quotedLayout, draft), null);
  assert.equal(plotPageSetupSaveCommand(quotedLayout, 'Plot A3'), null);
});

test('Add... captures this layout under the typed name', () => {
  const model = plotDialogModel(DOC_STATUS);
  assert.equal(plotPageSetupSaveCommand(model, 'Plot A3'), 'PAGESETUP SAVE "Plot A3" Sheet1');
  assert.equal(plotPageSetupSaveCommand(model, 'Plot'), 'PAGESETUP SAVE Plot Sheet1');
  assert.equal(admitCommandText(plotPageSetupSaveCommand(model, 'Plot A3'), { status: DOC_STATUS }).kind,
    'admitted');
  // A layout whose name has spaces is quoted, exactly like the host's parser.
  const spaced = plotDialogModel({
    ...DOC_STATUS,
    layouts: [{ id: 7, name: 'Sheet One', supported: true, reason: null, viewportCount: 0, paper: PAPER_A4 }],
    activeSpace: { kind: 'paper', id: 7 },
  });
  assert.equal(plotPageSetupSaveCommand(spaced, 'Plot A3'), 'PAGESETUP SAVE "Plot A3" "Sheet One"');
  // Names the grammar cannot carry are refused locally (the dialog shows its own
  // error instead of dispatching).
  for (const bad of ['', '   ', 'A"3', 'A\u0001B']) {
    assert.equal(plotPageSetupSaveCommand(model, bad), null, JSON.stringify(bad));
  }
  // No paper layout is current: there is nothing to capture from.
  assert.equal(plotPageSetupSaveCommand(plotDialogModel({ ...DOC_STATUS, activeSpace: { kind: 'model' } }),
    'Plot A3'), null);
});

test('the Plot dialog wires the shared named library and keeps selection honest', async () => {
  const dialog = await readModule('components/PlotDialog.tsx');
  assert.ok(dialog.includes('readPageSetupLibrary(invoke)'));
  assert.ok(dialog.includes('plotPageSetupModel(model, library, selectedSetup)'));
  assert.ok(dialog.includes('plotPageSetupSaveCommand(model, typed)'));
  assert.ok(dialog.includes('plotPageSetupDraft(picked)'));
  assert.ok(dialog.includes('selectPageSetup(event.target.value)'));
  assert.ok(dialog.includes('pageSetupLibraryNameToken(typed)'));
  assert.ok(dialog.includes("invoke('cad_command', { command: line })"));
  // The record write still rides the shared funnel, and a write drops the
  // selection instead of implying a name-to-layout binding.
  assert.ok(dialog.includes('await shell.submitCommand(applyCommand)'));
  assert.ok(dialog.includes('setSelectedSetup(null)'));
  // `<None>` stays the literal real empty state of the list.
  assert.ok(dialog.includes("t('plot_dialog.value.page_setup_none')"));
  assert.ok(dialog.includes('data-testid="plot-dialog-page-setup-new"'));
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');

  // The Manager edits the same store with the same writers: the two dialogs
  // cannot disagree about what the drawing keeps.
  const manager = await readModule('components/PageSetupManagerDialog.tsx');
  const pageSetup = await readModule('components/PageSetupDialog.tsx');
  assert.ok(manager.includes('readPageSetupBindingState(invoke)'));
  assert.ok(manager.includes('newPageSetupInitialDraft(shell.status, library, base, targetLayout)'));
  assert.ok(pageSetup.includes('pageSetupSaveCommand(saveAs, selectedLayout.name)'));
  assert.equal(CJK.test(manager), false, 'no hardcoded CJK');
});

test('the Plot Page setup catalog keys exist in both languages without vendor copy', () => {
  const keys = [
    'plot_dialog.page_setup.unavailable',
    'plot_dialog.page_setup.empty',
    'plot_dialog.page_setup.add_pending',
    'plot_dialog.page_setup.save_failed',
    'plot_dialog.pending.no_page_setup',
    'plot_dialog.value.page_setup_none',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const placeholders = (text: string) =>
      [...text.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(match => match[1]).sort();
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), key);
    // No reference-software name or version in shipping copy.
    assert.equal(/autocad|2024/i.test(`${zh[key]} ${en[key]}`), false, key);
  }
  assert.ok(en['plot_dialog.page_setup.save_failed'].includes('{reason}'));
  for (const key of keys) {
    assert.equal(
      /not modell?ed|this build|本构建|未建模/i.test(`${zh[key]} ${en[key]}`),
      false,
      key,
    );
  }
});
