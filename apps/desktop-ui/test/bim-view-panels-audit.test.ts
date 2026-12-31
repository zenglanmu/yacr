// BIM view-family panel audit: View range, View templates, View filters,
// Design options and Global parameters.
//
// The panels are thin mirrors of host projections (`cad_status.viewRange`,
// `viewTemplates`, `viewFilters`/`activeViewFilters`, `designOptions`/
// `activeDesignOption`, `globalParameters`) and dispatch typed commands on the
// shell funnel. These contracts pin the states the audit walked: missing and
// empty projections, real host data, accessible names/tooltips, honest
// disabled gates, local validation and error roles, no optimistic status
// writes or I/O, no new catalog keys, and the CSS scope / 22px hit targets /
// wrap and scroll rules that keep a narrow BIM tray from overflowing.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  VIEW_TEMPLATE_INVALID_KEY,
  normalizedViewTemplateName,
  viewTemplateCommand,
  viewTemplateNameError,
} from '../src/domains/bim/view-templates-model.ts';
import {
  VIEW_FILTER_INVALID_KEY,
  normalizedActiveViewFilters,
  normalizedViewFilterCategory,
  normalizedViewFilterParameter,
  normalizedViewFilterValue,
  viewFilterAddCommand,
  viewFilterCategoryError,
  viewFilterClearCommand,
  viewFilterInputError,
  viewFilterIsActive,
  viewFilterNameCommand,
  viewFilterNameError,
} from '../src/domains/bim/view-filters-model.ts';
import {
  DESIGN_OPTIONS_INVALID_KEY,
  designOptionNameError,
  designOptionsCommand,
  normalizedDesignOptionName,
} from '../src/domains/bim/design-options-model.ts';
import {
  GLOBAL_PARAMS_INVALID_KEY,
  globalParamCommand,
  globalParamEntryName,
  globalParamFormulaError,
  globalParamInputError,
  globalParamNameError,
  normalizedGlobalParamFormula,
  normalizedGlobalParamName,
} from '../src/domains/bim/global-parameters-model.ts';

const PANELS = {
  viewrange: {
    component: 'domains/bim/BimViewRange.tsx',
    css: 'domains/bim/viewrange.css',
    models: [],
    root: '.bim-viewrange',
  },
  templates: {
    component: 'domains/bim/BimViewTemplates.tsx',
    css: 'domains/bim/view-templates.css',
    models: ['domains/bim/view-templates-model.ts'],
    root: '.bim-viewtemplates',
  },
  filters: {
    component: 'domains/bim/BimViewFilters.tsx',
    css: 'domains/bim/view-filters.css',
    models: ['domains/bim/view-filters-model.ts'],
    root: '.bim-viewfilters',
  },
  design: {
    component: 'domains/bim/BimDesignOptions.tsx',
    css: 'domains/bim/design-options.css',
    models: ['domains/bim/design-options-model.ts'],
    root: '.bim-designoptions',
  },
  global: {
    component: 'domains/bim/BimGlobalParameters.tsx',
    css: 'domains/bim/global-parameters.css',
    models: ['domains/bim/global-parameters-model.ts'],
    root: '.bim-globalparams',
  },
};

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /revit|autocad|autodesk|solidworks|archicad|sketchup|yacr/i;
const IO = /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage|@tauri-apps|readFile|writeFile|node:fs/;

function stripCodeComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function stripCssComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function cssRules(css) {
  const out = [];
  for (const chunk of stripCssComments(css).split('}')) {
    const open = chunk.indexOf('{');
    if (open < 0) continue;
    const selector = chunk.slice(0, open).replace(/\s+/g, ' ').trim();
    if (selector === '' || selector.startsWith('@')) continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

/** Merged declarations of every rule whose selector list contains `target`. */
function declarations(css, target) {
  const out = {};
  for (const entry of cssRules(css)) {
    const parts = entry.selector.split(',').map(part => part.trim());
    if (!parts.includes(target)) continue;
    for (const part of entry.body.split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function px(value, selector, property) {
  const number = Number.parseFloat(value ?? '');
  assert.ok(Number.isFinite(number), `${selector} has no numeric ${property} (got ${value})`);
  return number;
}

test('missing, empty and malformed projections stay empty and never invent data', async () => {
  const templates = await readModule(PANELS.templates.component);
  assert.ok(templates.includes('const rawTemplates = shell.status?.viewTemplates;'));
  assert.ok(templates.includes('Array.isArray(rawTemplates)'));
  assert.ok(templates.includes("typeof entry === 'string' && entry.trim() !== ''"));
  assert.ok(templates.includes('templates.length === 0'));
  assert.ok(templates.includes('bim-viewtemplates__empty" role="status"'));
  assert.ok(templates.includes("t('bim.viewtemplates.empty')"));
  assert.ok(templates.includes('templates.map((template, index) =>'));
  assert.doesNotMatch(templates, /useState<[^>]*\[\]>/);

  const filters = await readModule(PANELS.filters.component);
  assert.ok(filters.includes('const rawFilters = shell.status?.viewFilters;'));
  assert.ok(filters.includes('Array.isArray(rawFilters)'));
  assert.ok(filters.includes("typeof entry === 'string' && entry.trim() !== ''"));
  assert.ok(filters.includes('filters.length === 0'));
  assert.ok(filters.includes('bim-viewfilters__empty" role="status"'));
  assert.ok(filters.includes("t('bim.viewfilters.empty')"));
  assert.ok(filters.includes('const activeFilters = normalizedActiveViewFilters(shell.status?.activeViewFilters);'));
  assert.ok(filters.includes('const applied = viewFilterIsActive(filter, activeFilters);'));
  assert.ok(filters.includes('filters.map((filter, index) => {'));
  assert.doesNotMatch(filters, /useState<[^>]*\[\]>/);

  const design = await readModule(PANELS.design.component);
  assert.ok(design.includes('const rawOptions = shell.status?.designOptions;'));
  assert.ok(design.includes('Array.isArray(rawOptions)'));
  assert.ok(design.includes("typeof entry === 'string' && entry.trim() !== ''"));
  assert.ok(design.includes('options.length === 0'));
  assert.ok(design.includes('bim-designoptions__empty" role="status"'));
  assert.ok(design.includes("t('bim.designoptions.empty')"));
  assert.ok(design.includes('const rawActive = shell.status?.activeDesignOption;'));
  assert.ok(design.includes("const activeOption = typeof rawActive === 'string' ? rawActive : null;"));
  assert.ok(design.includes('options.map((option, index) => {'));
  assert.doesNotMatch(design, /useState<[^>]*\[\]>/);

  const global = await readModule(PANELS.global.component);
  assert.ok(global.includes('const rawParameters = shell.status?.globalParameters;'));
  assert.ok(global.includes('Array.isArray(rawParameters)'));
  assert.ok(global.includes("typeof entry === 'string' && entry.trim() !== ''"));
  assert.ok(global.includes('parameters.length === 0'));
  assert.ok(global.includes('bim-globalparams__empty" role="status"'));
  assert.ok(global.includes("t('bim.globalparams.empty')"));
  assert.ok(global.includes('parameters.map((entry, index) => {'));
  assert.doesNotMatch(global, /useState<[^>]*\[\]>/);

  // View range: missing status/range mirrors as empty controlled fields, the
  // not-2D state explains itself through the pending status, and the crop is
  // optional empty state (never a fabricated rectangle).
  const viewRange = await readModule(PANELS.viewrange.component);
  assert.ok(viewRange.includes('const range = shell.status?.viewRange ?? null;'));
  assert.ok(viewRange.includes("const isPlan = shell.status?.view?.mode === '2d';"));
  assert.ok(viewRange.includes("const enabled = isPlan && shell.canCommand('VIEWRANGE');"));
  assert.ok(viewRange.includes('setFields(valuesOf(range));'));
  assert.ok(viewRange.includes('setCrop(range?.crop'));
  for (const key of [
    'bim.viewrange.top',
    'bim.viewrange.cut',
    'bim.viewrange.bottom',
    'bim.viewrange.depth',
  ]) {
    assert.ok(viewRange.includes(`'${key}'`), key);
  }
  assert.ok(viewRange.includes('bim-viewrange__pending" role="status"'));
  assert.ok(viewRange.includes("t('bim.viewrange.pending')"));

  // No local list copy and no optimistic status mutation in any panel.
  for (const [name, panel] of Object.entries(PANELS)) {
    const source = await readModule(panel.component);
    assert.doesNotMatch(source, /\bsetTemplates\b|\bsetFilters\b|\bsetOptions\b|\bsetParameters\b/, name);
    assert.doesNotMatch(source, /shell\.status\s*=(?!=)/, `${name} assigns shell.status`);
    assert.doesNotMatch(source, /shell\.status\.\w+\s*=(?!=)/, `${name} assigns a status field`);
    assert.doesNotMatch(source, /shell\.status\s*\[[^\]]*\]\s*=(?!=)/, `${name} assigns a status index`);
    assert.doesNotMatch(source, /Object\.assign\(shell\.status/, name);
  }
});

test('the models keep host-aligned validation and emit the real command lines', () => {
  // View templates: trimmed 1..=64 without control characters, whole trailing
  // name, no quotes added, no local store.
  assert.equal(viewTemplateCommand('SAVE', '  Plan Level 1  '), 'VIEWTEMPLATE SAVE Plan Level 1');
  assert.equal(viewTemplateCommand('APPLY', 'Plan   Level 1'), 'VIEWTEMPLATE APPLY Plan   Level 1');
  assert.equal(viewTemplateCommand('DELETE', 'As-Built'), 'VIEWTEMPLATE DELETE As-Built');
  assert.equal(viewTemplateCommand('SAVE', ''), null);
  assert.equal(viewTemplateCommand('SAVE', 'bad\nname'), null);
  assert.equal(viewTemplateCommand('SAVE', 'a'.repeat(65)), null);
  assert.equal(viewTemplateCommand('LIST', 'Plan'), null);
  assert.equal(normalizedViewTemplateName('  Plan  '), 'Plan');
  assert.equal(viewTemplateNameError(''), VIEW_TEMPLATE_INVALID_KEY);
  assert.equal(VIEW_TEMPLATE_INVALID_KEY, 'bim.viewtemplates.invalid');

  // View filters: name/category gate ADD; optional PARAM requires both tokens;
  // APPLY/DELETE gate on the name; the applied projection is host-ordered.
  assert.equal(
    viewFilterAddCommand('  Coordination  ', '  *  ', '  Level  ', '  First Floor  '),
    'VIEWFILTER ADD Coordination * PARAM Level First Floor',
  );
  assert.equal(viewFilterAddCommand('Coordination', 'Walls'), 'VIEWFILTER ADD Coordination Walls');
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', 'Level', ''), null);
  assert.equal(viewFilterAddCommand('Coordination', '', 'Level', '1'), null);
  assert.equal(viewFilterAddCommand('Bad\nName', 'Walls'), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Wa lls'), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', 'Bad Param', '1'), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', 'Level', 'bad\nvalue'), null);
  assert.equal(viewFilterNameCommand('APPLY', '  Plan Level 1  '), 'VIEWFILTER APPLY Plan Level 1');
  assert.equal(viewFilterNameCommand('DELETE', 'Coordination'), 'VIEWFILTER DELETE Coordination');
  assert.equal(viewFilterClearCommand(), 'VIEWFILTER CLEAR');
  assert.equal(viewFilterNameError(''), VIEW_FILTER_INVALID_KEY);
  assert.equal(viewFilterCategoryError('Walls'), null);
  assert.equal(viewFilterCategoryError('Wa lls'), VIEW_FILTER_INVALID_KEY);
  assert.equal(viewFilterInputError('Plan Level 1', 'Walls', 'Level', ''), VIEW_FILTER_INVALID_KEY);
  assert.equal(normalizedViewFilterParameter('  Level  '), 'Level');
  assert.equal(normalizedViewFilterValue(' Fire   Wall '), 'Fire   Wall');
  assert.deepEqual(normalizedActiveViewFilters(undefined), []);
  assert.deepEqual(normalizedActiveViewFilters(['  Alpha  ', 'Alpha', 'Zeta', 7, '']), ['Alpha', 'Zeta']);
  assert.equal(viewFilterIsActive('Alpha', normalizedActiveViewFilters(['Alpha'])), true);
  assert.equal(viewFilterIsActive('Alpha', []), false);
  assert.equal(VIEW_FILTER_INVALID_KEY, 'bim.viewfilters.invalid');

  // Design options: trailing standalone ASSIGN cannot be expressed on the line.
  assert.equal(designOptionsCommand({ name: '  Option A  ', assign: false }), 'DESIGNOPTIONS Option A');
  assert.equal(designOptionsCommand({ name: '  Option A  ', assign: true }), 'DESIGNOPTIONS Option A ASSIGN');
  assert.equal(designOptionsCommand({ name: 'Option ASSIGN', assign: false }), null);
  assert.equal(designOptionsCommand({ name: 'Option ASSIGN', assign: true }), null);
  assert.equal(designOptionsCommand({ name: 'bad\u0000name', assign: true }), null);
  assert.equal(normalizedDesignOptionName('myASSIGN'), 'myASSIGN');
  assert.equal(designOptionNameError(''), DESIGN_OPTIONS_INVALID_KEY);
  assert.equal(DESIGN_OPTIONS_INVALID_KEY, 'bim.designoptions.invalid');

  // Global parameters: identifier names, trimmed formula remainder, DELETE
  // gates on the name alone, list rows yield the name before the first '='.
  assert.equal(globalParamCommand('ADD', '  Width ', '  a + b  '), 'GLOBALPARAM ADD Width a + b');
  assert.equal(globalParamCommand('SET', 'Area', 'Width * Height'), 'GLOBALPARAM SET Area Width * Height');
  assert.equal(globalParamCommand('DELETE', '  Width  ', 'not a formula'), 'GLOBALPARAM DELETE Width');
  assert.equal(globalParamCommand('ADD', 'bad-name', '1'), null);
  assert.equal(globalParamCommand('ADD', 'Width', 'bad\nformula'), null);
  assert.equal(globalParamCommand('ADD', 'Width', ''), null);
  assert.equal(normalizedGlobalParamName('  Width  '), 'Width');
  assert.equal(normalizedGlobalParamName('1bad'), null);
  assert.equal(normalizedGlobalParamFormula('  a   +   b  '), 'a   +   b');
  assert.equal(normalizedGlobalParamFormula('bad\u007fformula'), null);
  assert.equal(globalParamEntryName('Width = 12.5'), 'Width');
  assert.equal(globalParamEntryName('Width = 1 == 1'), 'Width');
  assert.equal(globalParamEntryName('bad-name = 1'), null);
  assert.equal(globalParamNameError(''), GLOBAL_PARAMS_INVALID_KEY);
  assert.equal(globalParamFormulaError(''), GLOBAL_PARAMS_INVALID_KEY);
  assert.equal(globalParamInputError('Width', '12.5'), null);
  assert.equal(GLOBAL_PARAMS_INVALID_KEY, 'bim.globalparams.invalid');
});

test('view range validates finite numbers locally and leaves range order to the host', async () => {
  const source = await readModule(PANELS.viewrange.component);
  assert.ok(source.includes('const fieldReady = (field: Field): boolean => {'));
  assert.ok(source.includes("const text = fields[field].trim();"));
  assert.ok(source.includes("return text !== '' && Number.isFinite(Number(text));"));
  assert.ok(source.includes('const valid = FIELDS.every(fieldReady);'));
  assert.ok(source.includes('`VIEWRANGE SET ${parsed.join(\' \')}`'));
  assert.ok(source.includes('const cropEntered = crop.some(value => value.trim() !== \'\');'));
  assert.ok(source.includes('const cropValid = crop.every(value => value.trim() !== \'\')'));
  assert.ok(source.includes('&& cropValues.every(Number.isFinite);'));
  assert.ok(source.includes('cropValues[2] > cropValues[0] && cropValues[3] > cropValues[1]'));
  assert.ok(source.includes('`VIEWRANGE CROP ${cropValues.join(\' \')}`'));
  assert.ok(source.includes("shell.runCommand('VIEWRANGE OFF')"));
  assert.ok(source.includes("shell.runCommand('VIEWRANGE CROP OFF')"));
  assert.doesNotMatch(source, /Math\.(?:min|max|clamp)\(/);
  // A disabled Apply is explained instead of silent; the shell still shows
  // the host's own refusal sentence for a range order the host rejects.
  assert.ok(source.includes('let blockedName: string | null = null;'));
  assert.ok(source.includes('const missingField = FIELDS.find(field => !fieldReady(field));'));
  assert.ok(source.includes('else if (cropEntered && cropCommand === null)'));
  assert.ok(source.includes('bim-viewrange__error" role="alert"'));
  assert.ok(source.includes("{t('status.tool_parameter.invalid', { name: blockedName })}"));
});

test('every input and button carries an accessible name, tooltip and honest disabled gate', async () => {
  const sources = {};
  for (const [name, panel] of Object.entries(PANELS)) {
    sources[name] = await readModule(panel.component);
    const source = sources[name];
    // No form submit and every button is explicitly type="button": Enter in a
    // field never dispatches a half-typed command; Apply/Ret is the only path.
    assert.equal((source.match(/<button\b/g) ?? []).length, (source.match(/type="button"/g) ?? []).length, name);
    assert.doesNotMatch(source, /<form\b|onSubmit=/, name);
    assert.doesNotMatch(source, /onKeyDown=/, name);
    // Every input/button that is not a decorative wrapper is gated or enabled
    // honestly: a typed command is only dispatched when its builder is non-null
    // (or it is a fixed, safe clear command).
    assert.match(source, /shell\.runCommand\(/, name);
    assert.doesNotMatch(source, /try\s*\{[^}]*runCommand|runCommand\([^)]*\)\s*\.catch/, name);
  }

  // View templates.
  const templates = sources.templates;
  assert.ok(templates.includes("title={t('bim.viewtemplates.name')}"));
  assert.ok(templates.includes("aria-label={t('bim.viewtemplates.name')}"));
  assert.ok(templates.includes('aria-invalid={error === null ? undefined : true}'));
  assert.ok(templates.includes('title={template}'));
  assert.ok(templates.includes('aria-pressed={normalizedName === template}'));
  assert.ok(templates.includes("title={saveCommand === null ? t('bim.viewtemplates.invalid') : t('bim.viewtemplates.save')}"));
  assert.ok(templates.includes("title={applyCommand === null ? t('bim.viewtemplates.invalid') : t('bim.viewtemplates.apply')}"));
  assert.ok(templates.includes("title={deleteCommand === null ? t('bim.viewtemplates.invalid') : t('bim.viewtemplates.delete')}"));
  assert.ok(templates.includes('disabled={saveCommand === null}'));
  assert.ok(templates.includes('disabled={applyCommand === null}'));
  assert.ok(templates.includes('disabled={deleteCommand === null}'));
  assert.ok(templates.includes('if (saveCommand !== null) shell.runCommand(saveCommand);'));
  assert.ok(templates.includes('if (applyCommand !== null) shell.runCommand(applyCommand);'));
  assert.ok(templates.includes('if (deleteCommand !== null) shell.runCommand(deleteCommand);'));

  // View filters.
  const filters = sources.filters;
  for (const [className, key] of [
    ['name', 'bim.viewfilters.name'],
    ['category', 'bim.viewfilters.category'],
    ['parameter', 'bim.viewfilters.parameter'],
    ['value', 'bim.viewfilters.value'],
  ]) {
    assert.ok(filters.includes(`className="bim-viewfilters__${className}"`), className);
    assert.ok(filters.includes(`title={t('${key}')}`), `${className} title`);
    assert.ok(filters.includes(`aria-label={t('${key}')}`), `${className} aria`);
  }
  assert.ok(filters.includes('aria-invalid={dirty && nameInvalid ? true : undefined}'));
  assert.ok(filters.includes('aria-invalid={dirty && categoryInvalid ? true : undefined}'));
  assert.ok(filters.includes('aria-invalid={parameterInvalid ? true : undefined}'));
  assert.ok(filters.includes('aria-invalid={valueInvalid ? true : undefined}'));
  assert.ok(filters.includes('title={filter}'));
  assert.ok(filters.includes('aria-pressed={normalizedName === filter}'));
  assert.ok(filters.includes("aria-current={applied ? 'true' : undefined}"));
  assert.ok(filters.includes("data-applied={applied ? 'true' : undefined}"));
  assert.ok(filters.includes("applied ? 'bim-viewfilters__item is-active' : 'bim-viewfilters__item'"));
  assert.ok(filters.includes("const blockedKey = loading ? 'field.loading' : 'bim.dock.browser.no_document';"));
  assert.ok(filters.includes('t(blockedKey)'));
  assert.ok(filters.includes("t('bim.viewfilters.invalid')"));
  assert.ok(filters.includes("t('bim.viewfilters.add')"));
  assert.ok(filters.includes("t('bim.viewfilters.apply')"));
  assert.ok(filters.includes("t('bim.viewfilters.delete')"));
  assert.ok(filters.includes("t('bim.viewfilters.clear')"));
  assert.ok(filters.includes('disabled={!hasDocument || addCommand === null}'));
  assert.ok(filters.includes('disabled={!hasDocument || applyCommand === null}'));
  assert.ok(filters.includes('disabled={!hasDocument || deleteCommand === null}'));
  assert.ok(filters.includes('disabled={!hasDocument}'));
  assert.ok(filters.includes('if (addCommand !== null) shell.runCommand(addCommand);'));
  assert.ok(filters.includes('if (applyCommand !== null) shell.runCommand(applyCommand);'));
  assert.ok(filters.includes('if (deleteCommand !== null) shell.runCommand(deleteCommand);'));

  // Design options.
  const design = sources.design;
  assert.ok(design.includes("title={t('bim.designoptions.name')}"));
  assert.ok(design.includes("aria-label={t('bim.designoptions.name')}"));
  assert.ok(design.includes('aria-invalid={error === null ? undefined : true}'));
  assert.ok(design.includes("title={t('bim.designoptions.assign')}"));
  assert.ok(design.includes('title={option}'));
  assert.ok(design.includes('aria-pressed={normalizedName === option}'));
  assert.ok(design.includes("aria-current={isActive ? 'true' : undefined}"));
  assert.ok(design.includes("title={command === null ? t('bim.designoptions.invalid') : t('bim.designoptions.apply')}"));
  assert.ok(design.includes('disabled={command === null}'));
  assert.ok(design.includes('if (command !== null) shell.runCommand(command);'));

  // Global parameters.
  const global = sources.global;
  assert.ok(global.includes("title={t('bim.globalparams.name')}"));
  assert.ok(global.includes("aria-label={t('bim.globalparams.name')}"));
  assert.ok(global.includes("title={t('bim.globalparams.formula')}"));
  assert.ok(global.includes("aria-label={t('bim.globalparams.formula')}"));
  assert.ok(global.includes('aria-invalid={nameInvalid ? true : undefined}'));
  assert.ok(global.includes('aria-invalid={formulaInvalid ? true : undefined}'));
  assert.ok(global.includes('title={entry}'));
  assert.ok(global.includes('aria-pressed={picked !== null && normalizedName === picked}'));
  assert.ok(global.includes("title={addCommand === null ? t('bim.globalparams.invalid') : t('bim.globalparams.add')}"));
  assert.ok(global.includes("title={setCommand === null ? t('bim.globalparams.invalid') : t('bim.globalparams.set')}"));
  assert.ok(global.includes("title={deleteCommand === null ? t('bim.globalparams.invalid') : t('bim.globalparams.delete')}"));
  assert.ok(global.includes('disabled={addCommand === null}'));
  assert.ok(global.includes('disabled={setCommand === null}'));
  assert.ok(global.includes('disabled={deleteCommand === null}'));
  assert.ok(global.includes('if (addCommand !== null) shell.runCommand(addCommand);'));
  assert.ok(global.includes('if (setCommand !== null) shell.runCommand(setCommand);'));
  assert.ok(global.includes('if (deleteCommand !== null) shell.runCommand(deleteCommand);'));

  // View range.
  const viewRange = sources.viewrange;
  assert.ok(viewRange.includes("aria-label={t('bim.viewrange.title')}"));
  assert.ok(viewRange.includes("title={t(fieldLabelKey(field))}"));
  assert.ok(viewRange.includes("aria-label={t(fieldLabelKey(field))}"));
  assert.ok(viewRange.includes('title={`${t(\'bim.viewrange.crop\')} ${key}`}'));
  assert.ok(viewRange.includes('aria-label={`${t(\'bim.viewrange.crop\')} ${key}`}'));
  assert.ok(viewRange.includes('aria-invalid={invalid ? true : undefined}'));
  assert.ok(viewRange.includes("disabled={!enabled || setCommand === null}"));
  assert.ok(viewRange.includes("disabled={!enabled || range === null}"));
  assert.ok(viewRange.includes("disabled={!enabled || cropCommand === null}"));
  assert.ok(viewRange.includes("disabled={!enabled || range?.crop == null}"));
  assert.ok(viewRange.includes('title={rangeApplyTitle}'));
  assert.ok(viewRange.includes('aria-label={rangeApplyTitle}'));
  assert.ok(viewRange.includes('title={cropApplyTitle}'));
  assert.ok(viewRange.includes('aria-label={cropApplyTitle}'));
  assert.equal((viewRange.match(/\bdisabled=/g) ?? []).length, 6);
  assert.ok(viewRange.includes('if (setCommand !== null) shell.runCommand(setCommand);'));
  assert.ok(viewRange.includes('if (cropCommand !== null) shell.runCommand(cropCommand);'));
});

test('local validation errors render with an alert role and never a fake success', async () => {
  for (const [name, panel] of Object.entries(PANELS)) {
    const source = await readModule(panel.component);
    assert.match(source, /role="alert"/, `${name} has no alert role`);
    assert.ok(
      source.includes('{t(error)}') || source.includes("t('status.tool_parameter.invalid'"),
      `${name} renders no error sentence`,
    );
    assert.doesNotMatch(source, /setStatus\s*\(|setError\s*\(|setSuccess\s*\(/, `${name} fakes state`);
    assert.doesNotMatch(source, /\bTODO\b|\bFIXME\b|\bHACK\b|\bXXX\b/, name);
  }
  // Each panel derives its alert text from the model validation helper.
  assert.ok((await readModule(PANELS.templates.component)).includes('viewTemplateNameError(name)'));
  assert.ok((await readModule(PANELS.filters.component)).includes('viewFilterInputError(name, category, parameter, value)'));
  assert.ok((await readModule(PANELS.design.component)).includes('designOptionNameError(name)'));
  assert.ok((await readModule(PANELS.global.component)).includes('globalParamInputError(name, formula)'));

  // The shell funnel is the only dispatch surface: no extra IPC, no local
  // command text, and no swallowed request promise.
  for (const [name, panel] of Object.entries(PANELS)) {
    const texts = [await readModule(panel.component)];
    for (const model of panel.models) texts.push(await readModule(model));
    for (const text of texts) {
      assert.doesNotMatch(text, IO, `${name} reaches I/O`);
      assert.doesNotMatch(text, CJK, `${name} carries hard-coded CJK`);
      assert.doesNotMatch(text, PRODUCT, `${name} names a product`);
      assert.doesNotMatch(text, /\bTODO\b|\bFIXME\b|\bHACK\b|\bXXX\b/, `${name} has a developer note`);
    }
    for (const model of panel.models) {
      const text = await readModule(model);
      assert.doesNotMatch(text, /from ['"]|require\s*\(/, `${name} model imports something`);
    }
  }
});

test('the list keys stay stable per host row and every panel adds no new catalog key', async () => {
  const templates = await readModule(PANELS.templates.component);
  assert.ok(templates.includes('key={`${template}:${index}`}'));
  const filters = await readModule(PANELS.filters.component);
  assert.ok(filters.includes('key={`${filter}:${index}`}'));
  const design = await readModule(PANELS.design.component);
  assert.ok(design.includes('key={`${option}:${index}`}'));
  const global = await readModule(PANELS.global.component);
  assert.ok(global.includes('key={`${entry}:${index}`}'));

  const catalogs = {
    'zh-CN': await readCatalog('zh-CN'),
    en: await readCatalog('en'),
  };
  const allowed = {
    viewrange: new Set([
      'bim.viewrange.title',
      'bim.viewrange.top',
      'bim.viewrange.cut',
      'bim.viewrange.bottom',
      'bim.viewrange.depth',
      'bim.viewrange.crop',
      'bim.viewrange.apply',
      'bim.viewrange.off',
      'bim.viewrange.crop_off',
      'bim.viewrange.pending',
      'status.tool_parameter.invalid',
    ]),
    templates: new Set([
      'bim.viewtemplates.title',
      'bim.viewtemplates.hint',
      'bim.viewtemplates.name',
      'bim.viewtemplates.save',
      'bim.viewtemplates.apply',
      'bim.viewtemplates.delete',
      'bim.viewtemplates.empty',
      'bim.viewtemplates.invalid',
    ]),
    filters: new Set([
      'bim.viewfilters.title',
      'bim.viewfilters.hint',
      'bim.viewfilters.name',
      'bim.viewfilters.category',
      'bim.viewfilters.parameter',
      'bim.viewfilters.value',
      'bim.viewfilters.add',
      'bim.viewfilters.apply',
      'bim.viewfilters.delete',
      'bim.viewfilters.clear',
      'bim.viewfilters.empty',
      'bim.viewfilters.invalid',
    ]),
    design: new Set([
      'bim.designoptions.title',
      'bim.designoptions.hint',
      'bim.designoptions.name',
      'bim.designoptions.assign',
      'bim.designoptions.apply',
      'bim.designoptions.empty',
      'bim.designoptions.invalid',
    ]),
    global: new Set([
      'bim.globalparams.title',
      'bim.globalparams.hint',
      'bim.globalparams.name',
      'bim.globalparams.formula',
      'bim.globalparams.add',
      'bim.globalparams.set',
      'bim.globalparams.delete',
      'bim.globalparams.empty',
      'bim.globalparams.invalid',
    ]),
  };

  for (const [name, panel] of Object.entries(PANELS)) {
    const texts = [await readModule(panel.component)];
    for (const model of panel.models) texts.push(await readModule(model));
    const referenced = new Set();
    for (const raw of texts) {
      const source = stripCodeComments(raw);
      for (const match of source.matchAll(/bim\.(?:viewrange|viewtemplates|viewfilters|designoptions|globalparams)\.[a-z0-9_]+/g)) {
        referenced.add(match[0]);
      }
      for (const match of source.matchAll(/\bt\('([^']+)'/g)) {
        referenced.add(match[1]);
      }
    }
    assert.ok(referenced.size > 0, `${name} references no key`);
    for (const key of referenced) {
      assert.ok(allowed[name].has(key), `${name} invented or borrowed an unexpected key: ${key}`);
      for (const locale of ['zh-CN', 'en']) {
        const copy = catalogs[locale][key];
        assert.equal(typeof copy, 'string', `${name} ${locale} missing key ${key}`);
        assert.ok(copy.trim().length > 0, `${name} ${locale} empty key ${key}`);
      }
    }
  }
  // The view-range status sentence is an existing shared key, not a new one.
  for (const locale of ['zh-CN', 'en']) {
    assert.ok(catalogs[locale]['status.tool_parameter.invalid'].includes('{name}'));
  }
});

test('the stylesheets stay scoped, wrap in a narrow tray and keep 22px hit targets', async () => {
  for (const [name, panel] of Object.entries(PANELS)) {
    const css = await readModule(panel.css);
    const rules = cssRules(css);
    assert.ok(rules.length > 0, `${name} has no rules`);
    for (const entry of rules) {
      for (const part of entry.selector.split(',')) {
        assert.ok(
          part.trim().startsWith(panel.root),
          `${name} selector escaped ${panel.root}: ${part.trim()}`,
        );
      }
    }
  }

  // Shared action buttons keep the dock's 24px minimum; panel CSS relies on it.
  const dockCss = await readModule('domains/bim/dock.css');
  const action = declarations(dockCss, '.bim-dock .concept-panel__action');
  assert.ok(px(action['min-height'], 'action', 'min-height') >= 24, 'action height >= 24px');

  // View range.
  const rangeCss = await readModule(PANELS.viewrange.css);
  const rangeInput = declarations(rangeCss, '.bim-viewrange__input');
  assert.ok(px(rangeInput.height, 'range input', 'height') >= 22);
  assert.equal(rangeInput.width, '100%');
  assert.equal(rangeInput['min-width'], '0');
  const rangeGrid = declarations(rangeCss, '.bim-viewrange__grid');
  assert.equal(rangeGrid['grid-template-columns'], 'repeat(2, minmax(0, 1fr))');
  assert.equal(rangeGrid['min-width'], '0');
  const rangeActions = declarations(rangeCss, '.bim-viewrange__actions');
  assert.equal(rangeActions['flex-wrap'], 'wrap');
  const rangeField = declarations(rangeCss, '.bim-viewrange__field');
  assert.equal(rangeField['min-width'], '0');
  assert.equal(rangeField['max-width'], '100%');
  assert.equal(declarations(rangeCss, '.bim-viewrange__pending')['overflow-wrap'], 'anywhere');
  assert.equal(declarations(rangeCss, '.bim-viewrange__title')['overflow-wrap'], 'anywhere');
  const rangeError = declarations(rangeCss, '.bim-viewrange__error');
  assert.equal(rangeError['overflow-wrap'], 'anywhere');
  assert.equal(rangeError.color, 'var(--danger)');

  // Templates.
  const templatesCss = await readModule(PANELS.templates.css);
  assert.ok(px(declarations(templatesCss, '.bim-viewtemplates__name').height, 'templates input', 'height') >= 22);
  assert.equal(declarations(templatesCss, '.bim-viewtemplates__name')['max-width'], '100%');
  assert.equal(declarations(templatesCss, '.bim-viewtemplates__field')['max-width'], '100%');
  assert.equal(declarations(templatesCss, '.bim-viewtemplates__field')['min-width'], '0');
  assert.ok(px(declarations(templatesCss, '.bim-viewtemplates__item')['min-height'], 'templates item', 'min-height') >= 22);
  const templatesPick = declarations(templatesCss, '.bim-viewtemplates__pick');
  assert.ok(px(templatesPick['min-height'], 'templates pick', 'min-height') >= 22);
  assert.equal(templatesPick['overflow-wrap'], 'anywhere');
  assert.equal(declarations(templatesCss, '.bim-viewtemplates__list')['max-height'], '12rem');
  assert.equal(declarations(templatesCss, '.bim-viewtemplates__list')['overflow-y'], 'auto');
  assert.equal(declarations(templatesCss, '.bim-viewtemplates__list-wrap')['min-width'], '0');
  assert.equal(declarations(templatesCss, '.bim-viewtemplates__actions')['flex-wrap'], 'wrap');
  assert.ok(templatesCss.includes('.bim-viewtemplates__pick:focus-visible'));

  // Filters.
  const filtersCss = await readModule(PANELS.filters.css);
  for (const selector of [
    '.bim-viewfilters__name',
    '.bim-viewfilters__category',
    '.bim-viewfilters__parameter',
    '.bim-viewfilters__value',
  ]) {
    const input = declarations(filtersCss, selector);
    assert.ok(px(input.height, selector, 'height') >= 22, selector);
    assert.equal(input['max-width'], '100%', selector);
    assert.equal(input['min-width'], '0', selector);
  }
  assert.equal(declarations(filtersCss, '.bim-viewfilters__field')['max-width'], '100%');
  assert.equal(declarations(filtersCss, '.bim-viewfilters__field')['min-width'], '0');
  assert.ok(px(declarations(filtersCss, '.bim-viewfilters__item')['min-height'], 'filters item', 'min-height') >= 22);
  const filtersPick = declarations(filtersCss, '.bim-viewfilters__pick');
  assert.ok(px(filtersPick['min-height'], 'filters pick', 'min-height') >= 22);
  assert.equal(filtersPick['overflow-wrap'], 'anywhere');
  assert.equal(declarations(filtersCss, '.bim-viewfilters__list')['max-height'], '12rem');
  assert.equal(declarations(filtersCss, '.bim-viewfilters__list')['overflow-y'], 'auto');
  assert.equal(declarations(filtersCss, '.bim-viewfilters__list-wrap')['min-width'], '0');
  assert.equal(declarations(filtersCss, '.bim-viewfilters__actions')['flex-wrap'], 'wrap');
  assert.ok(filtersCss.includes('.bim-viewfilters__pick:focus-visible'));

  // Design options.
  const designCss = await readModule(PANELS.design.css);
  assert.ok(px(declarations(designCss, '.bim-designoptions__name').height, 'design input', 'height') >= 22);
  assert.equal(declarations(designCss, '.bim-designoptions__name')['max-width'], '100%');
  assert.equal(declarations(designCss, '.bim-designoptions__field')['max-width'], '100%');
  assert.equal(declarations(designCss, '.bim-designoptions__field')['min-width'], '0');
  const designAssign = declarations(designCss, '.bim-designoptions__assign');
  assert.ok(px(designAssign['min-height'], 'design assign', 'min-height') >= 22);
  assert.equal(designAssign['max-width'], '100%');
  assert.ok(px(declarations(designCss, '.bim-designoptions__item')['min-height'], 'design item', 'min-height') >= 22);
  const designPick = declarations(designCss, '.bim-designoptions__pick');
  assert.ok(px(designPick['min-height'], 'design pick', 'min-height') >= 22);
  assert.equal(designPick['overflow-wrap'], 'anywhere');
  assert.equal(declarations(designCss, '.bim-designoptions__list')['max-height'], '12rem');
  assert.equal(declarations(designCss, '.bim-designoptions__list')['overflow-y'], 'auto');
  assert.equal(declarations(designCss, '.bim-designoptions__list-wrap')['min-width'], '0');
  assert.equal(declarations(designCss, '.bim-designoptions__actions')['flex-wrap'], 'wrap');
  assert.ok(designCss.includes('.bim-designoptions__pick:focus-visible'));
  assert.ok(designCss.includes('.bim-designoptions__pick[aria-pressed="true"]'));

  // Global parameters.
  const globalCss = await readModule(PANELS.global.css);
  for (const selector of ['.bim-globalparams__name', '.bim-globalparams__formula']) {
    const input = declarations(globalCss, selector);
    assert.ok(px(input.height, selector, 'height') >= 22, selector);
    assert.equal(input['max-width'], '100%', selector);
    assert.equal(input['min-width'], '0', selector);
  }
  assert.equal(declarations(globalCss, '.bim-globalparams__field')['max-width'], '100%');
  assert.equal(declarations(globalCss, '.bim-globalparams__field')['min-width'], '0');
  assert.ok(px(declarations(globalCss, '.bim-globalparams__item')['min-height'], 'global item', 'min-height') >= 22);
  const globalPick = declarations(globalCss, '.bim-globalparams__pick');
  assert.ok(px(globalPick['min-height'], 'global pick', 'min-height') >= 22);
  assert.equal(globalPick['overflow-wrap'], 'anywhere');
  assert.equal(declarations(globalCss, '.bim-globalparams__list')['max-height'], '12rem');
  assert.equal(declarations(globalCss, '.bim-globalparams__list')['overflow-y'], 'auto');
  assert.equal(declarations(globalCss, '.bim-globalparams__list-wrap')['min-width'], '0');
  assert.equal(declarations(globalCss, '.bim-globalparams__actions')['flex-wrap'], 'wrap');
  assert.ok(globalCss.includes('.bim-globalparams__pick:focus-visible'));
  assert.ok(globalCss.includes('.bim-globalparams__pick[aria-pressed="true"]'));
});
