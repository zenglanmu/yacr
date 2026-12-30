// Visual contract for the start / welcome page.
//
// The page follows the modern start-tab anatomy: a quiet grey page with a
// white content card, a brand tile, two full-width creation actions, a
// Recent/Recovery rail and a responsive single-column fallback. Its rules live
// in the dedicated `components/start-panel.css` stylesheet (imported by the
// component), completely scoped to `.start-panel*`, and still derive every
// colour from the shared theme tokens. Behaviour and data sources stay exactly
// as before: the two actions dispatch the real OPEN/NEW commands, recent rows
// send the host-owned key, recovery rows are real opens, and the viewer branch
// remains Open-only. No new catalog keys or external images are introduced.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readMobileCss, readModule } from './helpers.ts';

function block(css, selector) {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const match = css.match(new RegExp(escaped + '\\s*\\{([^}]*)\\}'));
  assert.ok(match, `missing rule ${selector}`);
  return match[1];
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

test('the start page owns a dedicated, fully scoped stylesheet', async () => {
  const panel = await readModule('components/StartPanel.tsx');
  const css = await readModule('components/start-panel.css');
  assert.ok(panel.includes("import './start-panel.css';"), 'the component imports its own stylesheet');

  const { selectors, violations } = scopeViolations(css);
  assert.ok(selectors.length >= 30, 'the start stylesheet defines the page rules');
  assert.deepEqual(violations, [], 'every rule stays inside .start-panel scope');
  assert.equal(/@import\b/.test(css), false, 'no stylesheet import chain');
  assert.equal(css.includes('!important'), false, 'no important overrides');

  // The base start rules no longer live in the global stylesheet, so there is
  // one owner for the page's visual language.
  const baseCss = await readCss();
  assert.equal(baseCss.includes('.start-panel'), false, 'style.css does not duplicate the start page rules');
  // The compact layout still clears the phone menu button above the page.
  const mobileCss = await readMobileCss();
  assert.ok(mobileCss.includes(':root[data-layout="mobile"] .start-panel__body'));
});

test('the page is a grey surface with white cards and a gradient brand mark', async () => {
  const css = await readModule('components/start-panel.css');

  const page = block(css, '.start-panel');
  assert.match(page, /--start-page-top:\s*var\(--chrome-2\)/);
  assert.match(page, /--start-page-bottom:\s*var\(--chrome-3\)/);
  assert.match(page, /--start-card:\s*var\(--field\)/);
  assert.match(page, /--start-card-soft:\s*var\(--stripe\)/);
  assert.match(page, /--start-border:\s*var\(--line-soft\)/);
  assert.match(page, /--start-hairline:\s*var\(--line\)/);
  assert.match(page, /background:\s*linear-gradient\(180deg, var\(--start-page-top\) 0%, var\(--start-page-bottom\) 100%\)/);

  // Light theme pins the page to near-white grey and the card to pure white;
  // dark keeps the shared token ladder above.
  const light = block(css, ':root[data-theme="light"] .start-panel');
  assert.match(light, /--start-page-top:\s*#f3f5f8/);
  assert.match(light, /--start-page-bottom:\s*#e8ecf2/);
  assert.match(light, /--start-card:\s*#ffffff/);
  assert.match(light, /--start-card-soft:\s*#f4f6f9/);
  assert.match(light, /--start-border:\s*#d5dce6/);
  assert.match(light, /--start-hairline:\s*#e2e7ef/);

  const mark = block(css, '.start-panel__mark');
  assert.match(mark, /background:\s*linear-gradient\(145deg, var\(--brand-from\) 0%, var\(--brand-to\) 100%\)/);
  assert.match(mark, /color:\s*var\(--brand-ink\)/);
  assert.match(mark, /border-radius:\s*12px/);

  const tagline = block(css, '.start-panel__tagline');
  assert.match(tagline, /color:\s*var\(--start-muted\)/);
});

test('the body keeps the rail + content grid and collapses responsively', async () => {
  const css = await readModule('components/start-panel.css');

  const body = block(css, '.start-panel__body');
  assert.match(body, /max-width:\s*1080px/);
  assert.match(body, /grid-template-columns:\s*minmax\(236px, 264px\) minmax\(0, 1fr\)/);
  assert.match(body, /gap:\s*28px/);

  const viewerBody = block(css, '.start-panel__body--viewer');
  assert.match(viewerBody, /grid-template-columns:\s*minmax\(0, 460px\)/);
  assert.match(viewerBody, /justify-content:\s*center/);
  assert.match(viewerBody, /align-content:\s*center/);

  const viewerLead = block(css, '.start-panel__body--viewer .start-panel__lead');
  assert.match(viewerLead, /padding:\s*32px 34px 30px/);
  assert.match(viewerLead, /background:\s*var\(--start-card\)/);
  assert.match(viewerLead, /border-radius:\s*12px/);

  // <= 900px: one column, the rail stacks above the card and the actions wrap.
  const narrow = css.slice(css.indexOf('@media (max-width: 900px)'));
  assert.ok(narrow.includes('grid-template-columns: minmax(0, 1fr)'));
  assert.match(narrow, /\.start-panel__lead\s*\{\s*padding: 0 0 20px;\s*border-bottom: 1px solid var\(--start-hairline\);/);
  assert.match(narrow, /\.start-panel__actions\s*\{\s*flex-direction: row; flex-wrap: wrap; max-width: none;/);
  assert.match(narrow, /\.start-panel__actions \.ui-button\s*\{\s*width: auto; flex: 1 1 180px; min-width: 140px;/);

  // <= 640px: tighter padding and a three-track recent row (Last Opened folds
  // away while the name, type and pinned toggle keep their touch target).
  const phone = css.slice(css.indexOf('@media (max-width: 640px)'));
  assert.match(phone, /\.start-panel__body\s*\{\s*padding: 24px 16px 20px;/);
  assert.match(phone, /\.start-panel__search\s*\{\s*width: 100%;/);
  assert.match(phone, /grid-template-columns:\s*minmax\(0, 1fr\) minmax\(44px, \.5fr\) 32px/);
  assert.match(phone, /\.start-panel \.recent-files__opened\s*\{\s*display: none;/);
});

test('the content card, actions and recent list carry the card-card / button / list styles', async () => {
  const css = await readModule('components/start-panel.css');

  const content = block(css, '.start-panel__content');
  assert.match(content, /min-height:\s*360px/);
  assert.match(content, /padding:\s*22px 24px 24px/);
  assert.match(content, /border:\s*1px solid var\(--start-border\)/);
  assert.match(content, /border-radius:\s*12px/);
  assert.match(content, /background:\s*var\(--start-card\)/);
  assert.match(content, /box-shadow:\s*var\(--start-shadow\)/);

  const head = block(css, '.start-panel__panel-head');
  assert.match(head, /justify-content:\s*space-between/);
  const title = block(css, '.start-panel__title');
  assert.match(title, /font-size:\s*19px/);
  const search = block(css, '.start-panel__search input');
  assert.match(search, /height:\s*32px/);
  assert.match(search, /border-radius:\s*8px/);
  assert.match(search, /background:\s*var\(--start-card-soft\)/);

  const action = block(css, '.start-panel__actions .ui-button');
  assert.match(action, /width:\s*100%/);
  assert.match(action, /height:\s*40px/);
  assert.match(action, /border-radius:\s*8px/);
  assert.match(action, /background:\s*var\(--start-card\)/);
  assert.match(action, /color:\s*var\(--start-ink\)/);
  const solid = block(css, '.start-panel__actions .ui-button--solid');
  assert.match(solid, /background:\s*var\(--accent-strong\)/);
  assert.match(solid, /color:\s*var\(--on-text\)/);
  const solidHover = block(css, '.start-panel__actions .ui-button--solid:hover:not(:disabled)');
  assert.match(solidHover, /background:\s*var\(--accent-hover\)/);
  const disabled = block(css, '.start-panel__actions .ui-button:disabled');
  assert.match(disabled, /background:\s*var\(--start-card\)/);
  assert.match(disabled, /color:\s*var\(--text-disabled\)/);

  const activeNav = block(css, '.start-panel__nav-item.is-active');
  assert.match(activeNav, /background:\s*var\(--start-card\)/);
  assert.match(activeNav, /border-color:\s*var\(--start-border\)/);
  assert.match(activeNav, /font-weight:\s*600/);

  const row = block(css, '.start-panel .recent-files__row');
  assert.match(row, /min-height:\s*46px/);
  assert.match(row, /padding:\s*6px 10px/);
  assert.match(row, /border-radius:\s*8px/);
  const rowHover = block(css, '.start-panel .recent-files__row:hover:not(:disabled)');
  assert.match(rowHover, /background:\s*var\(--start-card-soft\)/);
  assert.match(rowHover, /border-color:\s*var\(--start-border\)/);
  const icon = block(css, '.start-panel .recent-files__icon');
  assert.match(icon, /width:\s*32px/);
  assert.match(icon, /height:\s*32px/);
  assert.match(icon, /border-radius:\s*8px/);
  const pinned = block(css, '.start-panel .recent-files__pin.is-pinned');
  assert.match(pinned, /color:\s*var\(--accent\)/);
  const state = block(css, '.start-panel .recent-files__state');
  assert.match(state, /min-height:\s*96px/);
  assert.match(state, /background:\s*var\(--start-card-soft\)/);
  // The card skin must not flatten the error variant's danger edge/colour.
  const errorState = block(css, '.start-panel .recent-files__state--error');
  assert.match(errorState, /border-style:\s*solid/);
  assert.match(errorState, /border-left:\s*2px solid var\(--danger\)/);
  assert.match(errorState, /color:\s*var\(--danger\)/);
});

test('the start panel keeps its real commands, host data sources and a11y/data contract', async () => {
  const panel = await readModule('components/StartPanel.tsx');

  for (const needle of [
    "const canOpen = shell.canCommand('OPEN');",
    "const canNew = shell.canCommand('NEW');",
    "onClick={() => shell.runCommand('OPEN')}",
    "onClick={() => shell.runCommand('NEW')}",
    'const recent = useRecentFiles();',
    'const recovery = useRecoveryFiles();',
    'recent.open(entry)',
    'recovery.open(entry)',
    'recent.pin(entry, !entry.pinned)',
    'sortRecentEntries(filterRecentEntries(recentEntries, query))',
    "aria-label={t('start.title')}",
    "aria-current={view === 'recent' ? 'page' : undefined}",
    "aria-current={view === 'recovery' ? 'page' : undefined}",
    'role="alert"',
    'aria-busy="true"',
    'aria-pressed={entry.pinned}',
    'aria-label={openLabel}',
    'title={recentDisabled ? openRefusal : openLabel}',
    'data-start-view={view}',
    'data-start-section="rail"',
    'data-start-section="actions"',
    'data-start-section="view"',
    'data-start-section="recovery"',
    'data-start-section="recent"',
    'data-start-action="open"',
    'data-start-action="new"',
    'className="start-panel__action start-panel__action--open"',
    'className="start-panel__action start-panel__action--new"',
  ]) {
    assert.ok(panel.includes(needle), `StartPanel keeps: ${needle}`);
  }
  assert.equal(panel.includes('invoke('), false, 'the panel never calls the host transport directly');
  assert.equal(panel.includes("pinned: true"), false, 'a pin is only ever painted from host data');
  assert.equal(panel.includes('useState<StartView>(\'recent\')'), true, 'Recent stays the initial view');

  const viewerStart = panel.slice(panel.indexOf('export function StartPanel'), panel.indexOf('function FullStartPanel'));
  assert.ok(viewerStart.includes('start-panel--viewer'));
  assert.ok(viewerStart.includes('start-panel__body--viewer'));
  assert.ok(viewerStart.includes('start-panel__note'));
  assert.ok(viewerStart.includes("t('start.viewer_hint')"));
  assert.equal(viewerStart.includes('data-start-action="new"'), false, 'viewer remains Open-only');
  assert.equal(viewerStart.includes("runCommand('NEW')"), false, 'viewer cannot create a drawing');
});

test('the start page adds no catalog keys; every referenced key already exists in both catalogs', async () => {
  const panel = await readModule('components/StartPanel.tsx');
  const used = new Set(
    [...panel.matchAll(/t\('([a-z][A-Za-z0-9_.]*)'/g)].map(match => match[1]),
  );
  const allowed = new Set([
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
  ]);
  assert.deepEqual([...used].sort(), [...allowed].sort(), 'the panel uses only the existing catalog keys');

  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const key of used) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
  }
  // The template/sample browsing catalog keys do not exist yet; the panel must
  // not invent them (see the handoff report for the missing-key list).
  for (const key of ['start.templates', 'start.samples']) {
    assert.equal(panel.includes(`t('${key}'`), false, `${key} is not invented`);
  }
});

test('the start page stays free of product names, dev notes and external images', async () => {
  const panel = await readModule('components/StartPanel.tsx');
  const css = await readModule('components/start-panel.css');
  const forbiddenNames = ['AutoCAD', 'Autodesk', 'AutoDesk', 'Learning', 'My Insights', 'Autodesk Projects', 'Announcements'];
  const forbiddenDevNotes = ['This build does not', 'not available in this build', '本版本', 'Cross-platform open-source CAD', '跨平台开源'];
  for (const [name, text] of [['StartPanel.tsx', panel], ['start-panel.css', css]]) {
    for (const term of forbiddenNames) {
      assert.equal(text.includes(term), false, `${name} must not name ${term}`);
    }
    for (const term of forbiddenDevNotes) {
      assert.equal(text.includes(term), false, `${name} must not carry the dev note ${term}`);
    }
    assert.equal(/https?:\/\//.test(text), false, `${name} carries no external URL`);
    assert.equal(text.includes('url('), false, `${name} carries no external image or font URL`);
    assert.equal(text.includes('<img'), false, `${name} renders no image element`);
    assert.equal(text.includes('data:image'), false, `${name} embeds no data image`);
  }
});
