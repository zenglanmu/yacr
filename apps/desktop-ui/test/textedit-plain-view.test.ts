// The text-edit dialog's two views of one stored string.
//
// The raw field (ADR 0021 D4) is the editor and stays exactly what it was; the
// plain view is a reader over the same draft, decoded by `cad/text-format.ts`.
// These assertions pin the three properties that make the pair safe:
//
//   1. the plain view is derived from the **draft**, so it can only ever show
//      what the user typed, and switching views touches no other state;
//   2. the plain view is a read-only selectable textarea — no onChange, no
//      contentEditable, no IPC — so it cannot become a second writer of the
//      entity's text; its selection is read by the format toolbar through the
//      source map, and every formatting result lands in the draft via the one
//      `commitDraft` writer;
//   3. the copy says what the summary is (declared values) and that typing and
//      editing stay in Raw markup while the format buttons act on a selection
//      in either view.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { TEXT_FORMAT_KEYS } from '../src/cad/text-format-summary.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const dialog = await readModule('components/TextEditDialog.tsx');

/** The source with comments stripped: copy-versus-code assertions read this. */
const code = source => source
  .replace(/\/\*[\s\S]*?\*\//g, '')
  .replace(/\/\/.*$/gm, '');

test('the plain view is decoded from the draft and from nothing else', () => {
  assert.ok(dialog.includes('const [showPlain, setShowPlain] = useState(false);'));
  assert.ok(
    dialog.includes('() => (showPlain ? mtextPlainView(draft, t) : null)'),
    'the decode takes the draft, never the boot payload',
  );
  assert.ok(dialog.includes('[draft, showPlain, t]'), 'the memo re-runs when either changes');
  // The draft keeps its single writer: `commitDraft` (typing and selection
  // formatting both call it), with `setDraft` nowhere else.
  assert.equal((dialog.match(/setDraft\(/g) ?? []).length, 1, 'the draft write lives only in commitDraft');
  assert.equal((dialog.match(/onClose\(\)/g) ?? []).length, 1, 'only a successful apply closes');
  assert.ok(dialog.includes('value={draft}'));
  // Switching is two calls on the view state and nothing else.
  assert.ok(dialog.includes('onClick={() => setShowPlain(false)}'));
  assert.ok(dialog.includes('onClick={() => setShowPlain(true)}'));
  assert.equal(
    (dialog.match(/setShowPlain\(/g) ?? []).length,
    2,
    'one call per toggle, and no other place switches the view',
  );
  // A refusal is shown in both views, so the switch never clears one.
  assert.equal(/setShowPlain\([^)]*\)\s*;\s*setNotice/.test(code(dialog)), false);
});

test('coming back to the raw view restores the caret at the end', () => {
  // The field is unmounted while the plain view is open. Without this guard the
  // remounted field's `autoFocus` would leave the caret at offset 0, and the
  // first keystroke after a look at the decoded text would prepend to the
  // entity's string — the exact hazard the original mount effect was written for.
  assert.ok(dialog.includes('if (showPlain) return;'));
  assert.ok(dialog.includes('}, [showPlain]);'), 'the effect re-runs when the view returns');
  assert.ok(dialog.includes('field.focus();'));
  assert.ok(dialog.includes('field.setSelectionRange(end, end);'));
  const effectAt = dialog.indexOf('}, [showPlain]);');
  const applyAt = dialog.indexOf('const apply = useCallback(');
  assert.ok(effectAt !== -1 && effectAt < applyAt, 'focus is restored before any typing path');
});

test('the plain view is a read-only selectable textarea, not a second editor', () => {
  const start = dialog.indexOf('function PlainView(');
  assert.ok(start !== -1, 'the plain view is its own component');
  const end = dialog.indexOf('interface FormatToggleProps');
  assert.ok(end > start, 'PlainView is bounded before the formatting toolbar');
  const plain = code(dialog.slice(start, end));
  // The plain text is shown in a textarea so its selection can be read and
  // copied. It is `readOnly` (not `disabled`, so it stays selectable) and has
  // no write path: no onChange, no contentEditable, no IPC, no submitter.
  assert.ok(plain.includes('<textarea'));
  assert.ok(plain.includes('readOnly'));
  assert.ok(plain.includes('value={text}'));
  assert.ok(plain.includes('onSelect={onSelect}'), 'selection is read, never written');
  for (const forbidden of ['<input', 'contentEditable', 'onChange', 'invoke(', 'submitter', 'disabled']) {
    assert.equal(plain.includes(forbidden), false, `PlainView must not contain ${forbidden}`);
  }
  // It renders text nodes; markup in the stored string is never re-interpreted
  // as HTML in either view.
  assert.equal(dialog.includes('dangerouslySetInnerHTML'), false);
  // The text comes from the decoder; paragraphs are joined with a newline, the
  // same projection `mtextEditPlain` uses for the formatting model.
  assert.ok(plain.includes('plain.paragraphs.map('));
  assert.ok(plain.includes('line.join(\'\')'), 'each paragraph is its decoded text');
  assert.ok(plain.includes(".join('\\n')"), 'paragraphs join with a newline');
  // The rows are pre-translated by the pure module, so the component stays a
  // renderer and the mapping stays testable without a renderer.
  assert.ok(plain.includes('plain.rows.map('));
  assert.ok(plain.includes('data-testid="textedit-plain"'));
});

test('the switch is an accessible pair of toggles on the body’s own edge', () => {
  assert.ok(dialog.includes('role="group"'));
  assert.ok(dialog.includes('aria-label={t(TEXT_FORMAT_KEYS.viewLabel)}'));
  // `pressed` is what maps to `aria-pressed` in the shared button.
  assert.ok(dialog.includes('size="sm" pressed={!showPlain}'));
  assert.ok(dialog.includes('size="sm" pressed={showPlain}'));
  assert.ok(dialog.includes('{t(TEXT_FORMAT_KEYS.viewRaw)}'));
  assert.ok(dialog.includes('{t(TEXT_FORMAT_KEYS.viewPlain)}'));
});

test('the format toolbar acts only on a real selection through the one draft writer', () => {
  // The toolbar state is computed from the draft/selection; a non-ready state
  // keeps every button disabled.
  assert.ok(dialog.includes('mtextFormatSelectionState('));
  assert.ok(dialog.includes('const disabled = busy || !state.ready;'));
  // Mixed selections show the ARIA mixed state and a visible "Mixed" tag.
  assert.ok(dialog.includes("state === 'mixed'"));
  assert.ok(dialog.includes("'aria-pressed': 'mixed' as const"));
  assert.ok(dialog.includes("trailing={state === 'mixed' ? t(TEXT_FORMAT_DIALOG_KEYS.mixed) : undefined}"));
  for (const key of ['bold', 'italic', 'underline', 'color', 'clear', 'mixed', 'aci', 'aciLabel']) {
    assert.ok(dialog.includes(`TEXT_FORMAT_DIALOG_KEYS.${key}`), key);
  }
  // A real apply is bounded by the dialog's 1024 limit and lands in the draft
  // only through the single `commitDraft` writer.
  assert.ok(dialog.includes('applyMtextFormatAtSelection('));
  assert.ok(dialog.includes('{ limit: POPUP_TEXT_MAX }'));
  assert.ok(dialog.includes('const commitDraft = useCallback((next: string) => {'));
  assert.equal((dialog.match(/setDraft\(/g) ?? []).length, 1, 'setDraft lives only in commitDraft');
  assert.ok(dialog.includes('if (!result.ok) {'));
  assert.ok(dialog.includes('setNotice(t(result.hintKey, result.hintParams));'));
  // The selection is put back after the formatted draft renders.
  assert.ok(dialog.includes('pendingSelectionRef.current = result.selection;'));
  assert.ok(dialog.includes('field.setSelectionRange(pending.start, pending.end);'));
  assert.ok(dialog.includes('setSelection({ start: pending.start, end: pending.end });'));
  // Typing still writes through commitDraft; the plain textarea only reports
  // its selection. No contenteditable anywhere.
  assert.ok(dialog.includes('onChange={event => commitDraft(event.target.value)}'));
  assert.ok(dialog.includes('<PlainView plain={plain} textareaRef={plainRef} onSelect={syncSelection} onKeyDown={handleHistoryKey} />'));
  assert.equal(dialog.includes('contentEditable'), false);
});

test('the meta line states the read-only rule while the plain view is open', () => {
  assert.ok(dialog.includes('const metaHint = showPlain ? t(TEXT_FORMAT_KEYS.plainHint) : hint;'));
  // The count still describes the draft in both views, so it stays.
  assert.ok(dialog.includes('const count = t(POPUP_TEXT_KEYS.count, { used: state.length, max: state.max });'));
  // The raw hint is the raw view's; the plain view never claims the codes are
  // left uninterpreted, because that half interprets them.
  for (const catalog of [en, zh]) {
    const hint = catalog['dialog.textedit.hint_multiline'];
    assert.equal(typeof hint, 'string');
    assert.equal(/nothing is interpreted/i.test(hint), false, hint);
    assert.equal(/不做解释|不解释/.test(hint), false, hint);
  }
  assert.ok(en['dialog.textedit.hint_multiline'].includes('Plain text view'));
  assert.ok(zh['dialog.textedit.hint_multiline'].includes('纯文本'));
});

test('every key the plain view renders is a bilingual catalog entry', () => {
  const keys = Object.values(TEXT_FORMAT_KEYS);
  assert.ok(keys.length >= 25);
  const shape = /^[a-z][a-z0-9_]*(\.[a-z0-9_]+)+$/;
  for (const key of keys) {
    assert.match(key, shape, key);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.ok(en[key].trim().length > 0, key);
    assert.ok(zh[key].trim().length > 0, key);
    // Placeholders must match across the pair or one language renders `{x}`.
    const placeholders = text => (text.match(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g) ?? []).sort().join(',');
    assert.equal(placeholders(en[key]), placeholders(zh[key]), key);
  }
  // The two colour labels reuse the app's existing symbolic-colour names.
  assert.equal(TEXT_FORMAT_KEYS.byLayer, 'color.symbol.bylayer');
  assert.equal(TEXT_FORMAT_KEYS.byBlock, 'color.symbol.byblock');
});

test('no catalog sentence of the plain view names the reference product', () => {
  for (const key of Object.values(TEXT_FORMAT_KEYS)) {
    for (const catalog of [zh, en]) {
      assert.equal(/autocad|2024/i.test(catalog[key]), false, `${key} must stay product-neutral`);
    }
  }
  assert.equal(/[\u3400-\u9fff]/.test(code(dialog)), false, 'the dialog carries no hardcoded copy');
});
