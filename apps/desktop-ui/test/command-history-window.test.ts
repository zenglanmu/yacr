// Contract tests for the F2 read-only command history text window.
//
// The window has no second history model: its text is the same
// `commandWindowRows` → `commandWindowText` fold the command line's expanded
// panel and the TEXTSCR text screen use, over `shell.historyEntries` plus the
// host echo. These are plain-JavaScript bodies in a `.ts` file (as with the rest
// of the suite): pure helper assertions plus source contracts, no DOM rendered.
import test from 'node:test';
import assert from 'node:assert/strict';
import { shortcutAction } from '../src/layout/layout-surfaces.ts';
import { createShortcutRunner } from '../src/layout/shell-shortcuts.ts';
import { commandHistoryScrollTarget } from '../src/commands/history-window-scroll.ts';
import { commandWindowRows } from '../src/commands/command-window.ts';
import { commandWindowText } from '../src/commands/history-copy.ts';
import { setCommandAliases, setCommandCatalog } from '../src/commands/commands.ts';
import { createTranslator } from '../src/i18n.ts';
import { HOST_NAMES, readCatalog, readCss, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);
setCommandAliases([{ alias: 'L', command: 'LINE' }]);

const en = await readCatalog('en');
const zh = await readCatalog('zh-CN');
const t = createTranslator({ en, 'zh-CN': zh }, 'en');

function command(sequence, name) {
  return { sequence, kind: 'command', command: name, code: null, measurement: null };
}

function result(sequence, value) {
  return {
    sequence,
    kind: 'result',
    command: null,
    code: null,
    measurement: { algorithm: 'polyline', value, unit: null, precision: 'analytic', points: [] },
  };
}

test('F2 toggles the global history window and Ctrl+9 keeps the command line', () => {
  // The F2 window is layout-independent: both layouts and both tool/text modes
  // route to the same action; it is no longer the command line history panel.
  for (const layout of ['desktop', 'mobile']) {
    assert.equal(shortcutAction(layout, 'history'), 'toggle-command-history-window');
    assert.equal(shortcutAction(layout, 'history', { textStep: true }), 'toggle-command-history-window');
  }
  // Ctrl+9's existing semantics are untouched (desktop toggles the docked line;
  // the compact layout has no docked command line and does not claim the chord).
  assert.equal(shortcutAction('desktop', 'commandLine'), 'toggle-command-line');
  assert.equal(shortcutAction('mobile', 'commandLine'), 'none');

  const calls = [];
  const targets = {
    setCleanScreen: update => { calls.push(`clean:${update(false)}`); },
    setPropertiesOpen: update => { calls.push(`properties:${update(false)}`); },
    setCommandLineOpen: update => { calls.push(`commandLine:${update(false)}`); },
    setCommandHistoryOpen: update => { calls.push(`commandHistory:${update(false)}`); },
  };
  const run = createShortcutRunner('desktop', false, targets);
  assert.equal(run('commandLine'), true);
  assert.equal(run('history'), true);
  assert.deepEqual(calls, ['commandLine:true', 'commandHistory:true']);
});

test('the window renders the full typed log in order, with refusals verbatim and echoed output', () => {
  const entries = [
    { kind: 'command', text: 'LINE' },
    { kind: 'error', text: 'No drawing is open.' },
    { kind: 'command', text: 'FIT' },
  ];
  const log = [command(1, 'LINE'), result(2, 5)];
  const rows = commandWindowRows(entries, log, t);
  // Oldest first, both kinds kept, nothing dropped or reordered.
  assert.deepEqual(rows.map(row => row.kind), ['command', 'error', 'command']);
  assert.deepEqual(rows.map(row => row.text), ['LINE', 'No drawing is open.', 'FIT']);
  assert.equal(rows[1].recall, null, 'a refusal is copy, never a recall control');
  assert.equal(rows[0].lines.length, 1, 'the host echo stays attached to its command');

  const text = commandWindowText(rows, t);
  assert.ok(text.startsWith(`${en['command.log.prompt']} LINE\n  `), 'the prompt prefix and indent are shared');
  assert.ok(text.includes('\nNo drawing is open.\n'), 'the refusal sentence is verbatim');
  assert.ok(text.endsWith(`${en['command.log.prompt']} FIT`), 'the newest entry is last');
  assert.ok(text.indexOf('LINE') < text.indexOf('No drawing is open.'));
  assert.ok(text.indexOf('No drawing is open.') < text.indexOf('FIT'));
  // A genuinely empty session folds to an empty body (the component names it).
  assert.equal(commandWindowRows([], log, t).length, 0);
  assert.equal(commandWindowText([], t), '');
});

test('paging keys move the scroll container and clamp at its ends', () => {
  const tall = { scrollTop: 0, scrollHeight: 500, clientHeight: 100 };
  assert.equal(commandHistoryScrollTarget('PageDown', tall), 90);
  assert.equal(commandHistoryScrollTarget('PageUp', tall), 0);
  assert.equal(commandHistoryScrollTarget('End', tall), 400);
  assert.equal(commandHistoryScrollTarget('Home', { ...tall, scrollTop: 400 }), 0);
  assert.equal(commandHistoryScrollTarget('PageDown', { ...tall, scrollTop: 400 }), 400);
  assert.equal(commandHistoryScrollTarget('PageUp', { ...tall, scrollTop: 90 }), 0);
  // A short log has no scroll range: every paging key is a stable no-op.
  const short = { scrollTop: 0, scrollHeight: 50, clientHeight: 100 };
  assert.equal(commandHistoryScrollTarget('PageDown', short), 0);
  assert.equal(commandHistoryScrollTarget('End', short), 0);
  // Non-paging keys stay with the browser/other handlers.
  for (const key of ['ArrowDown', 'a', 'Enter', 'F2', 'Escape']) {
    assert.equal(commandHistoryScrollTarget(key, tall), null, key);
  }
});

test('the component is a read-only dialog over the one folded log', async () => {
  const source = await readModule('components/CommandHistoryWindow.tsx');
  for (const needle of [
    "import { commandWindowRows } from '../commands/command-window.ts';",
    "import { commandWindowText } from '../commands/history-copy.ts';",
    "import { commandHistoryScrollTarget } from '../commands/history-window-scroll.ts';",
    'shell.historyEntries',
    'shell.status?.commandLog',
    'commandWindowRows(shell.historyEntries, logEntries ?? [], t, units)',
    'commandWindowText(rows, t)',
    "t('command.history')",
    "t('command.history_empty')",
    "t('command.history_window.close')",
    "t('command.history_window.hint')",
    'role="dialog"',
    'aria-modal="true"',
    "aria-label={t('command.history')}",
    'tabIndex={0}',
    '<pre',
    'bodyNode.scrollTop = bodyNode.scrollHeight',
    'commandHistoryScrollTarget(event.key',
    'restore.focus({ preventScroll: true })',
    "document.querySelector<HTMLElement>('.commandline__input')",
    'shell.setCommandHistoryOpen(false)',
    "window.addEventListener('keydown', onKeyDown, true)",
    "event.key !== 'Escape'",
    "event.key === 'Tab'",
    'first.focus({ preventScroll: true })',
    "icon=\"close\"",
  ]) {
    assert.ok(source.includes(needle), `missing ${needle}`);
  }
  // It is a reader, not an editor and not a host surface: no contentEditable,
  // no IPC, and the open flag stays in App/ShellValue rather than a local copy.
  assert.equal(source.includes('contentEditable'), false, 'read-only text, not an editor');
  assert.equal(source.includes('invoke('), false, 'no host wire for F2');
  assert.equal(source.includes('useState'), false, 'the open flag is shell state');
  // Both close paths clear the same flag; Escape does not reach the shell branch.
  assert.ok(source.includes('event.preventDefault();\n      event.stopPropagation();\n      closeRef.current();'),
    'Escape closes the top window');
});

test('ChromeSurfaces is the one mount point and the stylesheet keeps text selectable', async () => {
  const surfaces = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(surfaces.includes("import { CommandHistoryWindow } from './CommandHistoryWindow.tsx';"));
  assert.ok(surfaces.includes('{shell.commandHistoryOpen ? <CommandHistoryWindow /> : null}'));
  const css = await readCss();
  const start = css.indexOf('.command-history-window .text-screen__body {');
  assert.notEqual(start, -1, 'the history window keeps a readable body rule');
  const rule = css.slice(start, css.indexOf('}', start));
  assert.match(rule, /user-select:\s*text/, 'the body text stays selectable');
  assert.match(rule, /cursor:\s*text/);
  const screen = css.indexOf('.text-screen__body {');
  assert.notEqual(screen, -1);
  assert.match(css.slice(screen, css.indexOf('}', screen)), /overflow:\s*auto/, 'a long log scrolls');
});

test('the shell routes F2 without stealing a local outliner/scene-tab F2', async () => {
  const shortcuts = await readModule('shell/use-shell-shortcuts.ts');
  // F2 stays in the existing order (after Ctrl+9/Ctrl+1 and the tool/accelerator
  // guards) and goes through the one runner; Ctrl+9 still toggles the command line.
  assert.ok(shortcuts.includes("if (event.key === 'F2') { if (runShortcut('history')) event.preventDefault(); return; }"));
  assert.ok(shortcuts.includes("if (event.ctrlKey && event.key === '9') { if (runShortcut('commandLine')) event.preventDefault(); return; }"));
  assert.ok(shortcuts.includes('setCommandLineOpen, setCommandHistoryOpen'));
  assert.ok(shortcuts.includes('setCommandHistoryOpen(false);'), 'Escape has a fallback close');
  // The runner writes the F2 flag, never `historyOpen`: F2 is no longer the
  // command line panel toggle.
  const runner = await readModule('layout/shell-shortcuts.ts');
  assert.ok(runner.includes('else targets.setCommandHistoryOpen(value => !value);'));
  assert.equal(runner.includes('setHistoryOpen'), false);
  // Local F2 owners stop propagation at the target before the window bubble
  // listener runs, so row rename and scene-tab rename keep their F2.
  const outliner = await readModule('domains/ui/outliner-body.tsx');
  const renameAt = outliner.indexOf('const rowRenameKeyDown');
  assert.notEqual(renameAt, -1);
  const rename = outliner.slice(renameAt, renameAt + 700);
  assert.ok(rename.includes("if (event.key !== 'F2'"));
  assert.ok(rename.includes('event.preventDefault();'));
  assert.ok(rename.includes('event.stopPropagation();'));
  const tabs = await readModule('domains/concept/SceneTabStrip.tsx');
  const tabAt = tabs.indexOf("event.key === 'F2'");
  assert.notEqual(tabAt, -1);
  assert.ok(tabs.slice(tabAt, tabAt + 160).includes('event.stopPropagation();'));
});

test('the new copy is bilingual and free of development wording', () => {
  const keys = [
    'command.history',
    'command.history_empty',
    'command.history_window.close',
    'command.history_window.hint',
  ];
  const DEV = /尚未实现|未实现|未接线|宿主|本构建|本宿主|本版本|具名拒绝|待定|稳定原因|\bpending\b|\bADR\b|unsupported-runtime:|\.unsupported:/i;
  for (const key of keys) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
      assert.doesNotMatch(catalog[key], DEV, `${locale} ${key} uses development wording`);
    }
  }
  assert.equal(en['command.history'], 'Command history');
  assert.equal(zh['command.history'], '命令历史');
  assert.equal(en['command.history_empty'], 'No commands yet');
  assert.equal(zh['command.history_empty'], '暂无命令记录');
});
