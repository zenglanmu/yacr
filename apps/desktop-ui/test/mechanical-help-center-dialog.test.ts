// Mechanical Help Center dialog, F1 shortcut/listener and stylesheet tests.
//
// Split out of `mechanical-help-center.test.ts` in round 272 without changing
// any test name or assertion. These suites run plain Node without a DOM, so the
// window, its keyboard listener and the mechanical-scoped CSS are source-checked.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readAppSource, readModule } from './helpers.ts';
import {
  closeHelpCenter,
  helpCenterSnapshot,
  openHelpCenter,
  resetHelpCenter,
} from '../src/domains/mechanical/help-center-store.ts';
import { mechanicalHelpShortcut } from '../src/domains/mechanical/help-shortcut.ts';

test('the Help Center window is mounted once and gated by profile, carrier and open state', async () => {
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes(
    "import { MechanicalHelpCenter } from '../domains/mechanical/MechanicalHelpCenter.tsx';",
  ));
  assert.equal((workspace.match(/<MechanicalHelpCenter\s*\/>/g) ?? []).length, 1);
  const app = await readAppSource();
  assert.equal(
    (app.match(/<MechanicalHelpCenter\s*\/>/g) ?? []).length,
    1,
    'the dialog is mounted at exactly one point in the shipped tree',
  );

  const dialog = await readModule('domains/mechanical/MechanicalHelpCenter.tsx');
  for (const marker of [
    'role="dialog"',
    'aria-modal="true"',
    'aria-labelledby="mechanical-help-title"',
    "t('mechanical.help.title')",
    "t('layers.close')",
    'type="search"',
    "t('mechanical.help.search')",
    "t('mechanical.help.search_placeholder')",
    "t('mechanical.help.categories')",
    "t('mechanical.help.results')",
    "t('mechanical.help.empty')",
    "t('mechanical.help.run')",
    'sw-help-center__row-text',
    'sw-help-center__row-hint',
    'mechanicalHelpHintText',
    'const hint = mechanicalHelpHintText(t, entry);',
    'title={hint}',
    'filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, category, query, t)',
    'mechanicalHelpCategoryGroups(MECHANICAL_HELP_CATEGORIES, t)',
    'categories.map',
    'shell.runCommand(entry.command)',
    'shell.runAction(entry.action)',
    'mechanicalHelpEntryEnabled(entry, shell.canCommand)',
    'disabled={!enabled}',
    'useSyncExternalStore(',
    'helpCenterSnapshot',
    'subscribeHelpCenter',
    "renderedDomain(shell.status) !== 'mechanical'",
    'shell.viewerMode',
    'shell.mobile',
    'createPortal(',
    'document.body',
    'searchRef.current?.focus',
    'document.activeElement',
    'previous instanceof HTMLElement',
    'previous.focus({ preventScroll: true })',
    "event.key === 'Escape'",
    "window.addEventListener('keydown', onKeyDown, true)",
    'event.target === event.currentTarget',
  ]) {
    assert.ok(dialog.includes(marker), `the dialog carries ${marker}`);
  }

  const hintStart = dialog.indexOf('{hint === null ? null : (');
  const hintEnd = dialog.indexOf(')}', hintStart);
  assert.ok(hintStart > 0 && hintEnd > hintStart, 'the hint renders behind its null guard');
  const hintBranch = dialog.slice(hintStart, hintEnd);
  assert.ok(hintBranch.includes('className="sw-help-center__row-hint"'));
  assert.ok(hintBranch.includes('title={hint}'), 'the hint carries the same text as its title');
  assert.ok(hintBranch.includes('{hint}'), 'the hint is the localized catalog text');
  assert.equal(
    (dialog.match(/sw-help-center__row-hint/g) ?? []).length,
    1,
    'hintless rows render no hint placeholder and hinted rows render exactly one hint',
  );
  assert.equal(
    dialog.includes('entry.hintKey'),
    false,
    'the dialog delegates missing-key visibility to the helper instead of rendering the raw key',
  );
  assert.equal(
    /['"][A-Za-z0-9_.]+\.hint['"]/.test(dialog),
    false,
    'hints are never hard-coded in the dialog; every key comes from a real source row',
  );

  const runStart = dialog.indexOf('function runEntry');
  const runEnd = dialog.indexOf('return createPortal');
  assert.ok(runStart > 0 && runEnd > runStart, 'the run handler exists before the portal');
  const runBody = dialog.slice(runStart, runEnd);
  const guardAt = runBody.indexOf('if (!mechanicalHelpEntryEnabled(entry, shell.canCommand)) return;');
  const commandAt = runBody.indexOf("entry.kind === 'command'");
  const runCommandAt = runBody.indexOf('shell.runCommand(entry.command)');
  const runActionAt = runBody.indexOf('shell.runAction(entry.action)');
  const closeAt = runBody.indexOf('closeHelpCenter();');
  assert.ok(guardAt >= 0, 'the shared admission gates the dispatch');
  assert.ok(commandAt > guardAt && runCommandAt > commandAt, 'commands use the shared command funnel');
  assert.ok(runActionAt > runCommandAt, 'actions use the shared action funnel');
  assert.ok(closeAt > runActionAt, 'the window closes after the shared dispatch');
  assert.equal(dialog.includes("runCommand('"), false, 'no hard-coded command token');
  assert.equal(dialog.includes("runAction('"), false, 'no hard-coded action token');

  for (const source of [
    dialog,
    await readModule('domains/mechanical/mechanical-help.ts'),
    await readModule('domains/mechanical/help-shortcut.ts'),
    await readModule('domains/mechanical/menu.ts'),
  ]) {
    assert.equal(source.includes('invoke('), false, 'no second host call');
    assert.equal(source.includes("'cad_command'"), false, 'no direct router command');
    assert.equal(source.includes('localStorage'), false, 'no browser storage');
    assert.equal(source.includes('sessionStorage'), false, 'no browser storage');
    assert.equal(source.includes('indexedDB'), false, 'no browser storage');
    assert.equal(source.includes('fetch('), false, 'no network call');
    assert.equal(source.includes('WebSocket'), false, 'no network call');
  }
});

test('F1 opens the mechanical Help Center in the desktop profile and declines viewer, mobile, text, popup and other modals', () => {
  const base = {
    domain: 'mechanical',
    viewer: false,
    mobile: false,
    typing: false,
    popupOpen: false,
    modalOpen: false,
    helpCenterOpen: false,
  };
  const none = { kind: 'none', preventDefault: false };
  const open = { kind: 'open', preventDefault: true };
  const keep = { kind: 'keep-open', preventDefault: true };
  const f1 = { key: 'F1' };

  assert.deepEqual(mechanicalHelpShortcut(f1, base), open);
  assert.deepEqual(mechanicalHelpShortcut({ ...f1, shiftKey: true }, base), open,
    'Shift is irrelevant on a function key');
  assert.deepEqual(mechanicalHelpShortcut({ ...f1, key: 'F2' }, base), none);
  for (const modifier of ['ctrlKey', 'metaKey', 'altKey'] as const) {
    assert.deepEqual(mechanicalHelpShortcut({ ...f1, [modifier]: true }, base), none,
      `${modifier} declines`);
  }
  assert.deepEqual(mechanicalHelpShortcut({ ...f1, isComposing: true }, base), none);
  assert.deepEqual(mechanicalHelpShortcut({ ...f1, keyCode: 229 }, base), none);
  assert.deepEqual(mechanicalHelpShortcut({ ...f1, defaultPrevented: true }, base), none);

  assert.deepEqual(mechanicalHelpShortcut(f1, { ...base, domain: 'concept' }), none);
  assert.deepEqual(mechanicalHelpShortcut(f1, { ...base, viewer: true }), none);
  assert.deepEqual(mechanicalHelpShortcut(f1, { ...base, mobile: true }), none);
  assert.deepEqual(mechanicalHelpShortcut(f1, { ...base, typing: true }), none);
  assert.deepEqual(mechanicalHelpShortcut(f1, { ...base, popupOpen: true }), none);
  assert.deepEqual(mechanicalHelpShortcut(f1, { ...base, modalOpen: true }), none,
    'another modal owns the keyboard');

  assert.deepEqual(
    mechanicalHelpShortcut(f1, { ...base, helpCenterOpen: true, modalOpen: true }),
    keep,
    'F1 while open consumes the WebView default and keeps the window open',
  );
  assert.deepEqual(
    mechanicalHelpShortcut(f1, { ...base, helpCenterOpen: true, modalOpen: true, typing: true }),
    none,
    'the Help Center search field keeps its own key',
  );

  resetHelpCenter();
  try {
    openHelpCenter();
    const outcome = mechanicalHelpShortcut(f1, {
      ...base,
      helpCenterOpen: helpCenterSnapshot().open,
      modalOpen: true,
    });
    assert.equal(outcome.kind, 'keep-open');
    assert.deepEqual(helpCenterSnapshot(), { open: true },
      'the keep-open outcome never toggles the real store');
  } finally {
    closeHelpCenter();
  }
  assert.deepEqual(helpCenterSnapshot(), { open: false });
});

test('the Help Center F1 listener is gated to the mechanical desktop profile and cleans up', async () => {
  const dialog = await readModule('domains/mechanical/MechanicalHelpCenter.tsx');
  for (const marker of [
    "import { isTextEntryTarget } from '../../defaults.ts';",
    "import { mechanicalHelpShortcut } from './help-shortcut.ts';",
    "const enabled = renderedDomain(shell.status) === 'mechanical'",
    '&& !shell.viewerMode',
    '&& !shell.mobile',
    'if (!enabled) return undefined;',
    'const onHelpKeyDown = (event: KeyboardEvent) => {',
    'const outcome = mechanicalHelpShortcut(event, {',
    'domain: renderedDomain(current.status),',
    'viewer: current.viewerMode,',
    'mobile: current.mobile,',
    'typing: typingTarget(event.target)',
    '&& typingTarget(document.activeElement)',
    'popupOpen: current.popupOpen,',
    "document.querySelector('[aria-modal=\"true\"]')",
    'helpCenterOpen: helpCenterSnapshot().open,',
    'event.preventDefault();',
    'event.stopPropagation();',
    "if (outcome.kind === 'open') openHelpCenter();",
    "window.addEventListener('keydown', onHelpKeyDown, true);",
    "window.removeEventListener('keydown', onHelpKeyDown, true);",
    '}, [enabled]);',
  ]) {
    assert.ok(dialog.includes(marker), `the F1 listener carries ${marker}`);
  }
  const start = dialog.indexOf('const onHelpKeyDown');
  const removeAt = dialog.indexOf(
    "window.removeEventListener('keydown', onHelpKeyDown, true);",
    start,
  );
  assert.ok(start > 0 && removeAt > start, 'the effect removes the listener it added');
  const handler = dialog.slice(start, removeAt);
  assert.equal(handler.includes('toggleHelpCenter'), false, 'F1 never toggles the window');
  assert.equal(handler.includes('closeHelpCenter'), false, 'F1 never closes the window');
  assert.equal(handler.includes('runCommand'), false, 'F1 never enters the command funnel');
  assert.equal(handler.includes('invoke('), false, 'F1 never calls the host');
});

test('the Help Center stylesheet is mechanical-scoped, scrollable and keyboard-visible', async () => {
  const css = await readModule('domains/mechanical/mechanical-help-center.css');
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.match(clean, /\.sw-help-center__backdrop\s*\{[\s\S]*?position:\s*fixed;[\s\S]*?z-index:\s*74;/);
  assert.match(clean, /\.sw-help-center__list\s*\{[\s\S]*?overflow-y:\s*auto;/);
  assert.match(clean, /\.sw-help-center__search-input/);
  assert.match(clean, /\.sw-help-center__run:disabled/);
  assert.match(clean, /:focus-visible/);
  assert.match(
    clean,
    /\.sw-help-center__row-text\s*\{[\s\S]*?display:\s*flex;[\s\S]*?flex-direction:\s*column;[\s\S]*?min-width:\s*0;/,
  );
  assert.match(
    clean,
    /\.sw-help-center__row-hint\s*\{[\s\S]*?display:\s*-webkit-box;[\s\S]*?overflow:\s*hidden;[\s\S]*?color:\s*var\(--text-muted\);[\s\S]*?font-size:\s*11px;[\s\S]*?text-overflow:\s*ellipsis;[\s\S]*?-webkit-line-clamp:\s*2;/,
  );
  assert.match(
    clean,
    /\.sw-help-center__run\s*\{[\s\S]*?align-self:\s*center;/,
    'the Run button stays vertically aligned beside a two-line label/hint column',
  );
  assert.doesNotMatch(clean, /https?:|@import|url\(|data:image/);
  for (const match of clean.matchAll(/([^{}]+)\{/g)) {
    for (const part of match[1].split(',')) {
      const selector = part.trim();
      if (selector === '') continue;
      assert.ok(
        selector.startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${selector}`,
      );
    }
  }
});
