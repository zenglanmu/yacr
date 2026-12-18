// QuickCalc History: pure list operations plus a module-level session store.
//
// History is scoped to the running UI session (the same lifetime as the window
// placement store): closing and reopening the float keeps the calculations of
// this session, while a reload starts empty. Newest entries come first, and the
// list is capped at `CALC_HISTORY_LIMIT` so a long session cannot grow without
// bound.

/** One successful calculation recorded in the History area. */
export interface CalcHistoryEntry {
  readonly expression: string;
  readonly result: string;
}

/** Maximum number of entries kept in the session history. */
export const CALC_HISTORY_LIMIT = 50;

/** Prepend a calculation; empty input/results are ignored, oldest entries fall off. */
export function recordCalcHistory(
  entries: readonly CalcHistoryEntry[],
  expression: string,
  result: string,
): readonly CalcHistoryEntry[] {
  const nextExpression = String(expression ?? '').trim();
  const nextResult = String(result ?? '').trim();
  if (nextExpression === '' || nextResult === '') return entries;
  const next: CalcHistoryEntry[] = [{ expression: nextExpression, result: nextResult }, ...entries];
  return next.length > CALC_HISTORY_LIMIT ? next.slice(0, CALC_HISTORY_LIMIT) : next;
}

/** Clear every history entry. */
export function clearCalcHistoryEntries(): readonly CalcHistoryEntry[] {
  return [];
}

/** The expression a History click loads back into the input box. */
export function recallCalcHistory(entry: CalcHistoryEntry): string {
  return entry.expression;
}

// --- Session store -------------------------------------------------------

let history: readonly CalcHistoryEntry[] = [];
const HISTORY_LISTENERS = new Set<() => void>();

export function calcHistorySnapshot(): readonly CalcHistoryEntry[] {
  return history;
}

export function subscribeCalcHistory(listener: () => void): () => void {
  HISTORY_LISTENERS.add(listener);
  return () => { HISTORY_LISTENERS.delete(listener); };
}

function emitHistory(): void {
  for (const listener of [...HISTORY_LISTENERS]) listener();
}

/** Record a submitted calculation in the session history. */
export function pushCalcHistory(expression: string, result: string): void {
  const next = recordCalcHistory(history, expression, result);
  if (next === history) return;
  history = next;
  emitHistory();
}

/** Clear the session history. */
export function clearCalcHistory(): void {
  if (history.length === 0) return;
  history = clearCalcHistoryEntries();
  emitHistory();
}
