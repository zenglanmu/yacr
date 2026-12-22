// Page-setup name binding: the `cad_page_setups` binding/plot-name projection,
// the official `*Layout (Name)*` label, `Current page setup:`, and the
// `PAGESETUP APPLY` / `PAGESETUP MODIFY` command builders.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import { pageSetupManagerModel, pageSetupLibraryDraft } from '../src/cad/page-setup.ts';
import {
  pageSetupApplyCommand,
  pageSetupBindingCurrentSetup,
  pageSetupBindingForLayout,
  pageSetupBindingItems,
  pageSetupBindingLabel,
  pageSetupDetailsWithNamedPlotNames,
  pageSetupModifyCommand,
  pageSetupNamedPlotNames,
  pageSetupNamedSetCurrentCommand,
  parsePageSetupBindingState,
  parsePageSetupBindings,
  readPageSetupBindingState,
} from '../src/cad/page-setup-binding.ts';

const entry = {
  name: 'Plot A3',
  paperName: 'ISO A3 (420.00 x 297.00 MM)',
  width: 420,
  height: 297,
  marginLeft: 5,
  marginBottom: 5,
  marginRight: 5,
  marginTop: 5,
  rotation: 90,
  scaleNumerator: 1,
  scaleDenominator: 2,
  plotType: 'extents',
  paperUnits: 'mm',
};
const library = { setups: [entry], cap: 32 };
const paper = {
  name: 'A4', width: 210, height: 297, scaleNumerator: 1, scaleDenominator: 1,
  rotation: 0, provenance: 'default',
};
const status = {
  documentLabel: 'plan.dwg',
  layouts: [
    { id: 1, name: 'Layout1', supported: true, reason: null, viewportCount: 0, paper },
    { id: 2, name: 'Layout2', supported: true, reason: null, viewportCount: 0, paper },
  ],
  activeSpace: { kind: 'paper', id: 1 },
};

test('the binding/plot-name projection normalises the wire and keeps old hosts compatible', () => {
  assert.deepEqual(
    parsePageSetupBindings({
      bindings: [
        { layout: ' Sheet1 ', pageSetup: ' Plot A3 ' },
        { layout: '', pageSetup: 'Plot A3' },
        { layout: 'Sheet1', pageSetup: 'Other' },
        null,
      ],
    }),
    [{ layout: 'Sheet1', pageSetup: 'Plot A3' }],
  );
  assert.deepEqual(parsePageSetupBindings({}), [], 'an older host omits bindings');
  assert.deepEqual(parsePageSetupBindings(undefined), []);

  const state = parsePageSetupBindingState({
    setups: [
      { ...entry, deviceName: 'DWG To PDF.pc3', plotStyleSheet: 'monochrome.ctb' },
      { ...entry, name: 'Zero', width: 0, deviceName: 'Broken.pc3' },
      { ...entry, name: 'Ghost', width: 0, deviceName: 'Ghost.pc3' },
    ],
    cap: 32,
    bindings: [{ layout: 'Layout1', pageSetup: 'Plot A3' }],
  });
  assert.deepEqual(state.library.setups.map(row => row.name), ['Plot A3']);
  assert.deepEqual(state.bindings, [{ layout: 'Layout1', pageSetup: 'Plot A3' }]);
  assert.deepEqual(state.namedPlotNames, [{
    name: 'Plot A3',
    deviceName: 'DWG To PDF.pc3',
    plotStyleSheet: 'monochrome.ctb',
  }]);

  // An older answer without bindings/plot names decodes to no binding and None
  // names, never an invented binding.
  const legacy = parsePageSetupBindingState({ setups: [entry], cap: 32 });
  assert.deepEqual(legacy.bindings, []);
  assert.deepEqual(legacy.namedPlotNames, [
    { name: 'Plot A3', deviceName: null, plotStyleSheet: null },
  ]);
});

test('readPageSetupBindingState reads the one wire kind', async () => {
  let seen: string | null = null;
  const state = await readPageSetupBindingState(async command => {
    seen = command;
    return {
      setups: [{ ...entry, deviceName: 'HP DesignJet.pc3' }],
      cap: 32,
      bindings: [{ layout: 'Layout1', pageSetup: 'Plot A3' }],
    };
  });
  assert.equal(seen, 'cad_page_setups');
  assert.equal(state.bindings[0].pageSetup, 'Plot A3');
  assert.equal(state.namedPlotNames[0].deviceName, 'HP DesignJet.pc3');
});

test('the official label and Current page setup follow the real binding', () => {
  const bindings = [{ layout: 'Layout1', pageSetup: 'Plot A3' }];
  assert.equal(pageSetupBindingLabel('Layout1', 'Plot A3'), '*Layout1 (Plot A3)*');
  assert.equal(pageSetupBindingLabel('Layout1', null), '*Layout1*');
  assert.equal(pageSetupBindingLabel('Layout1', '  '), '*Layout1*');
  assert.equal(pageSetupBindingForLayout(bindings, 'Layout1'), 'Plot A3');
  assert.equal(pageSetupBindingForLayout(bindings, ' layout1 '), 'Plot A3');
  assert.equal(pageSetupBindingForLayout(bindings, 'Layout2'), null);
  assert.equal(pageSetupBindingForLayout([], 'Layout1'), null);

  assert.equal(pageSetupBindingCurrentSetup(status, bindings), 'Plot A3');
  assert.equal(pageSetupBindingCurrentSetup({ ...status, activeSpace: { kind: 'model' } }, bindings), null);
  assert.equal(pageSetupBindingCurrentSetup({ ...status, documentLabel: '' }, bindings), null);
  assert.equal(pageSetupBindingCurrentSetup({ ...status, activeSpace: { kind: 'paper', id: 99 } }, bindings), null);
  assert.equal(pageSetupBindingCurrentSetup(status, []), null, 'no binding shows <None>');

  const model = pageSetupManagerModel(status, 1, library, 'Plot A3');
  const items = pageSetupBindingItems(model.items, pageSetupBindingCurrentSetup(status, bindings), bindings);
  assert.deepEqual(items.map(item => [item.key, item.label, item.current]), [
    ['layout:1', '*Layout1 (Plot A3)*', true],
    ['layout:2', '*Layout2*', false],
    ['named:Plot A3', 'Plot A3', true],
  ]);
  // Without bindings the layout label stays the official `*Layout1*` and no
  // named row is marked current.
  const unbound = pageSetupBindingItems(model.items, null, []);
  assert.deepEqual(unbound.map(item => [item.label, item.current]), [
    ['*Layout1*', true],
    ['*Layout2*', false],
    ['Plot A3', false],
  ]);
});

test('APPLY/MODIFY command builders quote names and validate the draft', () => {
  const draft = pageSetupLibraryDraft(entry);
  assert.equal(pageSetupApplyCommand('Plot A3', 'Sheet1'), 'PAGESETUP APPLY "Plot A3" Sheet1');
  assert.equal(pageSetupApplyCommand('Plot', 'Sheet One'), 'PAGESETUP APPLY Plot "Sheet One"');
  assert.equal(pageSetupApplyCommand('', 'Sheet1'), null);
  assert.equal(pageSetupApplyCommand('A"3', 'Sheet1'), null);
  assert.equal(pageSetupApplyCommand('Plot A3', null), null);
  assert.equal(
    pageSetupNamedSetCurrentCommand('Plot A3', 'Sheet One'),
    'PAGESETUP APPLY "Plot A3" "Sheet One"',
  );
  assert.equal(pageSetupNamedSetCurrentCommand('Plot A3', null), null);

  assert.equal(
    pageSetupModifyCommand('Plot A3', draft),
    'PAGESETUP MODIFY "Plot A3" "ISO A3 (420.00 x 297.00 MM)" 420 297 1:2 90',
  );
  assert.equal(pageSetupModifyCommand('Plot', draft), 'PAGESETUP MODIFY Plot "ISO A3 (420.00 x 297.00 MM)" 420 297 1:2 90');
  assert.equal(pageSetupModifyCommand('Plot A3', { ...draft, width: '0' }), null);
  assert.equal(pageSetupModifyCommand('Plot A3', { ...draft, scale: '1' }), null);
  assert.equal(pageSetupModifyCommand('Plot A3', { ...draft, rotation: '45' }), null);
  assert.equal(pageSetupModifyCommand('A"3', draft), null);
});

test('named plot names feed the Manager details and the Page Setup dialog', async () => {
  const details = [
    { id: 'device_name', labelKey: 'page_setup_manager.detail.device_name', value: null, valueKey: 'page_setup_manager.detail_value.none' },
    { id: 'paper_size', labelKey: 'page_setup_manager.detail.paper_size', value: 'A3', valueKey: null },
  ];
  const names = pageSetupNamedPlotNames(
    [{ name: 'Plot A3', deviceName: 'DWG To PDF.pc3', plotStyleSheet: 'monochrome.ctb' }],
    'plot a3',
  );
  assert.equal(names?.deviceName, 'DWG To PDF.pc3');
  const withDevice = pageSetupDetailsWithNamedPlotNames(details, names);
  assert.deepEqual(withDevice[0], {
    id: 'device_name',
    labelKey: 'page_setup_manager.detail.device_name',
    value: 'DWG To PDF.pc3',
    valueKey: null,
  });
  assert.deepEqual(pageSetupDetailsWithNamedPlotNames(details, null), details);

  const manager = await readModule('components/PageSetupManagerDialog.tsx');
  assert.ok(manager.includes('pageSetupBindingItems(model.items, currentSetupName, bindings)'));
  assert.ok(manager.includes('pageSetupApplyCommand(target.name, model.currentLayout.name)'));
  assert.ok(manager.includes('pageSetupNamedSetCurrentCommand('));
  assert.ok(manager.includes('namedTarget={editing.kind === \'named\'}'));
  assert.ok(manager.includes('finishNamedModify'));
  const dialog = await readModule('components/PageSetupDialog.tsx');
  assert.ok(dialog.includes('pageSetupModifyCommand(setupName, values)'));
  assert.ok(dialog.includes("readonly namedTarget?: boolean"));
  assert.ok(dialog.includes('if (!named) {'));
  assert.ok(dialog.includes('setDraft(null);'));
  assert.equal(dialog.includes('<select'), false, 'Name is still not a layout selector');
  assert.ok(/<Button size="xs" disabled title=\{t\(PLOT_UNAVAILABLE_KEY\)\}>\s*\{t\('page_setup\.preview'\)\}/.test(dialog));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(manager), false, 'no hardcoded CJK');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
});
