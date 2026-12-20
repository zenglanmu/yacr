// The raw/plain source map behind the TextEditDialog formatting toolbar.
//
// The map records, for every token, its exact raw and plain UTF-16 offsets and
// its kind (`text`/`atomic`/`stack`/`break`/`opaque`/`zero`). The translation
// functions refuse a selection that starts or ends inside a control code,
// escape, stack, opaque token or surrogate pair; they never expand or shrink a
// selection to make it fit and never invent a mapping for something that has
// none.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import { parseMtext, mtextPlainText } from '../src/cad/text-format.ts';
import { mtextEditPlain, parseMtextEdit } from '../src/cad/text-format-edit.ts';
import {
  plainSelectionToRaw,
  rawSelectionToPlain,
  scanMtextSource,
} from '../src/cad/text-format-map.ts';

const MODULE_SOURCE = await readModule('cad/text-format-map.ts');

const RICH =
  'A\\L{\\fArial|b1;\\C1;Hi \\S1/2;\\~\\P\\T1.5;%%d\\U+4E2D\\X\\p1;Bye}Z';
const RICH_PLAIN = 'AHi 1/2\u00a0\n\u00b0\u4e2dByeZ';

function expectReason(result, reason) {
  assert.equal(result.ok, false, JSON.stringify(result));
  assert.equal(result.reason, reason);
}

function tokenByRaw(map, raw) {
  const token = map.tokens.find(candidate => map.raw.slice(candidate.rawStart, candidate.rawEnd) === raw);
  assert.ok(token, `missing raw token ${JSON.stringify(raw)}`);
  return token;
}

function rawRangeOf(map, first, last = first) {
  return { start: first.rawStart, end: last.rawEnd };
}

test('the map matches the decoder and the edit model on every fixture', () => {
  const fixtures = [
    '',
    'Hello',
    'A\\LB',
    'A\\S1/2;B',
    'A\\~B\\{C\\}D%%dE\\U+4E2D F',
    'L1\\PL2',
    'A^IB^JC',
    'A\\T1.5;\\X\\p1;B',
    RICH,
    'A\\fArial;\\H2x;\\W1.5;\\Q-10;\\A1;\\O\\K\\C3;X',
    '\\U+1F600',
    'A\u{1F600}B',
  ];
  for (const raw of fixtures) {
    const map = scanMtextSource(raw);
    const parsed = parseMtext(raw);
    assert.equal(map.malformed, false, raw);
    assert.equal(map.plain, mtextPlainText(raw), raw);
    const edit = parseMtextEdit(raw);
    assert.equal(edit.ok, true, raw);
    assert.equal(map.plain, mtextEditPlain(edit.doc), raw);
    if (raw === RICH) assert.equal(map.plain, RICH_PLAIN, 'rich plain projection');
    // Every token is a non-empty raw span and the plain offsets only go forward.
    let rawCursor = 0;
    let plainCursor = 0;
    for (const token of map.tokens) {
      assert.ok(token.rawEnd > token.rawStart, `${raw}: empty raw token`);
      assert.ok(token.rawStart >= rawCursor, `${raw}: overlapping raw tokens`);
      assert.ok(token.plainStart >= plainCursor, `${raw}: overlapping plain spans`);
      assert.ok(token.plainEnd >= token.plainStart, `${raw}: plain span went backwards`);
      rawCursor = token.rawEnd;
      plainCursor = token.plainEnd;
    }
    // The tokens cover the whole raw string without gaps.
    assert.equal(rawCursor, raw.length, `${raw}: raw coverage`);
    assert.equal(plainCursor, map.plain.length, `${raw}: plain coverage`);
  }
});

test('every token kind appears with the right raw/plain offsets', () => {
  const map = scanMtextSource(RICH);
  const kinds = new Set(map.tokens.map(token => token.kind));
  assert.deepEqual([...kinds].sort(), ['atomic', 'break', 'opaque', 'stack', 'text', 'zero']);

  const a = tokenByRaw(map, 'A');
  assert.deepEqual(a, { kind: 'text', rawStart: 0, rawEnd: 1, plainStart: 0, plainEnd: 1 });

  const control = tokenByRaw(map, '\\L');
  assert.equal(control.kind, 'zero');
  assert.equal(control.plainEnd, control.plainStart, 'a style code has no plain width');

  const brace = tokenByRaw(map, '{');
  assert.equal(brace.kind, 'zero');

  const stack = tokenByRaw(map, '\\S1/2;');
  assert.equal(stack.kind, 'stack');
  assert.equal(map.plain.slice(stack.plainStart, stack.plainEnd), '1/2');

  const nbsp = tokenByRaw(map, '\\~');
  assert.equal(nbsp.kind, 'atomic');
  assert.equal(map.plain.slice(nbsp.plainStart, nbsp.plainEnd), '\u00a0');

  const brk = tokenByRaw(map, '\\P');
  assert.equal(brk.kind, 'break');
  assert.equal(map.plain.slice(brk.plainStart, brk.plainEnd), '\n');

  const transparent = tokenByRaw(map, '\\T1.5;');
  assert.equal(transparent.kind, 'opaque');
  assert.equal(transparent.plainEnd, transparent.plainStart);

  const comment = tokenByRaw(map, '\\p1;');
  assert.equal(comment.kind, 'opaque');

  const degree = tokenByRaw(map, '%%d');
  assert.equal(degree.kind, 'atomic');
  assert.equal(map.plain.slice(degree.plainStart, degree.plainEnd), '\u00b0');

  const unicode = tokenByRaw(map, '\\U+4E2D');
  assert.equal(unicode.kind, 'atomic');
  assert.equal(map.plain.slice(unicode.plainStart, unicode.plainEnd), '\u4e2d');

  const invisible = tokenByRaw(map, '\\X');
  assert.equal(invisible.kind, 'opaque');
  assert.equal(invisible.plainEnd, invisible.plainStart);
});

test('a raw selection maps exactly when it covers whole tokens', () => {
  const map = scanMtextSource(RICH);
  const h = tokenByRaw(map, 'H');
  const i = tokenByRaw(map, 'i');
  const space = tokenByRaw(map, ' ');
  const plain = rawSelectionToPlain(map, h.rawStart, space.rawEnd);
  assert.equal(plain.ok, true);
  assert.deepEqual({ ...plain }, { ok: true, start: h.plainStart, end: space.plainEnd });
  assert.equal(map.plain.slice(plain.start, plain.end), 'Hi ');

  const stack = tokenByRaw(map, '\\S1/2;');
  const stackRange = rawSelectionToPlain(map, stack.rawStart, stack.rawEnd);
  assert.equal(stackRange.ok, true);
  assert.equal(map.plain.slice(stackRange.start, stackRange.end), '1/2');

  const escape = tokenByRaw(map, '\\U+4E2D');
  const char = rawSelectionToPlain(map, escape.rawStart, escape.rawEnd);
  assert.equal(char.ok, true);
  assert.equal(map.plain.slice(char.start, char.end), '\u4e2d');

  // A selection may include whole zero-width and opaque tokens; they add no
  // plain text, so the mapped range runs from the first to the last visible
  // token.
  const invisible = tokenByRaw(map, '\\X');
  const comment = tokenByRaw(map, '\\p1;');
  const b = tokenByRaw(map, 'B');
  const around = rawSelectionToPlain(map, invisible.rawStart, b.rawEnd);
  assert.equal(around.ok, true);
  assert.equal(map.plain.slice(around.start, around.end), 'B');
  assert.ok(comment.rawStart >= invisible.rawEnd);

  // A selection containing only zero/opaque codes has no plain text to format.
  expectReason(rawSelectionToPlain(map, invisible.rawStart, invisible.rawEnd), 'no_text_in_range');
  const control = tokenByRaw(map, '\\L');
  expectReason(rawSelectionToPlain(map, control.rawStart, control.rawEnd), 'no_text_in_range');
});

test('a raw selection that cuts a token is refused, never expanded or shrunk', () => {
  const map = scanMtextSource(RICH);
  for (const raw of ['\\~', '\\U+4E2D', '%%d', '\\S1/2;']) {
    const token = tokenByRaw(map, raw);
    const length = token.rawEnd - token.rawStart;
    // Start inside the token.
    expectReason(rawSelectionToPlain(map, token.rawStart + 1, token.rawEnd + 1), 'split_atom');
    // End inside the token.
    expectReason(rawSelectionToPlain(map, token.rawStart - 1, token.rawEnd - 1), 'split_atom');
    // Selecting a strict slice of a multi-unit token.
    if (length > 2) {
      expectReason(rawSelectionToPlain(map, token.rawStart, token.rawStart + 2), 'split_atom');
    }
  }
  // Inside a control code, an opaque code and a grouping brace.
  for (const raw of ['\\L', '\\fArial|b1;', '\\C1;', '\\X', '\\T1.5;']) {
    const token = tokenByRaw(map, raw);
    expectReason(rawSelectionToPlain(map, token.rawStart, token.rawStart + 1), 'split_atom');
    expectReason(rawSelectionToPlain(map, token.rawStart, token.rawEnd), 'no_text_in_range');
  }
  // Inside a stack, partial selection even without touching the separator.
  const stack = tokenByRaw(map, '\\S1/2;');
  expectReason(rawSelectionToPlain(map, stack.rawStart + 2, stack.rawEnd), 'split_atom');
});

test('the same raw selection maps to the same plain range from either raw or plain side', () => {
  const map = scanMtextSource('Hello world');
  const word = tokenByRaw(map, 'w');
  const d = tokenByRaw(map, 'd');
  const fromRaw = rawSelectionToPlain(map, word.rawStart, d.rawEnd);
  assert.equal(fromRaw.ok, true);
  const back = plainSelectionToRaw(map, fromRaw.start, fromRaw.end);
  assert.equal(back.ok, true);
  assert.equal(map.raw.slice(back.start, back.end), 'world');
});

test('a plain selection maps through zero-width codes to the covering raw range', () => {
  const map = scanMtextSource('A\\LB');
  assert.equal(map.plain, 'AB');
  const both = plainSelectionToRaw(map, 0, 2);
  assert.equal(both.ok, true);
  assert.equal(map.raw.slice(both.start, both.end), 'A\\LB');
  const b = plainSelectionToRaw(map, 1, 2);
  assert.equal(b.ok, true);
  assert.equal(map.raw.slice(b.start, b.end), 'B');
  // A selection ending at the zero-width code's start does not drag it in.
  const a = plainSelectionToRaw(map, 0, 1);
  assert.equal(a.ok, true);
  assert.equal(map.raw.slice(a.start, a.end), 'A');
});

test('plain selection boundaries inside stacks, escapes and surrogate pairs are refused', () => {
  const stackMap = scanMtextSource('A\\S1/2;B');
  const start = stackMap.plain.indexOf('1/2');
  const full = plainSelectionToRaw(stackMap, start, start + 3);
  assert.equal(full.ok, true);
  assert.equal(stackMap.raw.slice(full.start, full.end), '\\S1/2;');
  expectReason(plainSelectionToRaw(stackMap, start, start + 2), 'split_atom');
  expectReason(plainSelectionToRaw(stackMap, start + 1, start + 3), 'split_atom');

  // `^I` decodes to four spaces; selecting two of them cuts the escape.
  const tabMap = scanMtextSource('X^IY');
  assert.equal(tabMap.plain, 'X    Y');
  expectReason(plainSelectionToRaw(tabMap, 1, 3), 'split_atom');
  const tab = plainSelectionToRaw(tabMap, 1, 5);
  assert.equal(tab.ok, true);
  assert.equal(tabMap.raw.slice(tab.start, tab.end), '^I');

  // A literal astral character is one text token of two UTF-16 units.
  const emoji = '\u{1F600}';
  const astralMap = scanMtextSource(`A${emoji}B`);
  assert.equal(astralMap.plain, `A${emoji}B`);
  expectReason(plainSelectionToRaw(astralMap, 2, 3), 'split_surrogate');
  expectReason(rawSelectionToPlain(astralMap, 2, 4), 'split_surrogate');
  const whole = plainSelectionToRaw(astralMap, 1, 3);
  assert.equal(whole.ok, true);
  assert.equal(astralMap.raw.slice(whole.start, whole.end), emoji);
});

test('a break maps newline <-> raw break token', () => {
  const map = scanMtextSource('L1\\PL2');
  assert.equal(map.plain, 'L1\nL2');
  const brk = tokenByRaw(map, '\\P');
  const toPlain = rawSelectionToPlain(map, brk.rawStart, brk.rawEnd);
  assert.equal(toPlain.ok, true);
  assert.equal(map.plain.slice(toPlain.start, toPlain.end), '\n');
  const toRaw = plainSelectionToRaw(map, 2, 3);
  assert.equal(toRaw.ok, true);
  assert.equal(map.raw.slice(toRaw.start, toRaw.end), '\\P');
});

test('a selection that covers only a break has no styled text', () => {
  const map = scanMtextSource('A\\PB');
  assert.equal(rawSelectionToPlain(map, 1, 3).ok, true);
  assert.equal(plainSelectionToRaw(map, 1, 2).ok, true);
});

test('malformed markup is reported and never mapped', () => {
  for (const raw of ['\\Cabc;x', '\\H2', 'x\\', '\\S1;x', '\\U+D800']) {
    const map = scanMtextSource(raw);
    assert.equal(map.malformed, true, raw);
    expectReason(rawSelectionToPlain(map, 0, raw.length), 'malformed_markup');
    expectReason(plainSelectionToRaw(map, 0, Math.max(1, map.plain.length)), 'malformed_markup');
  }
});

test('empty, reversed and out-of-bounds selections are refused', () => {
  const map = scanMtextSource('abc');
  for (const [start, end, reason] of [
    [0, 0, 'empty_selection'],
    [1, 1, 'empty_selection'],
    [-1, 2, 'range_out_of_bounds'],
    [0, 4, 'range_out_of_bounds'],
    [2, 1, 'range_out_of_bounds'],
    [0, 1.5, 'range_out_of_bounds'],
  ]) {
    expectReason(rawSelectionToPlain(map, start, end), reason);
    expectReason(plainSelectionToRaw(map, start, end), reason);
  }
  // An empty plain text has no range to fabricate.
  const empty = scanMtextSource('');
  expectReason(plainSelectionToRaw(empty, 0, 1), 'range_out_of_bounds');
  expectReason(rawSelectionToPlain(empty, 0, 1), 'range_out_of_bounds');
});

test('the module source carries no hardcoded copy or product name', () => {
  assert.equal(/[\u3400-\u9fff]/.test(MODULE_SOURCE), false);
  assert.equal(/autocad|2024/i.test(MODULE_SOURCE), false);
});
