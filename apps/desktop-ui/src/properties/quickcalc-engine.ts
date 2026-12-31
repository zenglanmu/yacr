// Extended QuickCalc arithmetic engine.
//
// `chrome/quick-calc.ts` remains the base keyboard/state engine (and its
// contract suite is untouched). This module composes the same state shape with
// the QuickCalc panel additions: session variables in expressions, the extra
// scientific functions (`log10`, `exp`, `10^`, `r2d`, `d2r`, `rnd`, `trunc`),
// and the submission tuple the History panel records.
//
// The evaluator is deliberately a copy of the base grammar with the same
// precedence and the same "never fabricate a number" rule: undefined
// mathematics and malformed input are `null`, never `NaN`/`Infinity`.
import { formatCalcNumber } from '../chrome/quick-calc.ts';
import type { AngleMode, CalcState } from '../chrome/quick-calc.ts';

export {
  INITIAL_CALC_STATE,
  applyCalcUnary,
  backspaceCalc,
  calcDisplay,
  calcMemoryActive,
  clearCalc,
  memoryClearCalc,
  memoryRecallCalc,
  setCalcAngle,
  toggleCalcAngle,
  toggleSignCalc,
} from '../chrome/quick-calc.ts';
export { formatCalcNumber } from '../chrome/quick-calc.ts';
export type { AngleMode, CalcState, CalcUnaryKind } from '../chrome/quick-calc.ts';

/** Session variable bindings: a Map (preferred) or a plain name→number record. */
export type CalcBindings = ReadonlyMap<string, number> | Readonly<Record<string, number>>;

/** Which operand transform a unary key applies (mirrors the base engine). */
export type QuickCalcUnaryKind = 'square' | 'inverse' | 'cube';

function lookupBinding(bindings: CalcBindings | undefined, name: string): number | undefined {
  if (!bindings) return undefined;
  const reader = bindings as ReadonlyMap<string, number>;
  if (typeof reader.get === 'function') {
    const value = reader.get(name);
    return typeof value === 'number' ? value : undefined;
  }
  const record = bindings as Readonly<Record<string, number>>;
  const direct = record[name];
  if (typeof direct === 'number') return direct;
  for (const key of Object.keys(record)) {
    if (key.toLowerCase() === name) {
      const value = record[key];
      return typeof value === 'number' ? value : undefined;
    }
  }
  return undefined;
}

type Operator = '+' | '-' | '*' | '/' | '^' | '(' | ')';

interface IdentToken {
  readonly name: string;
}

type Token = number | Operator | IdentToken;

// A signed exponent is accepted so a formatted result (`1e+30`, `1e-7`) can be
// fed back as an operand. A bare `e` without a sign stays Euler's number and
// `3e2` stays malformed — that is the base engine's pinned contract.
const NUMBER_RE = /^(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]\d+)?/;
const IDENT_RE = /^\$?[A-Za-z_][A-Za-z0-9_]*/;
/** Deepest nesting the recursive-descent parser accepts before refusing. */
const MAX_PARSE_DEPTH = 256;

/** Tokenize the expression; `null` when it contains an unreadable character. */
function tokenize(text: string): Token[] | null {
  const input = String(text ?? '');
  const tokens: Token[] = [];
  let index = 0;
  while (index < input.length) {
    const char = input[index];
    if (/\s/.test(char)) { index += 1; continue; }
    if (/[()+\-*/^]/.test(char)) {
      tokens.push(char as Operator);
      index += 1;
      continue;
    }
    const rest = input.slice(index);
    const number = NUMBER_RE.exec(rest);
    if (number) {
      tokens.push(Number(number[0]));
      index += number[0].length;
      continue;
    }
    const ident = IDENT_RE.exec(rest);
    if (ident) {
      tokens.push({ name: ident[0].replace(/^\$/, '').toLowerCase() });
      index += ident[0].length;
      continue;
    }
    return null;
  }
  return tokens;
}

const CONSTANTS = new Map<string, number>([
  ['pi', Math.PI],
  ['e', Math.E],
]);

function toRadians(value: number, angle: AngleMode): number {
  return angle === 'deg' ? value * (Math.PI / 180) : value;
}

function fromRadians(value: number, angle: AngleMode): number {
  return angle === 'deg' ? value * (180 / Math.PI) : value;
}

type CalcFunction = (argument: number, angle: AngleMode) => number;

const CALC_FUNCTIONS: Record<string, CalcFunction> = {
  sin: (argument, angle) => Math.sin(toRadians(argument, angle)),
  cos: (argument, angle) => Math.cos(toRadians(argument, angle)),
  tan: (argument, angle) => {
    const radians = toRadians(argument, angle);
    return Math.abs(Math.cos(radians)) < 1e-12 ? Number.NaN : Math.tan(radians);
  },
  asin: (argument, angle) => fromRadians(Math.asin(argument), angle),
  acos: (argument, angle) => fromRadians(Math.acos(argument), angle),
  atan: (argument, angle) => fromRadians(Math.atan(argument), angle),
  ln: argument => Math.log(argument),
  log: argument => Math.log10(argument),
  log10: argument => Math.log10(argument),
  exp: argument => Math.exp(argument),
  sqrt: argument => Math.sqrt(argument),
  abs: argument => Math.abs(argument),
  r2d: argument => argument * (180 / Math.PI),
  d2r: argument => argument * (Math.PI / 180),
  rnd: argument => Math.round(argument),
  trunc: argument => Math.trunc(argument),
};

/**
 * Evaluate an infix expression with normal precedence, optionally resolving
 * session variables by case-insensitive name (with an optional `$` prefix).
 */
export function evaluateExpression(
  text: string,
  angle: AngleMode = 'deg',
  bindings?: CalcBindings,
): number | null {
  const tokens = tokenize(text);
  if (!tokens || tokens.length === 0) return null;
  let at = 0;
  let depth = 0;

  function push(value: number): number | null {
    return Number.isFinite(value) ? value : null;
  }

  function primary(): number | null {
    const token = tokens![at];
    if (token === undefined) return null;
    if (typeof token === 'number') {
      at += 1;
      // A literal long enough to overflow `Number()` is not a finite result.
      return push(token);
    }
    if (typeof token === 'string') {
      if (token !== '(') return null;
      at += 1;
      const inner = expression();
      if (inner === null || tokens![at] !== ')') return null;
      at += 1;
      return inner;
    }
    at += 1;
    const constant = CONSTANTS.get(token.name);
    if (constant !== undefined) return constant;
    const fn = CALC_FUNCTIONS[token.name];
    if (fn && tokens![at] === '(') {
      at += 1;
      const argument = expression();
      if (argument === null || tokens![at] !== ')') return null;
      at += 1;
      return push(fn(argument, angle));
    }
    const variable = lookupBinding(bindings, token.name);
    if (variable !== undefined) return push(variable);
    // A function name is only a value when it is called: bare `sin` is an error.
    return null;
  }

  function power(): number | null {
    const base = primary();
    if (base === null) return null;
    if (tokens![at] !== '^') return base;
    at += 1;
    const exponent = unary();
    if (exponent === null) return null;
    return push(Math.pow(base, exponent));
  }

  function unary(): number | null {
    // Every kind of nesting (parentheses, function calls, powers and unary
    // chains) re-enters `unary`, so one guard here stops a pasted expression
    // from overflowing the JS stack and crashing the render.
    if (depth >= MAX_PARSE_DEPTH) return null;
    depth += 1;
    try {
      const token = tokens![at];
      if (token === '+' || token === '-') {
        at += 1;
        const operand = unary();
        if (operand === null) return null;
        return token === '-' ? -operand : operand;
      }
      return power();
    } finally {
      depth -= 1;
    }
  }

  function term(): number | null {
    let left = unary();
    if (left === null) return null;
    while (tokens![at] === '*' || tokens![at] === '/') {
      const operator = tokens![at];
      at += 1;
      const right = unary();
      if (right === null) return null;
      const next = operator === '*' ? left * right : left / right;
      left = push(next);
      if (left === null) return null;
    }
    return left;
  }

  function expression(): number | null {
    let left = term();
    if (left === null) return null;
    while (tokens![at] === '+' || tokens![at] === '-') {
      const operator = tokens![at];
      at += 1;
      const right = term();
      if (right === null) return null;
      const next = operator === '+' ? left + right : left - right;
      left = push(next);
      if (left === null) return null;
    }
    return left;
  }

  const result = expression();
  return result !== null && at === tokens.length ? result : null;
}

// --- Transitions ----------------------------------------------------------

const ALLOWED_INPUT_RE = /[^0-9A-Za-z_.$+\-*/()^ \t]/g;

/** Keep the characters the extended calculator can read (letters, `_`, `$`). */
export function setCalcExpression(state: CalcState, text: unknown): CalcState {
  const expression = String(text ?? '').replace(ALLOWED_INPUT_RE, '');
  return { ...state, expression, error: false, justEvaluated: false };
}

const SINGLE_CHAR_TOKENS_RE = /^[0-9.+\-*/()^]$/;

const FUNCTION_TOKENS: readonly string[] = [
  'sin(', 'cos(', 'tan(', 'asin(', 'acos(', 'atan(', 'ln(', 'log(', 'sqrt(', 'abs(',
  'log10(', 'exp(', 'r2d(', 'd2r(', 'rnd(', 'trunc(',
];

const SPECIAL_TOKENS: readonly string[] = ['10^('];

const KEY_TOKENS = new Set<string>(['pi', 'e', ...FUNCTION_TOKENS, ...SPECIAL_TOKENS]);

/** Tokens that begin a fresh expression after `=` (instead of continuing its value). */
const FRESH_TOKENS = new Set<string>(['pi', 'e', ...FUNCTION_TOKENS, ...SPECIAL_TOKENS]);

function isAcceptedToken(token: string): boolean {
  return SINGLE_CHAR_TOKENS_RE.test(token) || KEY_TOKENS.has(token);
}

/** Append one keypad token (same contract as the base engine, plus new heads). */
export function appendCalcToken(state: CalcState, token: string): CalcState {
  if (!isAcceptedToken(token)) return state;
  const startsFresh = state.justEvaluated
    && (/[0-9.(]/.test(token) || FRESH_TOKENS.has(token));
  const base = state.justEvaluated
    ? (startsFresh ? '' : state.value)
    : state.expression;
  return { ...state, expression: base + token, error: false, justEvaluated: false };
}

/** The live result preview for a complete expression, or `null`. */
export function calcPreview(state: CalcState, bindings?: CalcBindings): string | null {
  if (state.error) return null;
  if (state.expression.trim() === '') return null;
  const result = evaluateExpression(state.expression, state.angle, bindings);
  return result === null ? null : formatCalcNumber(result);
}

/** The text "copy result" copies: the evaluated expression, else the last value. */
export function calcCopyText(state: CalcState, bindings?: CalcBindings): string {
  const fromExpression = evaluateExpression(state.expression, state.angle, bindings);
  if (fromExpression !== null) return formatCalcNumber(fromExpression);
  if (state.value !== '') return state.value;
  return calcDisplayState(state);
}

function calcDisplayState(state: CalcState): string {
  if (state.expression !== '') return state.expression;
  return state.value !== '' ? state.value : '0';
}

/** Evaluate with variable bindings; keeps the expression on failure. */
export function evaluateCalc(state: CalcState, bindings?: CalcBindings): CalcState {
  const expression = state.expression.trim() !== '' ? state.expression : state.value;
  const result = evaluateExpression(expression, state.angle, bindings);
  if (result === null) {
    return { ...state, error: true, justEvaluated: false };
  }
  return {
    ...state,
    expression: '',
    value: formatCalcNumber(result),
    error: false,
    justEvaluated: true,
  };
}

/** One history record produced by a successful submission. */
export interface CalcSubmissionEntry {
  readonly expression: string;
  readonly result: string;
}

/** The result of submitting the current entry (Enter or `=`). */
export interface CalcSubmission {
  readonly state: CalcState;
  readonly entry: CalcSubmissionEntry | null;
}

/**
 * Submit the input like Enter/`=` and return both the next calculator state and
 * the History record. A failed submission records nothing.
 */
export function submitCalc(state: CalcState, bindings?: CalcBindings): CalcSubmission {
  const source = state.expression.trim() !== '' ? state.expression.trim() : '';
  const next = evaluateCalc(state, bindings);
  const entry = source !== '' && !next.error && next.value !== ''
    ? { expression: source, result: next.value }
    : null;
  return { state: next, entry };
}

function currentNumber(state: CalcState, bindings?: CalcBindings): number | null {
  const fromExpression = evaluateExpression(state.expression, state.angle, bindings);
  if (fromExpression !== null) return fromExpression;
  if (state.value !== '') {
    const value = Number(state.value);
    return Number.isFinite(value) ? value : null;
  }
  return null;
}

/** Add the current result to memory (`M+`) with variable-aware evaluation. */
export function memoryAddCalc(state: CalcState, bindings?: CalcBindings): CalcState {
  const current = currentNumber(state, bindings);
  if (current === null) return state;
  const next = state.memory + current;
  // Never let the register become Infinity/NaN: the M indicator and MR would
  // otherwise display/recall an empty, non-finite value.
  return Number.isFinite(next) ? { ...state, memory: next } : state;
}

/** Replace memory with the current result (`MS`); no number is a no-op. */
export function memoryStoreCalc(state: CalcState, bindings?: CalcBindings): CalcState {
  const current = currentNumber(state, bindings);
  return current === null ? state : { ...state, memory: current };
}
