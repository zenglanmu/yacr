// Command-line usability/accessibility audit.
//
// Source and pure-model contracts on purpose: the field's keyboard mechanics
// live in the shared controller (`use-command-line.ts` + `command-line-model.ts`)
// and the suites run without a DOM. This audit pins the repairs made in round 35
// — saved history draft, IME composition ownership of arrows/Tab/Escape,
// combobox/listbox wiring, scroll-into-view, recall focus, touch targets, narrow
// overflow — plus the honest boundaries: no new catalog keys, no hardcoded CJK
// or reference product name, and no direct I/O or host-status writes outside the
// existing command/clipboard channels.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule, HOST_NAMES } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  COMMAND_SUGGESTIONS_ID,
  commandLineCanSubmit,
  commandLineDisabled,
  commandLineHistoryStep,
  commandLineImeOwnsKey,
  commandLineListOpen,
  commandLineNavIntent,
  commandLineOptionId,
  commandLinePlaceholderKey,
  commandLineSubmitText,
  commandLineSuggestions,
  commandLineTypeAhead,
  commandLineValue,
} from '../src/commands/command-line-model.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import {
  appendCommand,
  appendError,
  commandOnly,
  COMMAND_HISTORY_LIMIT,
} from '../src/commands/command-history.ts';
import { commandMessageFor } from '../src/commands/command-message.ts';
import { commandWindowRows } from '../src/commands/command-window.ts';
import {
  PROMPT_ANSWER_PLACEHOLDER_KEY,
  PROMPT_KEYWORDS_LABEL_KEY,
} from '../src/commands/plugin-prompt.ts';
import { HATCHPICK_CAPTURED_POINTS_KEY } from '../src/cad/tool-prompt-shape.ts';
import { TEXT_PROMPT_KEY, TEXT_STEP_PROMPT_KEY, TEXT_TOO_LONG_KEY } from '../src/tools/text.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const t = createTranslator({ en, 'zh-CN': zh }, 'en');
const CJK = /[\u3400-\u9fff\uf900-\ufaff]/;

/** Strip comments so a product name in a source note is not mistaken for UI copy. */
function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

/** The first top-level CSS rule for `selector` (exact opening text). */
function rule(css, selector) {
  const start = css.indexOf(`\n${selector} {`);
  assert.ok(start >= 0, `missing CSS rule ${selector}`);
  const open = css.indexOf('{', start);
  const close = css.indexOf('}', open);
  assert.ok(close > open, `unclosed CSS rule ${selector}`);
  return css.slice(open + 1, close);
}

function declaration(block, property) {
  const match = new RegExp(`(?:^|[;\\s])${property}\\s*:\\s*([^;]+);`).exec(block);
  return match ? match[1].trim() : '';
}

function px(value) {
  const match = /^(-?\d+(?:\.\d+)?)px$/.exec(String(value ?? '').trim());
  return match ? Number(match[1]) : Number.NaN;
}

test('suggestions accept a highlighted name, keep typed arguments and never navigate under an IME', () => {
  const rows = commandLineSuggestions({ textMode: false, command: 'LIN', history: [], aliases: [] });
  assert.ok(rows.some(row => row.id === 'LINE'), 'the real catalog offers LINE for LIN');
  assert.deepEqual(commandLineSuggestions({ textMode: true, command: 'LIN', history: [], aliases: [] }), []);
  assert.deepEqual(commandLineSuggestions({ textMode: false, promptMode: true, command: 'LIN', history: [], aliases: [] }), []);

  const suggestions = [{ id: 'LINE' }, { id: 'LINETYPE' }];
  assert.equal(commandLineSubmitText({ command: 'LIN', highlight: 1, suggestions }), 'LINETYPE');
  assert.equal(commandLineSubmitText({ command: 'LIN', highlight: -1, suggestions }), 'LIN');
  assert.equal(
    commandLineSubmitText({ command: 'ZOOM 2', highlight: 0, suggestions: [{ id: 'ZOOM' }] }),
    'ZOOM 2',
    'a typed argument belongs to the line, not to the highlighted name',
  );

  assert.deepEqual(
    commandLineNavIntent({ key: 'ArrowDown', listOpen: true, suggestionCount: 2, highlight: 0 }),
    { kind: 'suggestion', delta: 1 },
  );
  assert.deepEqual(
    commandLineNavIntent({ key: 'Tab', listOpen: true, suggestionCount: 2, highlight: 1 }),
    { kind: 'accept' },
  );
  assert.deepEqual(
    commandLineNavIntent({ key: 'ArrowUp', listOpen: false, suggestionCount: 0, highlight: -1 }),
    { kind: 'history', delta: -1 },
  );
  assert.equal(commandLineNavIntent({ key: 'Tab', listOpen: true, suggestionCount: 2, highlight: -1 }), null);
  for (const key of ['ArrowDown', 'ArrowUp', 'Tab']) {
    assert.equal(
      commandLineNavIntent({ key, listOpen: true, suggestionCount: 2, highlight: 0, composing: true }),
      null,
      `${key} belongs to the IME while composing`,
    );
  }
  assert.equal(commandLineImeOwnsKey({ composing: true }), true);
  assert.equal(commandLineImeOwnsKey({ keyCode: 229 }), true, 'the legacy IME marker is honoured too');
  assert.equal(commandLineImeOwnsKey({ composing: false, keyCode: 13 }), false);
  assert.equal(commandLineImeOwnsKey({}), false);
  assert.equal(commandLineTypeAhead({ key: 'l', composing: true }), false);
  assert.equal(commandLineTypeAhead({ key: 'l', keyCode: 229 }), false);
  assert.equal(commandLineTypeAhead({ key: 'l' }), true);

  // The controller's combobox references a stable, whitespace-free listbox id.
  assert.match(COMMAND_SUGGESTIONS_ID, /^[a-z][a-z0-9-]*$/);
  assert.equal(commandLineOptionId({ id: 'ZOOM EXTENTS' }), 'completion-ZOOM-EXTENTS');
  assert.equal(commandLineOptionId({ id: 'CHAMFER POLYLINE' }).includes(' '), false);

  // Disabled / list-open answers stay the model's, not the views'.
  assert.equal(commandLineDisabled({ cadReady: false, pending: false, textMode: false }), true);
  assert.equal(commandLineDisabled({ cadReady: true, pending: true, textMode: false }), true);
  assert.equal(commandLineDisabled({ cadReady: true, pending: true, textMode: false, promptMode: true }), false);
  assert.equal(commandLineListOpen({ textMode: false, focused: true, command: 'ZO', historyOpen: false }), true);
  assert.equal(commandLineListOpen({ textMode: false, focused: true, command: 'ZO', historyOpen: false, autoComplete: false }), false);
  assert.equal(commandLineListOpen({ textMode: false, focused: false, command: 'ZO', historyOpen: false }), false);
  assert.equal(commandLineListOpen({ textMode: false, focused: true, command: 'ZO', historyOpen: true }), false);
  assert.equal(commandLineCanSubmit(false, 'LINE', false, false), true);
  assert.equal(commandLineCanSubmit(false, '   ', false, false), false);
  assert.equal(commandLineCanSubmit(true, 'LINE', false, true), false);
  assert.equal(commandLineCanSubmit(false, '', true, false, true), true, 'an empty prompt answer is Enter = CONFIRM');
  assert.equal(commandLineValue(false, 'LINE', 'ignored'), 'LINE');
  assert.equal(commandLineValue(true, 'LINE', 'draft'), 'draft');
});

test('the history walk restores the typed draft, stops at both ends and never recalls a refusal', () => {
  const history = ['LINE', 'CIRCLE'];
  assert.deepEqual(
    commandLineHistoryStep({ history, cursor: null, delta: -1, draft: 'typed' }),
    { cursor: 1, text: 'CIRCLE', changed: true },
  );
  assert.deepEqual(
    commandLineHistoryStep({ history, cursor: 1, delta: -1, draft: 'typed' }),
    { cursor: 0, text: 'LINE', changed: true },
  );
  // The oldest entry is a wall: no state change, so the caller does not
  // preventDefault the browser's own caret movement.
  assert.deepEqual(
    commandLineHistoryStep({ history, cursor: 0, delta: -1, draft: 'typed' }),
    { cursor: 0, text: 'LINE', changed: false },
  );
  // Down past the newest entry returns the saved draft, not an empty line.
  assert.deepEqual(
    commandLineHistoryStep({ history, cursor: 1, delta: 1, draft: 'typed' }),
    { cursor: null, text: 'typed', changed: true },
  );
  assert.deepEqual(
    commandLineHistoryStep({ history: [], cursor: null, delta: -1, draft: 'typed' }),
    { cursor: null, text: 'typed', changed: false },
  );

  let log = appendCommand([], 'LINE');
  const duplicate = appendCommand(log, 'LINE');
  assert.equal(duplicate, log, 'an adjacent identical command is dropped without a new array');
  log = appendError(log, 'Command ZZZ is not supported yet.');
  assert.equal(log.length, 2);
  assert.equal(log[0].kind, 'command');
  assert.equal(log[1].kind, 'error');
  const repeated = appendError(log, 'Command ZZZ is not supported yet.');
  assert.equal(repeated, log, 'an adjacent identical refusal is dropped');
  log = appendCommand(log, 'LINE');
  assert.equal(log.length, 3, 'the same text in the other kind stays a distinct row');
  assert.deepEqual(commandOnly(log), ['LINE', 'LINE'], 'refusals never reach the Up/Down recall list');

  let bounded = [];
  for (let index = 0; index < COMMAND_HISTORY_LIMIT + 5; index += 1) bounded = appendCommand(bounded, `CMD${index}`);
  assert.equal(bounded.length, COMMAND_HISTORY_LIMIT);
  assert.equal(bounded[0].text, 'CMD5', 'the oldest entries are dropped past the bound');
  assert.equal(bounded.at(-1).text, `CMD${COMMAND_HISTORY_LIMIT + 4}`);
  assert.equal(commandOnly(bounded).length, COMMAND_HISTORY_LIMIT);

  const rows = commandWindowRows(
    [{ kind: 'command', text: 'LINE' }, { kind: 'error', text: 'Command ZZZ is not supported yet.' }],
    [],
    t,
  );
  assert.equal(rows.length, 2);
  assert.equal(rows[0].kind, 'command');
  assert.equal(rows[0].recall, 'LINE');
  assert.equal(rows[1].kind, 'error');
  assert.equal(rows[1].recall, null, 'a refusal is copy, not a re-runnable control');
  assert.deepEqual(rows[1].lines, []);
});

test('unknown commands and host refusals resolve through admission and the one message builder', () => {
  setCommandCatalog(HOST_NAMES);
  try {
    const unknown = admitCommandText('ZZZ_NOT_A_COMMAND', { status: null });
    assert.equal(unknown.kind, 'unsupported');
    assert.equal(unknown.reasonKey, 'command.unsupported');
    const sentence = commandMessageFor({ kind: 'unsupported', command: unknown.command, reasonKey: unknown.reasonKey }, t);
    assert.deepEqual(sentence, { kind: 'error', text: t('command.unsupported', { command: unknown.command }) });
    assert.ok(en['command.unsupported'].includes('{command}'), 'the catalog sentence keeps the command placeholder');
    assert.ok(zh['command.unsupported'].includes('{command}'));

    // A known command with no host status yet is not admitted on a guess.
    const waiting = admitCommandText('LINE', { status: null });
    assert.equal(waiting.kind, 'unavailable');
    assert.equal(waiting.reasonKey, 'command.unsupported');

    assert.deepEqual(
      commandMessageFor({ kind: 'blocked', command: 'LINE', messageKey: 'command.unsupported' }, t),
      { kind: 'error', text: t('command.unsupported', { command: 'LINE' }) },
    );
    assert.deepEqual(
      commandMessageFor({ kind: 'failed', command: 'LINE', error: 'boom' }, t),
      { kind: 'error', text: t('command.failed', { error: 'boom' }) },
    );
    assert.deepEqual(
      commandMessageFor({ kind: 'failed', command: 'LINE', error: 'boom', reasonKey: 'plot.no_document' }, t),
      { kind: 'error', text: t('plot.no_document', { command: 'LINE' }) },
    );
    // Queue admission is not completion: no fabricated success row.
    assert.equal(commandMessageFor({ kind: 'accepted', command: 'LINE' }, t), null);
    assert.equal(commandMessageFor({ kind: 'local', command: 'LINE' }, t), null);
    assert.equal(commandMessageFor(null, t), null);
  } finally {
    setCommandCatalog(HOST_NAMES);
  }
});

test('the shared field exposes combobox/listbox semantics only while suggesting', async () => {
  const field = await readModule('components/CommandField.tsx');
  const desktop = await readModule('components/CommandLine.tsx');
  const mobile = await readModule('components/MobileCommandBar.tsx');

  assert.ok(field.includes("import { COMMAND_SUGGESTIONS_ID } from '../commands/command-line-model.ts';"));
  assert.ok(field.includes("const suggests = line.autoComplete === 'list';"));
  assert.ok(field.includes("role={suggests ? 'combobox' : undefined}"));
  assert.ok(field.includes("aria-haspopup={suggests ? 'listbox' : undefined}"));
  assert.ok(field.includes('aria-controls={line.expanded ? COMMAND_SUGGESTIONS_ID : undefined}'));
  assert.ok(field.includes('aria-autocomplete={line.autoComplete}'));
  assert.ok(field.includes('aria-expanded={line.expanded}'));
  assert.ok(field.includes('aria-activedescendant={line.activeOptionId}'));
  assert.ok(field.includes('aria-invalid={line.invalid ? true : undefined}'));
  assert.ok(field.includes('disabled={line.disabled}'));
  assert.ok(field.includes('<label className="sr-only" htmlFor={id}>'));
  assert.equal(field.includes('aria-describedby='), false, 'the removed refusal line is not referenced');
  assert.equal(field.includes('onKeyDown={line.onKeyDown}'), true, 'the shared controller owns the keys');

  // Desktop listbox: only real option rows claim the role/id the field controls;
  // the no-matches state is an announced status instead.
  assert.ok(desktop.includes("import { COMMAND_SUGGESTIONS_ID } from '../commands/command-line-model.ts';"));
  assert.ok(desktop.includes('ref={completionsRef}'));
  assert.ok(desktop.includes("role={line.suggestions.length > 0 ? 'listbox' : undefined}"));
  assert.ok(desktop.includes('id={line.suggestions.length > 0 ? COMMAND_SUGGESTIONS_ID : undefined}'));
  assert.ok(desktop.includes("aria-label={line.suggestions.length > 0 ? t('command.completions') : undefined}"));
  assert.ok(desktop.includes('role="option"'));
  assert.ok(desktop.includes('tabIndex={-1}'), 'options are virtual: the field keeps focus');
  assert.ok(desktop.includes('aria-selected={index === line.highlight}'));
  assert.ok(desktop.includes(
    "title={suggestion.supported ? undefined : t(suggestion.reasonKey ?? unavailableReasonKey(suggestion.id), { command: suggestion.id })}",
  ), 'an unavailable row carries its real reason key');
  assert.ok(desktop.includes('<div className="completions__empty" role="status">{t(\'command.no_matches\')}</div>'));
  assert.ok(desktop.includes(
    "const active = completionsRef.current?.querySelector<HTMLElement>('[role=\"option\"][aria-selected=\"true\"]');",
  ));
  assert.ok(desktop.includes("active?.scrollIntoView({ block: 'nearest' });"));

  // History panel: a labelled region, refusal rows are copy, recall returns
  // focus to the field through the controller (so the next Enter submits).
  assert.ok(desktop.includes('role="region"'));
  assert.ok(desktop.includes('aria-label={t(\'command.history\')}'));
  assert.ok(desktop.includes('role="status"'));
  assert.ok(desktop.includes("role=\"log\""));
  assert.ok(desktop.includes('aria-label={t(\'command.log.label\')}'));
  assert.ok(desktop.includes('onClick={() => { if (recall !== null) line.choose(recall); }}'));
  assert.equal(desktop.includes('shell.setCommand(recall)'), false,
    'clicking a history row must not leave focus on the row button');
  assert.ok(desktop.includes('title={line.promptLine}'));
  assert.ok(desktop.includes('className="commandline__echo-line is-invalid" role="status"'));
  assert.ok(desktop.includes('if (event.nativeEvent.isComposing || event.keyCode === 229) return;'),
    'the shortcut-menu opener keeps the legacy IME marker out too');

  // Mobile presentation uses the same listbox id, virtual options and real reason.
  assert.ok(mobile.includes('id={COMMAND_SUGGESTIONS_ID}'));
  assert.ok(mobile.includes('tabIndex={-1}'));
  assert.ok(mobile.includes('suggestion.reasonKey ?? unavailableReasonKey(suggestion.id)'));
});

test('the controller keeps the IME, saved-draft and focus rules in one place', async () => {
  const hook = await readModule('commands/use-command-line.ts');
  assert.ok(hook.includes('commandLineImeOwnsKey,'));
  assert.ok(hook.includes('const imeOwns = commandLineImeOwnsKey({ composing: event.isComposing, keyCode: event.keyCode });'));
  assert.match(hook, /commandLineNavIntent\(\{[\s\S]*?composing: imeOwns,[\s\S]*?\}\);/);
  assert.ok(hook.includes("if (imeOwns && event.key === 'Escape') {"));
  assert.ok(hook.includes('event.stopPropagation();'), 'a composing Escape never bubbles to the blur handler');
  assert.equal((hook.match(/if \(imeOwns\) \{/g) ?? []).length, 2, 'prompt and text Escape branches share the IME guard');

  // The saved draft survives the walk and is handed to the model.
  assert.ok(hook.includes("const historyDraft = useRef('');"));
  assert.ok(hook.includes('if (cursor === null) historyDraft.current = shell.command;'));
  assert.ok(hook.includes('draft: historyDraft.current,'));
  assert.equal(hook.includes("draft: ''"), false, 'the walk restores the typed draft instead of an empty line');

  // Programmatic changes, submits and choose() leave the history walk.
  assert.ok(hook.includes('if (shell.history[cursor] !== shell.command) setCursor(null);'));
  assert.ok(hook.includes('function submit() {\n    setCursor(null);'));
  assert.ok(hook.includes('choose: (id: string) => {\n      setCursor(null);'));
  assert.ok(hook.includes('handleCommandKey(event, submit);'));
  assert.ok(hook.includes('expanded: textMode || promptMode ? undefined : listOpen && suggestions.length > 0'));
  assert.ok(hook.includes("autoComplete: textMode || promptMode ? undefined : 'list'"));
  assert.ok(hook.includes('const activeOptionId = listOpen && suggestions[highlight] ? commandLineOptionId(suggestions[highlight]) : undefined;'));
  assert.ok(hook.includes('void shell.submitCommand(commandLineSubmitText({'));
  assert.ok(hook.includes('void shell.submitToolText(textDraft)'));
});

test('the command line adds no copy keys, CJK, product name, I/O or host-status writes', async () => {
  const desktop = await readModule('components/CommandLine.tsx');
  const field = await readModule('components/CommandField.tsx');
  const model = await readModule('commands/command-line-model.ts');
  const hook = await readModule('commands/use-command-line.ts');
  const mobile = await readModule('components/MobileCommandBar.tsx');

  for (const [name, source] of [
    ['CommandLine.tsx', desktop],
    ['CommandField.tsx', field],
    ['command-line-model.ts', model],
    ['use-command-line.ts', hook],
    ['MobileCommandBar.tsx', mobile],
  ]) {
    assert.equal(CJK.test(source), false, `${name} has no hardcoded CJK`);
    assert.equal(/AutoCAD|2024/i.test(stripComments(source)), false, `${name} has no reference product name in copy`);
  }

  // Pure field/model: no I/O and no shell access.
  for (const source of [field, model]) {
    assert.equal(/invoke\(|fetch\(|localStorage|sessionStorage|indexedDB|WebSocket|shell\./.test(stripComments(source)), false);
  }
  // Desktop region: clipboard goes through the existing helper modules; no host
  // command dispatch, storage or status write.
  assert.equal(/invoke\(|fetch\(|localStorage|sessionStorage|indexedDB|WebSocket/.test(desktop), false);
  assert.equal(desktop.includes('navigator.clipboard'), false);
  assert.equal(/shell\.status\s*=/.test(desktop), false);
  assert.equal(desktop.includes('cad_command'), false);
  assert.ok(desktop.includes('writeClipboardText('), 'the clipboard write stays on the shared channel');
  assert.ok(desktop.includes('readClipboardText('), 'the clipboard read stays on the shared channel');
  // Controller: one funnel for commands/text; its only direct invoke is the
  // existing dynamic-lock tool-parameter channel, never cad_command.
  assert.equal(hook.includes("'cad_command'"), false);
  assert.equal(/fetch\(|localStorage|sessionStorage|indexedDB|WebSocket/.test(hook), false);
  assert.equal(/shell\.status\s*=/.test(hook), false);
  assert.ok(hook.includes("invoke('cad_set_tool_parameter', args)"));
  assert.ok(hook.includes('shell.submitCommand('));
  assert.ok(hook.includes('shell.submitToolText'));
  assert.ok(hook.includes('shell.recordHistoryError'));
  // Mobile mirrors the field ARIA/listbox id without adding I/O.
  assert.equal(/invoke\(|fetch\(|localStorage|sessionStorage|indexedDB|WebSocket/.test(mobile), false);
  assert.equal(/shell\.status\s*=/.test(mobile), false);

  // Every catalog key the audited files read exists in both locales; no new key
  // is invented locally (the locale JSONs are untouched by this audit).
  const keys = new Set();
  for (const source of [desktop, field, model, hook]) {
    for (const match of source.matchAll(/\bt\('([A-Za-z0-9_.]+)'/g)) keys.add(match[1]);
    for (const match of source.matchAll(/'(?:command|tool)\.[a-z0-9_.]+'/g)) keys.add(match[0].slice(1, -1));
  }
  for (const key of [
    PROMPT_KEYWORDS_LABEL_KEY,
    PROMPT_ANSWER_PLACEHOLDER_KEY,
    TEXT_STEP_PROMPT_KEY,
    TEXT_PROMPT_KEY,
    TEXT_TOO_LONG_KEY,
    HATCHPICK_CAPTURED_POINTS_KEY,
    commandLinePlaceholderKey(false),
    commandLinePlaceholderKey(true),
    commandLinePlaceholderKey(false, true),
  ]) {
    keys.add(key);
  }
  assert.ok(keys.size > 10, 'the scan found the real key set');
  for (const key of keys) {
    for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
    }
  }
  assert.deepEqual(Object.keys(en).sort(), Object.keys(zh).sort(), 'the catalogs keep identical key sets');
});

test('the command-line CSS stays scoped, anchored, narrow-safe and touchable at 22px', async () => {
  const css = await readCss();
  const desktop = await readModule('components/CommandLine.tsx');

  const region = rule(css, '.region--cmdline');
  assert.match(region, /position:\s*relative/, 'the docked region anchors both overlays');
  assert.match(region, /z-index:\s*\d+/);

  const row = rule(css, '.commandline__row');
  assert.match(row, /display:\s*flex/);
  assert.match(row, /min-width:\s*0/);

  const input = rule(css, '.commandline__input');
  assert.match(input, /flex:\s*1 1 auto/);
  assert.equal(declaration(input, 'min-width'), '0', 'a narrow docked command line must not be pushed wider by the field');
  assert.ok(px(declaration(input, 'height')) >= 22, 'the field is a 22px+ touch target');

  const keyword = rule(css, '.commandline__keyword');
  assert.ok(px(declaration(keyword, 'height')) >= 22, 'prompt keyword chips meet the touch floor');
  const smButton = rule(css, '.commandline .ui-icon-button.ui-button--sm');
  assert.ok(px(declaration(smButton, 'width')) >= 22, 'history toggle/copy controls meet the touch floor');
  assert.ok(px(declaration(smButton, 'height')) >= 22);

  // Suggestion overlay: positioned above the row, bounded and scrollable.
  const completions = rule(css, '.completions');
  assert.match(completions, /position:\s*absolute/);
  assert.match(completions, /left:\s*24px/);
  assert.match(completions, /right:\s*8px/);
  assert.match(completions, /bottom:\s*calc\(100% \+ 4px\)/);
  assert.match(completions, /max-height:\s*176px/);
  assert.match(completions, /overflow:\s*auto/);
  assert.match(completions, /overscroll-behavior:\s*contain/);
  assert.match(completions, /min-width:\s*0/);

  const completion = rule(css, '.completion');
  assert.match(completion, /display:\s*flex/);
  assert.match(completion, /width:\s*100%/);
  assert.equal(declaration(completion, 'min-width'), '0');
  assert.ok(px(declaration(completion, 'min-height')) >= 22, 'suggestion rows meet the touch floor');
  for (const selector of ['.completion__id', '.completion__label']) {
    const block = rule(css, selector);
    assert.equal(declaration(block, 'min-width'), '0', `${selector} can shrink in a narrow list`);
    assert.equal(declaration(block, 'overflow'), 'hidden', selector);
    assert.equal(declaration(block, 'text-overflow'), 'ellipsis', `${selector} truncates long text`);
    assert.equal(declaration(block, 'white-space'), 'nowrap', selector);
  }
  const title = rule(css, '.completions__title');
  assert.match(title, /overflow:\s*hidden/);
  assert.match(title, /text-overflow:\s*ellipsis/);
  assert.match(title, /white-space:\s*nowrap/);
  const badge = rule(css, '.completion__badge');
  assert.match(badge, /flex:\s*none/);
  assert.match(badge, /white-space:\s*nowrap/);

  // History overlay: fixed frame above the row, one scroll axis, wrapping rows.
  const panel = rule(css, '.history-panel');
  assert.match(panel, /position:\s*absolute/);
  assert.match(panel, /bottom:\s*calc\(100% \+ 6px\)/);
  assert.match(panel, /left:\s*8px/);
  assert.match(panel, /right:\s*8px/);
  assert.match(panel, /height:\s*min\(40vh, 340px\)/);
  assert.match(panel, /max-height:\s*40vh/);
  assert.match(panel, /overflow:\s*hidden/);
  const list = rule(css, '.history-panel__list');
  assert.match(list, /min-height:\s*0/);
  assert.match(list, /overflow-y:\s*auto/);
  assert.match(list, /overflow-x:\s*hidden/);
  assert.match(list, /overscroll-behavior:\s*contain/);
  const entry = rule(css, '.history-panel__entry');
  assert.match(entry, /width:\s*100%/);
  assert.ok(px(declaration(entry, 'min-height')) >= 22, 'recall rows meet the touch floor');
  assert.match(entry, /overflow-wrap:\s*anywhere/, 'a long command wraps instead of widening the panel');
  const errorEntry = rule(css, '.history-panel__entry.is-error');
  assert.equal(declaration(errorEntry, 'min-height'), '0', 'a refusal row is copy, not a touch control');
  assert.match(errorEntry, /overflow-wrap:\s*anywhere/);

  // Echo and prompt row: bounded wrap/ellipsis, never an in-flow growth.
  const echo = rule(css, '.commandline__echo');
  assert.match(echo, /position:\s*absolute/);
  assert.match(echo, /max-height:\s*72px/);
  assert.match(echo, /overflow:\s*hidden/);
  assert.match(echo, /pointer-events:\s*none/);
  const echoLine = rule(css, '.commandline__echo-line');
  assert.match(echoLine, /overflow:\s*hidden/);
  assert.match(echoLine, /text-overflow:\s*ellipsis/);
  assert.match(echoLine, /white-space:\s*nowrap/);
  const promptRow = rule(css, '.commandline__prompt-row');
  assert.match(promptRow, /white-space:\s*normal/);
  assert.match(promptRow, /overflow-wrap:\s*anywhere/);
  const promptText = rule(css, '.commandline__prompt-text');
  assert.match(promptText, /-webkit-line-clamp:\s*2/);
  assert.match(promptText, /max-height:/);
  assert.match(promptText, /overflow:\s*hidden/);

  // The component itself carries the scroll-into-view and overlay hooks.
  assert.ok(desktop.includes('className="completions"'));
  assert.ok(desktop.includes('className="history-panel"'));
  assert.ok(desktop.includes('data-more-below={moreBelow ? \'true\' : undefined}'));

  // Mobile keeps its 44px completion rows; the shared desktop floor cannot lower them.
  const mobileCss = await readModule('mobile-commandbar.css');
  const mobileCompletion = rule(mobileCss, '.mobile-sheet .completion');
  assert.ok(px(declaration(mobileCompletion, 'min-height')) >= 44);
});
