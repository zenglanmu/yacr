// The start page owns the whole workspace while no drawing is visible.
//
// It is an opaque full-workspace overlay above the CAD partition (so the
// welcome page fills the screen and no blank canvas / crosshair shows through),
// while `.workspace__canvas` stays mounted underneath: its rect keeps the host
// session alive and its open/new capabilities admitted. Document-scoped chrome
// (domain toolbar/tray, navigation dock) is not rendered on the start page.
//
// The page itself follows the start-tab shape: a left rail (brand, the real
// Open/New actions, Recent/Recovery navigation) and one content view at a time.
// Recent is a Name / File Type / Last Opened / Pinned table derived from real
// host rows; the Pinned cell is a real host-backed toggle (the host persists the
// marker, the panel sorts pinned rows first and shows a failed write's real
// reason). There is no Announcements or Connect surface because this build has
// no model for them. All copy is short and catalog-driven.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';

test('the start page covers the workspace above the CAD partition', async () => {
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes('const showStart = !shell.documentVisible;'));
  assert.ok(workspace.includes('const leftOpen = showStart;'));
  // The partition remains mounted (the host needs its rect/session for
  // OPEN/NEW) but the start overlay paints above it.
  assert.ok(workspace.indexOf('"workspace__left"') < workspace.indexOf('"workspace__canvas"'));
  assert.ok(workspace.includes('{showStart ? <StartPanel /> : null}'));

  const css = await readCss();
  const left = css.match(/\.workspace__left\s*\{([^}]*)\}/);
  assert.ok(left, 'the start column base rule exists');
  assert.match(left[1], /background:\s*var\(--chrome-3\)/, 'the start page is opaque');
  const open = css.match(/\.workspace__left\.is-open\s*\{([^}]*)\}/);
  assert.ok(open, 'the open start page rule exists');
  assert.match(open[1], /position:\s*absolute/);
  assert.match(open[1], /inset:\s*0/);
  assert.match(open[1], /z-index:\s*8/);
  // Above the viewball (6) / dock (5) and below the floating palette layer (10).
  const palette = css.match(/\.palette-layer\s*\{([^}]*)\}/);
  assert.ok(palette && /z-index:\s*10/.test(palette[1]));
});

test('document chrome is absent on the start page', async () => {
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes('!viewer && !showStart ? <DomainToolbar /> : null'));
  assert.ok(workspace.includes("!showStart && traySide === 'left'"));
  assert.ok(workspace.includes("!showStart && traySide === 'right'"));
  assert.ok(workspace.includes('{showStart ? null : <NavigationDock />}'));
});

test('the start panel uses a left rail and one content view, with compact stacking', async () => {
  const panel = await readModule('components/StartPanel.tsx');
  assert.ok(panel.includes('className="start-panel"'));
  assert.ok(panel.includes('start-panel__lead'));
  assert.ok(panel.includes('start-panel__content'));
  assert.ok(panel.includes('start-panel__nav'));
  assert.ok(panel.includes('start-panel__actions'));
  assert.ok(panel.includes('start-panel__hero'));
  assert.equal(panel.includes('start-panel__lists'), false, 'the two side-by-side lists are gone');
  // Left rail: both real creation actions and the two navigation views.
  assert.ok(panel.includes("onClick={() => shell.runCommand('OPEN')}"));
  assert.ok(panel.includes("onClick={() => shell.runCommand('NEW')}"));
  assert.ok(panel.includes("const canOpen = shell.canCommand('OPEN');"));
  assert.ok(panel.includes("const canNew = shell.canCommand('NEW');"));
  assert.ok(panel.includes('disabled={!canOpen}'));
  assert.ok(panel.includes('disabled={!canNew}'));
  assert.ok(panel.includes("refusal('OPEN', 'file.open')"));
  assert.ok(panel.includes("refusal('NEW', 'start.new_drawing')"));
  assert.ok(panel.includes("setView('recent')"));
  assert.ok(panel.includes("setView('recovery')"));
  assert.ok(panel.includes("aria-current={view === 'recent' ? 'page' : undefined}"));
  assert.ok(panel.includes("aria-current={view === 'recovery' ? 'page' : undefined}"));
  // Recent table: four real columns derived from the host row, plus a local filter.
  assert.ok(panel.includes("t('start.column_name')"));
  assert.ok(panel.includes("t('start.column_file_type')"));
  assert.ok(panel.includes("t('start.column_last_opened')"));
  assert.ok(panel.includes("t('start.column_pinned')"));
  assert.ok(panel.includes('recentFileType(entry)'));
  assert.ok(panel.includes('recentLastOpened(entry.openedAtMs)'));
  assert.ok(panel.includes('filterRecentEntries(recentEntries, query)'));
  assert.ok(panel.includes('sortRecentEntries(filterRecentEntries(recentEntries, query))'));
  assert.ok(panel.includes('type="search"'));
  assert.ok(panel.includes("t('start.recent_search')"));
  assert.ok(panel.includes("t('start.recent_no_match')"));
  // Pinned is a real host-backed toggle: separate button (never nested in the
  // open button), real label/pressed state, disabled while its write is in
  // flight, and a refusal is an inline alert with the host's own reason.
  assert.ok(panel.includes('className="recent-files__item"'));
  assert.ok(panel.includes('recent-files__pin'));
  assert.ok(panel.includes('aria-label={pinLabel}'));
  assert.ok(panel.includes('aria-pressed={entry.pinned}'));
  assert.ok(panel.includes('title={pinLabel}'));
  assert.ok(panel.includes('disabled={recent.pinBusy}'));
  assert.ok(panel.includes('onClick={() => recent.pin(entry, !entry.pinned)}'));
  assert.ok(panel.includes("t('start.pin'"));
  assert.ok(panel.includes("t('start.unpin'"));
  assert.ok(panel.includes("t('start.recent_pin_failed'"));
  assert.ok(panel.includes('role="alert"'));
  assert.equal(panel.includes('pinned: true'), false, 'the panel never paints a pin the host did not store');
  // No fake model-backed surfaces or columns.
  for (const forbidden of ['Announcements', 'Connect', 'Autodesk Projects', 'Learning', 'My Insights', 'AutoCAD', '2024', 'Autodesk']) {
    assert.equal(panel.includes(forbidden), false, `start page must not invent ${forbidden}`);
  }

  const startCss = await readModule('components/start-panel.css');
  const body = startCss.match(/\.start-panel__body\s*\{([^}]*)\}/);
  assert.ok(body && /grid-template-columns: minmax\(236px, 264px\) minmax\(0, 1fr\)/.test(body[1]));
  assert.ok(startCss.includes('@media (max-width: 900px)'));
  assert.ok(startCss.includes('grid-template-columns: minmax(0, 1fr)'));
  const recentCss = await readModule('files/recent.css');
  assert.ok(recentCss.includes('.recent-files__header'));
  assert.ok(recentCss.includes('.recent-files__type'));
  assert.ok(recentCss.includes('.recent-files__opened'));
  assert.ok(recentCss.includes('.recent-files__pin'));
  assert.ok(recentCss.includes('.recent-files__pin.is-pinned'));
  assert.match(recentCss, /grid-template-columns:\s*minmax\(0, 1\.8fr\) minmax\(56px, \.6fr\) minmax\(104px, \.8fr\) 32px/);
});

test('recovery is a separate navigation view, not a half-screen column', async () => {
  const panel = await readModule('components/StartPanel.tsx');
  assert.ok(panel.includes("React.useState<StartView>('recent')"));
  assert.ok(panel.includes("view === 'recovery' ?"));
  assert.ok(panel.includes("view === 'recent' ?"));
  // Both views are real catalog strings; recovery keeps every honest state and
  // its real hook/admission path.
  assert.ok(panel.includes('const recovery = useRecoveryFiles();'));
  for (const key of [
    'start.recovery_empty',
    'start.recovery_unavailable',
    'start.recovery_failed',
    'start.recovery_open',
    'start.recovery_open_failed',
    'start.recovery_revision',
    'start.recovery_saved',
  ]) {
    assert.ok(panel.includes(`t('${key}'`), key);
  }
  // Source order preserves the recovery section before the recent one while the
  // initial view is Recent and only one view renders at a time.
  const recoveryAt = panel.indexOf('start-recovery-heading');
  const recentAt = panel.indexOf('start-recent-heading');
  assert.ok(recoveryAt > 0 && recentAt > recoveryAt, 'recovery view precedes recent view in the source');
  assert.ok(panel.indexOf("React.useState<StartView>('recent')") < recoveryAt);
});

test('the start page uses short neutral states and no marketing copy', async () => {
  const panel = await readModule('components/StartPanel.tsx');
  assert.equal(panel.includes('start.intro'), false);
  assert.equal(panel.includes('start.product'), false);
  assert.equal(panel.includes('Cross-platform open-source CAD'), false);
  assert.equal(panel.includes('This build does not'), false);
  assert.equal(panel.includes('not available in this build'), false);

  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.equal('start.intro' in en, false);
  assert.equal('start.intro' in zh, false);
  assert.equal('start.product' in en, false);
  assert.equal('start.product' in zh, false);
  for (const [name, catalog] of [['en', en], ['zh-CN', zh]]) {
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('start.')) continue;
      assert.equal(/This build does not/i.test(value), false, `${name} ${key}`);
      assert.equal(value.includes('not available in this build'), false, `${name} ${key}`);
      assert.equal(value.includes('本版本'), false, `${name} ${key}`);
      assert.equal(value.includes('Cross-platform open-source CAD'), false, `${name} ${key}`);
      assert.equal(value.includes('跨平台开源'), false, `${name} ${key}`);
    }
  }
  assert.equal(en['start.recent_unavailable'], 'Recent drawings are not available');
  assert.equal(zh['start.recent_unavailable'], '最近打开的图纸不可用');
  assert.equal(en['start.recovery_unavailable'], 'Recovery snapshots are not available');
  assert.equal(zh['start.recovery_unavailable'], '恢复快照不可用');
  assert.equal(en['start.new_unavailable'], 'New drawing is not available');
  assert.equal(en['start.column_name'], 'Name');
  assert.equal(en['start.column_file_type'], 'File Type');
  assert.equal(en['start.column_last_opened'], 'Last Opened');
  assert.equal(en['start.column_pinned'], 'Pinned');
  assert.equal(zh['start.column_pinned'], '已固定');
  assert.equal(en['start.pin'], 'Pin {name}');
  assert.equal(en['start.unpin'], 'Unpin {name}');
  assert.equal(zh['start.pin'], '固定 {name}');
  assert.equal(zh['start.unpin'], '取消固定 {name}');
  assert.equal(en['start.recent_pin_failed'], 'Could not update {name}: {reason}');
  assert.equal(zh['start.recent_pin_failed'], '无法更新 {name}：{reason}');
  for (const key of ['start.column_name', 'start.column_file_type', 'start.column_last_opened', 'start.column_pinned', 'start.recent_search', 'start.recent_no_match', 'start.nav', 'start.viewer_hint', 'start.pin', 'start.unpin', 'start.recent_pin_failed']) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
  }
});

test('the read-only viewer start keeps a neutral Open-only branch', async () => {
  const panel = await readModule('components/StartPanel.tsx');
  const start = panel.indexOf('export function StartPanel');
  const full = panel.indexOf('function FullStartPanel');
  assert.ok(start >= 0 && full > start);
  const viewerStart = panel.slice(start, full);
  assert.ok(viewerStart.includes('if (!shell.viewerMode) return <FullStartPanel />;'));
  assert.ok(viewerStart.includes("t('start.viewer_hint')"));
  assert.ok(viewerStart.includes("onClick={() => shell.runCommand('OPEN')}"));
  assert.ok(viewerStart.includes('disabled={!canOpen}'));
  assert.equal(viewerStart.includes("runCommand('NEW')"), false);
  assert.equal(viewerStart.includes("t('start.recent')"), false);
  assert.equal(viewerStart.includes("t('start.recovery')"), false);
  assert.equal(viewerStart.includes('useRecentFiles'), false);
  assert.equal(viewerStart.includes('useRecoveryFiles'), false);
  assert.equal(viewerStart.includes('start.intro'), false);
});
