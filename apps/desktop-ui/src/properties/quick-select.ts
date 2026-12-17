// AutoCAD Quick Select dialog model: the staged fields and the exact
// `QSELECT <PROPERTY> <OP> <VALUE> [APPEND|EXCLUDE] [SELECTION]` line the host
// parses (`cad-ui-core/src/session/commands/modify/parse_qselect_request.rs`).
//
// Pure data + formatting only (no React/DOM), so the command grammar can be
// unit-tested directly. The host remains the authority for every match and
// refusal; this module only refuses the client-shaped mistakes (empty value,
// an embedded double quote the host's tokenizer cannot express).
/** Whether typed text is the bare `QSELECT` dialog selector (never `QSELECT PROP OP VALUE`). */
export function isQuickSelectDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'QSELECT';
}

export type QuickSelectProperty =
  | 'TYPE'
  | 'LAYER'
  | 'COLOR'
  | 'LINETYPE'
  | 'LINEWEIGHT'
  | 'LINETYPESCALE'
  | 'TRANSPARENCY'
  | 'SPACE'
  | 'TEXT'
  | 'NAME';

export type QuickSelectOperator = '=' | '!=' | '>' | '<' | '>=' | '<=' | '~' | '*';

export type QuickSelectScope = 'drawing' | 'selection';
export type QuickSelectApply = 'include' | 'exclude' | 'append';

export interface QuickSelectDraft {
  readonly property: QuickSelectProperty;
  readonly operator: QuickSelectOperator;
  readonly value: string;
  readonly scope: QuickSelectScope;
  readonly apply: QuickSelectApply;
}

/** The property order the dialog offers (the host's SelectionProperty set). */
export const QUICK_SELECT_PROPERTIES: readonly QuickSelectProperty[] = Object.freeze([
  'TYPE', 'LAYER', 'COLOR', 'LINETYPE', 'LINEWEIGHT',
  'LINETYPESCALE', 'TRANSPARENCY', 'SPACE', 'TEXT', 'NAME',
]);

/** The comparison operators the host parser accepts, in dialog order. */
export const QUICK_SELECT_OPERATORS: readonly QuickSelectOperator[] = Object.freeze([
  '=', '!=', '>', '<', '>=', '<=', '~', '*',
]);

/** The apply modes, in AutoCAD's "How to apply" order. */
export const QUICK_SELECT_APPLY: readonly QuickSelectApply[] = Object.freeze([
  'include', 'exclude', 'append',
]);

/** The two candidate scopes. */
export const QUICK_SELECT_SCOPES: readonly QuickSelectScope[] = Object.freeze([
  'drawing', 'selection',
]);

/** Default dialog draft: Layer equals an empty value, new selection set. */
export const DEFAULT_QUICK_SELECT_DRAFT: QuickSelectDraft = Object.freeze({
  property: 'LAYER',
  operator: '=',
  value: '',
  scope: 'drawing',
  apply: 'include',
});

/** The catalog key naming one property option. */
export function quickSelectPropertyKey(property: QuickSelectProperty): string {
  return `properties.quick_select.property.${property.toLowerCase()}`;
}

/** The catalog key naming one operator. */
export function quickSelectOperatorKey(operator: QuickSelectOperator): string {
  switch (operator) {
    case '=': return 'properties.quick_select.op.equals';
    case '!=': return 'properties.quick_select.op.not_equal';
    case '>': return 'properties.quick_select.op.greater';
    case '<': return 'properties.quick_select.op.less';
    case '>=': return 'properties.quick_select.op.greater_equal';
    case '<=': return 'properties.quick_select.op.less_equal';
    case '~': return 'properties.quick_select.op.wildcard';
    case '*': return 'properties.quick_select.op.select_all';
  }
}

/** The catalog key naming one scope option. */
export function quickSelectScopeKey(scope: QuickSelectScope): string {
  return `properties.quick_select.scope.${scope}`;
}

/** The catalog key naming one apply option. */
export function quickSelectApplyKey(apply: QuickSelectApply): string {
  return `properties.quick_select.apply.${apply}`;
}

/**
 * The catalog error key for an invalid draft, or `null` when it can be built.
 *
 * `*` (Select All) ignores its value, exactly like the host, so an empty value
 * is acceptable there and the literal `*` value token keeps the grammar valid.
 */
export function quickSelectErrorKey(draft: QuickSelectDraft): string | null {
  if (draft.operator === '*') return null;
  const value = draft.value.trim();
  if (value.length === 0) return 'properties.quick_select.value_required';
  if (value.includes('"')) return 'properties.quick_select.quote_unsupported';
  return null;
}

/**
 * The exact command line for one draft, or `null` when the draft is invalid.
 * A value with whitespace is double-quoted (the host tokenizer preserves quoted
 * runs); an embedded quote is refused before reaching the host.
 */
export function quickSelectCommand(draft: QuickSelectDraft): string | null {
  if (quickSelectErrorKey(draft) !== null) return null;
  const rawValue = draft.operator === '*' ? '*' : draft.value.trim();
  const valueToken = /\s/.test(rawValue) ? `"${rawValue}"` : rawValue;
  let line = `QSELECT ${draft.property} ${draft.operator} ${valueToken}`;
  if (draft.apply === 'append') line += ' APPEND';
  else if (draft.apply === 'exclude') line += ' EXCLUDE';
  if (draft.scope === 'selection') line += ' SELECTION';
  return line;
}
