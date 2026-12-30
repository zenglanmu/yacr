// The BIM status bar's active-design-option control (`cad_status.activeDesignOption`
// and `cad_status.designOptions`).
//
// The readout is a live projection of the document's
// `tables/design-options.json` record, not a mirror: the host omits the
// additive keys without a design-options record (or without a document), and
// the bar renders nothing unless a real non-empty active name is present. With
// a stored option list the readout is a real `<select>` that dispatches
// `DESIGNOPTIONS <name>` through the shell; with no usable list it keeps the
// static label. Every label/title reuses an existing `bim.designoptions.*`
// catalog row, so no new i18n key is introduced.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { BIM_STATUS_BAR } from '../src/domains/bim/statusbar.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { registerDomainUi, resetDomainUi } from '../src/domains/ui/registry.ts';
import {
  designOptionNameIsAssignAmbiguous,
  designOptionSelectOptions,
  designOptionSwitchCommand,
} from '../src/cad/design-option-select.ts';

const base = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false, canFit: false,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

function designOptionBlock(source) {
  const start = source.indexOf("case 'designOption'");
  assert.ok(start >= 0, "DomainStatusBar must handle the 'designOption' readout");
  const end = source.indexOf('default:', start);
  assert.ok(end > start, 'the designOption case sits in the readout switch');
  return source.slice(start, end);
}

test('the BIM status bar declares the design-option readout after workset and the registry accepts it', () => {
  const readouts = [...(BIM_STATUS_BAR.readouts ?? [])];
  assert.ok(readouts.includes('designOption'), 'BIM_STATUS_BAR.readouts must include designOption');
  assert.ok(
    readouts.indexOf('designOption') > readouts.indexOf('workset'),
    'the design-option readout follows the workset readout',
  );
  assert.deepEqual(readouts.slice(-2), ['workset', 'designOption']);
  resetDomainUi();
  assert.doesNotThrow(() => registerDomainUi('bim', {
    statusBar: { id: 'test.designoption', ariaLabelKey: 'bim.status.aria', readouts: ['designOption'] },
  }));
  resetDomainUi();
});

test('cad_status.activeDesignOption is optional and accepts a string or null', () => {
  // An older host omits the key entirely; the payload still parses unchanged
  // and the readout simply has no name to show.
  assert.equal(parseCadStatus(base), base);
  assert.equal(parseCadStatus({ ...base, activeDesignOption: 'Option A' }).activeDesignOption, 'Option A');
  assert.equal(parseCadStatus({ ...base, activeDesignOption: null }).activeDesignOption, null);
  // The host validates names before storing them; the status parser only
  // carries the string and the renderer hides an empty one.
  assert.equal(parseCadStatus({ ...base, activeDesignOption: '' }).activeDesignOption, '');
  for (const bad of [42, true, {}, []]) {
    assert.throws(
      () => parseCadStatus({ ...base, activeDesignOption: bad }),
      /CAD_STATUS_INVALID/,
      `activeDesignOption ${JSON.stringify(bad)} must be refused`,
    );
  }
});

test('cad_status.designOptions is optional and accepts an array of strings', () => {
  // Older hosts omit the key; the readout falls back to the static label.
  assert.equal(parseCadStatus(base).designOptions, undefined);
  assert.deepEqual(
    parseCadStatus({ ...base, designOptions: ['Option A', 'Option B'] }).designOptions,
    ['Option A', 'Option B'],
  );
  // An explicitly empty list is still a legal string array (the renderer
  // treats it like a missing list and keeps the static readout).
  assert.deepEqual(parseCadStatus({ ...base, designOptions: [] }).designOptions, []);
  for (const bad of [null, 'Option A', 42, true, {}, ['Option A', 1], [{}]]) {
    assert.throws(
      () => parseCadStatus({ ...base, designOptions: bad }),
      /CAD_STATUS_INVALID/,
      `designOptions ${JSON.stringify(bad)} must be refused`,
    );
  }
});

test('designOptionSelectOptions lists the host options in stored order with the active selected', () => {
  const options = designOptionSelectOptions({
    activeDesignOption: 'Option A',
    designOptions: ['Option A', 'Option B', 'Shared - Level 1'],
  });
  assert.deepEqual(options.map(option => option.name), ['Option A', 'Option B', 'Shared - Level 1']);
  assert.deepEqual(options.map(option => option.selected), [true, false, false]);
  assert.deepEqual(options.map(option => option.disabled), [false, false, false]);
  assert.deepEqual(options.map(option => option.command), [
    'DESIGNOPTIONS Option A',
    'DESIGNOPTIONS Option B',
    'DESIGNOPTIONS Shared - Level 1',
  ]);
  assert.deepEqual(options.map(option => option.titleKey), [null, null, null]);
});

test('names are carried verbatim, including inner spaces', () => {
  const options = designOptionSelectOptions({
    activeDesignOption: 'Option  A',
    designOptions: ['Option  A', 'MEP HVAC'],
  });
  assert.deepEqual(options.map(option => option.name), ['Option  A', 'MEP HVAC']);
  assert.deepEqual(options.map(option => option.selected), [true, false]);
  assert.deepEqual(options.map(option => option.command), [
    'DESIGNOPTIONS Option  A',
    'DESIGNOPTIONS MEP HVAC',
  ]);
});

test('a list holding only the active option still renders one selected option', () => {
  const options = designOptionSelectOptions({
    activeDesignOption: 'Option A',
    designOptions: ['Option A'],
  });
  assert.deepEqual(options.map(option => [option.name, option.selected, option.command]), [
    ['Option A', true, 'DESIGNOPTIONS Option A'],
  ]);
});

test('without a stored non-empty option list there are no dropdown options', () => {
  // Only the active name is present: the bar keeps the static readout.
  assert.deepEqual(designOptionSelectOptions({ activeDesignOption: 'Option A' }), []);
  assert.deepEqual(designOptionSelectOptions({ activeDesignOption: 'Option A', designOptions: null }), []);
  assert.deepEqual(designOptionSelectOptions({ activeDesignOption: 'Option A', designOptions: [] }), []);
  // No active name means the readout renders nothing.
  assert.deepEqual(designOptionSelectOptions({ designOptions: ['Option A'] }), []);
  assert.deepEqual(designOptionSelectOptions({ activeDesignOption: '', designOptions: ['Option A'] }), []);
  assert.deepEqual(designOptionSelectOptions({ activeDesignOption: null, designOptions: ['Option A'] }), []);
  assert.deepEqual(designOptionSelectOptions(null), []);
  assert.deepEqual(designOptionSelectOptions(undefined), []);
});

test('an option name ending in ASSIGN is disabled because DESIGNOPTIONS would parse it as the assign flag', () => {
  assert.equal(designOptionNameIsAssignAmbiguous('Option ASSIGN'), true);
  assert.equal(designOptionNameIsAssignAmbiguous('option assign'), true);
  assert.equal(designOptionNameIsAssignAmbiguous('Option\tASSIGN'), true);
  assert.equal(designOptionNameIsAssignAmbiguous('ASSIGN'), true);
  assert.equal(designOptionNameIsAssignAmbiguous('Option  ASSIGN'), true);
  assert.equal(designOptionNameIsAssignAmbiguous('ASSIGN Option'), false);
  assert.equal(designOptionNameIsAssignAmbiguous('My ASSIGN Option'), false);
  assert.equal(designOptionNameIsAssignAmbiguous('myASSIGN'), false);
  assert.equal(designOptionNameIsAssignAmbiguous('ASSIGNED'), false);
  assert.equal(designOptionNameIsAssignAmbiguous('Option-ASSIGN'), false);
  assert.equal(designOptionNameIsAssignAmbiguous(''), false);
  assert.equal(designOptionNameIsAssignAmbiguous(null), false);
  assert.equal(designOptionNameIsAssignAmbiguous(undefined), false);

  const options = designOptionSelectOptions({
    activeDesignOption: 'Option A',
    designOptions: ['Option A', 'Option ASSIGN', 'option assign', 'ASSIGN', 'ASSIGN Option', 'My ASSIGN Option'],
  });
  assert.deepEqual(
    options.map(option => [option.name, option.selected, option.disabled, option.command]),
    [
      ['Option A', true, false, 'DESIGNOPTIONS Option A'],
      ['Option ASSIGN', false, true, null],
      ['option assign', false, true, null],
      ['ASSIGN', false, true, null],
      ['ASSIGN Option', false, false, 'DESIGNOPTIONS ASSIGN Option'],
      ['My ASSIGN Option', false, false, 'DESIGNOPTIONS My ASSIGN Option'],
    ],
  );
  // Disabled rows explain the reserved trailing ASSIGN through an existing
  // catalog key; selectable rows carry no tooltip key.
  assert.equal(options[1].titleKey, 'bim.designoptions.hint');
  assert.equal(options[0].titleKey, null);
});

test('designOptionSwitchCommand spells the DESIGNOPTIONS line for a stored name and refuses unusable ones', () => {
  assert.equal(designOptionSwitchCommand('Option A'), 'DESIGNOPTIONS Option A');
  assert.equal(designOptionSwitchCommand('Option B'), 'DESIGNOPTIONS Option B');
  assert.equal(designOptionSwitchCommand('Shared - Level 1'), 'DESIGNOPTIONS Shared - Level 1');
  assert.equal(designOptionSwitchCommand('  Option A  '), 'DESIGNOPTIONS Option A');
  assert.equal(designOptionSwitchCommand('Option  A'), 'DESIGNOPTIONS Option  A');
  assert.equal(designOptionSwitchCommand('ASSIGN Option'), 'DESIGNOPTIONS ASSIGN Option');
  assert.equal(designOptionSwitchCommand('My ASSIGN Option'), 'DESIGNOPTIONS My ASSIGN Option');
  // A trailing ASSIGN would invoke the assign form instead of this name.
  assert.equal(designOptionSwitchCommand('Option ASSIGN'), null);
  assert.equal(designOptionSwitchCommand('option assign'), null);
  assert.equal(designOptionSwitchCommand('ASSIGN'), null);
  assert.equal(designOptionSwitchCommand(''), null);
  assert.equal(designOptionSwitchCommand('   '), null);
  assert.equal(designOptionSwitchCommand('bad\nname'), null);
  assert.equal(designOptionSwitchCommand('bad\tname'), null);
  assert.equal(designOptionSwitchCommand('bad\u0001name'), null);
  assert.equal(designOptionSwitchCommand('bad\u007fname'), null);
  // The host name gate is 1..=64 characters.
  assert.equal(
    designOptionSwitchCommand('a'.repeat(64)),
    `DESIGNOPTIONS ${'a'.repeat(64)}`,
  );
  assert.equal(designOptionSwitchCommand('a'.repeat(65)), null);
  assert.equal(designOptionSwitchCommand(null), null);
  assert.equal(designOptionSwitchCommand(undefined), null);
});

test('the design-option readout falls back to the static label without a stored list', async () => {
  const source = await readModule('components/DomainStatusBar.tsx');
  const block = designOptionBlock(source);
  // The name comes from the host snapshot; absent/empty values render nothing.
  assert.ok(block.includes('shell.status?.activeDesignOption'));
  assert.ok(block.includes("typeof name !== 'string' || name.length === 0) return null;"));
  assert.ok(block.includes('designOptionSelectOptions({'));
  assert.ok(block.includes('designOptions: shell.status?.designOptions'));
  // With no non-empty option list the existing static readout stays.
  assert.ok(block.includes('if (choices.length === 0)'));
  assert.ok(block.includes("t('bim.designoptions.title')"));
  assert.ok(block.includes(': ${name}'));
  assert.equal(/[\u4e00-\u9fff]/.test(block), false, 'no hardcoded CJK in the readout');
});

test('the design-option readout is a real dropdown over the host list and dispatches DESIGNOPTIONS', async () => {
  const source = await readModule('components/DomainStatusBar.tsx');
  const block = designOptionBlock(source);
  // A real select over the stored names, showing spaces verbatim, selected by
  // the host's active name (no local copy).
  assert.ok(block.includes('<select'));
  assert.ok(block.includes('className="domain-statusbar__designoption-select"'));
  assert.ok(block.includes("aria-label={t('bim.designoptions.title')}"));
  assert.ok(block.includes('value={name}'));
  assert.ok(block.includes('choices.map(choice =>'));
  assert.ok(block.includes('value={choice.name}'));
  assert.ok(block.includes('{choice.name}'));
  assert.ok(block.includes('disabled={choice.disabled}'));
  assert.ok(block.includes("title={choice.titleKey === null ? undefined : t(choice.titleKey)}"));
  // Admission gates the control, selecting sends DESIGNOPTIONS <name> through
  // the one command funnel, and the host status stays the only authority.
  assert.ok(block.includes("shell.canCommand('DESIGNOPTIONS')"));
  assert.ok(block.includes('disabled={!selectable}'));
  assert.ok(block.includes('designOptionSwitchCommand(event.currentTarget.value)'));
  assert.ok(block.includes('shell.runCommand(command)'));
  assert.equal(/shell\.status\s*=/.test(block), false, 'the readout never writes shell.status');
  assert.equal(/\binvoke\(/.test(block), false, 'no new IPC path');
  assert.equal(block.includes('useState'), false, 'no local state mirror');
  assert.equal(/[\u4e00-\u9fff]/.test(block), false, 'no hardcoded CJK in the readout');
});

test('the design-option selector model carries no state, IPC or hard-coded UI text', async () => {
  const model = await readModule('cad/design-option-select.ts');
  assert.equal(/[\u4e00-\u9fff]/.test(model), false, 'no hardcoded CJK in the model');
  assert.equal(/\binvoke\(/.test(model), false, 'no new IPC path');
  assert.equal(model.includes('shell.status'), false, 'the model never touches the shell');
  assert.equal(/from ['"]react['"]/.test(model), false, 'the model has no React state');
});

test('the design-option dropdown style lives in its own imported stylesheet', async () => {
  const component = await readModule('components/DomainStatusBar.tsx');
  assert.ok(component.includes("import './design-option-select.css';"));
  const css = await readModule('components/design-option-select.css');
  assert.match(css, /\.domain-statusbar__designoption-select\s*\{/);
  assert.ok(css.includes('height: 22px;'));
  assert.ok(css.includes('font-size: 11px;'));
  assert.equal(/[\u4e00-\u9fff]/.test(css), false, 'no hardcoded CJK in the stylesheet');
  // Every rule selector is scoped to the design-option select class.
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = [...withoutComments.matchAll(/(?:^|\})\s*([^{}]+)\{/g)].map(match => match[1].trim());
  assert.ok(selectors.length > 0, 'the stylesheet defines at least one rule');
  for (const selector of selectors) {
    assert.ok(
      selector.startsWith('.domain-statusbar__designoption-select'),
      `unscoped selector: ${selector}`,
    );
  }
});

test('the design-option readout reuses existing catalog keys in both catalogs', async () => {
  const source = await readModule('components/DomainStatusBar.tsx');
  const block = designOptionBlock(source);
  const literalKeys = new Set([...block.matchAll(/t\('([^']+)'\)/g)].map(match => match[1]));
  literalKeys.add('bim.designoptions.hint');
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of literalKeys) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
    }
    assert.equal(typeof catalog['bim.designoptions.title'], 'string', `${locale} is missing bim.designoptions.title`);
    assert.equal(typeof catalog['bim.designoptions.hint'], 'string', `${locale} is missing bim.designoptions.hint`);
  }
});
