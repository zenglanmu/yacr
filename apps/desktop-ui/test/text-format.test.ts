// The read-only MTEXT/TEXT decoder behind the text-edit dialog's plain view.
//
// The fixtures are the host parser's own cases (`cad-representation/src/text/
// tests/outlines_a_real_shx_when_provided.rs`), reused verbatim so the two
// implementations cannot drift apart unnoticed: if the client decoder stops
// agreeing with `parse_mtext`, one of these fails. Heights are compared through
// the host's base height (10) because this decoder deliberately reports what the
// markup declares — an absolute `\H` number, a relative `\H` factor, or "follows
// the text style" — instead of inventing world units the dialog cannot know.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { MTEXT_ISSUE, mtextPlainText, mtextRunText, parseMtext } from '../src/cad/text-format.ts';
import {
  TEXT_FORMAT_KEYS,
  formatMtextNumber,
  mtextColorLabel,
  mtextPlainView,
  summarizeMtext,
  textFormatSummaryRows,
} from '../src/cad/text-format-summary.ts';
import { createTranslator } from '../src/i18n.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const T_EN = createTranslator({ en }, 'en');
const T_ZH = createTranslator({ 'zh-CN': zh }, 'zh-CN');

/** Base height every fixture below passes to the host parser. */
const BASE = 10;

/** The drawn text of one paragraph (`line_text` in the host tests). */
function lineText(parsed, index = 0) {
  return parsed.paragraphs[index].runs.map(mtextRunText).join('');
}

function runs(parsed, index = 0) {
  return parsed.paragraphs[index].runs;
}

function hasIssue(parsed, code) {
  return parsed.issues.some(issue => issue.code === code);
}

/** A run's height resolved against the host's base height, or `null`. */
function resolvedHeight(run) {
  if (run.height.kind === 'absolute') return run.height.value;
  if (run.height.kind === 'relative') return BASE * run.height.factor;
  return null;
}

test('grouping, height and colour keep the host parser’s answer', () => {
  const parsed = parseMtext('{\\fArial|b0;Hello}\\P{\\H2x;Big} \\C1;red');
  assert.equal(parsed.paragraphs.length, 2);
  assert.equal(lineText(parsed, 0), 'Hello');
  assert.ok(runs(parsed, 0).some(run => run.font === 'Arial'), 'the grouped font reaches its run');
  // The `|b0` style flag is *declared* off, which is what the summary reports.
  assert.equal(runs(parsed, 0).find(run => run.font === 'Arial').bold, false);
  assert.equal(lineText(parsed, 1), 'Big red');
  const big = runs(parsed, 1).find(run => run.text === 'Big');
  assert.ok(big, 'the big run');
  assert.equal(resolvedHeight(big), 20, '\\H2x is twice the base height');
  const red = runs(parsed, 1).find(run => run.text === 'red');
  assert.ok(red, 'the red run');
  assert.deepEqual(red.color, { kind: 'aci', index: 1 });
  assert.equal(resolvedHeight(red), null, 'an unmarked run follows the text style');
});

test('a relative height compounds the active absolute height', () => {
  const parsed = parseMtext('\\H5;A\\H2x;B');
  const [a, b] = runs(parsed);
  assert.equal(a.text, 'A');
  assert.deepEqual(a.height, { kind: 'absolute', value: 5 });
  assert.equal(b.text, 'B');
  // 5 * 2 = 10: the factor multiplies the active absolute value, as `\H` does
  // in the host parser, so the run reports the compounded absolute height.
  assert.deepEqual(b.height, { kind: 'absolute', value: 10 });
});

test('true colour and the ACI range survive, byte-reversed like the host', () => {
  const parsed = parseMtext('\\c255;R\\C256;S');
  assert.deepEqual(runs(parsed)[0].color, { kind: 'rgb', red: 255, green: 0, blue: 0 });
  assert.deepEqual(runs(parsed)[1].color, { kind: 'aci', index: 256 });
  // Out of range and non-numeric indices are consumed and reported, not guessed.
  const bad = parseMtext('\\C300;x');
  assert.equal(lineText(bad), 'x');
  assert.ok(hasIssue(bad, MTEXT_ISSUE.malformedCode));
});

test('escapes, special characters and CJK decode whole', () => {
  const parsed = parseMtext('a\\~b\\{c\\}d%%d%%p%%c%%%%');
  assert.equal(lineText(parsed), 'a\u00a0b{c}d\u00b0\u00b1\u2300%');
  const cjk = parseMtext('中\\H20;文');
  assert.equal(runs(cjk)[0].text, '中');
  assert.equal(runs(cjk)[1].text, '文');
  assert.deepEqual(runs(cjk)[1].height, { kind: 'absolute', value: 20 });
  // `\U+XXXX` and a literal unicode escape both land on the code point.
  assert.equal(lineText(parseMtext('\\U+4E2D')), '中');
  assert.ok(hasIssue(parseMtext('\\U+D800'), MTEXT_ISSUE.malformedCode));
});

test('malformed and unknown codes degrade the same way the host does', () => {
  const malformed = parseMtext('a\\Hb');
  assert.equal(lineText(malformed), 'a');
  assert.ok(hasIssue(malformed, MTEXT_ISSUE.malformedCode));
  const unknown = parseMtext('a\\Zx');
  assert.equal(lineText(unknown), 'a\\Zx');
  assert.ok(hasIssue(unknown, MTEXT_ISSUE.unknownCode));
  const dangling = parseMtext('a\\');
  assert.equal(lineText(dangling), 'a\\');
  assert.ok(hasIssue(dangling, MTEXT_ISSUE.malformedCode));
});

test('a stacked fraction stays structured and is drawn inline', () => {
  const parsed = parseMtext('x\\S1/2;y');
  assert.equal(lineText(parsed), 'x1/2y');
  const stack = runs(parsed).find(run => run.stack);
  assert.ok(stack, 'a stack run');
  assert.deepEqual(stack.stack, { numerator: '1', denominator: '2', separator: '/' });
  assert.ok(hasIssue(parsed, MTEXT_ISSUE.stackedFractionFlat));
  // `^` is the tolerance separator and drops one leading space.
  const tolerance = parseMtext('\\S1^ 2;');
  assert.deepEqual(runs(tolerance)[0].stack, { numerator: '1', denominator: '2', separator: '^' });
  // No separator: the payload becomes literal text rather than a bogus stack.
  const flat = parseMtext('\\S12;');
  assert.equal(lineText(flat), '12');
  assert.equal(runs(flat).some(run => run.stack), false);
});

test('decorations, alignment and tracking are read as the host reads them', () => {
  const decorated = parseMtext('\\Lunder\\l plain \\Oover\\o \\Kstrike\\k');
  const list = runs(decorated);
  assert.ok(list.some(run => run.underline && run.text.includes('under')));
  assert.ok(list.some(run => run.overline && run.text.includes('over')));
  assert.ok(list.some(run => run.strike && run.text.includes('strike')));
  assert.ok(list.some(run => run.text.includes('plain') && !run.underline));
  // `\b1`/`\b0` is the strike toggle pair.
  assert.equal(runs(parseMtext('\\b1;x\\b0;y'))[0].strike, true);
  // `\A` is parsed and then reported as not applied.
  const aligned = parseMtext('\\A2;top');
  assert.equal(runs(aligned)[0].lineAlign, 2);
  assert.ok(hasIssue(aligned, MTEXT_ISSUE.lineAlignmentNotApplied));
  // `\T` tracking is parsed but not applied anywhere.
  const tracked = parseMtext('\\T1.5;A');
  assert.equal(lineText(tracked), 'A');
  assert.ok(hasIssue(tracked, MTEXT_ISSUE.trackingNotApplied));
});

test('paragraph breaks, column breaks and `\\p` follow the host grammar', () => {
  assert.equal(mtextPlainText('a\\Pb'), 'a\nb');
  // A trailing break keeps its empty last line: that blank line is drawn.
  assert.equal(mtextPlainText('a\\P'), 'a\n');
  assert.equal(mtextPlainText('\\P'), '\n');
  assert.equal(mtextPlainText(''), '');
  assert.equal(parseMtext('').paragraphs.length, 1, 'always at least one paragraph');
  // `^J` is a paragraph break too; `^M` is consumed; a bare `^` is literal.
  assert.equal(mtextPlainText('a^Jb'), 'a\nb');
  assert.equal(mtextPlainText('a^Mb'), 'ab');
  assert.equal(mtextPlainText('a^b'), 'a^b');
  // `^I` expands to the host's fixed tab step of four spaces.
  assert.equal(mtextPlainText('a^Ib'), 'a    b');
  // `\N` is a column break the host does not implement.
  const column = parseMtext('a\\Nb');
  assert.equal(mtextPlainText('a\\Nb'), 'a\nb');
  assert.ok(hasIssue(column, MTEXT_ISSUE.columnBreak));
  // A bare `\p`/`\p;` breaks the paragraph; `\p…;` carries properties this build
  // drops — and, like the host, consumes the text up to its `;`.
  assert.equal(mtextPlainText('a\\p;b'), 'a\nb');
  assert.equal(mtextPlainText('a\\pb'), 'a', 'an unterminated \\p eats its payload');
  const properties = parseMtext('a\\pI1;b');
  assert.equal(lineText(properties), 'ab');
  assert.ok(hasIssue(properties, MTEXT_ISSUE.paragraphProperties));
  // `\X` is consumed with nothing drawn and no diagnostic, as in the host.
  assert.equal(lineText(parseMtext('a\\Xb;c')), 'ab;c');
  assert.equal(lineText(parseMtext('a\\Bbg;b')), 'ab');
});

test('the summary reports only the values the markup really carries', () => {
  const summary = summarizeMtext(
    parseMtext('{\\fArial|b1;A}{\\f黑体|i1;B}\\H4;C\\C256;D\\W0.5;E\\Q12;F\\S1/2;G'),
  );
  assert.equal(summary.fonts.length, 2);
  assert.deepEqual(summary.fonts, ['Arial', '黑体']);
  assert.equal(summary.bold, true);
  assert.equal(summary.italic, true);
  assert.deepEqual(summary.absoluteHeights, [4]);
  assert.deepEqual(summary.relativeHeights, []);
  assert.equal(summary.colors.length, 1);
  assert.deepEqual(summary.colors[0], { kind: 'aci', index: 256 });
  assert.deepEqual(summary.widthFactors, [0.5]);
  assert.deepEqual(summary.obliqueAngles, [12]);
  assert.equal(summary.stacks, 1);
  assert.equal(summary.paragraphs, 1);
  assert.ok(summary.issues.some(issue => issue.code === MTEXT_ISSUE.stackedFractionFlat));
  // An empty draft carries nothing and claims nothing.
  const empty = summarizeMtext(parseMtext(''));
  assert.deepEqual(empty.fonts, []);
  assert.deepEqual(empty.absoluteHeights, []);
  assert.equal(empty.bold, false);
  assert.equal(empty.underline, false);
  assert.equal(empty.stacks, 0);
  assert.deepEqual(empty.issues, []);
});

test('the summary rows are catalog words, in reading order', () => {
  const rows = textFormatSummaryRows(summarizeMtext(parseMtext('\\H4;A\\C1;b\\Lc')), T_EN);
  assert.deepEqual(rows.map(row => row.id), [
    'paragraphs', 'fonts', 'heights', 'colors', 'emphasis',
  ]);
  const byId = new Map(rows.map(row => [row.id, row.value]));
  assert.equal(byId.get('paragraphs'), '1');
  // No `\f` anywhere: the run follows the text style, and the row says so
  // instead of naming a font the string never mentions.
  assert.equal(byId.get('fonts'), T_EN(TEXT_FORMAT_KEYS.inherit));
  assert.equal(byId.get('heights'), '4');
  assert.equal(byId.get('colors'), 'ACI 1');
  assert.equal(byId.get('emphasis'), T_EN(TEXT_FORMAT_KEYS.underline));
  // Rows with nothing to report are omitted rather than printed empty.
  assert.equal(byId.has('stacks'), false);
  assert.equal(byId.has('metrics'), false);
  assert.equal(byId.has('issues'), false);

  // A relative height reads as a factor, never as a world-unit number.
  const relative = textFormatSummaryRows(summarizeMtext(parseMtext('\\H2x;A')), T_EN);
  assert.equal(new Map(relative.map(row => [row.id, row.value])).get('heights'), '2×');

  // Symbolic colours come from the app's existing colour names.
  assert.equal(mtextColorLabel({ kind: 'aci', index: 256 }, T_ZH), T_ZH(TEXT_FORMAT_KEYS.byLayer));
  assert.equal(mtextColorLabel({ kind: 'aci', index: 0 }, T_ZH), T_ZH(TEXT_FORMAT_KEYS.byBlock));
  assert.equal(
    mtextColorLabel({ kind: 'rgb', red: 255, green: 0, blue: 16 }, T_EN),
    '#FF0010',
  );

  // Every row a parse can produce is a declared catalog key in both languages.
  const rich = summarizeMtext(
    parseMtext('{\\fArial;A}\\H4;B\\H2x;C\\C1;D\\W0.5;E\\Q-5;F\\S1/2;G\\T1;H'),
  );
  for (const row of textFormatSummaryRows(rich, T_EN)) {
    assert.equal(typeof en[row.labelKey], 'string', row.labelKey);
    assert.equal(typeof zh[row.labelKey], 'string', row.labelKey);
  }
});

test('the plain view is one decode: text and rows cannot disagree', () => {
  const view = mtextPlainView('{\\fArial;Hi}\\P\\H2x;there', T_EN);
  assert.deepEqual(view.paragraphs, [['Hi'], ['there']]);
  assert.equal(view.empty, false);
  assert.ok(view.rows.some(row => row.id === 'fonts' && row.value === 'Arial'));
  const empty = mtextPlainView('', T_EN);
  assert.equal(empty.empty, true);
  assert.deepEqual(empty.paragraphs, [[]], 'one paragraph with no runs');
});

test('numbers print without exponent or trailing zeros', () => {
  assert.equal(formatMtextNumber(1), '1');
  assert.equal(formatMtextNumber(1.5), '1.5');
  assert.equal(formatMtextNumber(1 / 3), '0.333');
  assert.equal(formatMtextNumber(-0), '0');
  assert.equal(formatMtextNumber(2.0), '2');
});

test('neither module carries hardcoded copy', async () => {
  for (const name of ['cad/text-format.ts', 'cad/text-format-summary.ts']) {
    const source = await readModule(name);
    assert.equal(/[\u3400-\u9fff]/.test(source), false, `${name} must stay CJK-free`);
  }
});
