// Contract tests for the title-bar InfoCenter command search.
//
// The search itself is a real `filterCommandSuggestions` list over the shared
// catalog, aliases, history and rendered domain; these tests pin the pure row
// decisions (`commands/infocenter.ts`), the bilingual catalog keys, the
// component's combobox/listbox/keyboard wiring, the TitleBar integration that
// preserves the existing QAT/ThemeToggle/language controls, and the CSS stacking
// / compact-layout rules. No React DOM is rendered.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  INFO_CENTER_LIMIT,
  firstEnabledInfoCenterIndex,
  infoCenterEnterIndex,
  infoCenterRow,
  infoCenterRows,
  infoCenterTarget,
  stepInfoCenterIndex,
} from '../src/commands/infocenter.ts';

const CATALOG_KEYS = {
  'infocenter.search_label': { 'zh-CN': '搜索命令', en: 'Search commands' },
  'infocenter.search_placeholder': { 'zh-CN': '键入关键字或短语', en: 'Type a keyword or phrase' },
  'infocenter.clear': { 'zh-CN': '清除搜索', en: 'Clear search' },
  'infocenter.results': { 'zh-CN': '命令搜索结果', en: 'Command search results' },
  'infocenter.no_results': { 'zh-CN': '没有匹配的命令', en: 'No matching commands' },
};

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

function suggestion(patch: Record<string, unknown> = {}) {
  return {
    id: 'LINE',
    labelKey: 'draw.kind.line',
    icon: 'line',
    supported: true,
    ...patch,
  };
}

test('InfoCenter copy exists in both catalogs and the key sets stay identical', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [key, values] of Object.entries(CATALOG_KEYS)) {
    assert.equal(zh[key], values['zh-CN'], `zh-CN ${key}`);
    assert.equal(en[key], values.en, `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, `${key} is non-empty`);
  }
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs share one key set');
});

test('InfoCenter.tsx and TitleBar.tsx carry no hardcoded CJK and use the literal catalog keys', async () => {
  const source = await readModule('components/InfoCenter.tsx');
  const titlebar = await readModule('components/TitleBar.tsx');
  assert.equal(CJK.test(source), false, 'InfoCenter.tsx has no hardcoded CJK');
  assert.equal(CJK.test(titlebar), false, 'TitleBar.tsx has no hardcoded CJK');
  for (const key of Object.keys(CATALOG_KEYS)) {
    assert.ok(source.includes(`t('${key}')`), `InfoCenter.tsx uses t('${key}')`);
  }
  assert.ok(source.includes("import './infocenter.css';"), 'InfoCenter imports its own stylesheet');
});

test('row rules dispatch alias targets, refuse unsupported rows, and use the shared reason keys', () => {
  assert.equal(INFO_CENTER_LIMIT >= 8 && INFO_CENTER_LIMIT <= 10, true);

  const canonical = suggestion();
  const enabled = infoCenterRow(canonical, () => true);
  assert.equal(enabled.target, 'LINE');
  assert.equal(enabled.enabled, true);
  assert.equal(enabled.reasonKey, null);

  // An alias row asks admission about the canonical target and runs the target.
  const alias = suggestion({ id: 'L', target: 'LINE' });
  const seen: string[] = [];
  const aliasRow = infoCenterRow(alias, id => {
    seen.push(id);
    return id === 'LINE';
  });
  assert.deepEqual(seen, ['LINE'], 'admission is asked about the canonical target');
  assert.equal(aliasRow.target, 'LINE');
  assert.equal(aliasRow.enabled, true);
  assert.equal(aliasRow.reasonKey, null);
  assert.equal(infoCenterTarget(alias), 'LINE');
  assert.equal(infoCenterTarget(canonical), 'LINE');

  // `supported: false` stays disabled and keeps the suggestion's own reason.
  const domainRefused = suggestion({ id: 'WALL', supported: false, reasonKey: 'command.domain' });
  const refused = infoCenterRow(domainRefused, () => true);
  assert.equal(refused.enabled, false);
  assert.equal(refused.reasonKey, 'command.domain');

  // `supported: true` but admission false right now stays disabled with the
  // shared reason helper instead of faking a run.
  const gated = infoCenterRow(suggestion(), () => false, { status: null });
  assert.equal(gated.enabled, false);
  assert.equal(gated.reasonKey, 'command.unsupported');
  const domainGated = infoCenterRow(suggestion({ id: 'WALL' }), () => false, { domain: 'cad2d' });
  assert.equal(domainGated.enabled, false);
  assert.equal(domainGated.reasonKey, 'command.domain');
});

test('arrow navigation and Enter only choose enabled rows', () => {
  const rows = infoCenterRows([
    suggestion({ id: 'A' }),
    suggestion({ id: 'B', supported: false, reasonKey: 'command.unsupported' }),
    suggestion({ id: 'C' }),
  ], () => true);

  assert.equal(firstEnabledInfoCenterIndex(rows), 0);
  assert.equal(stepInfoCenterIndex(rows, -1, 1), 0, 'down from nothing starts at the first enabled row');
  assert.equal(stepInfoCenterIndex(rows, 0, 1), 2, 'down skips the disabled row');
  assert.equal(stepInfoCenterIndex(rows, 2, 1), 0, 'down wraps');
  assert.equal(stepInfoCenterIndex(rows, 0, -1), 2, 'up wraps to the last enabled row');
  assert.equal(stepInfoCenterIndex(rows, -1, -1), 2, 'up from nothing starts at the last enabled row');
  assert.equal(stepInfoCenterIndex(rows, 1, 1), 2, 'a disabled starting index still moves forward');
  assert.equal(stepInfoCenterIndex(rows, 1, -1), 0, 'a disabled starting index still moves backward');

  assert.equal(infoCenterEnterIndex(rows, 0), 0, 'the highlighted enabled row runs');
  assert.equal(infoCenterEnterIndex(rows, 2), 2);
  assert.equal(infoCenterEnterIndex(rows, -1), 0, 'no highlight runs the first enabled row');
  assert.equal(infoCenterEnterIndex(rows, 1), -1, 'a disabled highlight never runs another row');

  const none = infoCenterRows([suggestion({ id: 'B', supported: false, reasonKey: 'command.unsupported' })], () => true);
  assert.equal(firstEnabledInfoCenterIndex(none), -1);
  assert.equal(stepInfoCenterIndex(none, -1, 1), -1);
  assert.equal(infoCenterEnterIndex(none, -1), -1);
});

test('InfoCenter wires a real filtered search over history, aliases and the rendered domain', async () => {
  const source = await readModule('components/InfoCenter.tsx');
  assert.ok(source.includes("import { filterCommandSuggestions } from '../commands/command-suggestions.ts';"));
  assert.ok(source.includes("import { useRenderedDomain } from '../domains/ui/use-domain.ts';"));
  assert.ok(source.includes('const domain = useRenderedDomain(shell.status);'));
  assert.ok(source.includes('filterCommandSuggestions(query, {'));
  assert.ok(source.includes('history: shell.history,'));
  assert.ok(source.includes('aliases: shell.commandAliases as readonly CommandAlias[],'));
  assert.ok(source.includes('limit: INFO_CENTER_LIMIT,'));
  assert.ok(source.includes('infoCenterRows(suggestions, shell.canCommand, {'));
  // Empty input never opens a panel; no matches show the honest empty sentence.
  assert.ok(source.includes('const hasQuery = query.trim().length > 0;'));
  assert.ok(source.includes('const panelOpen = open && hasQuery;'));
  assert.ok(source.includes("t('infocenter.no_results')"));
  assert.ok(source.includes('rows.length === 0'));
});

test('InfoCenter exposes valid combobox/listbox ARIA and keeps the clear affordance', async () => {
  const source = await readModule('components/InfoCenter.tsx');
  assert.ok(source.includes('role="combobox"'));
  assert.ok(source.includes('aria-label={t(\'infocenter.search_label\')}'));
  assert.ok(source.includes('aria-expanded={panelOpen}'));
  assert.ok(source.includes('aria-controls={LIST_ID}'));
  assert.ok(source.includes('aria-activedescendant={activeId}'));
  assert.ok(source.includes('aria-autocomplete="list"'));
  assert.ok(source.includes('placeholder={t(\'infocenter.search_placeholder\')}'));
  assert.ok(source.includes('role="listbox"'));
  assert.ok(source.includes('aria-label={t(\'infocenter.results\')}'));
  assert.ok(source.includes('role="option"'));
  assert.ok(source.includes('aria-selected={active}'));
  // The clear button exists only while there is text.
  assert.ok(source.includes("query === '' ? null : ("));
  assert.ok(source.includes("aria-label={t('infocenter.clear')}"));
});

test('InfoCenter keyboard, outside press, window blur/resize and row activation stay honest', async () => {
  const source = await readModule('components/InfoCenter.tsx');
  assert.ok(source.includes("event.key === 'ArrowDown'"));
  assert.ok(source.includes("event.key === 'ArrowUp'"));
  assert.ok(source.includes("event.key === 'Enter'"));
  assert.ok(source.includes("event.key === 'Escape'"));
  assert.ok(source.includes("event.key === 'Tab'"));
  assert.ok(source.includes('event.stopPropagation()'), 'Escape is not also the shell CANCEL key');
  assert.ok(source.includes('infoCenterEnterIndex(rows, panelOpen ? highlight : -1)'));
  assert.ok(source.includes('scrollIntoView({ block: \'nearest\' })'), 'the active row scrolls into view');

  // Outside pointerdown closes without swallowing the press.
  assert.ok(source.includes("document.addEventListener('pointerdown', onPointerDown)"));
  const pointerHandler = source.slice(
    source.indexOf('const onPointerDown'),
    source.indexOf('const onWindowBlur'),
  );
  assert.ok(pointerHandler.length > 0, 'the pointerdown handler exists');
  assert.equal(pointerHandler.includes('preventDefault'), false, 'outside press is not swallowed');
  assert.equal(pointerHandler.includes('stopPropagation'), false, 'outside press is not swallowed');
  assert.ok(source.includes("window.addEventListener('blur', onWindowBlur)"));
  assert.ok(source.includes("window.addEventListener('resize', onResize)"));

  // Disabled rows are real disabled buttons and the run path refuses them.
  assert.ok(source.includes('disabled={!row.enabled}'));
  assert.ok(source.includes('if (!row || !row.enabled) return;'));
  assert.ok(source.includes('shell.runCommand(row.target);'));
  assert.ok(source.includes('onMouseDown={event => event.preventDefault()}'), 'clicking a row keeps focus in the field');
  assert.ok(source.includes('onMouseEnter={() => { if (row.enabled) setHighlight(index); }}'));
  assert.ok(source.includes('closeAndClear();'), 'running clears the query and closes the popover');
  // Viewer mode is never a hide gate; the compact layout gate lives in TitleBar.
  assert.equal(source.includes('viewerMode'), false);
  assert.equal(source.includes('shell.mobile'), false);
});

test('TitleBar mounts InfoCenter at the right without removing QAT, theme or language controls', async () => {
  const titlebar = await readModule('components/TitleBar.tsx');
  const qat = await readModule('components/QuickAccessToolbar.tsx');
  assert.ok(titlebar.includes("import { InfoCenter } from './InfoCenter.tsx';"));
  assert.ok(titlebar.includes('{shell.mobile ? null : <InfoCenter onOpenChange={setInfoCenterOpen} />}'));
  assert.equal(titlebar.includes('viewer ? null : <InfoCenter'), false, 'the viewer keeps the search box');
  assert.ok(titlebar.includes("infoCenterOpen ? 'is-menu-open' : ''"));
  assert.equal(
    titlebar.indexOf('<div className="titlebar__spacer" />') < titlebar.indexOf('<InfoCenter'),
    true,
    'InfoCenter sits after the spacer on the right side',
  );
  assert.equal(
    titlebar.indexOf('<InfoCenter') < titlebar.indexOf('<div className="titlebar__utilities">'),
    true,
    'InfoCenter sits immediately before the utilities cluster',
  );
  // Existing title-row features remain intact.
  assert.ok(titlebar.includes('<QuickAccessToolbar />'), 'the title row still mounts the shared QAT');
  assert.ok(qat.includes('return shell.toolbarVisible ? ('), 'the QAT strip still owns toolbar visibility');
  assert.ok(titlebar.includes('<ThemeToggle />'));
  assert.ok(titlebar.includes('className="field-inline titlebar__language"'));
  assert.ok(titlebar.includes('value={locale}'));
  for (const id of ['NEW', 'OPEN', 'SAVE', 'UNDO', 'REDO']) {
    assert.ok(qat.includes(`action: () => shell.runCommand('${id}')`), id);
  }
  assert.ok(titlebar.includes('sidebars.map(sidebar => {'), 'plugin sidebars remain');
});

test('infocenter.css keeps the 30px title row, lifts the open popover and hides on mobile', async () => {
  const css = await readModule('components/infocenter.css');
  const style = await readModule('style.css');

  const titlebarRule = style.match(/\.titlebar\s*\{([^}]*)\}/);
  assert.ok(titlebarRule, 'the titlebar base rule exists');
  assert.match(titlebarRule[1], /height:\s*30px;/, 'style.css still pins the 30px title row');

  const openRule = css.match(/\.titlebar\.is-menu-open\s*\{([^}]*)\}/);
  assert.ok(openRule, 'the open menu stacking rule exists');
  assert.match(openRule[1], /position:\s*relative;/);
  assert.match(openRule[1], /z-index:\s*30;/);
  assert.equal(/height/.test(openRule[1]), false, 'the stacking rule changes no height');
  assert.equal(css.includes('.titlebar {'), false, 'infocenter.css does not redefine .titlebar');
  assert.equal(/position:\s*fixed/.test(css), false, 'the popover is absolute, not fixed');

  const panelRule = css.match(/\.infocenter__panel\s*\{([^}]*)\}/);
  assert.ok(panelRule, 'the popover rule exists');
  assert.match(panelRule[1], /position:\s*absolute;/);
  assert.match(panelRule[1], /top:\s*calc\(100%\s*\+\s*4px\);/);
  assert.match(panelRule[1], /right:\s*0;/);
  assert.match(panelRule[1], /width:\s*min\(360px,\s*calc\(100vw\s*-\s*16px\)\);/);
  assert.match(panelRule[1], /overflow-y:\s*auto;/);
  assert.match(panelRule[1], /max-height:/);

  assert.match(css, /:root\[data-layout="mobile"\]\s+\.infocenter\s*\{[^}]*display:\s*none;/);
  for (const token of ['var(--well)', 'var(--well-hi)', 'var(--line-soft)', 'var(--hover)', 'var(--pressed)', 'var(--accent-text)', 'var(--focus)', 'var(--shadow-rgb)']) {
    assert.ok(css.includes(token), `infocenter.css uses ${token}`);
  }
  assert.equal(CJK.test(css), false, 'infocenter.css carries no hardcoded CJK');
});
