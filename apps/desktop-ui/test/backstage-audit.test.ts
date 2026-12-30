// Backstage audit: navigation mapping, real action consumption, recent-files
// states, modal focus/Escape/aria, boundary hygiene and overflow-safe layout.
//
// The Node test runner has no JSX loader, so the component and stylesheet are
// pinned as source-level contracts; the pure navigation model is imported
// directly. No browser, host IPC or visual check runs here.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { SAVE_FAMILY_COMMANDS } from '../src/commands/save-embed.ts';
import { FILE_COMMAND_CATALOG } from '../src/commands/catalog-file.ts';
import {
  BACKSTAGE_DEFAULT_PAGE,
  BACKSTAGE_NAV,
  isBackstagePage,
} from '../src/chrome/backstage.ts';

const COMPONENT = 'components/Backstage.tsx';
const MODEL = 'chrome/backstage.ts';
const CSS = 'components/backstage.css';
const START_PANEL = 'components/StartPanel.tsx';
const RECENT = 'files/recent.ts';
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

function cssRules(css) {
  const text = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  for (const chunk of text.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selectorList = chunk.slice(0, open).replace(/\s+/g, ' ').trim();
    if (selectorList === '') continue;
    for (const raw of selectorList.split(',')) {
      const selector = raw.trim();
      if (selector !== '') out.push({ selector, body: chunk.slice(open + 1) });
    }
  }
  return out;
}

function ruleBody(rules, selector) {
  const rule = rules.find(entry => entry.selector === selector);
  assert.ok(rule, `missing stylesheet rule ${selector}`);
  return rule.body;
}

test('the ten navigation rows map to real pages and real dispatch tokens', async () => {
  assert.equal(BACKSTAGE_NAV.length, 10, 'nine existing rows plus Recent');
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
  assert.equal(BACKSTAGE_DEFAULT_PAGE, 'info', 'the existing Info page stays the default');

  const pageRows = BACKSTAGE_NAV.filter(item => isBackstagePage(item));
  assert.deepEqual(pageRows.map(item => [item.id, item.page, item.labelKey]), [
    ['backstage.info', 'info', 'fileinfo.title'],
    ['backstage.recent', 'recent', 'start.recent'],
  ]);
  for (const item of pageRows) {
    assert.equal('command' in item, false, `${item.id} page row carries no command`);
    assert.equal('action' in item, false, `${item.id} page row carries no action`);
    assert.equal(item.pendingKey, undefined);
    assert.equal(item.variants, undefined);
  }

  const dispatchRows = BACKSTAGE_NAV.filter(item => !isBackstagePage(item));
  assert.deepEqual(dispatchRows.map(item => [item.id, item.labelKey, item.command ?? item.action]), [
    ['backstage.new', 'qat.new', 'NEW'],
    ['backstage.open', 'file.open', 'OPEN'],
    ['backstage.save', 'qat.save', 'SAVE'],
    ['backstage.saveas', 'selection_filter.save_as', 'SAVEAS'],
    ['backstage.export', 'file.export', 'EXPORT'],
    ['backstage.plot', 'file.plot', 'PLOT'],
    ['backstage.close', 'doctabs.close', 'CLOSE'],
    ['backstage.options', 'file.options', SHELL_ACTIONS.options],
  ]);
  for (const item of dispatchRows) {
    const hasAction = typeof item.action === 'string';
    const hasCommand = typeof item.command === 'string';
    assert.equal(hasAction !== hasCommand, true, `${item.id} carries exactly one dispatch token`);
    assert.equal(item.pendingKey, undefined, `${item.id} is not a pending placeholder`);
    assert.equal(item.variants, undefined, `${item.id} invents no caret rows`);
    assert.equal(typeof item.icon, 'string');
    assert.ok(item.icon.length > 0);
  }

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  for (const item of BACKSTAGE_NAV) {
    assert.equal(typeof zh[item.labelKey], 'string', `missing zh-CN key ${item.labelKey}`);
    assert.ok(zh[item.labelKey].length > 0, `empty zh-CN key ${item.labelKey}`);
    assert.equal(typeof en[item.labelKey], 'string', `missing en key ${item.labelKey}`);
    assert.ok(en[item.labelKey].length > 0, `empty en key ${item.labelKey}`);
  }
});

test('every backstage action reaches a real host command, local dialog or shell panel', async () => {
  const dispatchRows = BACKSTAGE_NAV.filter(item => !isBackstagePage(item));
  const commands = dispatchRows.map(item => item.command).filter(Boolean);
  const actions = dispatchRows.map(item => item.action).filter(Boolean);
  assert.deepEqual(commands, ['NEW', 'OPEN', 'SAVE', 'SAVEAS', 'EXPORT', 'PLOT', 'CLOSE']);
  assert.deepEqual(actions, [SHELL_ACTIONS.options]);
  for (const command of commands) {
    assert.ok(HOST_NAMES.includes(command), `${command} stays in the host vocabulary mirror`);
  }
  for (const action of actions) {
    assert.ok(Object.values(SHELL_ACTIONS).includes(action), `${action} is a real shell action`);
  }

  const catalogIds = FILE_COMMAND_CATALOG.map(entry => entry.id);
  for (const command of ['OPEN', 'NEW', 'SAVE', 'EXPORT', 'PLOT', 'CLOSE']) {
    assert.ok(catalogIds.includes(command), `${command} stays in the file command catalog`);
  }
  assert.ok(SAVE_FAMILY_COMMANDS.includes('SAVEAS'), 'SAVEAS stays in the save family');

  // Host-owned file commands: canonical table, alias normalization and the
  // host's file dispatch all consume the tokens the backstage sends.
  const base = await readFile(
    new URL('../../../crates/cad-ui-core/src/session/commands/command_table/base.rs', import.meta.url),
    'utf8',
  );
  for (const row of [
    '("OPEN", CommandId::OpenDrawing)',
    '("NEW", CommandId::NewDrawing)',
    '("CLOSE", CommandId::CloseDrawing)',
    '("PLOT", CommandId::PlotDrawing)',
    '("SAVE", CommandId::SaveDrawingAs)',
    '("EXPORT", CommandId::Export)',
  ]) {
    assert.ok(base.includes(row), `host command table carries ${row}`);
  }
  const aliases = await readFile(
    new URL('../../../crates/cad-app/src/command_aliases.rs', import.meta.url),
    'utf8',
  );
  assert.ok(aliases.includes('("SAVEAS", "SAVE")'), 'SAVEAS normalizes onto the real SAVE selector');
  assert.ok(aliases.includes('("PRINT", "PLOT")'), 'PRINT normalizes onto the real PLOT selector');
  const hostDispatch = await readFile(
    new URL('../../../crates/cad-host/src/dispatch.rs', import.meta.url),
    'utf8',
  );
  for (const call of [
    'CommandId::OpenDrawing => record(self.request_open())',
    'CommandId::NewDrawing => record(self.request_new())',
    'CommandId::CloseDrawing => record(self.request_close())',
    'CommandId::PlotDrawing => record(self.request_plot())',
    'CommandId::SaveDrawingAs => record(self.request_save())',
    'CommandId::Export => record(self.request_export())',
  ]) {
    assert.ok(hostDispatch.includes(call), `host file dispatch consumes ${call}`);
  }

  // PLOT opens the real Plot dialog first; its OK runs the host PLOT command.
  const orientation = await readModule('cad/orientation-space.ts');
  assert.ok(orientation.includes("return word === 'PLOT' || word === 'PRINT';"));
  const resultPanel = await readModule('commands/result-panel.ts');
  assert.ok(resultPanel.includes("if (isPlotDialogCommand(text)) return { kind: 'plot' };"));
  const localSelectors = await readModule('commands/local-selectors.ts');
  assert.ok(localSelectors.includes("case 'plot': openPlot(); break;"));
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('export function openPlot(): void {'));
  assert.ok(surfaces.includes('plot: true, quickViewRevision: state.quickViewRevision'));
  const chromeSurfaces = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chromeSurfaces.includes('{state.plot ? <PlotDialog onClose={closePlot} /> : null}'));
  const plotDialog = await readModule('components/PlotDialog.tsx');
  assert.ok(plotDialog.includes("{ command: 'PLOT' }"), 'the Plot dialog runs the host PLOT command on OK');

  // The Options shell action and the About shell action both request the
  // host-owned popup; PopupOverlay renders each real dialog component.
  const shell = await readModule('shell/shell-value.ts');
  assert.ok(shell.includes("else if (action === 'options') openOptionsDialog(requestOpenPopup);"));
  assert.ok(shell.includes("else if (action === 'about') requestOpenPopup('about');"));
  const openOptions = await readModule('options/open-options.ts');
  assert.ok(openOptions.includes('requestOptionsTab(tab);'));
  assert.ok(openOptions.includes("requestOpenPopup('options');"));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('const requestOpenPopup = useCallback((kind: PopupKind) => {'));
  assert.ok(app.includes('void openPopup(invoke, kind)'));
  const popup = await readModule('popup/popup.ts');
  assert.ok(popup.includes("if (requestedKind === 'options')"));
  assert.ok(popup.includes("if (requestedKind === 'about')"));
  const overlay = await readModule('components/PopupOverlay.tsx');
  assert.ok(overlay.includes("if (view.kind === 'about')"));
  assert.ok(overlay.includes("view.kind === 'options'"));
  assert.ok(overlay.includes("import { AboutDialog } from './AboutDialog.tsx';"));
  assert.ok(overlay.includes("import { OptionsDialog } from './OptionsDialog.tsx';"));
  assert.ok(overlay.includes('<AboutDialog'));
  assert.ok(overlay.includes('<OptionsDialog'));

  // The shared dispatch helper is the only sender, and it gates commands.
  const dispatch = await readModule('components/item-unavailable.tsx');
  assert.ok(dispatch.includes('if (item.action) return shell.runAction(item.action);'));
  assert.ok(dispatch.includes('if (item.command) return shell.runCommand(item.command);'));
  assert.ok(dispatch.includes('item.command ? shell.canCommand(item.command)'));
});

test('the Recent page renders the real recent-files list and its honest states', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(
    component.includes("import { recentFileType, recentLastOpened, sortRecentEntries, useRecentFiles } from '../files/recent.ts';"),
    'the page reuses the shared recent-files hook and formatters',
  );
  const recentPage = between(component, 'function RecentFilesPage() {', 'export function Backstage(');
  assert.ok(recentPage.includes('const recent = useRecentFiles();'));
  assert.ok(
    recentPage.includes("recent.state.kind === 'supported' ? sortRecentEntries(recent.state.entries) : []"),
    'rows come only from the host answer, pinned rows first',
  );
  assert.ok(recentPage.includes("t('start.recent_open', { name: entry.displayName })"));
  assert.ok(recentPage.includes('{entry.displayName}'));
  assert.ok(recentPage.includes('{recentFileType(entry)}'));
  assert.ok(recentPage.includes('{recentLastOpened(entry.openedAtMs)}'));
  assert.ok(recentPage.includes('title={entry.location ?? entry.displayName}'));
  assert.ok(recentPage.includes("t('start.column_name')"));
  assert.ok(recentPage.includes("t('start.column_file_type')"));
  assert.ok(recentPage.includes("t('start.column_last_opened')"));

  // Same OPEN admission and refusal wording as the StartPanel.
  const startPanel = await readModule(START_PANEL);
  for (const line of [
    'const recent = useRecentFiles();',
    "const canOpen = shell.canCommand('OPEN');",
    'const recentDisabled = shell.loading || !canOpen;',
    "unavailableReasonKey('OPEN', { status: shell.status, pending: shell.pending })",
    "command: t('file.open'),",
    'if (!recentDisabled) recent.open(entry);',
    'disabled={recentDisabled}',
    'title={recentDisabled ? openRefusal : openLabel}',
  ]) {
    assert.ok(startPanel.includes(line), `StartPanel carries the shared line: ${line}`);
    assert.ok(recentPage.includes(line), `Recent page reuses the shared line: ${line}`);
  }
  assert.ok(recentPage.includes('onClick={() => openRecent(entry)}'));
  assert.ok(
    recentPage.indexOf('if (!recentDisabled) recent.open(entry);')
      < recentPage.indexOf('onClick={() => openRecent(entry)}'),
    'a held row never reaches recent.open',
  );

  // Loading announces loading, not the page title; failure, unsupported, open
  // failure and empty states each reuse an existing key and role.
  const loading = between(
    recentPage,
    "recent.state.kind === 'loading' ? (",
    ") : recent.state.kind === 'unsupported' ? (",
  );
  assert.ok(loading.includes('role="status"'));
  assert.ok(loading.includes('aria-busy="true"'));
  assert.ok(loading.includes("t('fileinfo.row.loading')"), 'loading announces the existing loading label');
  assert.equal(loading.includes("t('start.recent')"), false, 'loading never announces just the page title');
  assert.ok(recentPage.includes("recent.state.kind === 'unsupported'"));
  assert.ok(recentPage.includes("t('start.recent_unavailable')"));
  assert.ok(recentPage.includes("recent.state.kind === 'failed'"));
  assert.ok(recentPage.includes("t('start.recent_failed', { name: t('start.recent'), reason: recent.state.reason })"));
  assert.ok(recentPage.includes('entries.length === 0'));
  assert.ok(recentPage.includes("t('start.recent_empty')"));
  assert.ok(recentPage.includes("t('start.recent_failed', { name: recent.openError.name, reason: recent.openError.reason })"));
  assert.ok(recentPage.includes('role="alert"'));

  // No fabricated entries, no close on open, no direct IPC or I/O.
  assert.equal(recentPage.includes('onClose'), false, 'a recent open keeps the overlay for its refusal');
  assert.equal(recentPage.includes('runItem'), false);
  assert.equal(recentPage.includes('invoke('), false);
  assert.equal(recentPage.includes('fetch('), false);
  assert.equal(/displayName:\s*['"`]/.test(recentPage), false, 'no entry is fabricated');
  assert.equal(/opaque:\s*['"`]/.test(recentPage), false, 'no opaque token is fabricated');
  assert.equal(/entries\s*=\s*\[/.test(recentPage), false, 'the list is never a hardcoded array');

  // The hook reads and opens through the real host commands.
  const recent = await readModule(RECENT);
  for (const token of [
    "export const RECENT_LIST_COMMAND = 'cad_recent_files';",
    "export const RECENT_OPEN_COMMAND = 'cad_open_recent';",
    'call(RECENT_LIST_COMMAND)',
    'call(RECENT_OPEN_COMMAND, { opaque: entry.opaque, displayName: entry.displayName })',
    'export function useRecentFiles',
    'readonly state: RecentFilesState | { readonly kind: \'loading\' };',
    'readonly openError: RecentOpenFailure | null;',
    'export function recentFileType',
    'export function recentLastOpened',
    'export function sortRecentEntries',
  ]) {
    assert.ok(recent.includes(token), `files/recent.ts provides ${token}`);
  }
});

test('page rows switch the content in place, action rows dispatch and then close', async () => {
  const source = await readModule(COMPONENT);
  assert.ok(source.includes('const [page, setPage] = useState<BackstagePage>(BACKSTAGE_DEFAULT_PAGE);'));
  assert.ok(source.includes('if (isBackstagePage(item)) {'));
  const pageBranch = between(source, 'if (isBackstagePage(item)) {', 'const enabled = itemEnabled(shell, item);');
  assert.ok(pageBranch.includes('onClick={() => setPage(item.page)}'));
  assert.ok(pageBranch.includes("aria-current={active ? 'page' : undefined}"));
  assert.equal(pageBranch.includes('onClose'), false, 'page rows switch pages without closing');
  assert.equal(pageBranch.includes('runItem'), false, 'page rows never dispatch');

  const actionBranch = between(source, 'const enabled = itemEnabled(shell, item);', '</nav>');
  assert.ok(actionBranch.includes('disabled={!enabled}'));
  assert.ok(actionBranch.includes('title={enabled'));
  assert.ok(actionBranch.includes(': unavailable(t, item, shell)'));
  assert.ok(actionBranch.includes('if (!enabled) return;'));
  assert.ok(actionBranch.includes('runItem(shell, item);'));
  assert.ok(actionBranch.includes('onClose();'));
  assert.ok(
    actionBranch.indexOf('if (!enabled) return;') < actionBranch.indexOf('runItem(shell, item);'),
    'a disabled row never dispatches',
  );
  assert.ok(
    actionBranch.indexOf('runItem(shell, item);') < actionBranch.indexOf('onClose();'),
    'a dispatched row closes the backstage after its real action',
  );
  assert.equal(source.includes('shell.runCommand'), false, 'dispatch stays in the shared helper');
  assert.equal(source.includes('shell.runAction'), false, 'dispatch stays in the shared helper');

  // Header title, section label and visible content all follow the page state.
  assert.ok(source.includes("aria-label={page === 'recent' ? t('start.recent') : t('fileinfo.title')}"));
  assert.ok(source.includes('<h2 className="backstage__heading">{page === \'recent\' ? t(\'start.recent\') : t(\'fileinfo.title\')}</h2>'));
  assert.ok(source.includes("{page === 'recent' ? ("));
  assert.ok(source.includes('<RecentFilesPage />'));
  assert.equal(source.includes('backstage__content-heading'), false, 'the page title is not duplicated inside the content');

  // The Info page reports the host status facts and labels every row from the
  // existing catalogs; it is not an empty placeholder.
  const info = between(source, '!status ? (', '</section>');
  for (const key of [
    'fileinfo.empty',
    'fileinfo.section.document',
    'fileinfo.section.renderer',
    'fileinfo.section.status',
    'resources.import.identity',
    'fileinfo.row.domain',
    'fileinfo.row.entities',
    'fileinfo.row.imports',
    'fileinfo.row.backend',
    'fileinfo.row.adapter',
    'fileinfo.row.canOpen',
    'fileinfo.row.canFit',
  ]) {
    assert.ok(info.includes(`t('${key}')`), `Info page renders ${key}`);
  }
  assert.ok(info.includes('displayValue(documentLabel)'));
  assert.ok(info.includes('displayValue(status.entityCount)'));
  assert.ok(info.includes('displayValue(status.importCount)'));
  assert.ok(info.includes('displayValue(status.backend)'));
  assert.ok(info.includes('displayValue(status.adapter)'));
  assert.ok(info.includes('displayValue(status.canOpen)'));
  assert.ok(info.includes('displayValue(status.canFit)'));
  assert.ok(source.includes('DOMAIN_PROFILES[domainOf(status)]'));
});

test('the modal owns Escape and Tab, restores focus and exposes page aria', async () => {
  const source = await readModule(COMPONENT);
  assert.ok(source.includes('role="dialog"'));
  assert.ok(source.includes('aria-modal="true"'));
  assert.ok(source.includes("aria-label={t('bim.tab.file')}"));
  assert.ok(source.includes('<nav className="backstage__nav" aria-label={t(\'ribbon.tabs_label\')}>'));
  assert.ok(source.includes("aria-current={active ? 'page' : undefined}"));
  assert.ok(source.includes('aria-busy="true"'));
  assert.ok(source.includes('aria-hidden="true"'));

  // Backdrop, in-overlay File tab and the close button all dismiss.
  assert.ok(source.includes('className="backstage__backdrop"'));
  assert.ok(source.includes("aria-label={t('dialog.popup.close')}"));
  assert.equal((source.match(/onClick=\{onClose\}/g) ?? []).length, 3, 'backdrop, File tab and close button dismiss');
  const backdrop = between(source, 'className="backstage__backdrop"', '/>');
  assert.ok(backdrop.includes('tabIndex={-1}'), 'the pointer backdrop stays out of the tab order');
  assert.ok(backdrop.includes('onClick={onClose}'));

  // Escape claims the key before the shell shortcut handler; a live host
  // dialog keeps it, and Tab stays inside the modal while the backstage owns
  // the keyboard.
  const keydown = between(
    source,
    'const onKeyDown = (event: KeyboardEvent) => {',
    "window.addEventListener('keydown', onKeyDown, true);",
  );
  assert.ok(keydown.includes("if (event.key !== 'Escape' || event.isComposing) return;"));
  assert.ok(keydown.includes('if (popupOpen) return;'));
  assert.ok(keydown.includes('event.preventDefault();'));
  assert.ok(keydown.includes('event.stopPropagation();'));
  assert.ok(keydown.includes('onClose();'));
  assert.ok(source.includes("window.addEventListener('keydown', onKeyDown, true);"));
  assert.ok(source.includes("return () => window.removeEventListener('keydown', onKeyDown, true);"));
  assert.ok(source.includes('const FOCUSABLE = ['));
  assert.ok(keydown.includes("if (event.key === 'Tab')"));
  assert.ok(keydown.includes('if (event.isComposing || popupOpen) return;'));
  assert.ok(keydown.includes("node.querySelectorAll<HTMLElement>(FOCUSABLE)"));
  assert.ok(keydown.includes('element.getClientRects().length > 0 && element.tabIndex >= 0'));
  assert.ok(keydown.includes('const current = active instanceof HTMLElement ? focusable.indexOf(active) : -1;'));
  assert.ok(keydown.includes('if (event.shiftKey && current <= 0)'));
  assert.ok(keydown.includes('!event.shiftKey && (current === -1 || current === focusable.length - 1)'));
  assert.ok(keydown.includes('first.focus();'));
  assert.ok(keydown.includes('last.focus();'));

  // Focus enters the overlay on mount and returns to a still-connected opener.
  const focusEffect = between(source, 'const previous = document.activeElement;', '}, []);');
  assert.ok(focusEffect.includes('restoreFocusRef.current = previous instanceof HTMLElement ? previous : null;'));
  assert.ok(focusEffect.includes('rootRef.current?.focus({ preventScroll: true });'));
  assert.ok(focusEffect.includes('if (target && document.contains(target) && typeof target.focus === \'function\')'));
  assert.ok(focusEffect.includes('target.focus({ preventScroll: true });'));
});

test('the backstage adds no catalog keys, hardcoded UI text, product names, I/O or status writes', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const component = await readModule(COMPONENT);
  const model = await readModule(MODEL);
  const css = await readModule(CSS);

  const keys = new Set(BACKSTAGE_NAV.map(item => item.labelKey));
  for (const match of component.matchAll(/\bt\('([^']+)'/g)) keys.add(match[1]);
  assert.ok(keys.size > 10, 'the backstage reuses several existing keys');
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `missing zh-CN key ${key}`);
    assert.ok(zh[key].length > 0, `empty zh-CN key ${key}`);
    assert.equal(typeof en[key], 'string', `missing en key ${key}`);
    assert.ok(en[key].length > 0, `empty en key ${key}`);
  }

  for (const [label, text] of [['model', model], ['component', component], ['stylesheet', css]]) {
    assert.equal(CJK.test(text), false, `${label} has no hardcoded CJK`);
    assert.equal(/autodesk|revit|autocad|sketchup/i.test(text), false, `${label} names no product`);
    assert.equal(/https?:\/\//i.test(text), false, `${label} carries no external URL`);
    assert.equal(/<img\b|\burl\(|data:image/i.test(text), false, `${label} ships no image resource`);
    assert.equal(/TODO|FIXME|coming soon|lorem ipsum/i.test(text), false, `${label} ships no developer placeholder copy`);
  }

  for (const token of [
    'invoke(',
    'fetch(',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'XMLHttpRequest',
    'writeFile',
    'readFile',
    '@tauri-apps',
    'shell.set',
    'setStatus',
    'setCommandResult',
    'writeSetting',
    'shell.runCommand',
    'shell.runAction',
  ]) {
    assert.equal(component.includes(token), false, `component must not use ${token}`);
  }
  for (const token of ['invoke(', 'fetch(', 'localStorage', 'writeFile', 'readFile', '@tauri-apps']) {
    assert.equal(model.includes(token), false, `model must not use ${token}`);
  }
  assert.ok(component.includes("import './backstage.css';"), 'the component owns its stylesheet import');
});

test('the overlay contains its layout and keeps scrolling inside the content at 1920px', async () => {
  const css = await readModule(CSS);
  const rules = cssRules(css);
  const root = ruleBody(rules, '.backstage');
  assert.ok(root.includes('position: fixed;'));
  assert.ok(root.includes('inset: 31px 0 26px 0;'));
  assert.ok(root.includes('padding: 16px;'));
  assert.ok(root.includes('box-sizing: border-box;'));

  const surface = ruleBody(rules, '.backstage__surface');
  assert.ok(surface.includes('width: 100%;'));
  assert.ok(surface.includes('height: 100%;'));
  assert.ok(surface.includes('min-width: 0;'));
  assert.ok(surface.includes('min-height: 0;'));
  assert.ok(surface.includes('overflow: hidden;'));

  const body = ruleBody(rules, '.backstage__body');
  assert.ok(body.includes('min-width: 0;'));
  assert.ok(body.includes('min-height: 0;'));

  const nav = ruleBody(rules, '.backstage__nav');
  assert.ok(nav.includes('flex: 0 0 208px;'));
  assert.ok(nav.includes('overflow-y: auto;'));

  const content = ruleBody(rules, '.backstage__content');
  assert.ok(content.includes('flex: 1 1 auto;'));
  assert.ok(content.includes('min-width: 0;'));
  assert.ok(content.includes('min-height: 0;'));
  assert.ok(content.includes('overflow: auto;'));

  const rows = ruleBody(rules, '.backstage__rows');
  assert.ok(rows.includes('grid-template-columns: minmax(96px, 160px) 1fr;'));
  const dd = ruleBody(rules, '.backstage__rows dd');
  assert.ok(dd.includes('min-width: 0;'));
  assert.ok(dd.includes('overflow-wrap: anywhere;'));

  const header = ruleBody(rules, '.backstage__recent-header');
  assert.ok(header.includes('grid-template-columns: minmax(0, 1.8fr) minmax(56px, 0.6fr) minmax(104px, 0.8fr);'));
  assert.ok(header.includes('width: 100%;'));
  assert.ok(header.includes('box-sizing: border-box;'));
  const row = ruleBody(rules, '.backstage__recent-row');
  assert.ok(row.includes('width: 100%;'));
  assert.ok(row.includes('box-sizing: border-box;'));
  for (const selector of ['.backstage__recent-name', '.backstage__recent-type', '.backstage__recent-opened']) {
    const rule = ruleBody(rules, selector);
    assert.ok(rule.includes('min-width: 0;'));
    assert.ok(rule.includes('overflow: hidden;'));
    assert.ok(rule.includes('text-overflow: ellipsis;'));
  }
  const stateText = ruleBody(rules, '.backstage__recent-state p');
  assert.ok(stateText.includes('min-width: 0;'));
  assert.ok(stateText.includes('overflow-wrap: anywhere;'));

  // No fixed width or min-width in the overlay can exceed the 1920px viewport,
  // and the fixed nav plus both paddings still leaves positive content width.
  for (const rule of rules) {
    for (const match of rule.body.matchAll(/(?:min-)?width\s*:\s*(\d+)px/g)) {
      assert.ok(Number(match[1]) <= 1920, `${rule.selector} width ${match[1]}px fits 1920`);
    }
  }
  const navWidth = Number(/flex:\s*0\s+0\s+(\d+)px/.exec(nav)?.[1] ?? 'NaN');
  assert.ok(Number.isFinite(navWidth));
  assert.ok(1920 - 32 - navWidth - 48 > 0, 'the content keeps positive width at 1920');
  const globalStyle = await readModule('style.css');
  assert.ok(globalStyle.includes('* { box-sizing: border-box; }'), 'global border-box keeps padded nav items inside their track');
});

test('the backstage audit source stays within the file-size gate', async () => {
  const own = await readFile(new URL(import.meta.url), 'utf8');
  const lines = physicalLines(own);
  assert.ok(lines > 0 && lines <= 1000, `backstage-audit.test.ts has ${lines} lines`);
});
