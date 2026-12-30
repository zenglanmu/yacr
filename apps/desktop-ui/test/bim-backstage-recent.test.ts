// Recent-files page in the BIM File backstage: the pure navigation model
// (page rows vs dispatch rows), the real `useRecentFiles` hook contract, the
// shared OPEN admission/refusal wording and the scoped stylesheet.
//
// The Node test runner has no JSX loader, so the component and CSS contracts
// are pinned as source-level assertions; the navigation model is imported
// directly. No browser, host IPC or visual check runs here.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  BACKSTAGE_DEFAULT_PAGE,
  BACKSTAGE_NAV,
  isBackstagePage,
} from '../src/chrome/backstage.ts';

const COMPONENT = 'components/Backstage.tsx';
const MODEL = 'chrome/backstage.ts';
const CSS = 'components/backstage.css';
const RECENT = 'files/recent.ts';
const START_PANEL = 'components/StartPanel.tsx';
const CJK = /[\u3400-\u9fff\uf900-\ufaff]/;

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('the navigation model separates page rows from dispatch rows and keeps the reference order', () => {
  assert.equal(BACKSTAGE_DEFAULT_PAGE, 'info', 'existing Info page is the default');
  assert.deepEqual(BACKSTAGE_NAV.map(item => item.id), [
    'backstage.info',
    'backstage.recent',
    'backstage.new',
    'backstage.open',
    'backstage.save',
    'backstage.saveas',
    'backstage.export',
    'backstage.plot',
    'backstage.close',
    'backstage.options',
  ]);

  const pageRows = BACKSTAGE_NAV.filter(item => isBackstagePage(item));
  assert.deepEqual(pageRows.map(item => item.id), ['backstage.info', 'backstage.recent']);
  assert.deepEqual(pageRows.map(item => item.page), ['info', 'recent']);
  assert.deepEqual(pageRows.map(item => item.labelKey), ['fileinfo.title', 'start.recent']);
  for (const item of pageRows) {
    assert.equal('action' in item, false, `${item.id} page row carries no action`);
    assert.equal('command' in item, false, `${item.id} page row carries no command`);
    assert.equal('standardView' in item, false, `${item.id} page row carries no standard view`);
    assert.equal('viewPreset' in item, false, `${item.id} page row carries no view preset`);
    assert.equal(item.pendingKey, undefined);
    assert.equal(item.variants, undefined);
    assert.equal(typeof item.icon, 'string');
    assert.ok(item.icon.length > 0);
  }

  const dispatchRows = BACKSTAGE_NAV.filter(item => !isBackstagePage(item));
  assert.deepEqual(dispatchRows.map(item => item.id), [
    'backstage.new',
    'backstage.open',
    'backstage.save',
    'backstage.saveas',
    'backstage.export',
    'backstage.plot',
    'backstage.close',
    'backstage.options',
  ]);
  assert.deepEqual(dispatchRows.map(item => item.command ?? item.action), [
    'NEW',
    'OPEN',
    'SAVE',
    'SAVEAS',
    'EXPORT',
    'PLOT',
    'CLOSE',
    SHELL_ACTIONS.options,
  ]);
  for (const item of dispatchRows) {
    assert.equal('page' in item, false, `${item.id} dispatch row never carries a page`);
    assert.equal(isBackstagePage(item), false);
    const hasAction = typeof item.action === 'string';
    const hasCommand = typeof item.command === 'string';
    assert.equal(hasAction !== hasCommand, true, `${item.id} carries exactly one dispatch token`);
  }
});

test('the Recent page reuses the existing catalog keys in both locales', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.ok(typeof zh['start.recent'] === 'string' && zh['start.recent'].length > 0);
  assert.ok(typeof en['start.recent'] === 'string' && en['start.recent'].length > 0);
  for (const key of [
    'start.recent',
    'start.recent_empty',
    'start.recent_unavailable',
    'start.recent_open',
    'start.recent_failed',
    'start.column_name',
    'start.column_file_type',
    'start.column_last_opened',
    'file.open',
    'fileinfo.title',
  ]) {
    assert.equal(typeof zh[key], 'string', `missing zh-CN key ${key}`);
    assert.ok(zh[key].length > 0, `empty zh-CN key ${key}`);
    assert.equal(typeof en[key], 'string', `missing en key ${key}`);
    assert.ok(en[key].length > 0, `empty en key ${key}`);
  }

  const recentNav = BACKSTAGE_NAV.find(item => item.id === 'backstage.recent');
  assert.ok(recentNav, 'the navigation has a Recent page row');
  assert.equal(recentNav.labelKey, 'start.recent', 'the page row reuses the existing Recent key');
  assert.equal(recentNav.page, 'recent');

  const component = await readModule(COMPONENT);
  const model = await readModule(MODEL);
  for (const match of component.matchAll(/\bt\('([^']+)'/g)) {
    const key = match[1];
    assert.equal(typeof zh[key], 'string', `component uses a zh-CN key that exists: ${key}`);
    assert.equal(typeof en[key], 'string', `component uses an en key that exists: ${key}`);
  }
  for (const item of BACKSTAGE_NAV) {
    assert.equal(typeof zh[item.labelKey], 'string', `navigation key exists in zh-CN: ${item.labelKey}`);
    assert.equal(typeof en[item.labelKey], 'string', `navigation key exists in en: ${item.labelKey}`);
  }
  assert.equal(CJK.test(model), false, 'no hardcoded CJK in the pure model');
  assert.equal(CJK.test(component), false, 'no hardcoded CJK in the component');
  assert.equal(CJK.test(await readModule(CSS)), false, 'no hardcoded CJK in the stylesheet');
});

test('the Recent page reads the real host list through useRecentFiles and opens rows through recent.open', async () => {
  const source = await readModule(COMPONENT);
  assert.ok(
    source.includes("import { recentFileType, recentLastOpened, sortRecentEntries, useRecentFiles } from '../files/recent.ts';"),
    'the component reuses the shared recent-files hook and formatters',
  );
  const recentPage = between(source, 'function RecentFilesPage() {', 'export function Backstage(');

  assert.ok(recentPage.includes('const recent = useRecentFiles();'));
  assert.ok(recentPage.includes("recent.state.kind === 'supported'"));
  assert.ok(recentPage.includes('sortRecentEntries(recent.state.entries)'), 'pinned-first ordering reuses the shared sort');
  assert.ok(recentPage.includes("t('start.recent_open', { name: entry.displayName })"));
  assert.ok(recentPage.includes('{entry.displayName}'), 'the row shows the host display name');
  assert.ok(recentPage.includes('{recentFileType(entry)}'), 'the row shows the derived file type');
  assert.ok(recentPage.includes('{recentLastOpened(entry.openedAtMs)}'), 'the row shows the real opened tick');
  assert.ok(recentPage.includes('title={entry.location ?? entry.displayName}'), 'only a real host location is shown as the title');
  assert.ok(recentPage.includes("t('start.column_name')"));
  assert.ok(recentPage.includes("t('start.column_file_type')"));
  assert.ok(recentPage.includes("t('start.column_last_opened')"));

  // Same admission rule and refusal wording as the StartPanel.
  const startPanel = await readModule(START_PANEL);
  for (const line of [
    'const recent = useRecentFiles();',
    "const canOpen = shell.canCommand('OPEN');",
    'const recentDisabled = shell.loading || !canOpen;',
    "unavailableReasonKey('OPEN', { status: shell.status, pending: shell.pending })",
    "command: t('file.open'),",
    'if (!recentDisabled) recent.open(entry);',
  ]) {
    assert.ok(startPanel.includes(line), `the StartPanel carries the shared line: ${line}`);
    assert.ok(recentPage.includes(line), `the Recent page reuses the StartPanel line: ${line}`);
  }
  assert.ok(recentPage.includes('disabled={recentDisabled}'));
  assert.ok(recentPage.includes('title={recentDisabled ? openRefusal : openLabel}'), 'a held row shows the refusal sentence');
  assert.ok(recentPage.includes('onClick={() => openRecent(entry)}'));
  assert.ok(
    recentPage.indexOf('if (!recentDisabled) recent.open(entry);') < recentPage.indexOf('onClick={() => openRecent(entry)}'),
    'a disabled row never reaches recent.open',
  );

  // The hook surface the page consumes exists in the real recent.ts module.
  const recentSource = await readModule(RECENT);
  for (const token of [
    'export function useRecentFiles',
    'export interface RecentFileEntry',
    'export interface RecentFilesController',
    'readonly open: (entry: RecentFileEntry) => void;',
    'readonly openError: RecentOpenFailure | null;',
    'readonly displayName: string;',
    'readonly opaque: string;',
    'readonly location: string | null;',
    'readonly openedAtMs: number;',
    'readonly pinned: boolean;',
    'export function recentFileType',
    'export function recentLastOpened',
    'export function sortRecentEntries',
  ]) {
    assert.ok(recentSource.includes(token), `files/recent.ts provides ${token}`);
  }
});

test('the Recent page renders loading, unsupported, failed and empty states without inventing rows', async () => {
  const source = await readModule(COMPONENT);
  const recentPage = between(source, 'function RecentFilesPage() {', 'export function Backstage(');

  assert.ok(recentPage.includes("recent.state.kind === 'loading'"));
  assert.ok(recentPage.includes("recent.state.kind === 'unsupported'"));
  assert.ok(recentPage.includes("recent.state.kind === 'failed'"));
  assert.ok(recentPage.includes('entries.length === 0'));
  assert.ok(recentPage.includes("t('start.recent_empty')"));
  assert.ok(recentPage.includes("t('start.recent_unavailable')"));
  assert.ok(recentPage.includes("t('start.recent_failed', { name: t('start.recent'), reason: recent.state.reason })"));
  assert.ok(recentPage.includes("t('start.recent_failed', { name: recent.openError.name, reason: recent.openError.reason })"));
  assert.ok(recentPage.includes('role="alert"'));
  assert.ok(recentPage.includes('aria-busy="true"'));

  assert.equal(recentPage.includes('onClose'), false, 'the page keeps the overlay open (a refusal stays visible)');
  assert.equal(recentPage.includes('runItem'), false, 'a recent row is not a ribbon dispatch');
  assert.equal(recentPage.includes('invoke('), false, 'the component performs no direct IPC');
  assert.equal(recentPage.includes('fetch('), false, 'the component performs no network access');
  assert.equal(/displayName:\s*['"`]/.test(recentPage), false, 'no entry is fabricated');
  assert.equal(/opaque:\s*['"`]/.test(recentPage), false, 'no opaque token is fabricated');
  assert.equal(/entries\s*=\s*\[/.test(recentPage), false, 'the list is never a hardcoded array');
});

test('page rows switch in place while action/command rows still dispatch and close', async () => {
  const source = await readModule(COMPONENT);
  assert.ok(source.includes('const [page, setPage] = useState<BackstagePage>(BACKSTAGE_DEFAULT_PAGE);'));
  assert.ok(source.includes('{page === \'recent\' ? ('));
  assert.ok(source.includes('<RecentFilesPage />'));
  assert.ok(source.includes("aria-label={page === 'recent' ? t('start.recent') : t('fileinfo.title')}"));
  assert.ok(source.includes("<h2 className=\"backstage__heading\">{page === 'recent' ? t('start.recent') : t('fileinfo.title')}</h2>"));

  const pageBranch = between(source, 'if (isBackstagePage(item)) {', 'const enabled = itemEnabled(shell, item);');
  assert.ok(pageBranch.includes('onClick={() => setPage(item.page)}'));
  assert.ok(pageBranch.includes("aria-current={active ? 'page' : undefined}"));
  assert.equal(pageBranch.includes('onClose'), false, 'page rows never close the overlay');
  assert.equal(pageBranch.includes('runItem'), false, 'page rows never dispatch');

  const actionBranch = between(source, 'const enabled = itemEnabled(shell, item);', '</nav>');
  assert.ok(actionBranch.includes('disabled={!enabled}'));
  assert.ok(actionBranch.includes('if (!enabled) return;'));
  assert.ok(actionBranch.includes('runItem(shell, item);'));
  assert.ok(actionBranch.includes('onClose();'));
  assert.ok(
    actionBranch.indexOf('if (!enabled) return;') < actionBranch.indexOf('runItem(shell, item);'),
    'a disabled row never dispatches',
  );
  assert.ok(
    actionBranch.indexOf('runItem(shell, item);') < actionBranch.indexOf('onClose();'),
    'a dispatched row still closes the backstage',
  );
  assert.equal(source.includes('files/recent.css'), false, 'the component does not pull in the unscoped start-panel CSS');
});

test('the recent styles stay scoped to .backstage and the changed files fit the size gate', async () => {
  const css = await readModule(CSS);
  for (const selector of [
    '.backstage__nav-item.is-active',
    '.backstage__recent',
    '.backstage__recent-list',
    '.backstage__recent-row',
    '.backstage__recent-state',
    '.backstage__recent-state--loading',
    '.backstage__recent-state--error',
    '.backstage__recent-error',
    '.backstage__recent-name',
    '.backstage__recent-type',
    '.backstage__recent-opened',
  ]) {
    assert.ok(css.includes(selector), `missing style ${selector}`);
  }
  assert.equal(css.includes('.recent-files'), false, 'no unscoped start-panel styles are copied');
  assert.equal(/https?:\/\//i.test(css), false, 'no external URL in the stylesheet');
  assert.equal(/@import|url\(|<img\b/i.test(css), false, 'no image or imported stylesheet');

  const component = await readModule(COMPONENT);
  const model = await readModule(MODEL);
  const files = [
    ['Backstage.tsx', component],
    ['backstage.css', css],
    ['chrome/backstage.ts', model],
    ['bim-backstage-recent.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
