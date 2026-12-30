// The BIM status bar's active-workset control (`cad_status.activeWorkset` and
// `cad_status.worksets`).
//
// The readout is a live projection of the document's `tables/worksets.json`
// record, not a mirror: the host omits the additive keys without a worksets
// record (or without a document), and the bar renders nothing unless a real
// non-empty active name is present. With a stored workset list the readout is
// a real `<select>` that dispatches `WORKSETS <name>` through the shell; with
// no usable list it keeps the static label. The label reuses the existing
// `bim.item.worksets` catalog row, so no new i18n key is introduced.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { BIM_STATUS_BAR } from '../src/domains/bim/statusbar.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { registerDomainUi, resetDomainUi } from '../src/domains/ui/registry.ts';
import {
  worksetNameIsAssignAmbiguous,
  worksetSelectOptions,
  worksetSwitchCommand,
} from '../src/cad/workset-select.ts';

const base = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false, canFit: false,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('the BIM status bar declares the workset readout and the registry accepts it', () => {
  const readouts = [...(BIM_STATUS_BAR.readouts ?? [])];
  assert.ok(readouts.includes('workset'), 'BIM_STATUS_BAR.readouts must include workset');
  assert.ok(
    readouts.indexOf('workset') > readouts.indexOf('space'),
    'the workset readout follows the active-space readout',
  );
  assert.ok(readouts.includes('designOption'), 'BIM_STATUS_BAR.readouts must include designOption');
  assert.ok(
    readouts.indexOf('designOption') > readouts.indexOf('workset'),
    'the design-option readout follows the workset readout',
  );
  resetDomainUi();
  assert.doesNotThrow(() => registerDomainUi('bim', {
    statusBar: { id: 'test.workset', ariaLabelKey: 'bim.status.aria', readouts: ['workset'] },
  }));
  resetDomainUi();
});

test('cad_status.activeWorkset is optional and accepts a string or null', () => {
  // An older host omits the key entirely; the payload still parses unchanged
  // and the readout simply has no name to show.
  assert.equal(parseCadStatus(base), base);
  assert.equal(parseCadStatus({ ...base, activeWorkset: 'Main Model' }).activeWorkset, 'Main Model');
  assert.equal(parseCadStatus({ ...base, activeWorkset: null }).activeWorkset, null);
  // The host validates names before storing them; the status parser only
  // carries the string and the renderer hides an empty one.
  assert.equal(parseCadStatus({ ...base, activeWorkset: '' }).activeWorkset, '');
  for (const bad of [42, true, {}, []]) {
    assert.throws(
      () => parseCadStatus({ ...base, activeWorkset: bad }),
      /CAD_STATUS_INVALID/,
      `activeWorkset ${JSON.stringify(bad)} must be refused`,
    );
  }
});

test('cad_status.worksets is optional and accepts an array of strings', () => {
  // Older hosts omit the key; the readout falls back to the static label.
  assert.equal(parseCadStatus(base).worksets, undefined);
  assert.deepEqual(
    parseCadStatus({ ...base, worksets: ['Main Model', 'Architecture'] }).worksets,
    ['Main Model', 'Architecture'],
  );
  // An explicitly empty list is still a legal string array (the renderer
  // treats it like a missing list and keeps the static readout).
  assert.deepEqual(parseCadStatus({ ...base, worksets: [] }).worksets, []);
  for (const bad of [null, 'Main Model', 42, true, {}, ['Main Model', 1], [{}]]) {
    assert.throws(
      () => parseCadStatus({ ...base, worksets: bad }),
      /CAD_STATUS_INVALID/,
      `worksets ${JSON.stringify(bad)} must be refused`,
    );
  }
});

test('worksetSelectOptions lists the host worksets in stored order with the active selected', () => {
  const options = worksetSelectOptions({
    activeWorkset: 'Main Model',
    worksets: ['Main Model', 'Architecture', 'MEP HVAC'],
  });
  assert.deepEqual(options.map(option => option.name), ['Main Model', 'Architecture', 'MEP HVAC']);
  assert.deepEqual(options.map(option => option.selected), [true, false, false]);
  assert.deepEqual(options.map(option => option.disabled), [false, false, false]);
  assert.deepEqual(options.map(option => option.command), [
    'WORKSETS Main Model',
    'WORKSETS Architecture',
    'WORKSETS MEP HVAC',
  ]);
  assert.deepEqual(options.map(option => option.titleKey), [null, null, null]);
});

test('a list holding only the active workset still renders one selected option', () => {
  const options = worksetSelectOptions({
    activeWorkset: 'Main Model',
    worksets: ['Main Model'],
  });
  assert.deepEqual(options.map(option => [option.name, option.selected, option.command]), [
    ['Main Model', true, 'WORKSETS Main Model'],
  ]);
});

test('without a stored non-empty workset list there are no dropdown options', () => {
  // Only the active name is present: the bar keeps the static readout.
  assert.deepEqual(worksetSelectOptions({ activeWorkset: 'Main Model' }), []);
  assert.deepEqual(worksetSelectOptions({ activeWorkset: 'Main Model', worksets: null }), []);
  assert.deepEqual(worksetSelectOptions({ activeWorkset: 'Main Model', worksets: [] }), []);
  // No active name means the readout renders nothing.
  assert.deepEqual(worksetSelectOptions({ worksets: ['Main Model'] }), []);
  assert.deepEqual(worksetSelectOptions({ activeWorkset: '', worksets: ['Main Model'] }), []);
  assert.deepEqual(worksetSelectOptions(null), []);
  assert.deepEqual(worksetSelectOptions(undefined), []);
});

test('a workset name ending in ASSIGN is disabled because WORKSETS would parse it as the assign flag', () => {
  assert.equal(worksetNameIsAssignAmbiguous('Team ASSIGN'), true);
  assert.equal(worksetNameIsAssignAmbiguous('team assign'), true);
  assert.equal(worksetNameIsAssignAmbiguous('Team\tASSIGN'), true);
  assert.equal(worksetNameIsAssignAmbiguous('ASSIGN'), true);
  assert.equal(worksetNameIsAssignAmbiguous('ASSIGN Team'), false);
  assert.equal(worksetNameIsAssignAmbiguous('My ASSIGN Workset'), false);
  assert.equal(worksetNameIsAssignAmbiguous('Assignment'), false);
  assert.equal(worksetNameIsAssignAmbiguous(''), false);

  const options = worksetSelectOptions({
    activeWorkset: 'Main Model',
    worksets: ['Main Model', 'Team ASSIGN', 'team assign', 'ASSIGN', 'ASSIGN Team', 'My ASSIGN Workset'],
  });
  assert.deepEqual(
    options.map(option => [option.name, option.selected, option.disabled, option.command]),
    [
      ['Main Model', true, false, 'WORKSETS Main Model'],
      ['Team ASSIGN', false, true, null],
      ['team assign', false, true, null],
      ['ASSIGN', false, true, null],
      ['ASSIGN Team', false, false, 'WORKSETS ASSIGN Team'],
      ['My ASSIGN Workset', false, false, 'WORKSETS My ASSIGN Workset'],
    ],
  );
  // Disabled rows explain the reserved trailing ASSIGN through an existing
  // catalog key; selectable rows carry no tooltip key.
  assert.equal(options[1].titleKey, 'bim.worksets.assign');
  assert.equal(options[0].titleKey, null);
});

test('worksetSwitchCommand spells the WORKSETS line for a stored name and refuses unusable ones', () => {
  assert.equal(worksetSwitchCommand('Main Model'), 'WORKSETS Main Model');
  assert.equal(worksetSwitchCommand('Architecture'), 'WORKSETS Architecture');
  assert.equal(worksetSwitchCommand('MEP HVAC'), 'WORKSETS MEP HVAC');
  assert.equal(worksetSwitchCommand('  Architecture  '), 'WORKSETS Architecture');
  assert.equal(worksetSwitchCommand('ASSIGN Team'), 'WORKSETS ASSIGN Team');
  assert.equal(worksetSwitchCommand('My ASSIGN Workset'), 'WORKSETS My ASSIGN Workset');
  // A trailing ASSIGN would invoke the assign form instead of this name.
  assert.equal(worksetSwitchCommand('Team ASSIGN'), null);
  assert.equal(worksetSwitchCommand('team assign'), null);
  assert.equal(worksetSwitchCommand('ASSIGN'), null);
  assert.equal(worksetSwitchCommand(''), null);
  assert.equal(worksetSwitchCommand('   '), null);
  assert.equal(worksetSwitchCommand('bad\nname'), null);
  assert.equal(worksetSwitchCommand('bad\u0001name'), null);
  assert.equal(worksetSwitchCommand(null), null);
  assert.equal(worksetSwitchCommand(undefined), null);
});

test('the workset readout falls back to the static label without a stored list', async () => {
  const source = await readModule('components/DomainStatusBar.tsx');
  const start = source.indexOf("case 'workset'");
  assert.ok(start >= 0, "DomainStatusBar must handle the 'workset' readout");
  const end = source.indexOf('default:', start);
  assert.ok(end > start, 'the workset case sits in the readout switch');
  const block = source.slice(start, end);
  // The name comes from the host snapshot; absent/empty values render nothing.
  assert.ok(block.includes('shell.status?.activeWorkset'));
  assert.ok(block.includes("typeof name !== 'string' || name.length === 0) return null;"));
  assert.ok(block.includes('worksetSelectOptions({'));
  assert.ok(block.includes('worksets: shell.status?.worksets'));
  // With no non-empty workset list the existing static readout stays.
  assert.ok(block.includes('if (choices.length === 0)'));
  assert.ok(block.includes("t('bim.item.worksets')"));
  assert.ok(block.includes(': ${name}'));
  assert.equal(/[\u4e00-\u9fff]/.test(block), false, 'no hardcoded CJK in the readout');
});

test('the workset readout is a real dropdown over the host list and dispatches WORKSETS', async () => {
  const source = await readModule('components/DomainStatusBar.tsx');
  const start = source.indexOf("case 'workset'");
  assert.ok(start >= 0, "DomainStatusBar must handle the 'workset' readout");
  const end = source.indexOf('default:', start);
  assert.ok(end > start, 'the workset case sits in the readout switch');
  const block = source.slice(start, end);
  // A real select over the stored names, showing spaces verbatim, selected by
  // the host's active name (no local copy).
  assert.ok(block.includes('<select'));
  assert.ok(block.includes('className="domain-statusbar__workset-select"'));
  assert.ok(block.includes("aria-label={t('bim.item.worksets')}"));
  assert.ok(block.includes('value={name}'));
  assert.ok(block.includes('choices.map(choice =>'));
  assert.ok(block.includes('value={choice.name}'));
  assert.ok(block.includes('{choice.name}'));
  assert.ok(block.includes('disabled={choice.disabled}'));
  // Admission gates the control, selecting sends WORKSETS <name> through the
  // one command funnel, and the host status stays the only authority.
  assert.ok(block.includes("shell.canCommand('WORKSETS')"));
  assert.ok(block.includes('disabled={!selectable}'));
  assert.ok(block.includes('worksetSwitchCommand(event.currentTarget.value)'));
  assert.ok(block.includes('shell.runCommand(command)'));
  assert.equal(/shell\.status\s*=/.test(block), false, 'the readout never writes shell.status');
  assert.equal(/\binvoke\(/.test(block), false, 'no new IPC path');
  assert.equal(block.includes('useState'), false, 'no local state mirror');
  assert.equal(/[\u4e00-\u9fff]/.test(block), false, 'no hardcoded CJK in the readout');
});

test('the workset selector model carries no state, IPC or hard-coded UI text', async () => {
  const model = await readModule('cad/workset-select.ts');
  assert.equal(/[\u4e00-\u9fff]/.test(model), false, 'no hardcoded CJK in the model');
  assert.equal(/\binvoke\(/.test(model), false, 'no new IPC path');
  assert.equal(model.includes('shell.status'), false, 'the model never touches the shell');
});

test('the workset dropdown style lives in its own imported stylesheet', async () => {
  const component = await readModule('components/DomainStatusBar.tsx');
  assert.ok(component.includes("import './workset-select.css';"));
  const css = await readModule('components/workset-select.css');
  assert.match(css, /\.domain-statusbar__workset-select\s*\{/);
  assert.equal(/[\u4e00-\u9fff]/.test(css), false, 'no hardcoded CJK in the stylesheet');
});

test('the workset readout reuses bim.item.worksets in both catalogs', async () => {
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    assert.equal(typeof catalog['bim.item.worksets'], 'string', `${locale} is missing bim.item.worksets`);
    assert.ok(catalog['bim.item.worksets'].trim().length > 0, `${locale} bim.item.worksets is empty`);
    // The disabled-row tooltip reuses an existing workset catalog row too.
    assert.equal(typeof catalog['bim.worksets.assign'], 'string', `${locale} is missing bim.worksets.assign`);
  }
});
