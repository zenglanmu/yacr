// File backstage overlay for the BIM profile: pure toggle rules, band wiring,
// component contracts, catalog reuse, scoped styles and the file-size gate.
//
// The Node test runner has no JSX loader, so the band/component wiring is
// pinned as a source-level contract; the tab-toggle and navigation model are
// imported directly. No browser or visual check runs here.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { SAVE_FAMILY_COMMANDS } from '../src/commands/save-embed.ts';
import {
  BACKSTAGE_NAV,
  BIM_FILE_TAB_ID,
  isBackstageTab,
  nextBackstageOpen,
  nextRibbonActiveTab,
} from '../src/chrome/backstage.ts';

const BAND = 'domains/ui/DomainRibbonBand.tsx';
const COMPONENT = 'components/Backstage.tsx';
const MODEL = 'chrome/backstage.ts';
const CSS = 'components/backstage.css';
const CJK = /[\u3400-\u9fff\uf900-\ufaff]/;

const EXPECTED_IDS = [
  'backstage.info',
  'backstage.new',
  'backstage.open',
  'backstage.save',
  'backstage.saveas',
  'backstage.export',
  'backstage.plot',
  'backstage.close',
  'backstage.options',
];

const EXPECTED_LABELS = [
  'fileinfo.title',
  'qat.new',
  'file.open',
  'qat.save',
  'selection_filter.save_as',
  'file.export',
  'file.plot',
  'doctabs.close',
  'file.options',
];

const EXPECTED_TOKENS = [
  SHELL_ACTIONS.fileinfo,
  'NEW',
  'OPEN',
  'SAVE',
  'SAVEAS',
  'EXPORT',
  'PLOT',
  'CLOSE',
  SHELL_ACTIONS.options,
];

function between(source: string, start: string, end: string): string {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(css: string): string {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function splitSelectors(selectorList: string): string[] {
  const out: string[] = [];
  let depth = 0;
  let quote: string | null = null;
  let start = 0;
  for (let index = 0; index < selectorList.length; index += 1) {
    const char = selectorList[index];
    if (quote !== null) {
      if (char === '\\') index += 1;
      else if (char === quote) quote = null;
      continue;
    }
    if (char === '"' || char === "'") quote = char;
    else if (char === '(' || char === '[') depth += 1;
    else if (char === ')' || char === ']') depth -= 1;
    else if (char === ',' && depth === 0) {
      out.push(selectorList.slice(start, index).trim());
      start = index + 1;
    }
  }
  out.push(selectorList.slice(start).trim());
  return out.filter(selector => selector !== '');
}

function rules(css: string): Array<{ selector: string; body: string }> {
  const text = stripComments(css);
  const out: Array<{ selector: string; body: string }> = [];
  for (const chunk of text.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selectorList = chunk.slice(0, open).replace(/\s+/g, ' ').trim();
    if (selectorList === '') continue;
    for (const selector of splitSelectors(selectorList)) {
      out.push({ selector, body: chunk.slice(open + 1) });
    }
  }
  return out;
}

test('the BIM File tab toggles the backstage and keeps the previous ribbon tab active', () => {
  const file = BIM_RIBBON_TABS.find(tab => tab.id === BIM_FILE_TAB_ID);
  assert.ok(file, 'the BIM band carries the accented File tab');
  assert.equal(file.accent, true, 'the File tab is the accent tab');
  assert.equal(file.labelKey, 'bim.tab.file', 'the File tab reuses the existing label key');
  assert.equal(isBackstageTab(file), true);

  let open = false;
  let active = 'bim.architecture';
  open = nextBackstageOpen(open, file);
  active = nextRibbonActiveTab(active, file);
  assert.equal(open, true, 'first click opens the backstage');
  assert.equal(active, 'bim.architecture', 'the File tab never replaces the active ribbon tab');

  open = nextBackstageOpen(open, file);
  active = nextRibbonActiveTab(active, file);
  assert.equal(open, false, 'clicking File again closes the backstage');
  assert.equal(active, 'bim.architecture', 'the previous tab is still the active page after close');

  for (const tab of BIM_RIBBON_TABS.filter(entry => entry.id !== BIM_FILE_TAB_ID)) {
    assert.equal(isBackstageTab(tab), false, `${tab.id} is not a backstage opener`);
    assert.equal(nextBackstageOpen(true, tab), false, 'a normal tab never leaves the backstage open');
    assert.equal(nextRibbonActiveTab(active, tab), tab.id, 'a normal tab selects itself');
  }
});

test('non-BIM tabs and profiles never open the backstage and the drafting ribbon is untouched', async () => {
  for (const tab of MECHANICAL_RIBBON_TABS) {
    assert.equal(isBackstageTab(tab), false, `${tab.id} is not a backstage opener`);
    assert.equal(nextBackstageOpen(false, tab), false);
    assert.equal(nextBackstageOpen(true, tab), false);
    assert.equal(nextRibbonActiveTab('mechanical.features', tab), tab.id);
  }
  const otherAccent = { id: 'cad2d.file', accent: true };
  assert.equal(isBackstageTab(otherAccent), false, 'an accent class alone does not enable the backstage');
  assert.equal(nextBackstageOpen(false, otherAccent), false);
  assert.equal(nextRibbonActiveTab('home', otherAccent), 'cad2d.file');

  const ribbon = await readModule('components/Ribbon.tsx');
  assert.equal(ribbon.includes('Backstage'), false, 'the drafting ribbon does not mount the BIM backstage');
  assert.equal(ribbon.includes('backstage'), false, 'the drafting ribbon keeps its File tab behaviour');
});

test('the band intercepts the BIM File tab click and mounts the Backstage overlay', async () => {
  const source = await readModule(BAND);
  assert.ok(source.includes("import { Backstage } from '../../components/Backstage.tsx';"));
  assert.ok(source.includes("import { isBackstageTab, nextBackstageOpen, nextRibbonActiveTab } from '../../chrome/backstage.ts';"));
  assert.ok(source.includes('const [backstageOpen, setBackstageOpen] = useState(false);'));
  assert.ok(source.includes('const hasBimFileTab = visibleTabs.some(entry => isBackstageTab(entry));'));
  assert.ok(source.includes('if (!hasBimFileTab) setBackstageOpen(false);'));

  const capture = between(source, 'onClickCapture={event => {', '}}');
  assert.ok(capture.includes('if (!isBackstageTab(entry) && !backstageOpen) return;'), 'other tabs keep the normal click path');
  assert.ok(capture.includes('event.stopPropagation();'), 'the intercepted click does not reach the normal tab click');
  assert.ok(capture.includes('setOpenMenu(null);'));
  assert.ok(capture.includes('setBackstageOpen(open => nextBackstageOpen(open, entry));'));
  assert.ok(capture.includes('setActiveId(current => nextRibbonActiveTab(current, entry));'));
  assert.equal(capture.includes('preventDefault'), false, 'the click stays a pointer click');
  assert.equal(capture.includes('addEventListener'), false, 'the band adds no listener for the backstage');
  assert.ok(
    source.includes('onClick={() => { setOpenMenu(null); setActiveId(entry.id); }}'),
    'the original tab click remains for non-intercepted tabs',
  );
  assert.ok(
    source.includes('{backstageOpen && hasBimFileTab ? <Backstage onClose={() => setBackstageOpen(false)} /> : null}'),
    'the overlay is mounted only while open and only when the BIM File tab is present',
  );
  assert.equal(source.includes('role="dialog"'), false, 'only the component renders the dialog role');
});

test('the Backstage component dismisses on Escape, the backdrop, the close button and the File tab', async () => {
  const source = await readModule(COMPONENT);
  assert.ok(source.includes('role="dialog"'));
  assert.ok(source.includes('aria-modal="true"'));
  assert.ok(source.includes("aria-label={t('bim.tab.file')}"));
  assert.ok(source.includes('className="backstage__surface"'));
  assert.ok(source.includes('className="backstage__backdrop"'));
  assert.ok(source.includes("aria-label={t('dialog.popup.close')}"));
  assert.equal((source.match(/onClick=\{onClose\}/g) ?? []).length, 3, 'backdrop, File tab and close button dismiss');
  assert.ok(source.includes('aria-pressed={true}'), 'the in-overlay File tab reads as the active toggle');

  const escape = between(source, 'const onKeyDown = (event: KeyboardEvent) => {', "window.addEventListener('keydown', onKeyDown, true);");
  assert.ok(escape.includes("if (event.key !== 'Escape' || event.isComposing) return;"));
  assert.ok(escape.includes('if (popupOpen) return;'), 'a live host dialog keeps Escape');
  assert.ok(escape.includes('event.preventDefault();'));
  assert.ok(escape.includes('event.stopPropagation();'));
  assert.ok(escape.includes('onClose();'));
  assert.ok(source.includes("window.addEventListener('keydown', onKeyDown, true);"));
  assert.ok(source.includes("return () => window.removeEventListener('keydown', onKeyDown, true);"));
});

test('the backstage navigation uses shared item admission and dispatch (canCommand/runCommand/runAction)', async () => {
  const source = await readModule(COMPONENT);
  assert.ok(source.includes("import { itemEnabled, runItem, unavailable } from './item-unavailable.tsx';"));
  assert.ok(source.includes("import { BACKSTAGE_NAV } from '../chrome/backstage.ts';"));
  assert.ok(source.includes('{BACKSTAGE_NAV.map(item => {'));
  assert.ok(source.includes('const enabled = itemEnabled(shell, item);'));
  assert.ok(source.includes('disabled={!enabled}'));
  assert.ok(source.includes('title={enabled'));
  assert.ok(source.includes(': unavailable(t, item, shell)}'));
  assert.ok(source.includes('if (!enabled) return;'));
  assert.ok(source.includes('runItem(shell, item);'));
  assert.ok(source.indexOf('if (!enabled) return;') < source.indexOf('runItem(shell, item);'), 'a disabled item never dispatches');
  assert.ok(source.includes('onClose();'));
  assert.equal(source.includes('shell.runCommand'), false, 'dispatch stays in the shared helper');
  assert.equal(source.includes('shell.runAction'), false, 'dispatch stays in the shared helper');

  const dispatcher = await readModule('components/item-unavailable.tsx');
  assert.ok(dispatcher.includes('if (item.action) return shell.runAction(item.action);'));
  assert.ok(dispatcher.includes('if (item.command) return shell.runCommand(item.command);'));
  assert.ok(dispatcher.includes('item.command ? shell.canCommand(item.command)'));
});

test('the navigation column keeps the reference order and real existing keys/actions/commands', () => {
  assert.deepEqual(BACKSTAGE_NAV.map(item => item.id), EXPECTED_IDS);
  assert.deepEqual(BACKSTAGE_NAV.map(item => item.labelKey), EXPECTED_LABELS);
  assert.deepEqual(BACKSTAGE_NAV.map(item => item.command ?? item.action), EXPECTED_TOKENS);

  for (const item of BACKSTAGE_NAV) {
    const hasAction = typeof item.action === 'string';
    const hasCommand = typeof item.command === 'string';
    assert.equal(hasAction !== hasCommand, true, `${item.id} carries exactly one dispatch token`);
    assert.equal(item.pendingKey, undefined, `${item.id} is not a pending row`);
    assert.equal(item.variants, undefined, `${item.id} has no invented caret rows`);
    assert.equal(typeof item.icon, 'string');
  }

  const actions = BACKSTAGE_NAV.filter(item => item.action).map(item => item.action);
  assert.deepEqual(actions, [SHELL_ACTIONS.fileinfo, SHELL_ACTIONS.options]);
  for (const action of actions) {
    assert.ok(Object.values(SHELL_ACTIONS).includes(action), `${action} is a real shell action token`);
  }
  for (const command of ['NEW', 'OPEN', 'SAVE', 'SAVEAS', 'EXPORT', 'PLOT', 'CLOSE']) {
    assert.ok(HOST_NAMES.includes(command), `${command} is in the host vocabulary mirror`);
  }
  assert.ok(SAVE_FAMILY_COMMANDS.includes('SAVEAS'), 'SAVEAS belongs to the save family');
});

test('every label and title reuses an existing catalog key in both locales and adds no new text', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');

  const component = await readModule(COMPONENT);
  const model = await readModule(MODEL);
  const keys = new Set<string>(BACKSTAGE_NAV.map(item => item.labelKey));
  for (const match of component.matchAll(/\bt\('([^']+)'\)/g)) keys.add(match[1]);
  for (const key of [
    'domain.name.bim',
    'domain.name.cad2d',
    'domain.name.concept',
    'domain.name.mechanical',
  ]) {
    keys.add(key);
  }
  assert.ok(keys.size > 10, 'the backstage reuses several existing keys');
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `missing zh-CN key ${key}`);
    assert.ok(zh[key].length > 0, `empty zh-CN key ${key}`);
    assert.equal(typeof en[key], 'string', `missing en key ${key}`);
    assert.ok(en[key].length > 0, `empty en key ${key}`);
  }

  assert.equal(CJK.test(model), false, 'no hardcoded CJK in the pure model');
  assert.equal(CJK.test(component), false, 'no hardcoded CJK in the component');
  assert.equal(CJK.test(await readModule(CSS)), false, 'no hardcoded CJK in the stylesheet');
  assert.equal(/\b(?:labelKey|titleKey)\s*:\s*'file\.saveas'/.test(model), false, 'no invented save-as key');
});

test('the backstage ships no product name, external image or local I/O', async () => {
  const sources: Array<[string, string]> = [
    [MODEL, await readModule(MODEL)],
    [COMPONENT, await readModule(COMPONENT)],
    [CSS, await readModule(CSS)],
  ];
  for (const [label, source] of sources) {
    assert.equal(/autodesk|revit|autocad/i.test(source), false, `${label} names no product`);
    assert.equal(/https?:\/\//i.test(source), false, `${label} has no external URL`);
    assert.equal(/<img\b|\burl\(|data:image/i.test(source), false, `${label} ships no image resource`);
  }
  const component = sources[1][1];
  for (const token of [
    'invoke(',
    'fetch(',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'XMLHttpRequest',
    'writeFile',
    'readFile',
  ]) {
    assert.equal(component.includes(token), false, `the component must not perform local I/O (${token})`);
  }
  assert.ok(component.includes("import './backstage.css';"), 'the component owns its stylesheet import');
});

test('every stylesheet rule is scoped to .backstage classes and pins the overlay geometry', async () => {
  const css = await readModule(CSS);
  const entries = rules(css);
  assert.ok(entries.length > 10, 'the stylesheet carries the real layout rules');
  for (const entry of entries) {
    assert.ok(
      entry.selector.includes('.backstage'),
      `rule escaped the .backstage scope: ${entry.selector}`,
    );
  }
  const root = entries.find(entry => entry.selector === '.backstage');
  assert.ok(root, 'the overlay root has a rule');
  assert.ok(root.body.includes('position: fixed;'), 'the overlay is fixed over the chrome');
  assert.ok(root.body.includes('inset: 31px 0 26px 0;'), 'title row and status bar stay visible');
  assert.ok(root.body.includes('z-index: 46;'), 'the overlay sits above the ribbon and below host modals');
  for (const selector of [
    '.backstage__backdrop',
    '.backstage__surface',
    '.backstage__nav',
    '.backstage__nav-item',
    '.backstage__content',
  ]) {
    assert.ok(entries.some(entry => entry.selector === selector), `missing rule ${selector}`);
  }
});

test('the backstage files, the band and this suite stay within the file-size gate', async () => {
  const files: Array<[string, string]> = [
    ['Backstage.tsx', await readModule(COMPONENT)],
    ['backstage.css', await readModule(CSS)],
    ['chrome/backstage.ts', await readModule(MODEL)],
    ['DomainRibbonBand.tsx', await readModule(BAND)],
    ['bim-backstage.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
