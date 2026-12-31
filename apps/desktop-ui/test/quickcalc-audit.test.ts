// QuickCalc audit: keypad/input/clear/backspace/equals/scientific functions,
// formatted-result round-trip, non-finite/overflow/depth safety, history/units/
// variables edges, copy-to-command-line, non-modal focus/Enter/Escape, aria/
// title/disabled states, long-text ellipsis, >=22px touch targets, narrow-window
// scrolling, scoped CSS, catalog-key closure, no hard-coded CJK/product copy and
// no extra I/O or status writes.
//
// Pure-model assertions plus source/CSS scans only: no DOM mount and no compile
// or test command is run by this suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  INITIAL_CALC_STATE,
  appendCalcToken,
  applyCalcUnary,
  backspaceCalc,
  calcCopyText,
  calcDisplay,
  calcMemoryActive,
  calcPreview,
  clearCalc,
  evaluateCalc,
  evaluateExpression,
  formatCalcNumber,
  memoryAddCalc,
  memoryClearCalc,
  memoryRecallCalc,
  setCalcExpression,
  toggleCalcAngle,
  toggleSignCalc,
} from '../src/chrome/quick-calc.ts';
import * as extended from '../src/properties/quickcalc-engine.ts';
import { recallCalcHistory, recordCalcHistory } from '../src/properties/quickcalc-history.ts';
import {
  convertUnit,
  convertUnitText,
  formatUnitValue,
  parseUnitInput,
} from '../src/properties/quickcalc-units.ts';
import { createCalcVariable, parseVariableValue } from '../src/properties/quickcalc-variables.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|SolidWorks|ArchiCAD|BricsCAD|YACR|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /\b(?:cad_status|setStatus|writeStatus|saveStatus)\b/;

function close(actual, expected, tolerance = 1e-9, message = '') {
  assert.ok(
    typeof actual === 'number' && Math.abs(actual - expected) <= tolerance,
    `${message} expected ~${expected}, got ${String(actual)}`,
  );
}

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

function selectorsOf(css) {
  const code = stripComments(css);
  const out = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.replace(/\s+/g, ' ').trim();
      if (selector !== '' && !selector.startsWith('@')) out.push(selector);
    }
  }
  return out;
}

function declarationsFor(css, selector) {
  const code = stripComments(css);
  const out = {};
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(part => part.replace(/\s+/g, ' ').trim());
    if (!selectors.includes(selector)) continue;
    for (const part of match[2].split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
    }
  }
  return out;
}

/** Remove top-level @media/@keyframes blocks so declarationsFor reads desktop rules. */
function withoutAtBlocks(css) {
  const code = stripComments(css);
  let out = '';
  let index = 0;
  while (index < code.length) {
    const at = code.indexOf('@', index);
    if (at < 0) {
      out += code.slice(index);
      break;
    }
    out += code.slice(index, at);
    const open = code.indexOf('{', at);
    if (open < 0) {
      out += code.slice(at);
      break;
    }
    let depth = 1;
    let cursor = open + 1;
    while (cursor < code.length && depth > 0) {
      if (code[cursor] === '{') depth += 1;
      else if (code[cursor] === '}') depth -= 1;
      cursor += 1;
    }
    index = cursor;
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(value ?? '');
  return match === null ? Number.NaN : Number(match[1]);
}

function quickCalcCss(css) {
  const start = css.indexOf('/* QuickCalc:');
  const end = css.indexOf('/* Workspace settings:', start);
  assert.ok(start >= 0 && end > start, 'the QuickCalc stylesheet section exists');
  return css.slice(start, end);
}

// --- Model: keypad/input/clear/backspace/equals ---------------------------

test('keypad, input filtering, unary transforms, clear/backspace and equals use real transitions', () => {
  const typed = ['1', '2', '+', '3'].reduce(
    (state, token) => appendCalcToken(state, token),
    INITIAL_CALC_STATE,
  );
  assert.equal(calcDisplay(typed), '12+3');
  assert.equal(calcPreview(typed), '15');
  const done = evaluateCalc(typed);
  assert.equal(done.value, '15');
  assert.equal(done.expression, '');
  assert.equal(done.error, false);
  assert.equal(done.justEvaluated, true);

  // After `=` a value token starts fresh; an operator continues from the result.
  assert.equal(appendCalcToken(done, '7').expression, '7');
  assert.equal(appendCalcToken(done, '+').expression, '15+');
  assert.equal(appendCalcToken(appendCalcToken(done, '^'), '2').expression, '15^2');

  assert.equal(backspaceCalc(typed).expression, '12+');
  assert.equal(backspaceCalc(done).expression, '1', 'backspace edits the result text after equals');
  assert.equal(backspaceCalc(done).value, '');
  const cleared = clearCalc({ ...done, memory: 4, angle: 'rad' });
  assert.equal(cleared.expression, '');
  assert.equal(cleared.value, '');
  assert.equal(cleared.error, false);
  assert.equal(cleared.justEvaluated, false);
  assert.equal(cleared.memory, 4);
  assert.equal(cleared.angle, 'rad');

  // The input field keeps calculator characters and strips everything else.
  assert.equal(setCalcExpression(INITIAL_CALC_STATE, '2+2;\u4e2d\u6587$').expression, '2+2');
  assert.equal(extended.setCalcExpression(INITIAL_CALC_STATE, '$my_var + Phi$').expression, '$my_var + Phi$');

  const squared = applyCalcUnary(setCalcExpression(INITIAL_CALC_STATE, '5'), 'square');
  assert.equal(evaluateCalc(squared).value, '25');
  const inverted = applyCalcUnary(setCalcExpression(INITIAL_CALC_STATE, '5'), 'inverse');
  assert.equal(evaluateCalc(inverted).value, '0.2');
  assert.equal(applyCalcUnary(INITIAL_CALC_STATE, 'square'), INITIAL_CALC_STATE);

  assert.equal(toggleCalcAngle(INITIAL_CALC_STATE).angle, 'rad');
  assert.equal(clearCalc(toggleCalcAngle(INITIAL_CALC_STATE)).angle, 'rad');
  assert.equal(backspaceCalc(toggleCalcAngle(INITIAL_CALC_STATE)).angle, 'rad');

  // New scientific heads are accepted; unknown/uppercase/bare tokens are not.
  for (const token of ['log10(', 'exp(', 'r2d(', 'd2r(', 'rnd(', 'trunc(', '10^(']) {
    assert.equal(extended.appendCalcToken(INITIAL_CALC_STATE, token).expression, token);
  }
  for (const token of ['pow(', 'sin', 'Sin(', 'PI', 'sin(x)', 'x+']) {
    assert.equal(appendCalcToken(INITIAL_CALC_STATE, token).expression, '', token);
    assert.equal(extended.appendCalcToken(INITIAL_CALC_STATE, token).expression, '', token);
  }
});

test('scientific functions stay real and domain-checked in both engines', () => {
  close(evaluateExpression('sin(30)'), 0.5, 1e-12);
  close(evaluateExpression('sqrt(16)'), 4, 1e-12);
  close(extended.evaluateExpression('log10(1000)'), 3, 1e-12);
  close(extended.evaluateExpression('exp(1)'), Math.E, 1e-12);
  close(extended.evaluateExpression('10^(3)'), 1000, 1e-12);
  close(extended.evaluateExpression('r2d(pi)'), 180, 1e-9);
  close(extended.evaluateExpression('d2r(180)'), Math.PI, 1e-12);
  assert.equal(extended.evaluateExpression('rnd(2.6)'), 3);
  assert.equal(extended.evaluateExpression('trunc(-2.9)'), -2);

  for (const source of ['tan(90)', 'sqrt(-1)', 'ln(0)', 'asin(2)', '1/0', '0/0']) {
    assert.equal(evaluateExpression(source), null, `base ${source}`);
    assert.equal(extended.evaluateExpression(source), null, `extended ${source}`);
  }
  for (const source of ['exp(1000)', 'log10(0)', 'log10(-1)']) {
    assert.equal(extended.evaluateExpression(source), null, source);
  }
});

// --- Model: non-finite / overflow / depth safety --------------------------

test('overflowing literals, non-finite results and deep nesting never leak or throw', () => {
  const hugeLiteral = '9'.repeat(400);
  for (const [label, evaluate] of [['base', evaluateExpression], ['extended', extended.evaluateExpression]]) {
    assert.equal(evaluate(hugeLiteral), null, `${label}: overflowing literal`);
    assert.equal(evaluate('1e+400'), null, `${label}: overflowing exponent`);
    assert.equal(evaluate('10^400'), null, `${label}: overflowing power`);
    assert.equal(evaluate('1/0'), null, `${label}: division by zero`);
    const nested = '('.repeat(2000) + '1' + ')'.repeat(2000);
    assert.doesNotThrow(() => {
      assert.equal(evaluate(nested), null, `${label}: deep parentheses`);
      assert.equal(evaluate('-'.repeat(2000) + '1'), null, `${label}: deep unary chain`);
    });
    assert.equal(evaluate('('.repeat(50) + '1+1' + ')'.repeat(50)), 2, `${label}: normal nesting works`);
    assert.equal(evaluate('1+'.repeat(100) + '1'), 101, `${label}: long flat expression works`);
  }

  const failed = evaluateCalc(setCalcExpression(INITIAL_CALC_STATE, hugeLiteral));
  assert.equal(failed.error, true);
  assert.equal(failed.expression, hugeLiteral, 'the expression is kept for repair');
  assert.equal(failed.justEvaluated, false);
  const submission = extended.submitCalc(setCalcExpression(INITIAL_CALC_STATE, hugeLiteral));
  assert.equal(submission.entry, null, 'a non-finite literal is never recorded in history');
  assert.equal(submission.state.error, true);
  assert.equal(extended.calcPreview(setCalcExpression(INITIAL_CALC_STATE, hugeLiteral)), null);
  assert.equal(extended.calcCopyText(setCalcExpression(INITIAL_CALC_STATE, hugeLiteral)), hugeLiteral);

  // A non-finite variable binding is refused like any other undefined value.
  const bindings = new Map([['x', Number.POSITIVE_INFINITY]]);
  assert.equal(extended.evaluateExpression('x', 'deg', bindings), null);
});

test('formatted exponent results round-trip and continue after equals', () => {
  assert.equal(formatCalcNumber(1e30), '1e+30');
  assert.equal(formatCalcNumber(1e-7), '1e-7');

  for (const [label, evaluate] of [['base', evaluateExpression], ['extended', extended.evaluateExpression]]) {
    close(evaluate('1e+30'), 1e30, 1e30 * 1e-12, label);
    close(evaluate('1e-7'), 1e-7, 1e-21, label);
    close(evaluate('1E+2'), 100, 1e-12, label);
    assert.equal(evaluate('3e2'), null, `${label}: an unsigned e is still Euler's number`);
    close(evaluate('2*e+3'), 2 * Math.E + 3, 1e-12, label);
  }

  const done = evaluateCalc(setCalcExpression(INITIAL_CALC_STATE, '10^30'));
  assert.equal(done.value, '1e+30');
  assert.equal(done.error, false);
  assert.equal(appendCalcToken(done, '+').expression, '1e+30+');
  const continued = evaluateCalc(appendCalcToken(appendCalcToken(done, '+'), '1'));
  assert.equal(continued.error, false);
  assert.equal(continued.value, '1e+30');

  const small = evaluateCalc(setCalcExpression(INITIAL_CALC_STATE, '10^-7'));
  assert.equal(small.value, '1e-7');
  assert.equal(evaluateCalc(appendCalcToken(appendCalcToken(small, '*'), '2')).value, '2e-7');

  const flipped = toggleSignCalc(done);
  assert.equal(flipped.expression, '(-1e+30)');
  assert.equal(evaluateCalc(flipped).value, '-1e+30');
  assert.equal(toggleSignCalc(flipped).expression, '1e+30');

  // MR after a large memory value is evaluable rather than an error.
  const fromMemory = memoryRecallCalc({ ...INITIAL_CALC_STATE, memory: 1e30 });
  assert.equal(fromMemory.expression, '1e+30');
  assert.equal(calcPreview(fromMemory), '1e+30');
  assert.equal(calcCopyText(fromMemory), '1e+30');
  assert.equal(calcPreview(setCalcExpression(INITIAL_CALC_STATE, '10^30')), '1e+30');
  assert.equal(calcCopyText(evaluateCalc(setCalcExpression(INITIAL_CALC_STATE, '10^30'))), '1e+30');
});

test('memory accumulation refuses non-finite sums in both engines', () => {
  for (const [label, evaluate, memoryAdd] of [
    ['base', evaluateExpression, memoryAddCalc],
    ['extended', extended.evaluateExpression, extended.memoryAddCalc],
  ]) {
    const current = evaluate('10^308');
    assert.equal(Number.isFinite(current), true, `${label}: 10^308 is finite`);
    const nearMax = { ...INITIAL_CALC_STATE, expression: '10^308' };
    const first = memoryAdd(nearMax);
    assert.equal(first.memory, current, `${label}: first add stores the finite result`);
    const overflowed = memoryAdd(first);
    assert.equal(overflowed.memory, current, `${label}: overflow is a no-op, not Infinity`);
    assert.equal(Number.isFinite(overflowed.memory), true);
    assert.equal(calcMemoryActive(overflowed), true);

    const negative = memoryAdd({ ...INITIAL_CALC_STATE, memory: -1e308, expression: '-10^308' });
    assert.equal(negative.memory, -1e308, `${label}: negative overflow is a no-op`);
    assert.equal(memoryAdd({ ...INITIAL_CALC_STATE, expression: 'sqrt(-1)' }).memory, 0);
    assert.equal(memoryAdd({ ...INITIAL_CALC_STATE, expression: '1/0' }).memory, 0);
  }

  const storedOverflow = extended.memoryStoreCalc({ ...INITIAL_CALC_STATE, expression: '1e+400' });
  assert.equal(storedOverflow.memory, 0);
  const storedFinite = extended.memoryStoreCalc({ ...INITIAL_CALC_STATE, expression: '2+3' });
  assert.equal(storedFinite.memory, 5);
  assert.equal(memoryClearCalc(storedFinite).memory, 0);
  assert.equal(calcMemoryActive(INITIAL_CALC_STATE), false);
  assert.equal(memoryRecallCalc({ ...INITIAL_CALC_STATE, memory: 5 }).expression, '5');
});

// --- Model: history, copy, units, variables edges -------------------------

test('history, copy, units and variables keep invalid or overflowing input explicit', () => {
  const ok = extended.submitCalc(setCalcExpression(INITIAL_CALC_STATE, ' 2+3 '));
  assert.deepEqual(ok.entry, { expression: '2+3', result: '5' });
  assert.equal(ok.state.value, '5');
  assert.equal(ok.state.expression, '');
  assert.equal(ok.state.error, false);

  const bad = extended.submitCalc(setCalcExpression(INITIAL_CALC_STATE, 'ln(0)'));
  assert.equal(bad.entry, null, 'a failed evaluation records no history row');
  assert.equal(bad.state.error, true);
  assert.equal(bad.state.expression, 'ln(0)');
  assert.equal(extended.submitCalc(INITIAL_CALC_STATE).entry, null);
  assert.equal(extended.submitCalc(INITIAL_CALC_STATE).state.error, true);
  assert.deepEqual(recordCalcHistory([], '   ', '1'), []);
  assert.deepEqual(recordCalcHistory([], '1+1', ' '), []);
  assert.equal(recallCalcHistory({ expression: '2+2', result: '4' }), '2+2');

  // Copy text is the evaluated result, then the last value, then the display.
  assert.equal(extended.calcCopyText(setCalcExpression(INITIAL_CALC_STATE, '2+3')), '5');
  assert.equal(extended.calcCopyText({ ...INITIAL_CALC_STATE, value: '7' }), '7');
  assert.equal(extended.calcCopyText(INITIAL_CALC_STATE), '0');

  // Units: overflow, invalid text and full-width digits are refused.
  assert.equal(parseUnitInput('1e3'), 1000);
  assert.equal(parseUnitInput('1e400'), null);
  assert.equal(parseUnitInput(' \uff11\uff12 '), null);
  assert.equal(parseUnitInput('   '), null);
  assert.equal(convertUnit('length', 'mi', 'mm', Number.MAX_VALUE), null);
  assert.equal(convertUnitText('length', 'm', 'mm', '1e400'), null);
  assert.equal(formatUnitValue(Number.POSITIVE_INFINITY), '');

  // Variables: non-finite values are refused, finite expressions still chain.
  assert.equal(parseVariableValue('1e+400', []), null);
  assert.equal(createCalcVariable([], 'x', '1e+400').error, 'value_invalid');
  assert.equal(createCalcVariable([], 'x', '2+2').variables[0].value, 4);
  assert.equal(extended.calcPreview(setCalcExpression(INITIAL_CALC_STATE, 'missing+1'), new Map()), null);
});

// --- UI: focus, keyboard, drag, states ------------------------------------

test('the dialog keeps non-modal focus, composition-safe Enter, Escape and drag recovery', async () => {
  const dialog = await readModule('components/QuickCalcDialog.tsx');
  const focus = await readModule('components/surface-focus.ts');

  // Non-modal float: no scrim, no aria-modal, no focus trap.
  assert.ok(dialog.includes("import { useSurfacePanelFocus } from './surface-focus.ts';"));
  assert.ok(dialog.includes('useSurfacePanelFocus(onClose)'));
  assert.ok(dialog.includes('inputRef.current?.focus({ preventScroll: true })'));
  assert.ok(dialog.includes('data-yacr-dialog="quickcalc"'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-label={t(\'quickcalc.title\')}'));
  assert.ok(dialog.includes('tabIndex={-1}'));
  assert.equal(dialog.includes('popup-overlay'), false);
  assert.equal(/aria-modal=/.test(dialog), false);
  assert.equal(dialog.includes('useConfirmDialogFocus'), false);

  // Escape is handled by the shared hook, which ignores IME composition and
  // restores the element that opened the float.
  assert.ok(focus.includes('if (event.isComposing || event.keyCode === 229) return;'));
  assert.ok(focus.includes("if (event.key !== 'Escape' || event.defaultPrevented) return;"));
  assert.ok(focus.includes('event.preventDefault();'));
  assert.ok(focus.includes('onClose();'));
  assert.ok(focus.includes('document.contains(target)'));

  // Enter submits, but an IME composition Enter confirms the candidate instead.
  assert.ok(dialog.includes("if (event.key !== 'Enter' || event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229) return;"));
  assert.ok(dialog.includes('event.preventDefault();'));
  assert.ok(dialog.includes('submit();'));
  assert.ok(dialog.includes('setCalc(state => setCalcExpression(state, event.target.value))'));

  // Result / error / empty states are real and associated with the input.
  assert.ok(dialog.includes("const preview = calcPreview(calc, bindings);"));
  assert.ok(dialog.includes('const display = calcDisplay(calc);'));
  assert.ok(dialog.includes('title={display}'));
  assert.ok(dialog.includes('aria-invalid={calc.error || undefined}'));
  assert.ok(dialog.includes("aria-describedby={calc.error ? 'quickcalc-error' : undefined}"));
  assert.ok(dialog.includes('id="quickcalc-error"'));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('aria-live="polite"'));
  assert.ok(dialog.includes('placeholder="0"'));
  assert.ok(dialog.includes("t('quickcalc.memory_empty')"));
  assert.ok(dialog.includes('calcMemoryActive(calc) ? `M ${formatCalcNumber(calc.memory)}`'));

  // Clear/recall/insert return focus to the expression field.
  assert.ok((dialog.match(/inputRef\.current\?\.focus\(\);/g) ?? []).length >= 3);

  // Submission records history only for a successful entry; equals uses submit
  // (not the row's raw transition), and memory add/store are variable-aware.
  assert.ok(dialog.includes('if (submission.entry) pushCalcHistory(submission.entry.expression, submission.entry.result);'));
  assert.ok(dialog.includes("if (item.tone === 'equals') {"));
  assert.ok(dialog.includes('memoryAddCalc(state, bindings)'));
  assert.ok(dialog.includes('memoryStoreCalc(state, bindings)'));
  assert.ok(dialog.includes("key('C', 'quickcalc.clear', clearCalc, 'action')"));
  assert.ok(dialog.includes("key('⌫', 'quickcalc.backspace', backspaceCalc, 'action')"));
  assert.ok(dialog.includes("key('=', 'quickcalc.equals', evaluateCalc, 'equals')"));

  // Copy/paste to the command line is the existing implementation.
  assert.ok(dialog.includes('shell.setCommand(calcCopyText(calc, bindings))'));
  assert.ok(dialog.includes('shell.setCommandLineOpen(true)'));

  // Drag blurs no focus, keeps pointer capture and recovers from a lost capture.
  assert.ok(dialog.includes('isDragHandleTarget(event.target'));
  assert.ok(dialog.includes('setPointerCapture'));
  assert.ok(dialog.includes('releasePointerCapture'));
  assert.ok(dialog.includes('onPointerMove'));
  assert.ok(dialog.includes('onPointerUp'));
  assert.ok(dialog.includes('onPointerCancel'));
  assert.ok(dialog.includes('onLostPointerCapture={endDrag}'));
});

test('controls keep names, titles, disabled states and full-value tooltips', async () => {
  const dialog = await readModule('components/QuickCalcDialog.tsx');
  const panels = await readModule('components/quickcalc-panels.tsx');
  const css = await readCss();
  const block = quickCalcCss(css);

  // Key buttons and tool buttons are real buttons with accessible names.
  assert.ok(dialog.includes('aria-label={label}'));
  assert.ok(dialog.includes('onClick={() => onRun(item)}'));
  assert.ok(dialog.includes('type="button"'));
  assert.ok(dialog.includes('title={title ?? label}'));
  assert.ok(dialog.includes('disabled={disabled}'));
  assert.ok(dialog.includes('onClick={disabled ? undefined : onClick}'));

  const toolButtons = dialog.match(/<ToolButton[\s\S]*?\/>/g) ?? [];
  assert.equal(toolButtons.length, 8, 'three live tools and five disabled tools');
  const disabledTools = toolButtons.filter(button => button.includes('title={unavailable}'));
  assert.equal(disabledTools.length, 5);
  for (const button of disabledTools) {
    assert.ok(button.includes('disabled'), 'unavailable tool is disabled');
    assert.equal(button.includes('onClick'), false, 'unavailable tool has no fake action');
    assert.match(button, /icon="[^"]+"/);
    assert.match(button, /label=\{t\('quickcalc\.[^']+'\)\}/);
  }
  const liveTools = toolButtons.filter(button => !button.includes('title={unavailable}'));
  assert.equal(liveTools.length, 3);
  for (const button of liveTools) {
    assert.ok(button.includes('onClick='), 'live tool is wired');
    assert.equal(button.includes('disabled'), false);
  }

  assert.ok(dialog.includes('<IconButton icon="close" size="xs" label={t(\'quickcalc.close\')} onClick={onClose} />'));
  assert.ok(dialog.includes('aria-label={angleLabel}'));
  assert.ok(dialog.includes('title={angleLabel}'));
  assert.ok(dialog.includes('aria-label={t(\'quickcalc.panel.more_less\')}'));
  assert.ok(dialog.includes('aria-expanded={allOpen}'));
  assert.ok(dialog.includes('title={t(\'quickcalc.panel.more_less\')}'));
  assert.ok(panels.includes('aria-expanded={open}'));
  assert.ok(panels.includes("title={t(open ? 'quickcalc.panel.collapse' : 'quickcalc.panel.expand')}"));

  // Disabled organize/retrieve controls stay explained and unclickable.
  assert.match(panels, /disabled\s*\n\s*title=\{t\('quickcalc\.variables\.organize_pending'\)\}/);
  assert.match(panels, /disabled\s*\n\s*title=\{t\('quickcalc\.variables\.retrieve_pending'\)\}/);
  assert.ok(panels.includes("aria-label={t('quickcalc.variables.organize')}"));
  assert.ok(panels.includes("aria-label={t('quickcalc.variables.retrieve')}"));

  // Empty/invalid/error states.
  assert.ok(panels.includes("t('quickcalc.history.empty')"));
  assert.ok(panels.includes("t('quickcalc.variables.empty')"));
  assert.ok(panels.includes("t('quickcalc.units.invalid')"));
  assert.ok(panels.includes('is-invalid'));
  assert.ok(panels.includes('role="alert"'));
  assert.ok(panels.includes('aria-live="polite"'));
  assert.ok(panels.includes("aria-invalid={valueText.trim() !== '' && converted === null ? true : undefined}"));

  // Long values carry the full text in title; CSS ellipsizes the row.
  assert.ok(panels.includes("title={`${t('quickcalc.history.recall_hint')}: ${entry.expression} = ${entry.result}`}"));
  assert.ok(panels.includes("title={`${t('quickcalc.variables.insert')}: ${variable.name}`}"));
  assert.ok(panels.includes("title={`= ${formatCalcNumber(variable.value)}`}"));
  assert.ok(panels.includes("title={resultText !== '' ? resultText : undefined}"));
  assert.ok(panels.includes('<span className="quickcalc__unit-result-text">{resultText}</span>'));

  for (const selector of [
    '.quickcalc__history-expr',
    '.quickcalc__history-result',
    '.quickcalc__unit-result-text',
    '.quickcalc__var-value',
  ]) {
    const rule = declarationsFor(withoutAtBlocks(block), selector);
    assert.equal(rule['min-width'], '0', `${selector} can shrink`);
    assert.equal(rule.overflow, 'hidden', `${selector} hides overflow`);
    assert.equal(rule['text-overflow'], 'ellipsis', `${selector} ellipsizes`);
    assert.equal(rule['white-space'], 'nowrap', `${selector} stays on one line`);
  }
});

// --- CSS: scoping, touch targets, narrow window ---------------------------

test('CSS is scoped, touch targets are >=22px and the narrow window scrolls without overflow', async () => {
  const css = await readCss();
  const block = quickCalcCss(css);
  const base = withoutAtBlocks(block);

  // Every selector is scoped to QuickCalc (media-query selectors included).
  for (const selector of selectorsOf(block)) {
    assert.ok(selector.startsWith('.quickcalc'), `unscoped selector: ${selector}`);
  }

  const card = declarationsFor(base, '.quickcalc-window');
  assert.equal(card.position, 'fixed');
  assert.equal(card.width, 'min(280px, calc(100vw - 16px))');
  assert.equal(card['min-width'], 'min(280px, calc(100vw - 16px))');
  assert.equal(card['max-height'], 'calc(100dvh - var(--quickcalc-top) - 16px)');
  assert.equal(card.overflow, 'hidden');
  const body = declarationsFor(base, '.quickcalc-window__body');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overflow-x'], 'hidden');
  assert.equal(body['overscroll-behavior'], 'contain');
  const toolbar = declarationsFor(base, '.quickcalc__toolbar');
  assert.equal(toolbar['flex-wrap'], 'wrap');
  assert.equal(declarationsFor(base, '.quickcalc')['min-width'], '0');

  // Minimum 22px touch targets on every interactive control on a fine pointer.
  const minHeight = (selector, property = 'height') =>
    assert.ok(px(declarationsFor(base, selector)[property]) >= 22, `${selector} ${property} >= 22px`);
  const minWidth = selector =>
    assert.ok(px(declarationsFor(base, selector).width) >= 22, `${selector} width >= 22px`);
  minHeight('.quickcalc__display');
  minHeight('.quickcalc__key');
  minHeight('.quickcalc__tool');
  minWidth('.quickcalc__tool');
  minHeight('.quickcalc__angle');
  minHeight('.quickcalc__more-less');
  minWidth('.quickcalc__more-less');
  minHeight('.quickcalc__section-toggle');
  minHeight('.quickcalc__link');
  minHeight('.quickcalc__history-item', 'min-height');
  minHeight('.quickcalc__var-name', 'min-height');
  minHeight('.quickcalc__field input');
  minHeight('.quickcalc__field select');
  minHeight('.quickcalc__unit-result');
  minHeight('.quickcalc__var-edit input');
  minHeight('.quickcalc__var-add input');
  const headerButton = declarationsFor(base, '.quickcalc-window__head > .ui-icon-button');
  assert.ok(px(headerButton.width) >= 22 && px(headerButton.height) >= 22);

  // Coarse pointers grow the same controls to 40px.
  assert.match(block, /@media \(pointer: coarse\) \{[\s\S]*?\.quickcalc__key \{ height: 40px; \}/);
  for (const fragment of [
    '.quickcalc__more-less { width: 40px; height: 40px; }',
    '.quickcalc__section-toggle { height: 40px; }',
    '.quickcalc__history-item { min-height: 40px; }',
    '.quickcalc__var-name { min-height: 40px; }',
  ]) {
    assert.ok(block.includes(fragment), `coarse target: ${fragment}`);
  }
});

// --- Source contracts: no CJK/product, catalog keys, no I/O/status ---------

test('QuickCalc adds no CJK/product copy, unknown catalog keys, I/O or status writes', async () => {
  const dialog = await readModule('components/QuickCalcDialog.tsx');
  const keyTone = await readModule('components/key-tone.tsx');
  const panels = await readModule('components/quickcalc-panels.tsx');
  const engine = await readModule('properties/quickcalc-engine.ts');
  const history = await readModule('properties/quickcalc-history.ts');
  const units = await readModule('properties/quickcalc-units.ts');
  const variables = await readModule('properties/quickcalc-variables.ts');
  const baseEngine = await readModule('chrome/quick-calc.ts');
  const layout = await readModule('layout/quick-calc-window.ts');
  const cssBlock = quickCalcCss(await readCss());

  const files = [
    ['dialog', dialog],
    ['key-tone', keyTone],
    ['panels', panels],
    ['engine', engine],
    ['history', history],
    ['units', units],
    ['variables', variables],
    ['base engine', baseEngine],
    ['window layout', layout],
    ['css', cssBlock],
  ];
  for (const [name, source] of files) {
    assert.equal(CJK.test(source), false, `${name}: hardcoded CJK`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${name}: development note`);
    const code = stripComments(source).replace(/data-yacr-dialog="[^"]*"/g, '');
    assert.equal(PRODUCT.test(code), false, `${name}: product name`);
  }
  for (const [name, source] of files) {
    if (name === 'css') continue;
    const code = stripComments(source);
    assert.equal(DIRECT_IO.test(code), false, `${name}: direct I/O`);
    assert.equal(STATUS_WRITE.test(code), false, `${name}: status write`);
  }

  // The only shell writes are the existing command-line paste pair.
  const shellCalls = [...stripComments(dialog).matchAll(/\bshell\.([A-Za-z0-9_]+)\s*\(/g)]
    .map(match => match[1]);
  assert.deepEqual(shellCalls, ['setCommand', 'setCommandLineOpen']);

  // Every literal QuickCalc catalog key resolves in both locales; the key sets
  // match. No total-key count is pinned here.
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalog key sets match');
  const usedKeys = new Set();
  for (const source of [dialog, panels, engine, units, variables, history, baseEngine]) {
    for (const match of stripComments(source).matchAll(/['"](quickcalc\.[A-Za-z0-9_.]+)['"]/g)) {
      usedKeys.add(match[1]);
    }
  }
  assert.ok(usedKeys.size > 30, 'the QuickCalc catalog keys are actually referenced');
  for (const key of usedKeys) {
    assert.ok(zh[key]?.trim(), `zh-CN missing ${key}`);
    assert.ok(en[key]?.trim(), `en missing ${key}`);
  }
});
