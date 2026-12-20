// TEXT text-entry contract (ADR 0019 decision A, P7a).
//
// TEXT takes one point and then its text, and the text is the command's
// **terminal** step: submitting it completes the command, with no second
// confirm. The text therefore travels on its own IPC (`cad_set_tool_text`) —
// never `cad_command` — and the UI enters text mode only when the host's
// `tool.awaiting_text` flag says so. Nothing here may infer "needs text" from
// the tool key or from the captured point count, and nothing may rewrite what
// the user typed: an over-long draft is refused with the real bound shown.
//
// The keyboard rules are part of the contract too: Enter submits once (an IME
// composition's Enter never does), a single Escape only dismisses the field and
// the second cancels, and typed characters go to the field, never to the canvas.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  awaitingToolText,
  checkToolText,
  MTEXT_STEP_PROMPT_KEY,
  MTEXT_STEP_PROMPT_KEYS,
  setToolText,
  textDraftState,
  textEscapeAction,
  textLength,
  textStepPromptKey,
  TEXT_PICK_PROMPT_KEY,
  TEXT_PROMPT_KEY,
  TEXT_STEP_PROMPT_KEY,
  TEXT_TOO_LONG_KEY,
  TOOL_TEXT_COMMAND,
  TOOL_TEXT_MAX_LENGTH,
  toolAwaitingText,
} from '../src/tools/text.ts';
import { handleCommandKey } from '../src/cad/cad-command.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { TOOL_READY_PROMPTS, TOOL_STEP_PROMPTS, toolStepPromptKey } from '../src/cad/cad.ts';
import { filterCommandSuggestions, isSupportedCommand, setCommandCatalog, toolLabelKey } from '../src/commands/commands.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { RIBBON_TABS, ribbonCommandIds } from '../src/ribbon/ribbon-model.ts';
import { readAppSource, readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

// The router vocabulary once the text channel lands (ADR 0019 P7a): TEXT is a
// real selector, admission — not a local flag — is what enables the button.
const HOST_NAMES = ['TEXT', 'MTEXT', 'LINE', 'CONFIRM', 'CANCEL'];
setCommandCatalog(HOST_NAMES);
const loaded = { documentLabel: 'fixture.dwg', entityCount: 3, loading: false, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false, snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true };
const withTool = tool => ({ ...loaded, tool });

// A structurally complete status payload, so `parseCadStatus` is exercised for
// real rather than through a partial stub.
const BASE = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  importProgress: null,
  error: null,
  canOpen: true,
  canNew: true, gridEnabled: true, snapGridEnabled: false, snapSpacing: 10, orthoEnabled: false, iblEnabled: false,
  canSave: true,
  canPlot: true,
  canFit: true,
  backend: null,
  adapter: null,
  camera: null,
  importCount: 0,
  frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const TEXT_TOOL = { key: 'draw.text', points: 1, ready: false };
const AWAITING = { ...TEXT_TOOL, awaiting_text: true };

const drawPanel = tabId => RIBBON_TABS.find(tab => tab.id === 'home').panels.find(panel => panel.id === 'draw');
const annotationPanel = () => RIBBON_TABS.find(tab => tab.id === 'home').panels.find(panel => panel.id === 'annotation');

test('text mode is the host flag alone — never the tool key, never the point count', () => {
  assert.equal(awaitingToolText(withTool(AWAITING)), true);
  // The same tool, the same point count, without the flag: no text mode.
  assert.equal(awaitingToolText(withTool(TEXT_TOOL)), false);
  assert.equal(awaitingToolText(withTool({ ...TEXT_TOOL, ready: true })), false);
  // The flag with no point yet still opens text mode: the host decides, and a
  // count that disagrees is not a reason to guess.
  assert.equal(awaitingToolText(withTool({ ...AWAITING, points: 0 })), true);
  // Another tool's "ready"/open-ended state never opens it.
  assert.equal(awaitingToolText(withTool({ key: 'draw.line', points: 3, ready: true, openEnded: true })), false);
  // Only a real boolean opens it: a truthy string/number/object does not.
  for (const malformed of ['true', 'false', 1, 0, {}, [], null]) {
    assert.equal(toolAwaitingText({ key: 'draw.text', awaiting_text: malformed }), false, String(malformed));
  }
  for (const absent of [null, undefined, {}, { tool: null }, { tool: 'draw.text' }, { tool: [] }]) {
    assert.equal(awaitingToolText(absent), false, String(absent));
  }
});

test('the status payload validates the text flag instead of coercing it', () => {
  for (const tool of [null, TEXT_TOOL, AWAITING, { key: 'draw.text', awaiting_text: false }, { key: 'draw.line', points: 2 }]) {
    const status = { ...BASE, tool };
    assert.equal(parseCadStatus(status), status, JSON.stringify(tool));
  }
  // A present flag that is not a boolean is a contract violation, exactly like
  // the other optional flags: it must never be read as "awaiting text".
  for (const awaiting_text of ['true', 1, {}, [], null]) {
    assert.throws(() => parseCadStatus({ ...BASE, tool: { key: 'draw.text', awaiting_text } }), /CAD_STATUS_INVALID/);
  }
  // A tool block that is not an object (nor null) is malformed too.
  for (const tool of ['draw.text', 1, []]) {
    assert.throws(() => parseCadStatus({ ...BASE, tool }), /CAD_STATUS_INVALID/);
  }
});

test('Enter sends exactly one cad_set_tool_text carrying the typed text', async () => {
  const calls = [];
  const result = await setToolText(async (...args) => { calls.push(args); return { accepted: true }; }, 'Ground floor');
  assert.deepEqual(calls, [['cad_set_tool_text', { text: 'Ground floor' }]]);
  assert.equal(TOOL_TEXT_COMMAND, 'cad_set_tool_text');
  assert.deepEqual(result, { kind: 'accepted' });
  // Acceptance is queue admission: the completion comes from the next status.
  assert.equal('completed' in result, false);
  assert.equal('text' in result, false);
  // The text is sent exactly as typed — never trimmed, never rewritten.
  calls.length = 0;
  await setToolText(async (...args) => { calls.push(args); return { accepted: true }; }, '  Spaced  ');
  assert.deepEqual(calls, [['cad_set_tool_text', { text: '  Spaced  ' }]]);
});

test('empty, whitespace-only and over-long text never reach IPC', async () => {
  const invoke = () => assert.fail('a refused text reached IPC');
  for (const text of ['', '   ', '\n\t ', null, undefined, 42, {}]) {
    const result = await setToolText(invoke, text);
    assert.equal(result.kind, 'refused', String(text));
    assert.ok(result.error);
  }
  assert.equal((await setToolText(invoke, '   ')).reason, 'empty');
  assert.equal((await setToolText(invoke, null)).reason, 'kind');
  // The bound is inclusive: 1024 characters are sent, 1025 are refused.
  const max = 'a'.repeat(TOOL_TEXT_MAX_LENGTH);
  assert.equal(checkToolText(max).kind, 'ok');
  const over = 'a'.repeat(TOOL_TEXT_MAX_LENGTH + 1);
  const refused = checkToolText(over);
  assert.equal(refused.kind, 'refused');
  assert.equal(refused.reason, 'too_long');
  assert.equal(refused.length, TOOL_TEXT_MAX_LENGTH + 1);
  // Characters, not UTF-16 code units: the host counts `chars()`, so an astral
  // character is one character (this is 1024 characters, 2048 code units).
  assert.equal(textLength('😀'.repeat(1024)), 1024);
  assert.equal(checkToolText('😀'.repeat(TOOL_TEXT_MAX_LENGTH)).kind, 'ok');
  assert.equal(checkToolText('😀'.repeat(TOOL_TEXT_MAX_LENGTH + 1)).reason, 'too_long');
  // A real host refusal is explicit, never a silent success.
  for (const failing of [
    async () => { throw Error('queue full'); },
    async () => ({ accepted: false }),
    async () => null,
    async () => undefined,
  ]) {
    const result = await setToolText(failing, 'ok text');
    assert.equal(result.kind, 'failed');
    assert.ok(result.error);
  }
});

test('over the bound the limit is recorded, the draft is kept and nothing is truncated', async () => {
  const draft = textDraftState('a'.repeat(TOOL_TEXT_MAX_LENGTH + 1));
  assert.deepEqual(draft, { length: TOOL_TEXT_MAX_LENGTH + 1, max: TOOL_TEXT_MAX_LENGTH, tooLong: true, empty: false });
  assert.equal(textDraftState('hello').tooLong, false);
  assert.equal(textDraftState('   ').empty, true);
  assert.equal(textDraftState('   ').tooLong, false);
  assert.equal(TOOL_TEXT_MAX_LENGTH, 1024);
  // The draft and its bound live in the shared controller.
  const commandline = await readModule('commands/use-command-line.ts');
  const desktop = await readModule('components/CommandLine.tsx');
  // The bound is reported from the catalog with the real number, into the one
  // surface a refusal has: the history row. There is no line under the field any
  // more (the duplicate the screenshots showed), so the region announces nothing.
  assert.ok(commandline.includes('t(TEXT_TOO_LONG_KEY, { max: TOOL_TEXT_MAX_LENGTH })'), 'the limit is shown from the catalog');
  assert.ok(commandline.includes('const tooLong = textMode && draft.tooLong'));
  assert.ok(
    commandline.includes('recordHistoryError(t(TEXT_TOO_LONG_KEY, { max: TOOL_TEXT_MAX_LENGTH }))'),
    'the limit goes into the history, the only surface left',
  );
  assert.equal(commandline.includes('messageText'), false, 'no controller message is published');
  assert.equal(desktop.includes('role="alert"'), false, 'the region renders no second warning line');
  // No silent truncation: the field has no `maxLength`, and the draft is only
  // cleared on acceptance.
  assert.ok(!commandline.includes('maxLength'), 'the field must not truncate the draft');
  assert.ok(commandline.includes('const [textDraft, setTextDraft] = useState(\'\')'));
  const accepted = commandline.indexOf("if (result.kind === 'accepted') {");
  const cleared = commandline.indexOf("setTextDraft('');", accepted);
  assert.ok(accepted !== -1 && cleared > accepted, 'the draft is cleared only after acceptance');
  // An over-long draft is not sent at all: the recorded limit is the answer.
  assert.ok(commandline.includes('if (draft.empty || draft.tooLong) return;'));
});

test('one Escape dismisses the text field and only the next one cancels', () => {
  // While the text step is focused, Escape is a dismissal — the tool stays
  // awaiting text, so the command must not be cancelled.
  assert.equal(textEscapeAction({ awaitingText: true, focused: true }), 'dismiss');
  // With no field focused the press belongs to the global handler, which sends
  // CANCEL: that is the second press (or a press after the user clicked away).
  assert.equal(textEscapeAction({ awaitingText: true, focused: false }), 'cancel');
  // No text step: Escape keeps its panel-closing behaviour untouched.
  assert.equal(textEscapeAction({ awaitingText: false, focused: true }), null);
  assert.equal(textEscapeAction({ awaitingText: false, focused: false }), null);
  assert.equal(textEscapeAction(), null);
});

test('the Escape wiring keeps the two-step behaviour and never cancels from the field', async () => {
  // The field's own key handling is the shared controller's; the docked region and
  // the mobile bar therefore take the focused press the same way.
  const commandline = await readModule('commands/use-command-line.ts');
  const app = await readAppSource();
  // The field's own handler takes the focused press and hands the keyboard back.
  assert.ok(commandline.includes("textEscapeAction({ awaitingText: textMode, focused: true }) === 'dismiss'"));
  assert.ok(commandline.includes('event.preventDefault();'));
  assert.ok(commandline.includes('inputRef.current?.blur()'));
  // It never submits a command itself, and the text step's first press only
  // dismisses: the one `CANCEL` the field sends belongs to a pending **plugin
  // prompt**'s own branch (the host resolves Escape there), never to the tool.
  const cancelAt = commandline.indexOf("shell.submitCommand('CANCEL')");
  assert.ok(cancelAt !== -1);
  assert.ok(commandline.indexOf('if (promptMode) {') < cancelAt, 'only the prompt branch cancels');
  assert.ok(!commandline.includes('shell.runCommand'));
  // The global handler runs after the field's handler, so a prevented press is
  // not also a tool command; a press with no field focused is.
  assert.ok(app.includes('if (event.defaultPrevented || event.metaKey || event.altKey) return;'));
  assert.ok(app.includes('toolCommandForKey(event.key, {'));
  assert.ok(app.includes('typing: isTyping(event.target)'));
  // An armed grip drag (which is **not** a tool) widens Escape only, and the flag
  // comes from the host's own `cad_status.gripDrag` — never from a local guess.
  assert.ok(app.includes('const gripDragActive = Boolean(status?.gripDrag);'));
  assert.ok(app.includes('gripDragActive,'));
  // First Escape while typing must never reach that branch; the existing blur
  // path is what restores the pointer lane.
  assert.ok(app.includes('if (isTyping(event.target)) event.target.blur();'));
});

test('an IME-composing Enter is ignored, and Enter submits once', () => {
  let submitted = 0;
  let prevented = 0;
  const event = props => ({ preventDefault() { prevented++; }, ...props });
  handleCommandKey(event({ key: 'Enter', isComposing: true }), () => { submitted++; });
  // Legacy IMEs report the committing Enter as keyCode 229 without `isComposing`.
  handleCommandKey(event({ key: 'Enter', keyCode: 229 }), () => { submitted++; });
  // A held Enter is one submit, not a burst.
  handleCommandKey(event({ key: 'Enter', repeat: true }), () => { submitted++; });
  assert.equal(submitted, 0);
  assert.equal(prevented, 0, 'an IME/held Enter must not be swallowed either');
  handleCommandKey(event({ key: 'Enter' }), () => { submitted++; });
  assert.equal(submitted, 1);
  assert.equal(prevented, 1);
  // Other keys are never submits.
  for (const key of ['Tab', 'Escape', 'a', ' ', 'ArrowDown']) {
    handleCommandKey(event({ key }), () => { submitted++; });
  }
  assert.equal(submitted, 1);
});

test('typed characters stay in the field and Enter never also runs a command', async () => {
  const commandline = await readModule('commands/use-command-line.ts');
  const desktop = await readModule('components/CommandLine.tsx');
  const app = await readAppSource();
  // The text draft is controller state; typing it never dispatches an IPC.
  assert.ok(commandline.includes('setTextDraft(next)'));
  // The one direct host call in the controller is the dynamic-input lock sync
  // (`sendDynLockOps` → `cad_set_tool_parameter` for Tab/Esc lock transitions);
  // no other path in this controller may talk to the host directly.
  const lockSyncStart = commandline.indexOf('function sendDynLockOps');
  assert.ok(lockSyncStart !== -1, 'the lock sync helper must stay named');
  const lockSyncEnd = commandline.indexOf('\n}', lockSyncStart);
  assert.ok(lockSyncEnd > lockSyncStart);
  const lockSync = commandline.slice(lockSyncStart, lockSyncEnd);
  assert.ok(lockSync.includes("invoke('cad_set_tool_parameter'"));
  const withoutLockSync = commandline.slice(0, lockSyncStart) + commandline.slice(lockSyncEnd);
  assert.ok(!withoutLockSync.includes('invoke('), 'the view never otherwise talks to the host directly');
  assert.ok(!desktop.includes("invoke("), 'the docked region never talks to the host directly');
  // Three Enter paths in one handler, in one order: the plugin prompt's answer,
  // the command branch, then the text step — each with its own `return`.
  const promptPath = commandline.indexOf('if (promptMode) {');
  const commandPath = commandline.indexOf('if (!textMode) {');
  const textPath = commandline.indexOf('textEscapeAction({ awaitingText: textMode');
  assert.ok(promptPath !== -1, 'the prompt answer branch must stay');
  assert.ok(commandPath !== -1, 'the command branch must stay');
  assert.ok(promptPath < commandPath, 'an answer is routed before any command');
  assert.ok(textPath > commandPath, 'the text branch comes after it');
  assert.ok(commandline.slice(commandPath, textPath).includes('return;'), 'text mode never falls through to a command');
  // Both modes end in the shared Enter rule (IME- and repeat-aware), and the one
  // submit decides prompt-vs-text-vs-command in a single place.
  assert.equal((commandline.match(/handleCommandKey\(event, submit\);/g) ?? []).length, 3, 'one Enter rule, three modes');
  assert.ok(commandline.includes('shell.submitCommand(commandLineSubmitText('), 'the command path is the one funnel');
  // One IPC for the text, from the shell, and nothing queued as a command.
  assert.ok(app.includes('setToolText(invoke, text)'));
  assert.ok(app.includes('submitToolText,'));
  assert.ok(!app.includes("invoke('cad_command', { text"), 'the text step must not ride cad_command');
  // The field owns the keyboard while it is focused (the pointer lane is
  // suspended), so a keystroke can never become a canvas shortcut.
  assert.ok(commandline.includes('shell.suspendPointer(true)'));
  assert.ok(commandline.includes('shell.suspendPointer(false)'));
  // Awaiting text never disables the field mid-edit (that would drop focus); the
  // rule is the shared model's, and the controller applies it.
  const model = await readModule('commands/command-line-model.ts');
  assert.ok(model.includes('return !cadReady || (pending && !textMode && !promptMode);'));
  assert.ok(commandline.includes('commandLineDisabled({ cadReady: shell.cadReady, pending: shell.pending, textMode, promptMode })'));
});

test('the command line is a text prompt only while the host says so, then returns to command names', async () => {
  const commandline = await readModule('commands/use-command-line.ts');
  const model = await readModule('commands/command-line-model.ts');
  // The mode comes from the flag (through the shared reader) — no tool key and
  // no `points` may decide it.
  assert.ok(commandline.includes('awaitingToolText(shell.status)'));
  assert.ok(!commandline.includes('draw.text'), 'the mode must not be keyed to the TEXT tool');
  // A tool may show its own captured-point count (HATCH's prompt), but the text
  // mode must never be derived from it.
  assert.ok(!/textMode[^\n]*\.points/.test(commandline), 'the mode must not be derived from the point count');
  // Text mode: the prompt, the value and the step name all come from the
  // catalog, through the model's one chooser; the completion list is not offered.
  assert.ok(model.includes("return textMode ? TEXT_PROMPT_KEY : 'command.placeholder';"));
  assert.ok(model.includes('return textMode ? textDraft : command;'));
  // The list is gated by the local AutoComplete preference first and still
  // never opens for a text step, a plugin prompt, an unfocused field, an empty
  // draft or the history panel.
  assert.ok(model.includes('return autoComplete && !textMode && !promptMode && focused'));
  assert.ok(commandline.includes('t(commandLinePlaceholderKey(textMode, promptMode))'));
  assert.ok(commandline.includes('textStepKey: textMode ? TEXT_STEP_PROMPT_KEY : null'));
  // Leaving the step clears the draft, so the field is a command line again.
  assert.ok(commandline.includes('if (textMode) return;'));
  assert.ok(commandline.includes('setTextDraft(\'\');'));
  // A new text step focuses the field so typing can start right away.
  assert.ok(commandline.includes('inputRef.current?.focus();'));
});
