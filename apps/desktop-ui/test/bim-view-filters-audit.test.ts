// BIM view filters panel audit.
//
// The panel is a thin mirror of the host's document store
// (`cad_status.viewFilters`) and session applied list
// (`cad_status.activeViewFilters`); it emits only the real
// `VIEWFILTER ADD|APPLY|DELETE|CLEAR` command lines on the shell's one funnel.
// These contracts pin the states the audit walked: loading, no-document, empty,
// malformed projections, local validation and error roles, applied markers, the
// ADD-only `PARAM` keyword ambiguity, long names/tooltips, honest disabled
// gates/titles, native keyboard/focus (the inline panel has no dialog, close
// control or Escape handler to guard), stable list keys, catalog-key closure
// without new keys, no direct I/O or status writes, and the scoped CSS with
// 22px touch targets and narrow-tray wrapping/scroll rules. Source contracts
// and the pure model only (no DOM mount, no build/test command).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  VIEW_FILTER_CATEGORY_MAX_CHARS,
  VIEW_FILTER_INVALID_KEY,
  VIEW_FILTER_NAME_MAX_CHARS,
  VIEW_FILTER_PARAMETER_MAX_CHARS,
  VIEW_FILTER_VALUE_MAX_CHARS,
  normalizedActiveViewFilters,
  normalizedViewFilterCategory,
  normalizedViewFilterName,
  normalizedViewFilterParameter,
  normalizedViewFilterValue,
  viewFilterAddCommand,
  viewFilterCategoryError,
  viewFilterClearCommand,
  viewFilterHasParamToken,
  viewFilterInputError,
  viewFilterIsActive,
  viewFilterListCommand,
  viewFilterNameCommand,
  viewFilterNameError,
} from '../src/domains/bim/view-filters-model.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:Revit|AutoCAD|AutoDesk|SolidWorks|ArchiCAD|SketchUp|YACR)\b/i;
const DIRECT_IO = /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)|Object\.assign\(shell\.status/;
const DEV_NOTE = /\bTODO\b|\bFIXME\b|\bHACK\b|\bXXX\b/;

const PANEL_KEYS = [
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
];
const SHARED_STATE_KEYS = ['field.loading', 'bim.dock.browser.no_document'];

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

function px(value, label) {
  const number = Number.parseFloat(value ?? '');
  assert.ok(Number.isFinite(number), `${label} has no numeric value (got ${value})`);
  return number;
}

function literalKeys(source) {
  return [...new Set([...source.matchAll(/\bt\('([^']+)'/g)].map(match => match[1]))].sort();
}

function grammarAccepts(command) {
  assert.ok(command.startsWith('VIEWFILTER '), `unexpected selector: ${command}`);
  return ARCHITECTURE_ARGUMENT_COMMANDS.VIEWFILTER.parse(command.slice('VIEWFILTER '.length));
}

test('loading, no-document, empty and ready list states stay distinct', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  // The real status projections are read each render; no local list store.
  assert.ok(source.includes('const rawFilters = shell.status?.viewFilters;'));
  assert.ok(source.includes('Array.isArray(rawFilters)'));
  assert.ok(source.includes("typeof entry === 'string' && entry.trim() !== ''"));
  assert.ok(source.includes('filters.length === 0'));
  assert.ok(source.includes("{t('bim.viewfilters.empty')}"));
  assert.equal((source.match(/useState\(/g) ?? []).length, 4);
  assert.equal((source.match(/useState\(''\)/g) ?? []).length, 4, 'initial drafts are empty');
  assert.doesNotMatch(source, /setFilters|setTemplates|setActiveFilters|setApplied/);
  // Loading and no-document reuse the existing shared copy and replace the
  // empty list sentence instead of claiming the document stores no filters.
  assert.ok(source.includes('const loading = shell.status?.loading === true;'));
  assert.ok(
    source.includes("const hasDocument = typeof shell.status?.documentLabel === 'string'"),
  );
  assert.ok(source.includes('&& shell.status.documentLabel.length > 0'));
  assert.ok(source.includes('&& !loading;'));
  assert.ok(
    source.includes("const blockedKey = loading ? 'field.loading' : 'bim.dock.browser.no_document';"),
  );
  assert.ok(source.includes('{t(blockedKey)}'));
  assert.ok(
    source.includes("{!hasDocument ? (") &&
      source.includes('bim-viewfilters__empty" role="status"'),
  );
  // Applied filters come from the host's active projection via the pure model;
  // no optimistic marker is invented.
  assert.ok(
    source.includes('const activeFilters = normalizedActiveViewFilters(shell.status?.activeViewFilters);'),
  );
  assert.ok(source.includes('const applied = viewFilterIsActive(filter, activeFilters);'));
  assert.ok(source.includes('aria-current={applied ? \'true\' : undefined}'));
  assert.ok(source.includes('data-applied={applied ? \'true\' : undefined}'));
  // Local validation stays quiet on the pristine (all-empty) draft and shows
  // the model alert once the user types.
  assert.ok(
    source.includes("const dirty = name !== '' || category !== '' || parameter !== '' || value !== '';"),
  );
  assert.ok(source.includes('{error !== null && dirty ? ('));
  assert.ok(source.includes('role="alert"'));
  assert.ok(source.includes('{t(error)}'));
});

test('empty and malformed status projections never invent filters or active markers', () => {
  assert.deepEqual(normalizedActiveViewFilters(undefined), []);
  assert.deepEqual(normalizedActiveViewFilters(null), []);
  assert.deepEqual(normalizedActiveViewFilters('Alpha'), []);
  assert.deepEqual(normalizedActiveViewFilters({ Alpha: true }), []);
  assert.deepEqual(normalizedActiveViewFilters(['Alpha', ' Zeta ', 'Alpha', 7, '', 'bad\nname']), [
    'Alpha',
    'Zeta',
  ]);
  assert.equal(viewFilterIsActive('Alpha', normalizedActiveViewFilters(['Alpha'])), true);
  assert.equal(viewFilterIsActive('Alpha', []), false);
  assert.equal(viewFilterIsActive('Alpha', undefined), false);
  assert.equal(viewFilterIsActive(' alpha ', ['Alpha']), false);
});

test('ADD refuses the reserved PARAM keyword token while APPLY/DELETE stay addressable', () => {
  // The helper matches whole ASCII case-insensitive tokens only.
  assert.equal(viewFilterHasParamToken('PARAM'), true);
  assert.equal(viewFilterHasParamToken('param'), true);
  assert.equal(viewFilterHasParamToken('A  Param  B'), true);
  assert.equal(viewFilterHasParamToken('A\nparam\nB'), true);
  assert.equal(viewFilterHasParamToken('MyPARAM'), false);
  assert.equal(viewFilterHasParamToken('Parameter'), false);
  assert.equal(viewFilterHasParamToken(''), false);
  assert.equal(viewFilterHasParamToken('   '), false);

  // A PARAM token in any ADD field would split the line (or add a second
  // delimiter), so the whole ADD is refused and shows the invalid alert.
  assert.equal(viewFilterAddCommand('A B PARAM C', 'Walls'), null);
  assert.equal(viewFilterAddCommand('A B param C', 'Walls'), null);
  assert.equal(viewFilterAddCommand('Coordination', 'PARAM'), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', 'PARAM', '1'), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', 'param', '1'), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', 'Level', 'A PARAM B'), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', 'Level', 'param'), null);
  assert.equal(viewFilterInputError('A B PARAM C', 'Walls'), VIEW_FILTER_INVALID_KEY);
  assert.equal(viewFilterInputError('Coordination', 'PARAM'), VIEW_FILTER_INVALID_KEY);
  assert.equal(viewFilterInputError('Coordination', 'Walls', 'PARAM', '1'), VIEW_FILTER_INVALID_KEY);
  assert.equal(
    viewFilterInputError('Coordination', 'Walls', 'Level', 'A PARAM B'),
    VIEW_FILTER_INVALID_KEY,
  );
  // Tokens that merely contain the word are ordinary text.
  assert.equal(
    viewFilterAddCommand('Coordination', 'Walls', 'Level', 'MyPARAM'),
    'VIEWFILTER ADD Coordination Walls PARAM Level MyPARAM',
  );
  assert.equal(
    viewFilterInputError('Coordination', 'Walls', 'Level', 'MyPARAM'),
    null,
  );

  // APPLY/DELETE take the whole rest of the line as the name, so a stored name
  // carrying the word remains addressable (the name rule itself allows it).
  assert.equal(normalizedViewFilterName('A PARAM B'), 'A PARAM B');
  assert.equal(viewFilterNameError('A PARAM B'), null);
  assert.equal(viewFilterNameCommand('APPLY', 'A PARAM B'), 'VIEWFILTER APPLY A PARAM B');
  assert.equal(viewFilterNameCommand('DELETE', 'A PARAM B'), 'VIEWFILTER DELETE A PARAM B');
  assert.equal(grammarAccepts('VIEWFILTER APPLY A PARAM B'), true);
  assert.equal(grammarAccepts('VIEWFILTER DELETE A PARAM B'), true);

  // Every command the panel can emit passes the local argument grammar.
  for (const command of [
    viewFilterAddCommand('Coordination', 'Walls'),
    viewFilterAddCommand('  Plan Level 1  ', '  *  '),
    viewFilterAddCommand('Coordination', 'Walls', ' Level ', ' First Floor '),
    viewFilterAddCommand('Coordination', 'Walls', 'Level', 'MyPARAM'),
    viewFilterNameCommand('APPLY', ' Plan Level 1 '),
    viewFilterNameCommand('DELETE', 'Coordination'),
    viewFilterClearCommand(),
  ]) {
    assert.ok(command !== null, `expected a command, got null`);
    assert.equal(grammarAccepts(command), true, `grammar rejected ${command}`);
  }
});

test('name, category, parameter and value validation keeps the host bounds', () => {
  const longName = '\u957f'.repeat(VIEW_FILTER_NAME_MAX_CHARS);
  const longCategory = '\u7c7b'.repeat(VIEW_FILTER_CATEGORY_MAX_CHARS);
  const longParameter = '\u53c2'.repeat(VIEW_FILTER_PARAMETER_MAX_CHARS);
  const longValue = '\u503c'.repeat(VIEW_FILTER_VALUE_MAX_CHARS);
  assert.equal(
    viewFilterAddCommand(longName, longCategory, longParameter, longValue),
    `VIEWFILTER ADD ${longName} ${longCategory} PARAM ${longParameter} ${longValue}`,
  );
  assert.equal(normalizedViewFilterName('\u{1F600}'.repeat(VIEW_FILTER_NAME_MAX_CHARS)),
    '\u{1F600}'.repeat(VIEW_FILTER_NAME_MAX_CHARS));
  assert.equal(normalizedViewFilterName('\u{1F600}'.repeat(VIEW_FILTER_NAME_MAX_CHARS + 1)), null);
  assert.equal(viewFilterAddCommand('', 'Walls'), null);
  assert.equal(viewFilterAddCommand('Plan', ''), null);
  assert.equal(viewFilterAddCommand('Plan', 'Wa lls'), null);
  assert.equal(viewFilterAddCommand('Plan', 'Walls', 'Level', ''), null);
  assert.equal(viewFilterAddCommand('Plan', 'Walls', '', '1'), null);
  for (const bad of ['bad\u0000x', 'bad\u001fx', 'bad\u007fx', 'bad\u0080x', 'bad\u009fx']) {
    assert.equal(normalizedViewFilterName(bad), null, JSON.stringify(bad));
    assert.equal(normalizedViewFilterCategory(bad), null, JSON.stringify(bad));
    assert.equal(normalizedViewFilterParameter(bad), null, JSON.stringify(bad));
    assert.equal(normalizedViewFilterValue(bad), null, JSON.stringify(bad));
    assert.equal(viewFilterNameCommand('APPLY', bad), null, JSON.stringify(bad));
  }
  assert.equal(viewFilterNameError(''), VIEW_FILTER_INVALID_KEY);
  assert.equal(viewFilterCategoryError('Wa lls'), VIEW_FILTER_INVALID_KEY);
  assert.equal(viewFilterNameCommand('ADD', 'Plan'), null);
  assert.equal(viewFilterNameCommand('LIST', 'Plan'), null);
});

test('the component dispatches only the four real VIEWFILTER actions on the shell funnel', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  const model = await readModule('domains/bim/view-filters-model.ts');
  assert.match(source, /export function BimViewFiltersBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, 4);
  assert.ok(source.includes('viewFilterAddCommand(name, category, parameter, value)'));
  assert.ok(source.includes("viewFilterNameCommand('APPLY', name)"));
  assert.ok(source.includes("viewFilterNameCommand('DELETE', name)"));
  assert.ok(source.includes('viewFilterClearCommand()'));
  assert.ok(source.includes('shell.runCommand(addCommand)'));
  assert.ok(source.includes('shell.runCommand(applyCommand)'));
  assert.ok(source.includes('shell.runCommand(deleteCommand)'));
  assert.ok(source.includes('shell.runCommand(clearCommand)'));
  // LIST is the model's completeness helper only; the panel reads the status
  // list and never dispatches it (or invents SAVE/RENAME/SELECT actions).
  assert.equal(viewFilterListCommand(), 'VIEWFILTER LIST');
  assert.equal(viewFilterClearCommand(), 'VIEWFILTER CLEAR');
  assert.equal(source.includes('viewFilterListCommand'), false);
  assert.doesNotMatch(stripCodeComments(model), /VIEWFILTER (?:RENAME|SAVE|SET|TOGGLE)/);
  assert.doesNotMatch(stripCodeComments(model), /from ['"]|require\s*\(/);
});

test('inputs, rows and buttons carry names, tooltips and honest disabled gates', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  for (const [className, key] of [
    ['name', 'bim.viewfilters.name'],
    ['category', 'bim.viewfilters.category'],
    ['parameter', 'bim.viewfilters.parameter'],
    ['value', 'bim.viewfilters.value'],
  ]) {
    assert.ok(source.includes(`className="bim-viewfilters__${className}"`), className);
    assert.ok(source.includes(`title={t('${key}')}`), `${className} title`);
    assert.ok(source.includes(`aria-label={t('${key}')}`), `${className} aria`);
  }
  assert.ok(source.includes('aria-invalid={dirty && nameInvalid ? true : undefined}'));
  assert.ok(source.includes('aria-invalid={dirty && categoryInvalid ? true : undefined}'));
  assert.ok(source.includes('aria-invalid={parameterInvalid ? true : undefined}'));
  assert.ok(source.includes('aria-invalid={valueInvalid ? true : undefined}'));
  // Rows show the full host name in the tooltip and mark selection/applied
  // independently.
  assert.ok(source.includes('title={filter}'));
  assert.ok(source.includes('aria-pressed={normalizedName === filter}'));
  assert.ok(source.includes("aria-current={applied ? 'true' : undefined}"));
  assert.ok(source.includes("data-applied={applied ? 'true' : undefined}"));
  assert.ok(
    source.includes("applied ? 'bim-viewfilters__item is-active' : 'bim-viewfilters__item'"),
  );
  // Every command button names what it does, explains an invalid or blocked
  // state and is disabled until a loaded document plus valid command exists.
  assert.ok(source.includes("const blockedKey = loading ? 'field.loading' : 'bim.dock.browser.no_document';"));
  assert.ok(source.includes('t(blockedKey)'));
  for (const key of [
    'bim.viewfilters.add',
    'bim.viewfilters.apply',
    'bim.viewfilters.delete',
    'bim.viewfilters.clear',
    'bim.viewfilters.invalid',
  ]) {
    assert.ok(source.includes(`t('${key}')`), `missing button title key ${key}`);
  }
  assert.ok(source.includes('disabled={!hasDocument || addCommand === null}'));
  assert.ok(source.includes('disabled={!hasDocument || applyCommand === null}'));
  assert.ok(source.includes('disabled={!hasDocument || deleteCommand === null}'));
  assert.ok(source.includes('disabled={!hasDocument}'));
  assert.equal((source.match(/\bdisabled=/g) ?? []).length, 4);
  assert.ok(source.includes('if (addCommand !== null) shell.runCommand(addCommand);'));
  assert.ok(source.includes('if (applyCommand !== null) shell.runCommand(applyCommand);'));
  assert.ok(source.includes('if (deleteCommand !== null) shell.runCommand(deleteCommand);'));
  assert.ok(source.includes('if (hasDocument) shell.runCommand(clearCommand);'));
});

test('keyboard and focus stay native: no fabricated dialog, Escape or submit path', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  assert.equal((source.match(/<button\b/g) ?? []).length, 5);
  assert.equal((source.match(/type="button"/g) ?? []).length, 5);
  assert.equal((source.match(/<label\b/g) ?? []).length, 4);
  assert.equal((source.match(/type="text"/g) ?? []).length, 4);
  assert.equal((source.match(/onChange=/g) ?? []).length, 4);
  // Inline tray panel: no form submit, no implicit Enter dispatch, no autofocus
  // or focus steal, no dialog/close/Escape/busy-close behavior to guard.
  assert.doesNotMatch(
    source,
    /<form\b|onSubmit=|onKeyDown=|onKeyUp=|onKeyPress=|autoFocus|role="dialog"|aria-modal|Escape/,
  );
  // Rows are keyboard-focusable buttons that fill the draft without stealing
  // a local selection copy, and their keys stay stable per host row.
  assert.ok(source.includes('onClick={() => setName(filter)}'));
  assert.ok(source.includes('key={`${filter}:${index}`}'));
  assert.doesNotMatch(source, /key=\{index\}|key=\{i\}/);
  // The stylesheet gives the pick rows a visible keyboard focus outline.
  const css = await readModule('domains/bim/view-filters.css');
  assert.ok(css.includes('.bim-viewfilters__pick:focus-visible'));
});

test('long names and optional tokens remain bounded and the row keeps the full title', async () => {
  const longName = '\u957f'.repeat(64);
  assert.equal(normalizedViewFilterName(longName), longName);
  assert.equal(viewFilterNameCommand('DELETE', longName), `VIEWFILTER DELETE ${longName}`);
  assert.equal(
    viewFilterAddCommand(longName, 'Walls'),
    `VIEWFILTER ADD ${longName} Walls`,
  );
  assert.equal(
    viewFilterAddCommand('Coordination', 'Walls', 'Description', '\u503c'.repeat(128)),
    `VIEWFILTER ADD Coordination Walls PARAM Description ${'\u503c'.repeat(128)}`,
  );
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  const css = await readModule('domains/bim/view-filters.css');
  // Rows wrap arbitrarily long names, keep the full name as the tooltip and
  // live in a bounded scroll area; inputs cap themselves at the tray width.
  assert.ok(source.includes('title={filter}'));
  assert.equal(declarations(css, '.bim-viewfilters__pick')['overflow-wrap'], 'anywhere');
  assert.equal(declarations(css, '.bim-viewfilters__item')['min-height'], '22px');
  assert.equal(declarations(css, '.bim-viewfilters__list')['max-height'], '12rem');
  assert.equal(declarations(css, '.bim-viewfilters__list')['overflow-y'], 'auto');
  assert.equal(declarations(css, '.bim-viewfilters__list-wrap')['min-width'], '0');
});

test('the panel adds no catalog key and uses only the known panel and shared keys', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  const model = await readModule('domains/bim/view-filters-model.ts');
  const referenced = new Set();
  for (const text of [source, model]) {
    for (const match of text.matchAll(/bim\.viewfilters\.[a-z0-9_]+/g)) {
      referenced.add(match[0]);
    }
  }
  assert.deepEqual([...referenced].sort(), [...PANEL_KEYS].sort());
  const allowedLiteralKeys = new Set(PANEL_KEYS);
  for (const key of literalKeys(source)) {
    assert.ok(allowedLiteralKeys.has(key), `unexpected literal t() key ${key}`);
  }
  for (const key of SHARED_STATE_KEYS) {
    assert.ok(source.includes(`'${key}'`), `component does not reference shared key ${key}`);
  }
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of [...PANEL_KEYS, ...SHARED_STATE_KEYS, 'bim.viewfilters.title']) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
    }
  }
});

test('no hard-coded CJK, product name, developer note, I/O or status write', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  const model = await readModule('domains/bim/view-filters-model.ts');
  const css = await readModule('domains/bim/view-filters.css');
  for (const [label, text] of [['component', source], ['model', model], ['css', css]]) {
    assert.equal(CJK.test(text), false, `${label} carries hard-coded CJK`);
    assert.doesNotMatch(stripCodeComments(text), PRODUCT, `${label} names a product`);
    assert.doesNotMatch(text, DIRECT_IO, `${label} reaches I/O`);
    assert.doesNotMatch(stripCodeComments(text), DEV_NOTE, `${label} has a developer note`);
  }
  for (const [label, text] of [['component', source], ['model', model]]) {
    assert.doesNotMatch(text, STATUS_WRITE, `${label} writes shell.status`);
  }
  assert.doesNotMatch(source, /shell\.status\s*=(?!=)/);
  assert.doesNotMatch(source, /setStatus\s*\(|setError\s*\(|setSuccess\s*\(/);
});

test('the stylesheet stays scoped, wraps, scrolls and keeps 22px touch targets', async () => {
  const css = await readModule('domains/bim/view-filters.css');
  const rules = cssRules(css);
  assert.ok(rules.length > 0);
  for (const entry of rules) {
    for (const part of entry.selector.split(',')) {
      assert.ok(
        part.trim().startsWith('.bim-viewfilters'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
  const root = declarations(css, '.bim-viewfilters');
  assert.equal(root['min-width'], '0');
  const pick = declarations(css, '.bim-viewfilters__pick');
  assert.ok(px(pick['min-height'], 'pick min-height') >= 22);
  assert.equal(pick['overflow-wrap'], 'anywhere');
  assert.equal(pick['text-align'], 'left');
  assert.equal(declarations(css, '.bim-viewfilters__item')['min-height'], '22px');
  const list = declarations(css, '.bim-viewfilters__list');
  assert.equal(list['max-height'], '12rem');
  assert.equal(list['overflow-y'], 'auto');
  assert.equal(declarations(css, '.bim-viewfilters__list-wrap')['min-width'], '0');
  assert.equal(declarations(css, '.bim-viewfilters__list-wrap')['overflow-x'], 'hidden');
  for (const selector of [
    '.bim-viewfilters__name',
    '.bim-viewfilters__category',
    '.bim-viewfilters__parameter',
    '.bim-viewfilters__value',
  ]) {
    const input = declarations(css, selector);
    assert.ok(px(input.height, `${selector} height`) >= 22, selector);
    assert.equal(input['max-width'], '100%', selector);
    assert.equal(input['min-width'], '0', selector);
  }
  assert.equal(declarations(css, '.bim-viewfilters__field')['max-width'], '100%');
  assert.equal(declarations(css, '.bim-viewfilters__field')['min-width'], '0');
  assert.equal(declarations(css, '.bim-viewfilters__actions')['flex-wrap'], 'wrap');
  assert.equal(declarations(css, '.bim-viewfilters__error')['overflow-wrap'], 'anywhere');
  assert.equal(declarations(css, '.bim-viewfilters__empty')['overflow-wrap'], 'anywhere');
  assert.ok(css.includes('.bim-viewfilters__pick:focus-visible'));
  assert.ok(css.includes('.bim-viewfilters__pick[aria-pressed="true"]'));
  assert.ok(css.includes('.bim-viewfilters__item.is-active'));
  // No fixed input width may exceed the ~274px inner width of the 286px BIM
  // dock column unless the rule also caps it at 100%.
  const widthPattern = /[^{}]*\{([^}]*)\}/g;
  let rule;
  while ((rule = widthPattern.exec(stripCssComments(css))) !== null) {
    const width = /(?:^|;)\s*width:\s*([\d.]+)rem/.exec(rule[1]);
    if (width === null) continue;
    if (Number(width[1]) * 16 <= 274) continue;
    assert.match(rule[1], /max-width:\s*100%/, `${width[1]}rem width needs max-width:100%`);
  }
  // The shared action rules keep the panel's four buttons at >=22px inside the
  // BIM dock (24px) and wherever they fall back to the generic panel (26px).
  const dockCss = await readModule('domains/bim/dock.css');
  const dockAction = declarations(dockCss, '.bim-dock .concept-panel__action');
  assert.ok(px(dockAction['min-height'], 'dock action min-height') >= 22);
  const sharedCss = await readModule('style.css');
  const sharedAction = declarations(sharedCss, '.concept-panel__action');
  assert.ok(px(sharedAction['min-height'], 'shared action min-height') >= 22);
});
