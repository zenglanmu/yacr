// Paragraph formatting and the three Clear scopes for MTEXT.
//
// `text-format-paragraph.ts` parses the official `\p...;` paragraph-property
// payloads into structured values and clears them per paragraph. This suite
// pins:
//   * parsing alignment, indents, spacing, line spacing and tab stops,
//     including the list `x` prefix (`\pxi-3,l3,t3;`);
//   * unsupported or unknown `\p...;` payloads staying opaque and untouched;
//   * Clear Paragraph Formatting removing only paragraph codes in the touched
//     paragraphs, keeping character formatting, text and breaks;
//   * Clear All Formatting removing character attributes and paragraph codes
//     while keeping font family, height and untouched paragraphs;
//   * the dialog selection path (raw/plain), no-selection refusal, the 1024
//     bound, and dialog-local Undo/Redo;
//   * the three-option Clear menu wiring and bilingual, product-neutral copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseMtext, mtextPlainText } from '../src/cad/text-format.ts';
import {
  clearMtextAllFormatting,
  clearMtextParagraphFormatting,
  parseMtextParagraphCode,
} from '../src/cad/text-format-paragraph.ts';
import {
  applyMtextFormatAtSelection,
  TEXT_FORMAT_DIALOG_KEYS,
} from '../src/cad/text-format-dialog.ts';
import { mtextEditPlain, parseMtextEdit, serializeMtextEdit } from '../src/cad/text-format-edit.ts';
import {
  createMtextDraftHistory,
  recordMtextDraftHistory,
  redoMtextDraftHistory,
  undoMtextDraftHistory,
} from '../src/cad/text-format-history.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const dialog = await readModule('components/TextEditDialog.tsx');
const contextual = await readModule('ribbon/contextual-text.ts');
const MODULE_SOURCE = await readModule('cad/text-format-paragraph.ts');
const MAX = 1024;

function parseOk(raw) {
  const parsed = parseMtextEdit(raw);
  assert.equal(parsed.ok, true, raw);
  return parsed.doc;
}

function props(raw) {
  const parsed = parseMtextParagraphCode(raw);
  assert.equal(parsed.kind, 'properties', raw);
  return parsed.properties;
}

function applyOk(draft, view, start, end, change, options = {}) {
  const result = applyMtextFormatAtSelection(draft, true, view, start, end, change, options);
  assert.equal(result.ok, true, JSON.stringify(result));
  const before = parseOk(draft);
  const after = parseOk(result.raw);
  assert.equal(mtextPlainText(result.raw), mtextPlainText(draft));
  assert.equal(mtextEditPlain(after), mtextEditPlain(before));
  return result;
}

test('official paragraph property codes parse into structured values', () => {
  assert.equal(parseMtextParagraphCode('\\X').kind, 'not_properties');
  assert.equal(parseMtextParagraphCode('\\p').kind, 'not_properties');
  assert.equal(parseMtextParagraphCode('\\p;').kind, 'not_properties');
  assert.equal(parseMtextParagraphCode('\\P').kind, 'not_properties');

  assert.equal(props('\\pql;').alignment, 'left');
  assert.equal(props('\\pqr;').alignment, 'right');
  assert.equal(props('\\pqj;').alignment, 'justified');
  assert.equal(props('\\pqd;').alignment, 'distributed');
  const centered = props('\\pxqc;');
  assert.equal(centered.alignment, 'center');
  assert.equal(centered.listPrefix, true);

  const full = props('\\pi2,l0.8,r3.2,b0.3948,a0.2616,se0.492;');
  assert.equal(full.firstLineIndent, 2);
  assert.equal(full.leftIndent, 0.8);
  assert.equal(full.rightIndent, 3.2);
  assert.equal(full.spacingBefore, 0.3948);
  assert.equal(full.spacingAfter, 0.2616);
  assert.deepEqual(full.lineSpacing, { kind: 'exact', value: 0.492 });
  const list = props('\\pxi-3,l3,t3;');
  assert.equal(list.listPrefix, true);
  assert.equal(list.firstLineIndent, -3);
  assert.equal(list.leftIndent, 3);

  assert.deepEqual(props('\\ps*;').lineSpacing, { kind: 'default' });
  assert.deepEqual(props('\\psm1.5;').lineSpacing, { kind: 'multiple', value: 1.5 });
  assert.deepEqual(props('\\psa0.8;').lineSpacing, { kind: 'atLeast', value: 0.8 });

  assert.deepEqual(props('\\pxt10,t12;').tabStops, [
    { position: 10, align: 'left' },
    { position: 12, align: 'left' },
  ]);
  assert.deepEqual(props('\\pt4,8,12;').tabStops, [
    { position: 4, align: 'left' },
    { position: 8, align: 'left' },
    { position: 12, align: 'left' },
  ]);
  assert.deepEqual(props('\\ptc2,tr4;').tabStops, [
    { position: 2, align: 'center' },
    { position: 4, align: 'right' },
  ]);
  assert.deepEqual(props('\\ptz;').tabStops, []);
});

test('unknown or malformed paragraph payloads stay unsupported, never guessed', () => {
  for (const raw of ['\\p1;', '\\pI1;', '\\pzz;', '\\pqx;', '\\pi;', '\\piabc;', '\\pql,zz;', '\\px;', '\\pt;', '\\psx1;']) {
    const parsed = parseMtextParagraphCode(raw);
    assert.equal(parsed.kind, 'unsupported', raw);
  }
});

test('Clear Paragraph removes paragraph codes only in the selected paragraph', () => {
  const draft = '\\pql;\\L\\C1;\\pxi-3,l3,t3;Hello\\P\\pql,r2;World';
  const parsed = parseOk(draft);
  const cleared = clearMtextParagraphFormatting(parsed, { start: 0, end: 5 });
  assert.equal(cleared.ok, true);
  assert.equal(cleared.changed, true);
  const raw = serialize(cleared.doc);
  assert.equal(mtextPlainText(raw), 'Hello\nWorld');
  assert.equal(raw.includes('\\pxi-3,l3,t3;'), false);
  assert.equal(raw.includes('\\pql,r2;'), true, 'the other paragraph keeps its code');
  // Character formatting is untouched: the selected run keeps colour/underline.
  const run = parseMtext(raw).paragraphs[0].runs[0];
  assert.equal(run.text, 'Hello');
  assert.equal(run.underline, true);
  assert.equal(run.color.kind, 'aci');
  assert.equal(run.color.index, 1);
  // The roundtrip is still a clean editable document.
  assert.equal(parseMtextEdit(raw).ok, true);
  assert.equal(mtextEditPlain(parseOk(raw)), 'Hello\nWorld');

  // Selecting the second paragraph clears only its code.
  const second = clearMtextParagraphFormatting(parsed, { start: 6, end: 11 });
  assert.equal(second.ok, true);
  assert.equal(second.changed, true);
  const rawSecond = serialize(second.doc);
  assert.equal(rawSecond.includes('\\pql,r2;'), false);
  assert.equal(rawSecond.includes('\\pxi-3,l3,t3;'), true);
});

test('a selection spanning paragraphs clears both, and unknown codes stay opaque', () => {
  const draft = '\\pql;Hello\\P\\pqc;World';
  const parsed = parseOk(draft);
  const cleared = clearMtextParagraphFormatting(parsed, { start: 0, end: 11 });
  assert.equal(cleared.ok, true);
  assert.equal(cleared.changed, true);
  assert.equal(serialize(cleared.doc), 'Hello\\PWorld');

  const unknown = '\\pzz;Hello\\P\\p1;World';
  const parsedUnknown = parseOk(unknown);
  const result = clearMtextParagraphFormatting(parsedUnknown, { start: 0, end: 11 });
  assert.equal(result.ok, true);
  assert.equal(result.changed, false);
  assert.equal(serialize(result.doc), unknown);
  // Unsupported codes stay editable and keep their raw spelling.
  assert.equal(parseMtextEdit(serialize(result.doc)).ok, true);
});

test('Clear Paragraph refuses no selection, a break-only range and out-of-bounds ranges', () => {
  const parsed = parseOk('\\pql;A\\PB');
  const empty = clearMtextParagraphFormatting(parsed, { start: 0, end: 0 });
  assert.equal(empty.ok, false);
  assert.equal(empty.reason, 'empty_selection');
  const breakOnly = clearMtextParagraphFormatting(parsed, { start: 1, end: 2 });
  assert.equal(breakOnly.ok, false);
  assert.equal(breakOnly.reason, 'no_text_in_range');
  const outside = clearMtextParagraphFormatting(parsed, { start: 0, end: 99 });
  assert.equal(outside.ok, false);
  assert.equal(outside.reason, 'range_out_of_bounds');
  const noCodes = clearMtextParagraphFormatting(parseOk('ABC'), { start: 0, end: 3 });
  assert.equal(noCodes.ok, true);
  assert.equal(noCodes.changed, false);
});

test('Clear All clears character attributes and paragraph codes, keeping font and metrics', () => {
  const draft = '\\fArial|b1|i1;\\H2;\\L\\C1;\\pql;Act\\P\\pql,r2;Bold';
  const parsed = parseOk(draft);
  const cleared = clearMtextAllFormatting(parsed, { start: 0, end: 3 });
  assert.equal(cleared.ok, true);
  assert.equal(cleared.changed, true);
  const raw = serialize(cleared.doc);
  assert.equal(mtextPlainText(raw), 'Act\nBold');
  const paragraphs = parseMtext(raw).paragraphs;
  const first = paragraphs[0].runs[0];
  assert.equal(first.text, 'Act');
  assert.equal(first.bold, false);
  assert.equal(first.italic, false);
  assert.equal(first.underline, false);
  assert.equal(first.color, null);
  assert.equal(first.font, 'Arial');
  assert.deepEqual(first.height, { kind: 'absolute', value: 2 });
  // The unselected second paragraph keeps its character properties and code.
  const second = paragraphs[1].runs[0];
  assert.equal(second.text, 'Bold');
  assert.equal(second.bold, true);
  assert.equal(second.italic, true);
  assert.equal(second.underline, true);
  assert.equal(raw.includes('\\pql,r2;'), true);
});

test('Clear All leaves unsupported opaque codes and line alignment untouched', () => {
  const draft = '\\A1;\\pzz;\\L\\C2;Text\\X';
  const parsed = parseOk(draft);
  const cleared = clearMtextAllFormatting(parsed, { start: 0, end: 4 });
  assert.equal(cleared.ok, true);
  assert.equal(cleared.changed, true);
  const raw = serialize(cleared.doc);
  assert.equal(mtextPlainText(raw), 'Text');
  assert.equal(raw.includes('\\pzz;'), true);
  assert.equal(raw.includes('\\X'), true);
  const run = parseMtext(raw).paragraphs[0].runs[0];
  assert.equal(run.lineAlign, 1);
  assert.equal(run.color, null);
});

test('the dialog path clears paragraph/all on raw and plain selections and restores selection', () => {
  const draft = '\\pql;\\LHello\\P\\pql;World';
  const plain = applyOk(draft, 'plain', 0, 5, { kind: 'clear-paragraph' });
  assert.equal(plain.changed, true);
  assert.equal(plain.raw.includes('\\pql;\\P'), false);
  assert.deepEqual(plain.selection, { view: 'plain', start: 0, end: 5, cleared: false });

  const rawView = applyOk(draft, 'raw', 0, 12, { kind: 'clear-paragraph' });
  assert.equal(rawView.changed, true);
  assert.equal(rawView.selection.view, 'raw');
  assert.equal(rawView.selection.cleared, false);
  assert.equal(rawView.raw.slice(rawView.selection.start, rawView.selection.end), 'Hello');

  const all = applyOk(draft, 'plain', 0, 5, { kind: 'clear-all' });
  assert.equal(all.changed, true);
  const run = parseMtext(all.raw).paragraphs[0].runs[0];
  assert.equal(run.underline, false);
  assert.equal(run.text, 'Hello');
});

test('the dialog Clear scopes require a selection and respect the 1024 bound', () => {
  for (const change of [{ kind: 'clear-paragraph' }, { kind: 'clear-all' }]) {
    const noSelection = applyMtextFormatAtSelection('\\pql;abc', true, 'plain', 1, 1, change, { limit: MAX });
    assert.equal(noSelection.ok, false);
    assert.equal(noSelection.reason, 'no_selection');
  }
  // Clearing paragraph codes shrinks the raw draft, so it fits the bound.
  const long = '\\pql;' + 'a'.repeat(1019);
  const fits = applyOk(long, 'plain', 0, 1019, { kind: 'clear-paragraph' }, { limit: MAX });
  assert.equal(fits.raw.length, 1019);
  // A draft that still exceeds the bound after clearing is refused untouched.
  const over = '\\pql;' + 'a'.repeat(1025);
  const refused = applyMtextFormatAtSelection(over, true, 'plain', 0, 1025, { kind: 'clear-paragraph' }, { limit: MAX });
  assert.equal(refused.ok, false);
  assert.equal(refused.reason, 'too_long');
});

test('dialog Clear formatting lands in local Undo/Redo as one format step', () => {
  const original = '\\pql;\\LHello';
  const cleared = applyOk(original, 'plain', 0, 5, { kind: 'clear-paragraph' });
  let history = createMtextDraftHistory(original);
  history = recordMtextDraftHistory(history, cleared.raw, 'format', 1000);
  const undone = undoMtextDraftHistory(history);
  assert.equal(undone.changed, true);
  assert.equal(undone.raw, original);
  const redone = redoMtextDraftHistory(undone.history);
  assert.equal(redone.changed, true);
  assert.equal(redone.raw, cleared.raw);
});

test('the Clear menu is a real three-scope select with no clear-pending copy', () => {
  assert.ok(dialog.includes('data-testid="textedit-format-clear"'));
  for (const key of ['clearCharacter', 'clearParagraph', 'clearAll', 'clearHint']) {
    assert.ok(dialog.includes(`TEXT_FORMAT_DIALOG_KEYS.${key}`), key);
  }
  assert.ok(dialog.includes("onFormat({ kind: 'clear' })"));
  assert.ok(dialog.includes("onFormat({ kind: 'clear-paragraph' })"));
  assert.ok(dialog.includes("onFormat({ kind: 'clear-all' })"));
  assert.equal(dialog.includes('clearPending'), false);
  assert.equal(dialog.includes('clear_pending'), false);
  // The ribbon Clear Formatting item stays a pending placeholder: no selection
  // channel into the dialog exists on the ribbon.
  const clearLine = contextual.split('\n').find(line => line.includes("pendingItem('CLEAR_FORMATTING'"));
  assert.ok(clearLine, 'CLEAR_FORMATTING stays pending');
  assert.equal(/\bcommandItem\(/.test(clearLine), false);
  // Copy is bilingual and product-neutral.
  for (const key of ['clear', 'clearCharacter', 'clearParagraph', 'clearAll', 'clearHint']) {
    const catalogKey = TEXT_FORMAT_DIALOG_KEYS[key];
    for (const catalog of [zh, en]) {
      assert.equal(typeof catalog[catalogKey], 'string', catalogKey);
      assert.ok(catalog[catalogKey].trim().length > 0, catalogKey);
      assert.equal(/autocad|2024/i.test(catalog[catalogKey]), false, catalogKey);
    }
  }
  assert.equal(/[\u3400-\u9fff]/.test(dialog), false);
  assert.equal(/autocad|2024/i.test(MODULE_SOURCE), false);
});

function serialize(doc) {
  return serializeMtextEdit(doc);
}
