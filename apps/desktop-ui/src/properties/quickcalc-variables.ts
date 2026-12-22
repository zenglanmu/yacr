// QuickCalc Variables: session-level scalar variables plus a pure CRUD model.
//
// A variable is a named finite number, usable in any expression by name (the
// evaluator is case-insensitive and also accepts the official `$Name` form).
// Names are validated against the built-in constants (`pi`, `e`) and every
// function name so a variable can never shadow the engine. The official sample
// geometry functions (`dee`, `ille`, `mee`, `nee`, `rad`, `vee`, `vee1`) need
// point picking and are kept as explicit pending entries instead of fake
// numbers.
import { evaluateExpression } from './quickcalc-engine.ts';

/** One calculator variable. `name` keeps the user's casing. */
export interface CalcVariable {
  readonly name: string;
  readonly value: number;
}

/** Why a variable create/edit was rejected. */
export type CalcVariableError =
  | 'name_invalid'
  | 'name_reserved'
  | 'name_duplicate'
  | 'value_invalid'
  | 'missing';

/** Result of a pure CRUD operation. */
export interface CalcVariableResult {
  readonly variables: readonly CalcVariable[];
  readonly error: CalcVariableError | null;
}

/** Official sample variables whose geometry semantics are not implemented yet. */
export const PENDING_SAMPLE_VARIABLES: readonly string[] = Object.freeze([
  'dee', 'ille', 'mee', 'nee', 'rad', 'vee', 'vee1',
]);

/** Default sample constant (Lead task: `Phi` = π). */
export const DEFAULT_CALC_VARIABLES: readonly CalcVariable[] = Object.freeze([
  Object.freeze({ name: 'Phi', value: Math.PI }),
]);

const VARIABLE_NAME_RE = /^[A-Za-z][A-Za-z0-9_]*$/;
const VARIABLE_NAME_MAX = 64;

/** Names owned by the evaluator (constants and functions), lower-cased. */
export const RESERVED_VARIABLE_NAMES: ReadonlySet<string> = new Set([
  'pi', 'e',
  'sin', 'cos', 'tan', 'asin', 'acos', 'atan',
  'ln', 'log', 'log10', 'exp', 'sqrt', 'abs',
  'r2d', 'd2r', 'rnd', 'trunc',
]);

/** Validate a proposed name; `originalName` lets an edit keep its own name. */
export function validateVariableName(
  nameInput: string,
  variables: readonly CalcVariable[],
  originalName?: string,
): CalcVariableError | null {
  const name = String(nameInput ?? '').trim();
  if (name === '' || name.length > VARIABLE_NAME_MAX || !VARIABLE_NAME_RE.test(name)) {
    return 'name_invalid';
  }
  const lower = name.toLowerCase();
  if (RESERVED_VARIABLE_NAMES.has(lower)) return 'name_reserved';
  const originalLower = originalName === undefined ? null : originalName.toLowerCase();
  for (const variable of variables) {
    if (variable.name.toLowerCase() === lower && lower !== originalLower) return 'name_duplicate';
  }
  return null;
}

/** A map the evaluator can read, keyed by lower-cased variable name. */
export function variableBindings(variables: readonly CalcVariable[]): Map<string, number> {
  const bindings = new Map<string, number>();
  for (const variable of variables) bindings.set(variable.name.toLowerCase(), variable.value);
  return bindings;
}

/** Evaluate a variable's value expression against the current variables. */
export function parseVariableValue(
  valueExpression: string,
  variables: readonly CalcVariable[],
): number | null {
  const result = evaluateExpression(String(valueExpression ?? ''), 'deg', variableBindings(variables));
  return result !== null && Number.isFinite(result) ? result : null;
}

/** Create a variable; names are unique case-insensitively and values finite. */
export function createCalcVariable(
  variables: readonly CalcVariable[],
  nameInput: string,
  valueExpression: string,
): CalcVariableResult {
  const name = String(nameInput ?? '').trim();
  const nameError = validateVariableName(name, variables);
  if (nameError) return { variables, error: nameError };
  const value = parseVariableValue(valueExpression, variables);
  if (value === null) return { variables, error: 'value_invalid' };
  return {
    variables: [...variables, { name, value }],
    error: null,
  };
}

/** Edit a variable's name and value; the original row is found case-insensitively. */
export function editCalcVariable(
  variables: readonly CalcVariable[],
  originalName: string,
  nameInput: string,
  valueExpression: string,
): CalcVariableResult {
  const index = variables.findIndex(variable => variable.name.toLowerCase() === originalName.toLowerCase());
  if (index < 0) return { variables, error: 'missing' };
  const name = String(nameInput ?? '').trim();
  const nameError = validateVariableName(name, variables, originalName);
  if (nameError) return { variables, error: nameError };
  const value = parseVariableValue(valueExpression, variables);
  if (value === null) return { variables, error: 'value_invalid' };
  const next = [...variables];
  next[index] = { name, value };
  return { variables: next, error: null };
}

/** Delete a variable by case-insensitive name (a no-op when absent). */
export function deleteCalcVariable(
  variables: readonly CalcVariable[],
  name: string,
): readonly CalcVariable[] {
  const lower = String(name ?? '').toLowerCase();
  const next = variables.filter(variable => variable.name.toLowerCase() !== lower);
  return next.length === variables.length ? variables : next;
}

// --- Session store -------------------------------------------------------

let sessionVariables: readonly CalcVariable[] = DEFAULT_CALC_VARIABLES;
const VARIABLE_LISTENERS = new Set<() => void>();

export function variablesSnapshot(): readonly CalcVariable[] {
  return sessionVariables;
}

export function subscribeVariables(listener: () => void): () => void {
  VARIABLE_LISTENERS.add(listener);
  return () => { VARIABLE_LISTENERS.delete(listener); };
}

function emitVariables(): void {
  for (const listener of [...VARIABLE_LISTENERS]) listener();
}

function applyVariables(next: readonly CalcVariable[]): boolean {
  if (next === sessionVariables) return false;
  sessionVariables = next;
  emitVariables();
  return true;
}

/** Add a session variable; returns the validation error or `null`. */
export function addSessionVariable(name: string, valueExpression: string): CalcVariableError | null {
  const result = createCalcVariable(sessionVariables, name, valueExpression);
  if (result.error) return result.error;
  applyVariables(result.variables);
  return null;
}

/** Edit a session variable; returns the validation error or `null`. */
export function editSessionVariable(
  originalName: string,
  name: string,
  valueExpression: string,
): CalcVariableError | null {
  const result = editCalcVariable(sessionVariables, originalName, name, valueExpression);
  if (result.error) return result.error;
  applyVariables(result.variables);
  return null;
}

/** Delete a session variable (missing names are a no-op). */
export function deleteSessionVariable(name: string): void {
  applyVariables(deleteCalcVariable(sessionVariables, name));
}
