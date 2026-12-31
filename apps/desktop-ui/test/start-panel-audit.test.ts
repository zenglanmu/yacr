// Start / welcome panel audit.
//
// The panel is the no-document landing surface: it renders the host's real
// recent-drawings and recovery-snapshot lists, dispatches the real OPEN/NEW
// commands, and keeps loading, failed, empty, unsupported and open-refused
// states explicit. This suite is the house-style source/pure-model audit (no
// DOM mount, no compile/test command run by the suite): it pins honest states,
// host-only row tokens, title/aria/disabled admission, native keyboard/focus
// behaviour, ellipsized names with titles, scoped CSS, narrow/1920 layout,
// >=22px touch targets, catalog-key closure and the absence of extra I/O,
// status writes, CJK or foreign product names.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  RECENT_INVALID_PAYLOAD,
  RECENT_LIST_COMMAND,
  RECENT_OPEN_COMMAND,
  RECENT_PIN_COMMAND,
  filterRecentEntries,
  loadRecentFiles,
  openRecentFile,
  sortRecentEntries,
} from '../src/files/recent.ts';
import {
  RECOVERY_LIST_COMMAND,
  RECOVERY_OPEN_COMMAND,
  loadRecoveryFiles,
  openRecoveryFile,
  recoveryRowName,
} from '../src/files/recovery.ts';

const PANEL = 'components/StartPanel.tsx';
const STYLE = 'components/start-panel.css';
const RECENT_CSS = 'files/recent.css';
const PRIMITIVES = 'components/primitives.tsx';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Autodesk|AutoDesk|Revit|SolidWorks|ArchiCAD|SketchUp|Learning|My Insights|Announcements)\b/i;
const IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b|host\/invoke/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)|Object\.assign\(\s*shell\.status|\bsetStatus\s*\(/;

function between(source, startNeedle, endNeedle) {
  const start = source.indexOf(startNeedle);
  assert.ok(start >= 0, `missing ${startNeedle}`);
  const end = source.indexOf(endNeedle, start + startNeedle.length);
  assert.ok(end > start, `missing ${endNeedle} after ${startNeedle}`);
  return source.slice(start, end);
}

function block(css, selector) {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const match = css.match(new RegExp(escaped + '\\s*\\{([^}]*)\\}'));
  assert.ok(match, `missing rule ${selector}`);
  return match[1];
}

function declarations(css, selector) {
  const out = {};
  for (const part of block(css, selector).split(';')) {
    const colon = part.indexOf(':');
    if (colon < 0) continue;
    out[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(value ?? '');
  return match === null ? Number.NaN : Number(match[1]);
}

function scopeViolations(css) {
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const violations = [];
  const selectors = [];
  const re = /([^{}]+)\{/g;
  let match;
  while ((match = re.exec(stripped))) {
    const prelude = match[1].trim();
    if (!prelude || prelude.startsWith('@')) continue;
    for (const part of prelude.split(',')) {
      const selector = part.trim().replace(/\s+/g, ' ');
      if (!selector) continue;
      selectors.push(selector);
      const scoped = selector.startsWith('.start-panel')
        || selector.startsWith(':root[data-theme="light"] .start-panel');
      if (!scoped) violations.push(selector);
    }
  }
  return { selectors, violations };
}

test('the welcome panel renders the real host lists and every honest state', async () => {
  const panel = await readModule(PANEL);
  assert.ok(panel.includes("import '../files/recent.css';"), 'the panel imports the shared recent-list stylesheet');
  assert.ok(panel.includes("import './start-panel.css';"), 'the panel imports its own stylesheet');
  assert.ok(panel.includes('const recent = useRecentFiles();'), 'recent rows come from the real hook');
  assert.ok(panel.includes('const recovery = useRecoveryFiles();'), 'recovery rows come from the real hook');

  // Loading announces the loading label instead of just the section title.
  const recentLoading = between(
    panel,
    "recent.state.kind === 'loading' ? (",
    ") : recent.state.kind === 'unsupported' ? (",
  );
  assert.ok(recentLoading.includes('role="status"'));
  assert.ok(recentLoading.includes('aria-busy="true"'));
  assert.ok(recentLoading.includes("t('fileinfo.row.loading')"), 'recent loading announces the shared loading label');
  assert.equal(recentLoading.includes("t('start.recent')"), false, 'recent loading never announces just the section title');
  const recoveryLoading = between(
    panel,
    "recovery.state.kind === 'loading' ? (",
    ") : recovery.state.kind === 'unsupported' ? (",
  );
  assert.ok(recoveryLoading.includes('role="status"'));
  assert.ok(recoveryLoading.includes('aria-busy="true"'));
  assert.ok(recoveryLoading.includes("t('fileinfo.row.loading')"), 'recovery loading announces the shared loading label');
  assert.equal(recoveryLoading.includes("t('start.recovery')"), false, 'recovery loading never announces just the section title');

  // Unsupported, failed, empty and no-match are distinct honest states.
  for (const needle of [
    "recent.state.kind === 'unsupported'",
    "t('start.recent_unavailable')",
    "recent.state.kind === 'failed'",
    "t('start.recent_failed', { name: t('start.recent'), reason: recent.state.reason })",
    'recent.state.entries.length === 0',
    "t('start.recent_empty')",
    "recent.state.kind === 'supported' && recentEntries.length > 0",
    'visibleEntries.length === 0',
    "t('start.recent_no_match')",
    "recovery.state.kind === 'unsupported'",
    "t('start.recovery_unavailable')",
    "recovery.state.kind === 'failed'",
    "t('start.recovery_failed', { reason: recovery.state.reason })",
    'recovery.state.entries.length === 0',
    "t('start.recovery_empty')",
  ]) {
    assert.ok(panel.includes(needle), `the panel keeps the state: ${needle}`);
  }
  assert.ok(panel.includes("t('start.recent_failed', { name: recent.openError.name, reason: recent.openError.reason })"));
  assert.ok(panel.includes("t('start.recent_pin_failed', { name: recent.pinError.name, reason: recent.pinError.reason })"));
  assert.ok(panel.includes("t('start.recovery_open_failed', { name: recovery.openError.name, reason: recovery.openError.reason })"));
  assert.equal((panel.match(/role="status"/g) ?? []).length, 2, 'both loading states are status regions');
  assert.ok((panel.match(/role="alert"/g) ?? []).length >= 5, 'load/open/pin failures are alert regions');

  // Recovery rows show the shared row name, revision and saved time; the
  // expiry/unknown refusal is the host's reason shown inline (never an invented
  // success and never an optimistic list change).
  assert.ok(panel.includes('const name = recoveryRowName(entry);'));
  assert.ok(panel.includes('const openLabel = t(\'start.recovery_open\', { name });'));
  assert.ok(panel.includes('const revision = t(\'start.recovery_revision\', { revision: String(entry.revision) });'));
  assert.ok(panel.includes('t(\'start.recovery_saved\', { time: new Date(entry.savedAtMs).toLocaleString() })'));
  assert.ok(panel.includes('recovery.openError ? ('));

  // One view at a time, with Recent as the initial view; no fabricated list or
  // template/sample/announcement surface.
  assert.ok(panel.includes("React.useState<StartView>('recent')"));
  assert.ok(panel.includes("view === 'recovery' ?"));
  assert.ok(panel.includes("view === 'recent' ?"));
  assert.ok(panel.includes("data-start-view={view}"));
  assert.equal(panel.includes('pinned: true'), false, 'a pin is only ever painted from host data');
  assert.equal(panel.includes('setState('), false, 'the panel owns no list state');
  assert.equal(panel.includes('start.templates'), false, 'no template surface is invented');
  assert.equal(panel.includes('start.samples'), false, 'no sample surface is invented');
  assert.equal(panel.includes('Announcements'), false);
  assert.equal(panel.includes('Connect'), false);
  const actions = [...panel.matchAll(/data-start-action="([^"]+)"/g)].map(match => match[1]).sort();
  assert.deepEqual(actions, ['new', 'open', 'open'], 'only the real Open/New creation entries exist');

  // Read-only viewer branch: Open only, never New and never the host lists.
  const viewer = between(panel, 'export function StartPanel', 'function FullStartPanel');
  assert.ok(viewer.includes('if (!shell.viewerMode) return <FullStartPanel />;'));
  assert.ok(viewer.includes('start-panel--viewer'));
  assert.ok(viewer.includes('start-panel__body--viewer'));
  assert.ok(viewer.includes("t('start.viewer_hint')"));
  assert.ok(viewer.includes("shell.runCommand('OPEN')"));
  assert.ok(viewer.includes('disabled={!canOpen}'));
  assert.ok(viewer.includes("title={canOpen ? t('file.open') : openRefusal}"));
  assert.equal(viewer.includes("runCommand('NEW')"), false, 'viewer cannot create a drawing');
  assert.equal(viewer.includes('data-start-action="new"'), false);
  assert.equal(viewer.includes('useRecentFiles'), false);
  assert.equal(viewer.includes('useRecoveryFiles'), false);
  assert.equal(viewer.includes("t('start.recent')"), false);
  assert.equal(viewer.includes("t('start.recovery')"), false);
});

test('the panel dispatches only real OPEN/NEW and sends host-owned row tokens', async () => {
  const panel = await readModule(PANEL);
  const full = panel.slice(panel.indexOf('function FullStartPanel'));
  const viewer = between(panel, 'export function StartPanel', 'function FullStartPanel');

  assert.ok(full.includes("const canOpen = shell.canCommand('OPEN');"));
  assert.ok(full.includes("const canNew = shell.canCommand('NEW');"));
  assert.equal((full.match(/shell\.runCommand\(/g) ?? []).length, 2, 'the full panel dispatches exactly OPEN and NEW');
  assert.ok(full.includes("shell.runCommand('OPEN')"));
  assert.ok(full.includes("shell.runCommand('NEW')"));
  assert.equal((viewer.match(/shell\.runCommand\(/g) ?? []).length, 1, 'the viewer branch dispatches exactly OPEN');
  assert.ok(viewer.includes("shell.runCommand('OPEN')"));

  // Rows dispatch through the hook controllers guarded by the shared admission;
  // the component never spells an IPC name or calls the transport.
  assert.ok(full.includes('const openRecent = (entry: RecentFileEntry) => {'));
  assert.ok(full.includes('if (!recentDisabled) recent.open(entry);'));
  assert.ok(full.includes('onClick={() => openRecent(entry)}'));
  assert.ok(full.indexOf('if (!recentDisabled) recent.open(entry);') < full.indexOf('onClick={() => openRecent(entry)}'));
  assert.ok(full.includes('const openRecovery = (entry: RecoveryFileEntry) => {'));
  assert.ok(full.includes('if (!recoveryDisabled) recovery.open(entry);'));
  assert.ok(full.includes('onClick={() => openRecovery(entry)}'));
  assert.ok(full.indexOf('if (!recoveryDisabled) recovery.open(entry);') < full.indexOf('onClick={() => openRecovery(entry)}'));
  assert.ok(full.includes('onClick={() => recent.pin(entry, !entry.pinned)}'));
  assert.equal(panel.includes('invoke('), false, 'the panel never calls the host transport directly');
  assert.equal(panel.includes('openRecentFile'), false, 'the recent hook owns the open request');
  assert.equal(panel.includes('openRecoveryFile'), false, 'the recovery hook owns the open request');
  assert.equal(panel.includes('loadRecentFiles'), false, 'the recent hook owns the list read');
  assert.equal(panel.includes('loadRecoveryFiles'), false, 'the recovery hook owns the list read');
  for (const command of ['cad_recent_files', 'cad_open_recent', 'cad_set_recent_pinned', 'cad_recovery_files', 'cad_open_recovery', 'cad_open_path']) {
    assert.equal(panel.includes(command), false, `the command name ${command} lives in the files modules`);
  }
  assert.equal(panel.includes('location:'), false, 'no row payload is constructed in the panel');

  // Real command names and module wiring.
  assert.equal(RECENT_LIST_COMMAND, 'cad_recent_files');
  assert.equal(RECENT_OPEN_COMMAND, 'cad_open_recent');
  assert.equal(RECENT_PIN_COMMAND, 'cad_set_recent_pinned');
  assert.equal(RECOVERY_LIST_COMMAND, 'cad_recovery_files');
  assert.equal(RECOVERY_OPEN_COMMAND, 'cad_open_recovery');
  const recentSource = await readModule('files/recent.ts');
  assert.ok(recentSource.includes('void loadRecentFiles(call).then(next => {'));
  assert.ok(recentSource.includes('void openRecentFile(entry, call).then(result => {'));
  assert.ok(recentSource.includes('void setRecentPinned(entry, pinned, call).then(result => {'));
  const recoverySource = await readModule('files/recovery.ts');
  assert.ok(recoverySource.includes('void loadRecoveryFiles(call).then(next => {'));
  assert.ok(recoverySource.includes('void openRecoveryFile(entry, call).then(result => {'));

  // No extra I/O or polling: one list read per hook on mount, no timers or
  // listeners added by the panel.
  assert.equal((panel.match(/useRecentFiles\(\)/g) ?? []).length, 1);
  assert.equal((panel.match(/useRecoveryFiles\(\)/g) ?? []).length, 1);
  for (const forbidden of ['setInterval', 'setTimeout', 'addEventListener', 'setCatalogStatus', 'shell.setStatus', 'Object.assign(shell.status']) {
    assert.equal(panel.includes(forbidden), false, `the panel adds no ${forbidden}`);
  }
});

test('every button keeps its title, aria state and honest disabled admission', async () => {
  const panel = await readModule(PANEL);
  for (const needle of [
    "disabled={!canOpen}",
    "title={canOpen ? t('file.open') : refusal('OPEN', 'file.open')}",
    "disabled={!canNew}",
    "title={canNew ? t('start.new_drawing') : refusal('NEW', 'start.new_drawing')}",
    "title={canOpen ? t('file.open') : openRefusal}",
    "const openRefusal = refusal('OPEN', 'file.open');",
    "unavailableReasonKey('OPEN', { status: shell.status, pending: shell.pending })",
    "command: t('file.open'),",
    'const recentDisabled = shell.loading || !canOpen;',
    'const recoveryDisabled = shell.loading || !canOpen;',
    'disabled={recentDisabled}',
    'aria-label={openLabel}',
    'title={recentDisabled ? openRefusal : openLabel}',
    'disabled={recoveryDisabled}',
    'title={recoveryDisabled ? openRefusal : openLabel}',
    'aria-label={pinLabel}',
    'aria-pressed={entry.pinned}',
    'title={pinLabel}',
    'disabled={recent.pinBusy}',
    "aria-label={t('start.nav')}",
    "aria-current={view === 'recent' ? 'page' : undefined}",
    "aria-current={view === 'recovery' ? 'page' : undefined}",
    "aria-label={t('start.recent_search')}",
    "aria-label={t('start.title')}",
    'aria-busy="true"',
  ]) {
    assert.ok(panel.includes(needle), `the panel keeps: ${needle}`);
  }
  assert.ok((panel.match(/aria-label=\{t\('start\.title'\)\}/g) ?? []).length >= 2, 'both branches label the page region');
  assert.equal((panel.match(/className="sr-only"/g) ?? []).length >= 2, true, 'both branches keep the page heading');
  // The title is the shared refusal sentence while disabled and the real action
  // label while admitted; there is no second local reason vocabulary.
  assert.equal(panel.includes('start.new_unavailable'), false, 'the new action uses the shared reason key');
  assert.equal(panel.includes('disabled={shell'), false, 'disabled follows the shared admission');
});

test('keyboard/focus stay native and long names keep ellipsis plus full titles', async () => {
  const panel = await readModule(PANEL);
  const css = await readModule(STYLE);
  const recentCss = await readModule(RECENT_CSS);
  const primitives = await readModule(PRIMITIVES);

  // Native buttons (Enter/Space activation) and a native search input; no
  // custom button role, tabindex, key handler or form submission.
  assert.equal((panel.match(/type="button"/g) ?? []).length, 5, 'nav, row and pin controls are native buttons');
  assert.equal(panel.includes('role="button"'), false);
  assert.equal(panel.includes('tabIndex'), false);
  assert.equal(panel.includes('onKeyDown'), false);
  assert.equal(panel.includes('<form'), false);
  assert.ok(panel.includes('type="search"'));
  assert.ok(primitives.includes("type = 'button',"), 'the shared Button primitive defaults to type=button');
  assert.ok(primitives.includes('onClick={disabled ? undefined : onClick}'), 'a disabled primitive never fires');

  // The row key is the host's opaque identity, never the list index: sorting
  // pinned rows or filtering cannot remount the row and drop keyboard focus.
  assert.ok(panel.includes('key={entry.opaque}'));
  assert.equal(panel.includes('${index}:${entry.opaque}'), false, 'the row key does not depend on position');
  assert.ok(panel.includes('key={entry.key}'), 'recovery rows key on the host snapshot key');

  // The row shows the drawing's file name with its directory beside it (the
  // complete path stays in the title and the search), long values ellipsize,
  // and the accessible name carries the full display name as well.
  assert.ok(panel.includes("t('start.recent_open', { name: entry.displayName })"));
  assert.ok(panel.includes("t('start.recovery_open', { name })"));
  assert.ok(panel.includes('const rowName = recentRowName(entry);'));
  assert.ok(panel.includes('const rowDirectory = recentRowDirectory(entry);'));
  assert.ok(panel.includes('const rowTitle = recentRowTitle(entry);'));
  assert.ok(panel.includes('<span className="recent-files__name" title={rowTitle}>'), 'the complete path is the name title');
  assert.ok(panel.includes('{rowName}'), 'the primary label is the file name from the model');
  assert.ok(panel.includes('rowDirectory !== \'\' ? ('));
  assert.ok(panel.includes('<span className="recent-files__path" title={rowDirectory}>'), 'the directory is the secondary line');
  assert.ok(panel.includes('{rowDirectory}'));
  assert.ok(panel.includes("from '../files/recent.ts'"));
  assert.ok(panel.includes('recentRowName,') && panel.includes('recentRowDirectory,') && panel.includes('recentRowTitle,'));
  assert.equal(panel.includes('title={entry.location || entry.displayName}'), false, 'the raw path is no longer the primary title');
  assert.ok(panel.includes('<span className="recent-files__name" title={name}>{name}</span>'));
  assert.ok(panel.includes('<span className="recent-files__path" title={meta}>{meta}</span>'));
  const nameRule = block(recentCss, '.recent-files__name');
  assert.match(nameRule, /overflow:\s*hidden/);
  assert.match(nameRule, /text-overflow:\s*ellipsis/);
  assert.match(nameRule, /white-space:\s*nowrap/);
  const pathRule = block(recentCss, '.recent-files__path');
  assert.match(pathRule, /overflow:\s*hidden/);
  assert.match(pathRule, /text-overflow:\s*ellipsis/);
  assert.match(pathRule, /white-space:\s*nowrap/);
  assert.match(block(recentCss, '.recent-files__text'), /min-width:\s*0/);
  assert.match(block(recentCss, '.recent-files__name-cell'), /min-width:\s*0/);

  // Visible focus on every interactive surface.
  assert.ok(css.includes('.start-panel__actions .ui-button:focus-visible'));
  assert.ok(css.includes('.start-panel__nav-item:focus-visible'));
  assert.ok(css.includes('.start-panel__search input:focus-visible'));
  assert.ok(recentCss.includes('.recent-files__row:focus-visible'));
  assert.ok(recentCss.includes('.recent-files__pin:focus-visible'));
});

test('stylesheets stay scoped, fit narrow and 1920 windows and keep >=22px targets', async () => {
  const css = await readModule(STYLE);
  const recentCss = await readModule(RECENT_CSS);
  const { selectors, violations } = scopeViolations(css);
  assert.ok(selectors.length >= 30, 'the start stylesheet defines the page rules');
  assert.deepEqual(violations, [], 'every selector stays inside .start-panel scope');
  assert.equal(/@import\b/.test(css), false);
  assert.equal(css.includes('!important'), false);
  assert.equal(css.includes('position: fixed'), false, 'the panel stays inside the workspace');
  const baseCss = await readCss();
  assert.equal(baseCss.includes('.start-panel'), false, 'style.css does not duplicate the start page');

  // 1920: a centred 1080 measure; narrow: one column with wrapping actions.
  const page = declarations(css, '.start-panel');
  assert.equal(page.width, '100%');
  assert.equal(page.height, '100%');
  assert.equal(page['min-width'], '0');
  assert.equal(page['min-height'], '0');
  const body = declarations(css, '.start-panel__body');
  assert.equal(body['max-width'], '1080px');
  assert.equal(body.margin, '0 auto');
  assert.equal(body.overflow, 'auto');
  assert.equal(body['min-height'], '0');
  assert.equal(body['grid-template-columns'], 'minmax(236px, 264px) minmax(0, 1fr)');
  assert.equal(declarations(css, '.start-panel__lead')['min-width'], '0');
  assert.equal(declarations(css, '.start-panel__content')['min-width'], '0');
  assert.equal(declarations(css, '.start-panel__identity')['min-width'], '0');
  assert.equal(declarations(css, '.start-panel__quick')['min-width'], '0');
  assert.equal(declarations(css, '.start-panel__tagline')['overflow-wrap'], 'anywhere');
  assert.equal(declarations(css, '.start-panel__content .recent-files')['min-width'], '0');
  assert.equal(declarations(css, '.start-panel .recent-files__state')['min-height'], '96px');
  assert.ok(recentCss.includes('overflow-wrap: anywhere'));

  const narrow = css.slice(css.indexOf('@media (max-width: 900px)'));
  assert.ok(narrow.includes('grid-template-columns: minmax(0, 1fr)'));
  assert.match(narrow, /\.start-panel__actions\s*\{\s*flex-direction: row; flex-wrap: wrap; max-width: none;/);
  assert.match(narrow, /\.start-panel__lead\s*\{\s*padding: 0 0 20px;\s*border-bottom: 1px solid var\(--start-hairline\);/);
  const phone = css.slice(css.indexOf('@media (max-width: 640px)'));
  assert.ok(phone.includes('grid-template-columns: minmax(0, 1fr) minmax(44px, .5fr) 32px'));
  assert.ok(phone.includes('.start-panel .recent-files__opened { display: none; }'));
  assert.ok(phone.includes('.start-panel__search { width: 100%; }'));
  assert.ok(narrow.includes('.start-panel__body--viewer { grid-template-columns: minmax(0, 1fr); max-width: 560px; }'));

  // The 32px card icon stays inside the recovery row's first grid track and the
  // action label ellipsizes instead of spilling out of its button.
  assert.equal(declarations(css, '.start-panel .recent-files__row--recovery')['grid-template-columns'], '32px minmax(0, 1fr)');
  const label = declarations(css, '.start-panel__actions .ui-button__label');
  assert.equal(label['min-width'], '0');
  assert.equal(label.overflow, 'hidden');
  assert.equal(label['text-overflow'], 'ellipsis');
  assert.equal(label['white-space'], 'nowrap');

  // >=22px touch targets everywhere (24px minimum is the repo's own floor, so
  // every start-page target clears it with room to spare).
  const touch = [
    [css, '.start-panel__actions .ui-button', 'height'],
    [css, '.start-panel__nav-item', 'min-height'],
    [css, '.start-panel__search input', 'height'],
    [css, '.start-panel .recent-files__row', 'min-height'],
    [css, '.start-panel .recent-files__icon', 'width'],
    [css, '.start-panel .recent-files__icon', 'height'],
    [css, '.start-panel .recent-files__state', 'min-height'],
    [recentCss, '.recent-files__pin', 'width'],
    [recentCss, '.recent-files__pin', 'height'],
  ];
  for (const [sheet, selector, prop] of touch) {
    const value = px(declarations(sheet, selector)[prop]);
    assert.ok(value >= 22, `${selector} ${prop} is ${value}px, expected >=22px`);
  }
});

test('catalog closure, source hygiene and no extra writes', async () => {
  const panel = await readModule(PANEL);
  const css = await readModule(STYLE);
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');

  for (const [name, text] of [['StartPanel.tsx', panel], ['start-panel.css', css]]) {
    assert.equal(CJK.test(text), false, `${name} carries no hardcoded CJK`);
    assert.equal(PRODUCT.test(text), false, `${name} names no foreign product`);
    assert.equal(IO.test(text), false, `${name} adds no I/O`);
    assert.equal(/https?:\/\//.test(text), false, `${name} carries no external URL`);
    assert.equal(text.includes('url('), false, `${name} carries no external image or font URL`);
    assert.equal(text.includes('<img'), false, `${name} renders no image element`);
    assert.equal(text.includes('data:image'), false, `${name} embeds no data image`);
  }
  assert.equal(STATUS_WRITE.test(panel), false, 'the panel writes no shell status');
  assert.equal(panel.includes('cad_'), false, 'no command id is spelled in the panel');

  const used = [...new Set([...panel.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]))].sort();
  const allowed = [
    'app.title',
    'file.open',
    'fileinfo.row.loading',
    'start.column_file_type',
    'start.column_last_opened',
    'start.column_name',
    'start.column_pinned',
    'start.hint',
    'start.nav',
    'start.new_drawing',
    'start.pin',
    'start.recent',
    'start.recent_empty',
    'start.recent_failed',
    'start.recent_no_match',
    'start.recent_open',
    'start.recent_pin_failed',
    'start.recent_search',
    'start.recent_unavailable',
    'start.recovery',
    'start.recovery_empty',
    'start.recovery_failed',
    'start.recovery_open',
    'start.recovery_open_failed',
    'start.recovery_revision',
    'start.recovery_saved',
    'start.recovery_unavailable',
    'start.title',
    'start.unpin',
    'start.viewer_hint',
  ];
  assert.deepEqual(used, allowed, 'the panel uses only existing catalog keys');
  for (const key of used) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
  }
});

test('the real recent/recovery channels keep empty, list, failure and refusal states truthful', async () => {
  // Recent read: empty is honest, a list is the host's rows, unsupported and
  // failures keep their reasons, malformed is an explicit invalid payload.
  const reads = [];
  assert.deepEqual(
    await loadRecentFiles(async command => {
      reads.push(command);
      return { supported: true, entries: [], reason: null };
    }),
    { kind: 'supported', entries: [] },
  );
  assert.deepEqual(reads, ['cad_recent_files']);
  const row = {
    displayName: 'plan.dwg',
    opaque: 'opaque-1',
    location: '/home/user/plan.dwg',
    openedAtMs: 1_700_000_000_000,
    pinned: false,
  };
  assert.deepEqual(
    await loadRecentFiles(async () => ({ supported: true, entries: [row], reason: null })),
    { kind: 'supported', entries: [row] },
  );
  assert.deepEqual(
    await loadRecentFiles(async () => {
      throw 'recent.read_failed: permission denied';
    }),
    { kind: 'failed', reason: 'recent.read_failed: permission denied' },
  );
  assert.deepEqual(
    await loadRecentFiles(async () => {
      throw 'unsupported-runtime: cad_recent_files';
    }),
    { kind: 'unsupported', reason: 'unsupported-runtime: cad_recent_files' },
  );
  assert.deepEqual(
    await loadRecentFiles(async () => ({ supported: true, entries: 'nope', reason: null })),
    { kind: 'failed', reason: RECENT_INVALID_PAYLOAD },
  );

  // Opening a recent row sends exactly the host token and display name — never
  // the location/path — and a refusal keeps the host's own reason.
  const recentCalls = [];
  assert.deepEqual(
    await openRecentFile({ ...row, location: '/secret/plan.dwg', openedAtMs: 42 }, async (command, args) => {
      recentCalls.push({ command, args });
    }),
    { kind: 'accepted' },
  );
  assert.deepEqual(recentCalls, [{ command: 'cad_open_recent', args: { opaque: 'opaque-1', displayName: 'plan.dwg' } }]);
  assert.equal('location' in recentCalls[0].args, false, 'no path travels');
  assert.deepEqual(
    await openRecentFile(row, async () => {
      throw 'recent.open_failed: file moved';
    }),
    { kind: 'refused', reason: 'recent.open_failed: file moved' },
  );

  // Recovery read: same honest states; the store's unreadable failure is not
  // "no snapshots" and a missing carrier is unsupported.
  const recoveryReads = [];
  assert.deepEqual(
    await loadRecoveryFiles(async command => {
      recoveryReads.push(command);
      return { supported: true, entries: [], reason: null };
    }),
    { kind: 'supported', entries: [] },
  );
  assert.deepEqual(recoveryReads, ['cad_recovery_files']);
  const snapshot = {
    key: '0123456789abcdef',
    displayName: 'plan.ymodel',
    revision: 7,
    savedAtMs: 1_700_000_000_000,
  };
  assert.deepEqual(
    await loadRecoveryFiles(async () => ({ supported: true, entries: [snapshot], reason: null })),
    { kind: 'supported', entries: [snapshot] },
  );
  assert.deepEqual(
    await loadRecoveryFiles(async () => {
      throw 'recovery.store.list_unreadable: denied';
    }),
    { kind: 'failed', reason: 'recovery.store.list_unreadable: denied' },
  );
  assert.deepEqual(
    await loadRecoveryFiles(async () => {
      throw 'unsupported-runtime: cad_recovery_files';
    }),
    { kind: 'unsupported', reason: 'unsupported-runtime: cad_recovery_files' },
  );

  // Opening sends exactly the key; a stale/gone snapshot (the host discards an
  // expired snapshot and answers recovery.unknown) stays an explicit refusal
  // with the host's reason, never a silent success.
  const recoveryCalls = [];
  assert.deepEqual(
    await openRecoveryFile({ ...snapshot, displayName: '/secret/plan.ymodel' }, async (command, args) => {
      recoveryCalls.push({ command, args });
    }),
    { kind: 'accepted' },
  );
  assert.deepEqual(recoveryCalls, [{ command: 'cad_open_recovery', args: { key: '0123456789abcdef' } }]);
  assert.equal('displayName' in recoveryCalls[0].args, false);
  assert.equal('revision' in recoveryCalls[0].args, false);
  assert.deepEqual(
    await openRecoveryFile(snapshot, async () => {
      throw 'recovery.unknown: 0123456789abcdef is not an available snapshot';
    }),
    { kind: 'refused', reason: 'recovery.unknown: 0123456789abcdef is not an available snapshot' },
  );
  assert.equal(recoveryRowName({ key: '0123456789abcdef', displayName: null }), '01234567');

  // Search and pinned-first sorting are display-only; the host order stays.
  const rows = [
    { ...row, opaque: 'a', pinned: false },
    { ...row, opaque: 'b', pinned: true },
  ];
  assert.deepEqual(sortRecentEntries(rows).map(entry => entry.opaque), ['b', 'a']);
  assert.deepEqual(rows.map(entry => entry.opaque), ['a', 'b'], 'the host order is untouched');
  assert.equal(filterRecentEntries(rows, 'nomatch').length, 0);
  assert.equal(filterRecentEntries(rows, '').length, 2);
});
