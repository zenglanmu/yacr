// AutoCAD Quick Select dialog model: the staged fields and the exact
// `QSELECT <PROPERTY> <OP> <VALUE> [APPEND|EXCLUDE] [SELECTION]` line the host
// parses (`cad-ui-core/src/session/commands/modify/parse_qselect_request.rs`).
//
// The layout follows the AutoCAD 2024 Quick Select dialog: Apply to → Object
// type → Properties → Operator → Value → How to apply → Append. Only fields the
// host actually models are live; the rest are explicit disabled placeholders
// (see `QUICK_SELECT_PROPERTY_ROWS` and the dialog's pending hints).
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

/** AutoCAD's `How to apply` radio group: include or exclude from the new set. */
export type QuickSelectMethod = 'include' | 'exclude';

export interface QuickSelectDraft {
  readonly property: QuickSelectProperty;
  readonly operator: QuickSelectOperator;
  readonly value: string;
  readonly scope: QuickSelectScope;
  readonly method: QuickSelectMethod;
  readonly append: boolean;
}

/** One row of the Properties listbox, in AutoCAD 2024's visible order. */
export interface QuickSelectPropertyRow {
  /** Stable row id (also the React key). */
  readonly key: string;
  /** The host SelectionProperty this row selects, or `null` for an unmodeled row. */
  readonly property: QuickSelectProperty | null;
  /** Static catalog key naming the row (the i18n checker scans this field). */
  readonly labelKey: string;
  /** `official` rows follow AutoCAD 2024's list; `extra` rows are host-only. */
  readonly section: 'official' | 'extra';
  readonly status: 'supported' | 'unmodeled';
}

/**
 * The Properties listbox rows.
 *
 * The six host-supported rows keep AutoCAD 2024's relative order
 * (`Color`, `Layer`, `Linetype`, `Linetype scale`, `Lineweight`,
 * `Transparency`). `Plot style` and `Hyperlink` are in the official list but are
 * not modeled by the host QSELECT grammar (`parse_qselect_request.rs` has no
 * tokens for them), so they stay as disabled placeholders. The four remaining
 * host properties (`Object type`, `Space`, `Text`, `Block name`) follow in their
 * own "additional in this build" section.
 */
export const QUICK_SELECT_PROPERTY_ROWS: readonly QuickSelectPropertyRow[] = Object.freeze([
  Object.freeze({
    key: 'color', property: 'COLOR', labelKey: 'properties.quick_select.property.color',
    section: 'official', status: 'supported',
  }),
  Object.freeze({
    key: 'layer', property: 'LAYER', labelKey: 'properties.quick_select.property.layer',
    section: 'official', status: 'supported',
  }),
  Object.freeze({
    key: 'linetype', property: 'LINETYPE', labelKey: 'properties.quick_select.property.linetype',
    section: 'official', status: 'supported',
  }),
  Object.freeze({
    key: 'linetype_scale', property: 'LINETYPESCALE', labelKey: 'properties.quick_select.property.linetypescale',
    section: 'official', status: 'supported',
  }),
  Object.freeze({
    key: 'plot_style', property: null, labelKey: 'properties.quick_select.property.plot_style',
    section: 'official', status: 'unmodeled',
  }),
  Object.freeze({
    key: 'lineweight', property: 'LINEWEIGHT', labelKey: 'properties.quick_select.property.lineweight',
    section: 'official', status: 'supported',
  }),
  Object.freeze({
    key: 'transparency', property: 'TRANSPARENCY', labelKey: 'properties.quick_select.property.transparency',
    section: 'official', status: 'supported',
  }),
  Object.freeze({
    key: 'hyperlink', property: null, labelKey: 'properties.quick_select.property.hyperlink',
    section: 'official', status: 'unmodeled',
  }),
  Object.freeze({
    key: 'type', property: 'TYPE', labelKey: 'properties.quick_select.property.type',
    section: 'extra', status: 'supported',
  }),
  Object.freeze({
    key: 'space', property: 'SPACE', labelKey: 'properties.quick_select.property.space',
    section: 'extra', status: 'supported',
  }),
  Object.freeze({
    key: 'text', property: 'TEXT', labelKey: 'properties.quick_select.property.text',
    section: 'extra', status: 'supported',
  }),
  Object.freeze({
    key: 'name', property: 'NAME', labelKey: 'properties.quick_select.property.name',
    section: 'extra', status: 'supported',
  }),
]);

/** The host SelectionProperty set, in dialog order (supported rows only). */
export const QUICK_SELECT_PROPERTIES: readonly QuickSelectProperty[] = Object.freeze(
  QUICK_SELECT_PROPERTY_ROWS.flatMap(row => (row.property === null ? [] : [row.property])),
);

/** The unmodeled official rows: rendered disabled, never selectable. */
export const QUICK_SELECT_UNMODELED_PROPERTIES: readonly QuickSelectPropertyRow[] = Object.freeze(
  QUICK_SELECT_PROPERTY_ROWS.filter(row => row.status === 'unmodeled'),
);

/** The comparison operators the host parser accepts, in dialog order. */
export const QUICK_SELECT_OPERATORS: readonly QuickSelectOperator[] = Object.freeze([
  '=', '!=', '>', '<', '>=', '<=', '~', '*',
]);

/** The two `How to apply` methods, in AutoCAD's radio order. */
export const QUICK_SELECT_METHODS: readonly QuickSelectMethod[] = Object.freeze([
  'include', 'exclude',
]);

/** The two candidate scopes. */
export const QUICK_SELECT_SCOPES: readonly QuickSelectScope[] = Object.freeze([
  'drawing', 'selection',
]);

/** Default dialog draft: Color equals an empty value, new selection set. */
export const DEFAULT_QUICK_SELECT_DRAFT: QuickSelectDraft = Object.freeze({
  property: 'COLOR',
  operator: '=',
  value: '',
  scope: 'drawing',
  method: 'include',
  append: false,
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

/** The catalog key naming one `How to apply` method. */
export function quickSelectMethodKey(method: QuickSelectMethod): string {
  return `properties.quick_select.apply.${method}`;
}

/**
 * Whether the `Append to current selection set` checkbox is available.
 *
 * The host grammar accepts at most one modifier token (`APPEND` **or**
 * `EXCLUDE`, never both). Choosing `Exclude` therefore disables Append in the
 * dialog; a draft that still carries `append: true` with `exclude` is mapped by
 * `quickSelectCommand` to `EXCLUDE` (see the fixed behavior in the tests).
 */
export function quickSelectAppendAllowed(method: QuickSelectMethod): boolean {
  return method === 'include';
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
 * A value with whitespace or parentheses is double-quoted: the host tokenizer
 * preserves quoted runs, while an unquoted `(`/`)` is a standalone token and
 * would split the value (the chrome tokenizer does not split parentheses, so
 * the dialog must quote them before admission). An embedded quote is refused
 * before reaching the host.
 *
 * `include` maps to no modifier (or `APPEND` when the checkbox is on);
 * `exclude` maps to `EXCLUDE` (append is ignored because the grammar allows
 * only one of the two; the dialog keeps the checkbox disabled).
 */
export function quickSelectCommand(draft: QuickSelectDraft): string | null {
  if (quickSelectErrorKey(draft) !== null) return null;
  const rawValue = draft.operator === '*' ? '*' : draft.value.trim();
  const valueToken = /[\s()]/.test(rawValue) ? `"${rawValue}"` : rawValue;
  let line = `QSELECT ${draft.property} ${draft.operator} ${valueToken}`;
  if (draft.method === 'exclude') line += ' EXCLUDE';
  else if (draft.append) line += ' APPEND';
  if (draft.scope === 'selection') line += ' SELECTION';
  return line;
}
