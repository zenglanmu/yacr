// Text-edit popup contract (ADR 0021 D4), UI half.
//
// The dialog edits one text entity's **raw** DXF string. The host derives the
// payload from the current single selection (`{text, multiline}`, both always
// present), owns the `\n` ⇄ `\P` mapping per source class, and owns every
// refusal; this bundle edits the string verbatim and sends it back through
// `cad_set_selected_text`.
//
// These tests lock what must stay true without a renderer:
//   * the boot predicate accepts exactly `{text: string, multiline: boolean}`
//     and falls back to the normal shell for anything else;
//   * the raw string is shown and returned verbatim (markup, braces, astral
//     characters) and nothing in the UI converts a line break;
//   * the key rules per mode: Enter = line break (multiline) / apply (single
//     line), Ctrl/Cmd+Enter = apply, Shift+Enter inserts nothing single-line,
//     and an IME composition never submits;
//   * the live count uses Unicode scalar values, the 1024 bound refuses without
//     truncating, and an empty draft is refused with the catalog's own line;
//   * a refusal (local, host, or busy) keeps the draft; only a successful apply
//     closes the window;
//   * the palette entry is offered only for a real `selection.text` and sends
//     `{kind:'textEdit'}`; the host's `popup.no_text_selection` reaches the
//     error banner as catalog copy;
//   * the dialog document still starts none of the shell's global effects;
//   * every key used is a declared contract key and resolves in both locales.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  DIALOG_HEAD,
  DIALOG_TEXT_BODY,
  DIALOG_TITLE,
  TEXT_FIELD,
  TEXT_FIELD_FOCUS,
  TEXT_FIELD_FOCUSED,
  TEXT_META,
} from '../src/popup/popup-layout.ts';
import {
  openPopup,
  POPUP_KINDS,
  POPUP_OPEN_COMMAND,
  popupPayload,
  popupView,
  textEditPayload,
} from '../src/popup/popup.ts';
import {
  POPUP_TEXT_KEYS,
  POPUP_TEXT_MAX,
  canOpenTextEditPopup,
  createTextEditSubmitter,
  textEditApplyOutcome,
  textEditDraftView,
  textEditKeyAction,
  textEditLocalRefusal,
  textEditOpenError,
} from '../src/popup/popup-textedit.ts';
import { createTranslator } from '../src/i18n.ts';

const ZH = await readCatalog('zh-CN');
const EN = await readCatalog('en');
const T_ZH = createTranslator({ 'zh-CN': ZH, en: EN }, 'zh-CN');
const T_EN = createTranslator({ 'zh-CN': ZH, en: EN }, 'en');

// A string that is raw DXF content and nothing else: a `\P` paragraph break, the
// grouping braces MTEXT uses, an `\W` line-spacing code, and an astral character
// (one Unicode scalar value, two UTF-16 code units).
const RAW_MTEXT = '\\W1.5;First line\\P{Second} line \u{1F600}';

/** A valid textEdit payload exactly as the host derives it. */
function textEditLiteral(payload = { text: RAW_MTEXT, multiline: true }, overrides = {}) {
  return { kind: 'textEdit', ...payload, ...overrides };
}

/** An `invoke` stand-in that records calls and answers `response`. */
function recordingInvoke(response = { accepted: true }) {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    return typeof response === 'function' ? response(command, args) : response;
  };
  return { invoke, calls };
}



test('a host refusal to open is shown as catalog copy, other failures verbatim', async () => {
  // The host names the refusal with a catalog key; the banner shows the line,
  // not the machine name.
  const named = { kind: 'failed', error: 'popup.no_text_selection' };
  assert.equal(textEditOpenError(named, T_EN), T_EN(POPUP_TEXT_KEYS.noSelection));
  // Also when the IPC wraps it in a message.
  assert.equal(
    textEditOpenError({ kind: 'failed', error: 'cad_open_popup: popup.no_text_selection' }, T_ZH),
    T_ZH(POPUP_TEXT_KEYS.noSelection),
  );
  // An unrelated failure is never swallowed nor translated into something else.
  assert.equal(textEditOpenError({ kind: 'failed', error: 'ipc down' }, T_EN), 'ipc down');
  // A malformed result still names itself instead of reporting nothing.
  assert.equal(textEditOpenError({ kind: 'failed' }, T_EN), 'failed');
  // Success (including "already open, focused") has nothing to report.
  assert.equal(textEditOpenError({ kind: 'accepted', existing: true }, T_EN), '');
  assert.equal(textEditOpenError(null, T_EN), '');
  // And the popup layer never refuses the kind itself any more.
  const untouched = recordingInvoke();
  const local = await openPopup(untouched.invoke, 'textEdit');
  assert.equal(local.kind, 'accepted', 'textEdit is an implemented kind');
});

test('the textEdit document starts none of the shell global effects', async () => {
  const shared = [
    'useCadEvents(',
    'cadEventSource(',
    "'cad_status'",
    'bindBrowserDefaults(',
    'bindProbeInput(',
    'createInputLane(',
    'setCommandCatalog(',
    'probe_input',
    './cad/cad.ts',
    './defaults.ts',
    './cad/input.ts',
    './commands/commands.ts',
    'useShell()',
  ];
  // The dialog adds no listener of its own: the window's one key (Escape) stays
  // in `PopupOverlay`.
  const dialogOnly = [...shared, 'addEventListener'];
  for (const [file, forbiddenList] of [
    ['components/TextEditDialog.tsx', dialogOnly],
    ['components/PopupOverlay.tsx', shared],
  ]) {
    const source = await readModule(file);
    for (const forbidden of forbiddenList) {
      assert.equal(source.includes(forbidden), false, `${file} must not start ${forbidden}`);
    }
  }
  // The dialog talks to the host through exactly one existing command.
  const dialog = await readModule('components/TextEditDialog.tsx');
  assert.equal(dialog.includes('setSelectedText(invoke, text)'), true);
  assert.equal(dialog.includes("invoke('cad_"), false, 'no hand-rolled IPC name');
  const root = await readModule('components/PopupOverlay.tsx');
  // Escape remains the document's one global key, and it still closes.
  assert.ok(root.includes("event.key !== 'Escape'"));
  assert.ok(root.includes('closePopup(invoke)'));
});

test('every key the text-edit dialog uses is a declared contract key', async () => {
  // Pinned so a rename is a contract change, not a silent catalog miss.
  assert.deepEqual(POPUP_TEXT_KEYS, {
    title: 'dialog.textedit.title',
    apply: 'dialog.textedit.apply',
    close: 'dialog.textedit.close',
    count: 'dialog.textedit.count',
    hintMultiline: 'dialog.textedit.hint_multiline',
    hintSingle: 'dialog.textedit.hint_single',
    entry: 'properties.edit_in_window',
    noSelection: 'popup.no_text_selection',
    empty: 'properties.text.empty',
    tooLong: 'status.tool_text.too_long',
    refused: 'properties.text.failed',
    busy: 'linux.busy',
  });
  // Declared once, as data, and addressed through the registry. The dialog's own
  // copy is a literal here; the reused bound is the shared `TEXT_TOO_LONG_KEY`
  // constant, so the dialog and the text step cannot drift apart.
  const source = await readModule('popup/popup-textedit.ts');
  for (const key of NEW_KEYS) {
    assert.equal(source.includes(`'${key}'`), true, `popup-textedit.mjs must declare ${key}`);
  }
  assert.equal(POPUP_TEXT_KEYS.tooLong, 'status.tool_text.too_long');
  assert.equal(source.includes('TEXT_TOO_LONG_KEY, textLength'), true, 'the bound key is imported, not repeated');
  const shape = /^[a-z][a-z0-9_]*(\.[a-z0-9_]+)+$/;
  for (const key of Object.values(POPUP_TEXT_KEYS)) assert.match(key, shape, key);
});

// The keys the Rust lane is adding (the reused ones already resolve). A key that
// is neither in the catalog nor in this list is a typo, and fails below even
// while the catalogs are still landing.
const NEW_KEYS = [
  'dialog.textedit.title',
  'dialog.textedit.apply',
  'dialog.textedit.close',
  'dialog.textedit.count',
  'dialog.textedit.hint_multiline',
  'dialog.textedit.hint_single',
  'properties.edit_in_window',
  'popup.no_text_selection',
];
const USED_KEYS = [...new Set(Object.values(POPUP_TEXT_KEYS))];
const MISSING_KEYS = USED_KEYS.filter(key => typeof ZH[key] !== 'string' || typeof EN[key] !== 'string');

test('no key outside the contract is used, and every reused key resolves today', () => {
  for (const key of USED_KEYS) {
    if (NEW_KEYS.includes(key)) continue;
    assert.equal(typeof ZH[key], 'string', `zh-CN missing reused key ${key}`);
    assert.equal(typeof EN[key], 'string', `en missing reused key ${key}`);
  }
  // The dialog's own copy is exactly the eight contract keys — nothing invented.
  assert.deepEqual([...NEW_KEYS].sort(), [
    'dialog.textedit.apply',
    'dialog.textedit.close',
    'dialog.textedit.count',
    'dialog.textedit.hint_multiline',
    'dialog.textedit.hint_single',
    'dialog.textedit.title',
    'popup.no_text_selection',
    'properties.edit_in_window',
  ]);
  for (const key of USED_KEYS) {
    assert.ok(NEW_KEYS.includes(key) || typeof ZH[key] === 'string', `invented key used: ${key}`);
  }
});

test('every text-edit dialog catalog key resolves in both locales with matching placeholders',
  { skip: MISSING_KEYS.length > 0 && `catalog keys not landed by the backend lane yet: ${MISSING_KEYS.join(', ')}` },
  () => {
    const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
    for (const key of USED_KEYS) {
      assert.equal(typeof ZH[key], 'string', `zh-CN missing ${key}`);
      assert.equal(typeof EN[key], 'string', `en missing ${key}`);
      assert.ok(ZH[key].trim().length > 0, `empty zh-CN ${key}`);
      assert.ok(EN[key].trim().length > 0, `empty en ${key}`);
      const a = [...ZH[key].matchAll(placeholder)].map(match => match[1]).sort();
      const b = [...EN[key].matchAll(placeholder)].map(match => match[1]).sort();
      assert.deepEqual(a, b, `placeholders differ for ${key}`);
      // A concrete key must resolve, not fall back to the key itself.
      assert.notEqual(T_ZH(key), key, `zh-CN does not resolve ${key}`);
      assert.notEqual(T_EN(key), key, `en does not resolve ${key}`);
    }
    // The count template carries both placeholders and renders them.
    for (const template of [ZH[POPUP_TEXT_KEYS.count], EN[POPUP_TEXT_KEYS.count]]) {
      for (const name of ['{used}', '{max}']) assert.ok(template.includes(name), `${template} missing ${name}`);
    }
    const filled = T_EN(POPUP_TEXT_KEYS.count, { used: 3, max: 1024 });
    assert.ok(filled.includes('3') && filled.includes('1024'), filled);
    assert.equal(/\{[A-Za-z_]/.test(filled), false, filled);
  });
