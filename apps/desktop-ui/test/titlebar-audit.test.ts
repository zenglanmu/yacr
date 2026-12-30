// Title row / Quick Access Toolbar audit.
//
// Source and stylesheet contracts, the same shape as the other chrome suites
// (no DOM library and no browser):
//
//   * the app mark is a real File-page toggle only on the drafting profile
//     (where `shell.ribbonTab` is the File surface); BIM/concept own their File
//     surface elsewhere, so the mark is the decorative application icon there
//     instead of a dead button claiming a toggle/expanded state;
//   * the QAT buttons carry real router commands, enable only through the shared
//     `shell.canCommand` admission and word every refusal through the one
//     `unavailableReasonKey` table with the same status/pending/domain context
//     the command funnel uses;
//   * the customise dropdown stays inside the viewport on a narrow window and
//     keeps its portalled placement / keyboard / ARIA contract;
//   * document identity and the drawing name stay with `DocTabs`; the host has no
//     dirty/unsaved flag, so the title row invents no fake unsaved marker;
//   * long workspace labels ellipsize while the full label remains in `title` and
//     `aria-label`, the row keeps its 30px height, narrow widths drop optional
//     copy instead of overflowing, and the title row never clips the InfoCenter
//     popover;
//   * component/CSS files stay free of hardcoded CJK, competitor product names,
//     new catalog keys, direct host I/O or status writes, and the title-row
//     stylesheets keep their profile/component scopes.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { CAPABILITY_GATES } from '../src/commands/gating-capabilities.ts';
import { unavailableReasonKey } from '../src/commands/command-support.ts';
import { COMMAND_DOMAIN_REFUSAL_KEY } from '../src/commands/command-domains.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const COMPETITOR_PRODUCT = /SolidWorks|SOLIDWORKS|Dassault|3DS|SketchUp|Revit|AutoCAD|help\.autodesk\.com/i;
const DIRECT_HOST_IO = /\b(invoke|fetch|XMLHttpRequest|localStorage|sessionStorage)\b|document\.title|cad_status|cad_command|cad_set_/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function rules(css) {
  const text = stripComments(css);
  const out = [];
  for (const chunk of text.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

function rule(css, selector) {
  const found = rules(css).find(entry => entry.selector === selector);
  assert.ok(found, `missing rule: ${selector}`);
  return found.body;
}

function literalKeys(source) {
  return [...source.matchAll(/\bt\('([^']+)'\)/g)].map(match => match[1]);
}

test('the title row exposes the real app mark, workspace chooser, search, theme and language controls', async () => {
  const bar = await readModule('components/TitleBar.tsx');
  const qat = await readModule('components/QuickAccessToolbar.tsx');

  assert.ok(bar.includes('role="banner"'), 'the row is the banner landmark');
  assert.ok(bar.includes("import { IconButton } from './primitives.tsx';"));
  assert.equal(bar.includes('import { Button, IconButton }'), false, 'the unused primitive import stays out');
  assert.ok(bar.includes('const domain = useRenderedDomain(shell.status);'));
  assert.ok(bar.includes("const mechanical = domain === 'mechanical';"));
  assert.ok(bar.includes("const ownFileMark = domain === 'cad2d';"));

  // Only the drafting profile's File surface is the shell.ribbonTab page the
  // mark toggles. There the application mark is a real File-page toggle: the
  // same `ribbonTab` state the ribbon reads, with the pressed state matching
  // the active File ribbon page.
  assert.ok(bar.includes("className={['app-mark', shell.ribbonTab === 'file' ? 'is-active' : ''].filter(Boolean).join(' ')}"));
  assert.ok(bar.includes("aria-label={t('app.menu')}"));
  assert.ok(bar.includes("title={t('app.menu')}"));
  assert.ok(bar.includes("aria-pressed={shell.ribbonTab === 'file'}"));
  assert.ok(bar.includes("onClick={() => shell.setRibbonTab(shell.ribbonTab === 'file' ? 'home' : 'file')}"));
  assert.ok(bar.includes('<Icon name="app" size={20} />'));
  assert.ok(bar.includes('{viewer ? null : ownFileMark ? ('), 'the read-only viewer drops the File mark');
  // BIM owns its File backstage in the band's File tab and concept owns its
  // File panel in the menubar: the mark stays the application icon there, with
  // no dead button, hover pointer or false pressed/expanded state.
  assert.ok(bar.includes('<span className="app-mark" aria-hidden="true">'));

  // The workspace selector opens the one shared WORKSPACE selector surface.
  assert.ok(bar.includes('useChromeSurfaceState, useWorkspaceSnapshot'));
  assert.ok(bar.includes("import { workspaceName, workspacePreset } from '../chrome/workspaces.ts'"));
  assert.ok(bar.includes('const workspaceLabel = currentWorkspace === null ? t(\'status.workspace\') : workspaceName(currentWorkspace, t);'));
  assert.ok(bar.includes('className="titlebar__workspace"'));
  assert.ok(bar.includes('aria-label={`${t(\'status.workspace\')}: ${workspaceLabel}`}'));
  assert.ok(bar.includes('title={`${t(\'status.workspace\')}: ${workspaceLabel}`}'), 'the full workspace name stays in title');
  assert.ok(bar.includes('aria-haspopup="dialog"'));
  assert.ok(bar.includes('aria-expanded={chromeSurfaces.workspaceSelector}'));
  assert.ok(bar.includes("onClick={() => shell.runCommand('WORKSPACE')}"));
  assert.ok(bar.includes('className="titlebar__workspace-label"'));
  assert.ok(bar.includes('<Icon name="chevronDown" size={12} />'));
  assert.ok(bar.includes('viewer || shell.mobile ? null : ('), 'the chooser stays out of the viewer and compact chrome');

  // The brand is the catalog prefix, never an inline product string.
  assert.ok(bar.includes("const brand = t('app.title').split(' — ')[0];"));
  assert.ok(bar.includes('<span className="titlebar__brand">{brand}</span>'));

  // Search, sidebar toggles, theme and language keep their real owners.
  assert.ok(bar.includes('{shell.mobile ? null : <InfoCenter onOpenChange={setInfoCenterOpen} />}'));
  assert.ok(bar.includes('{viewer ? null : sidebars.map(sidebar => {'));
  assert.ok(bar.includes('const label = t(sidebar.labelKey);'));
  assert.ok(bar.includes('label={label}'));
  assert.ok(bar.includes('title={label}'));
  assert.ok(bar.includes('size="sm"'));
  assert.ok(bar.includes('pressed={activeSidebar === sidebar.id}'));
  assert.ok(bar.includes('onClick={() => toggleSidebar(sidebar.id)}'));
  assert.ok(bar.includes('<ThemeToggle />'));
  assert.ok(bar.includes('className="field-inline titlebar__language"'));
  assert.ok(bar.includes("aria-label={t('host.language_label')}"));
  assert.ok(bar.includes('value={locale}'));
  assert.ok(bar.includes('onChange={event => setLocale(event.target.value as Locale)}'));
  assert.ok(bar.includes('locales.map(code => <option key={code} value={code}>{code}</option>)'));

  // The one QAT lives in the title row unless the shared placement predicate
  // moves it into the mechanical CommandManager; no second copy exists here.
  assert.ok(bar.includes('const qatInCommandManager = qatShownInCommandManager({'));
  assert.ok(bar.includes('{qatInCommandManager ? null : <QuickAccessToolbar />}'));
  assert.equal(bar.includes('QatCustomizeMenu'), false);
  assert.ok(qat.includes("import { QatCustomizeMenu } from './QatCustomizeMenu.tsx';"));
  assert.ok(qat.includes('<QatCustomizeMenu />'));
});

test('document identity stays with DocTabs: the title row invents no document title or unsaved marker', async () => {
  const bar = await readModule('components/TitleBar.tsx');
  const qat = await readModule('components/QuickAccessToolbar.tsx');
  const tabs = await readModule('components/DocTabs.tsx');
  const context = await readModule('context.ts');
  const css = await readCss();

  // DocTabs owns the drawing name: basename for display, the host's full label
  // in the tab's title. The host has no dirty/unsaved projection at all.
  assert.ok(tabs.includes('const fullLabel = shell.documentLabel;'));
  assert.ok(tabs.includes('const label = documentTabLabel(fullLabel);'));
  assert.ok(tabs.includes('title={fullLabel ?? label}'));
  assert.ok(tabs.includes('className="doc-tab__label"'));
  assert.match(rule(css, '.doc-tab'), /max-width:\s*260px/);
  assert.match(rule(css, '.doc-tab__label'), /overflow:\s*hidden/);
  assert.match(rule(css, '.doc-tab__label'), /text-overflow:\s*ellipsis/);
  assert.match(rule(css, '.doc-tab__label'), /white-space:\s*nowrap/);
  assert.match(rule(css, '.doc-tab__label'), /min-width:\s*0/);
  assert.ok(context.includes('readonly documentLabel: string | null;'));
  assert.equal(/unsaved|dirty/i.test(stripComments(context)), false, 'the shell value carries no dirty/unsaved document state');

  // The title row neither consumes the document label nor fabricates an
  // unsaved dot/asterisk, so there is no misleading marker with no data behind
  // it. The full label + ellipsis requirement lives in DocTabs above.
  const titleCode = stripComments(bar);
  const qatCode = stripComments(qat);
  assert.equal(/documentLabel|unsaved|dirty/i.test(titleCode), false);
  assert.equal(/documentLabel|unsaved|dirty/i.test(qatCode), false);
  assert.equal(/\*\s*[<{`]|titlebar__unsaved|titlebar__dirty/.test(titleCode), false);
});

test('QAT buttons dispatch real router commands and enable only through shared admission', async () => {
  const qat = await readModule('components/QuickAccessToolbar.tsx');
  const ids = ['NEW', 'OPEN', 'SAVE', 'PLOT', 'UNDO', 'REDO'];

  // Every entry is a catalogued router command dispatched through the one
  // `shell.runCommand` funnel, in the visible order.
  const dispatched = [...qat.matchAll(/action: \(\) => shell\.runCommand\('([A-Z]+)'\)/g)].map(match => match[1]);
  assert.deepEqual(dispatched, ids, 'the QAT dispatches exactly NEW/OPEN/SAVE/PLOT/UNDO/REDO');
  for (const id of ids) {
    assert.equal(COMMAND_CATALOG.some(entry => entry.id === id), true, `${id} is a catalogued command`);
  }
  const order = [
    "id: 'NEW', icon: 'new', labelKey: 'qat.new', action: () => shell.runCommand('NEW'), group: 'file'",
    "id: 'OPEN', icon: 'open', labelKey: 'file.open', action: () => shell.runCommand('OPEN'), group: 'file'",
    "id: 'SAVE', icon: 'save', labelKey: 'qat.save', action: () => shell.runCommand('SAVE'), group: 'file'",
    "id: 'PLOT', icon: 'printer', labelKey: 'file.plot', action: () => shell.runCommand('PLOT'), group: 'file'",
    "id: 'UNDO', icon: 'undo', labelKey: 'toolbar.undo', action: () => shell.runCommand('UNDO'), group: 'history'",
    "id: 'REDO', icon: 'redo', labelKey: 'toolbar.redo', action: () => shell.runCommand('REDO'), group: 'history'",
  ];
  let last = -1;
  for (const marker of order) {
    const at = qat.indexOf(marker);
    assert.ok(at > last, `entry order: ${marker}`);
    last = at;
  }
  assert.ok(qat.includes('...(mechanical ? [{ id: \'PLOT\''), 'PLOT is the mechanical-only entry');
  assert.equal((qat.match(/id: 'PLOT'/g) ?? []).length, 1);
  assert.equal(CAPABILITY_GATES.NEW, 'canNew');
  assert.equal(CAPABILITY_GATES.SAVE, 'canSave');
  assert.equal(CAPABILITY_GATES.PLOT, 'canPlot');

  // Availability is the shared admission only; no local per-button override,
  // no optimistic click while disabled.
  assert.ok(qat.includes('const domain = useRenderedDomain(shell.status);'));
  assert.ok(qat.includes("const mechanical = domain === 'mechanical';"));
  assert.ok(qat.includes('const enabled = Boolean(item.action) && shell.canCommand(item.id);'));
  assert.ok(qat.includes('disabled={!enabled}'));
  assert.ok(qat.includes('title={enabled ? t(item.labelKey) : `${t(item.labelKey)} — ${refusal(item)}`}'));
  assert.ok(qat.includes('onClick={item.action}'));
  // The only per-item id comparison that may survive is the viewer's OPEN
  // filter; admission itself is asked with `item.id`, never a literal id.
  assert.ok(qat.includes("const visibleQat = viewer ? qat.filter(item => item.id === 'OPEN') : qat;"));
  const admissionSource = qat.split('\n').filter(line => !line.includes('visibleQat')).join('\n');
  assert.equal(/item\.id === '(NEW|OPEN|SAVE|PLOT|UNDO|REDO)'/.test(admissionSource), false, 'no per-entry gate');
  assert.equal(/canCommand\('(NEW|OPEN|SAVE|PLOT|UNDO|REDO)'\)/.test(admissionSource), false, 'no per-entry admission check');
  assert.equal(/disabled=\{(?!\!enabled\})/.test(qat), false, 'no second disabled condition');

  // The disabled tooltip is the shared refusal table with the same
  // status/pending/domain context the command funnel passes to admission.
  assert.ok(qat.includes('const refusal = (item: Pick<QatItem, \'id\' | \'labelKey\'>) => t('));
  assert.ok(qat.includes('unavailableReasonKey(item.id, { status: shell.status, pending: shell.pending, domain })'));
  assert.ok(qat.includes('{ command: t(item.labelKey) }'));

  // The QAT is a real labelled toolbar; the viewer keeps only OPEN and loses
  // the customise trigger; hiding TOOLBAR unmounts the whole strip.
  assert.ok(qat.includes('<div className="qat" role="toolbar" aria-label={t(\'qat.label\')}>'));
  assert.ok(qat.includes("const visibleQat = viewer ? qat.filter(item => item.id === 'OPEN') : qat;"));
  assert.ok(qat.indexOf('{viewer ? null : (') < qat.indexOf('<QatCustomizeMenu />'));
  assert.ok(qat.includes('return shell.toolbarVisible ? ('));
  assert.ok(qat.includes('<span className="qat__rule" aria-hidden="true" />'));
  assert.ok(qat.includes("const startsGroup = index > 0 && visibleQat[index - 1]?.group !== item.group;"));
  assert.ok(qat.includes('<IconButton'));
  assert.ok(qat.includes('label={t(item.labelKey)}'));
  assert.ok(qat.includes('size="sm"'));
});

test('the shared refusal table keeps the title wording honest for status, pending and domain', () => {
  const empty = { documentLabel: null, loading: false, canOpen: true, canNew: false, canSave: false, canPlot: false };
  assert.equal(unavailableReasonKey('NEW', { status: empty, domain: 'bim' }), 'command.unsupported');
  assert.equal(unavailableReasonKey('SAVE', { status: empty, domain: 'bim' }), 'plot.no_document');
  assert.equal(unavailableReasonKey('PLOT', { status: empty, domain: 'bim' }), 'plot.no_document');
  const loaded = { ...empty, documentLabel: 'plan.dwg', canNew: true, canSave: true, canPlot: true };
  assert.equal(unavailableReasonKey('SAVE', { status: loaded, pending: true, domain: 'bim' }), 'linux.busy');
  assert.equal(unavailableReasonKey('SAVE', { status: { ...loaded, loading: true }, domain: 'bim' }), 'linux.busy');
  // The domain answer is the reason the QAT now passes its rendered domain:
  // the same command admitted in one profile must not be described with the
  // generic unsupported sentence in another.
  assert.equal(unavailableReasonKey('WALL', { status: empty, domain: 'cad2d' }), COMMAND_DOMAIN_REFUSAL_KEY);
  assert.equal(unavailableReasonKey('WALL', { status: empty, domain: 'bim' }), 'command.unsupported');
});

test('the QAT customise dropdown keeps real owners, keyboard/ARIA and a viewport-bounded box', async () => {
  const source = await readModule('components/QatCustomizeMenu.tsx');
  const css = await readModule('components/qat-customize.css');

  // Real owners: TOOLBAR / -TOOLBAR HIDE through the command funnel, the shell
  // ribbon/command-line setters and the cleanScreen action; no local copies.
  assert.ok(source.includes("run: () => shell.runCommand(shell.toolbarVisible ? '-TOOLBAR HIDE' : 'TOOLBAR')"));
  assert.ok(source.includes('run: () => shell.setRibbonCollapsed(!shell.ribbonCollapsed)'));
  assert.ok(source.includes('run: () => shell.setCommandLineOpen(!shell.commandLineOpen)'));
  assert.ok(source.includes("run: () => shell.runAction('cleanScreen')"));
  assert.ok(source.includes("role={toggle ? 'menuitemcheckbox' : 'menuitem'}"));
  assert.ok(source.includes('aria-checked={toggle ? Boolean(item.checked) : undefined}'));
  assert.ok(source.includes('role="separator"'));
  assert.ok(source.includes('disabled={disabled}'));
  assert.ok(source.includes('if (!item || !item.enabled) return;'));
  assert.ok(source.includes('(TOOLBAR)'), 'the toolbar row tooltip names the restore command');

  // Trigger and menu ARIA + keyboard model.
  assert.ok(source.includes('aria-haspopup="menu"'));
  assert.ok(source.includes('aria-expanded={open}'));
  assert.ok(source.includes('aria-controls={MENU_ID}'));
  assert.ok(source.includes('role="menu"'));
  assert.ok(source.includes("aria-label={t('qat.customize')}"));
  assert.ok(source.includes('label={t(\'qat.customize\')}'));
  assert.ok(source.includes("key === 'ArrowDown' || key === 'ArrowUp'"));
  assert.ok(source.includes("key === 'Home' || key === 'End'"));
  assert.ok(source.includes("key === 'Enter' || key === ' ' || key === 'Spacebar'"));
  assert.ok(source.includes("key === 'Escape' || key === 'Tab'"));
  assert.ok(source.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(source.includes('if (event.isComposing || event.keyCode === 229) return;'));
  assert.ok(source.includes('closeMenu(true)'), 'keyboard dismiss restores trigger focus');
  assert.ok(source.includes('nextEnabledIndex(items, activeIndex'));
  assert.ok(source.includes('createPortal('));
  assert.ok(source.includes('document.body'));
  assert.ok(source.includes('placeContextMenu({'));
  assert.ok(source.includes('is-unplaced'));

  // The menu is portalled/fixed and bounded by the viewport on both axes: on a
  // narrow window the width shrinks with `calc(100vw - 16px)` (the placement
  // helper's 8px margin on each side) instead of crossing the right edge, and
  // a tall menu scrolls inside `calc(100vh - 16px)`.
  const menuRule = rule(css, '.qat-customize-menu');
  assert.match(menuRule, /position:\s*fixed/);
  assert.match(menuRule, /min-width:\s*min\(220px,\s*calc\(100vw - 16px\)\)/);
  assert.match(menuRule, /max-width:\s*min\(320px,\s*calc\(100vw - 16px\)\)/);
  assert.match(menuRule, /max-height:\s*calc\(100vh - 16px\)/);
  assert.match(menuRule, /overflow-y:\s*auto/);
  assert.ok(css.includes('.qat-customize-menu.is-unplaced { visibility: hidden; }'));
  assert.equal(/\.titlebar\b/.test(stripComments(css)), false, 'the menu stylesheet never touches .titlebar');
  for (const { selector } of rules(css)) {
    assert.ok(selector.includes('.qat-customize'), `unscoped dropdown selector: ${selector}`);
  }
});

test('long labels ellipsize with full titles, the row keeps 30px and narrow windows drop optional copy', async () => {
  const css = await readCss();
  const bar = rule(css, '.titlebar');
  assert.match(bar, /height:\s*30px/);
  assert.match(bar, /display:\s*flex/);
  assert.match(bar, /align-items:\s*center/);
  assert.equal(/overflow:\s*hidden/.test(bar), false, 'the title row must not clip the InfoCenter popover');
  assert.equal(/flex-wrap:\s*wrap/.test(bar), false, 'the row stays one 30px line');

  const workspace = rule(css, '.titlebar__workspace');
  assert.match(workspace, /height:\s*22px/);
  assert.match(workspace, /min-width:\s*0/);
  assert.match(workspace, /max-width:\s*180px/);
  assert.match(workspace, /display:\s*inline-flex/);
  const workspaceLabel = rule(css, '.titlebar__workspace-label');
  assert.match(workspaceLabel, /min-width:\s*0/);
  assert.match(workspaceLabel, /overflow:\s*hidden/);
  assert.match(workspaceLabel, /text-overflow:\s*ellipsis/);
  assert.match(workspaceLabel, /white-space:\s*nowrap/);
  assert.match(rule(css, '.titlebar__workspace:focus-visible'), /outline:\s*1px solid var\(--focus\)/);
  assert.match(rule(css, '.app-mark:focus-visible'), /outline:\s*1px solid var\(--focus\)/);
  const staticMark = rule(css, '.app-mark[aria-hidden="true"]');
  assert.match(staticMark, /cursor:\s*default/);
  assert.match(staticMark, /pointer-events:\s*none/);

  const utilities = rule(css, '.titlebar__utilities');
  assert.match(utilities, /min-width:\s*0/);
  assert.match(rule(css, '.titlebar__utilities > .ui-icon-button'), /width:\s*22px/);
  assert.match(rule(css, '.titlebar__language .select'), /height:\s*20px/);
  assert.match(rule(css, '.ui-button--sm'), /height:\s*20px/);
  assert.match(rule(css, '.ui-icon-button.ui-button--sm'), /width:\s*20px/);

  // Narrow-window guards: the brand goes at 900px and the visible label of the
  // language field goes at 640px; the accessible label stays on the select.
  assert.match(css, /@media \(max-width: 900px\)\s*\{[\s\S]*?\.titlebar__brand\s*\{\s*display:\s*none;/);
  assert.match(css, /@media \(max-width: 640px\)\s*\{[\s\S]*?\.field-inline__label\s*\{\s*display:\s*none;/);

  // The InfoCenter popover is absolute (never fixed), viewport-bounded and
  // scrolls internally; the open-menu rule lifts stacking without touching the
  // row height.
  const info = await readModule('components/infocenter.css');
  const panel = rule(info, '.infocenter__panel');
  assert.match(panel, /position:\s*absolute/);
  assert.match(panel, /right:\s*0/);
  assert.match(panel, /width:\s*min\(360px,\s*calc\(100vw - 16px\)\)/);
  assert.match(panel, /max-height:/);
  assert.match(panel, /overflow-y:\s*auto/);
  const open = rule(info, '.titlebar.is-menu-open');
  assert.match(open, /position:\s*relative/);
  assert.match(open, /z-index:\s*30/);
  assert.equal(/height/.test(open), false, 'the stacking lift adds no height');
  assert.match(info, /:root\[data-layout="mobile"\]\s+\.infocenter\s*\{\s*display:\s*none;/);
  const infoTitlebarRules = [...stripComments(info).matchAll(/\.titlebar[^{]*\{/g)].map(match => match[0].trim());
  assert.deepEqual(infoTitlebarRules, ['.titlebar.is-menu-open {'], 'the InfoCenter stylesheet never redefines the row');
});

test('title-row stylesheets stay scoped and carry no hardcoded copy, new keys or direct host writes', async () => {
  const bar = await readModule('components/TitleBar.tsx');
  const qat = await readModule('components/QuickAccessToolbar.tsx');
  const menu = await readModule('components/QatCustomizeMenu.tsx');
  const qatCss = await readModule('components/qat-customize.css');
  const infoCss = await readModule('components/infocenter.css');
  const bimCss = await readModule('domains/bim/ribbon.css');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  // No hardcoded CJK or competitor product names in the components/styles.
  for (const [name, source] of [
    ['TitleBar.tsx', bar],
    ['QuickAccessToolbar.tsx', qat],
    ['QatCustomizeMenu.tsx', menu],
    ['qat-customize.css', qatCss],
    ['infocenter.css', infoCss],
  ]) {
    assert.equal(CJK.test(source), false, `${name} carries no hardcoded CJK`);
    assert.equal(COMPETITOR_PRODUCT.test(stripComments(source)), false, `${name} carries no competitor product name`);
  }
  assert.equal(COMPETITOR_PRODUCT.test(stripComments(bar)), false);
  assert.equal(COMPETITOR_PRODUCT.test(stripComments(qat)), false);

  // Every literal `t('key')` and every QAT label key exists in both catalogs;
  // no key is invented on the title row or the toolbar.
  const keys = new Set([...literalKeys(bar), ...literalKeys(qat)]);
  for (const match of qat.matchAll(/labelKey: '([^']+)'/g)) keys.add(match[1]);
  assert.ok(keys.has('qat.label'));
  assert.ok(keys.has('qat.new'));
  assert.ok(keys.has('toolbar.undo'));
  assert.ok(keys.has('toolbar.redo'));
  assert.ok(keys.has('status.workspace'));
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN has ${key}`);
    assert.equal(typeof en[key], 'string', `en has ${key}`);
    assert.ok(zh[key].trim().length > 0, `${key} is non-empty in zh-CN`);
    assert.ok(en[key].trim().length > 0, `${key} is non-empty in en`);
  }

  // No direct host I/O or status writes from the title-row components: they
  // only read the shell and dispatch through its existing action folds.
  const barCode = stripComments(bar);
  const qatCode = stripComments(qat);
  for (const [name, code] of [['TitleBar.tsx', barCode], ['QuickAccessToolbar.tsx', qatCode]]) {
    assert.equal(DIRECT_HOST_IO.test(code), false, `${name} performs no direct host I/O or status write`);
    assert.equal(/\bsetStatus\b|\bwindow\.__|document\.body|document\.documentElement/.test(code), false, `${name} owns no status/DOM write`);
  }
  assert.deepEqual([...barCode.matchAll(/shell\.runCommand\('([A-Z]+)'\)/g)].map(match => match[1]), ['WORKSPACE']);
  assert.deepEqual(
    [...qatCode.matchAll(/shell\.runCommand\('([A-Z]+)'\)/g)].map(match => match[1]),
    ['NEW', 'OPEN', 'SAVE', 'PLOT', 'UNDO', 'REDO'],
  );

  // Profile styles that touch the title row stay under their profile scope;
  // the shared drafting row keeps its own 30px rule in style.css.
  for (const { selector } of rules(bimCss)) {
    if (selector.includes('.titlebar')) {
      assert.ok(selector.includes(':root[data-domain="bim"]'), `unscoped BIM title rule: ${selector}`);
    }
  }
  assert.match(rule(await readCss(), '.titlebar'), /height:\s*30px/);
});
