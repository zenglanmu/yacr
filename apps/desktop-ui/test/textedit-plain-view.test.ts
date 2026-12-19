// The text-edit dialog's two views of one stored string.
//
// The raw field (ADR 0021 D4) is the editor and stays exactly what it was; the
// plain view is a reader over the same draft, decoded by `cad/text-format.ts`.
// These assertions pin the three properties that make the pair safe:
//
//   1. the plain view is derived from the **draft**, so it can only ever show
//      what the user typed, and switching views touches no other state;
//   2. the plain view is read-only — no field, no contentEditable, no onChange,
//      no IPC — so it cannot become a second writer of the entity's text;
//   3. the copy says what the summary is (declared values) and what the raw
//      field is (the only place to change anything).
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
  // The draft keeps the single writer it always had: typing.
  assert.equal((dialog.match(/setDraft\(/g) ?? []).length, 1, 'only typing touches the draft');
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

test('the plain view cannot write: it is a reader, not a second editor', () => {
  const start = dialog.indexOf('function PlainView(');
  assert.ok(start !== -1, 'the plain view is its own component');
  const plain = code(dialog.slice(start, dialog.indexOf('/** The text-edit modal')));
  for (const forbidden of ['<textarea', '<input', 'contentEditable', 'onChange', 'invoke(', 'submitter']) {
    assert.equal(plain.includes(forbidden), false, `PlainView must not contain ${forbidden}`);
  }
  // It renders text nodes; markup in the stored string is never re-interpreted
  // as HTML in either view.
  assert.equal(dialog.includes('dangerouslySetInnerHTML'), false);
  // The paragraphs come from the decoder, one `<p>` per paragraph.
  assert.ok(plain.includes('plain.paragraphs.map('));
  assert.ok(plain.includes('line.join(\'\')'), 'each paragraph is its decoded text');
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
