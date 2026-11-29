// BIM value inference and the property-filter draft (pure, no IPC).
import type {
  BimFilter, BimPropertyFilter, BimPropertyOp, BimValue, BimValueKind,
} from './bim-query-types.ts';

/** The evidence label keys the catalog ships, or `null` for an unknown token. */
export function bimEvidenceKey(evidence: unknown): string | null {
  switch (evidence) {
    case 'declared': return 'bim.evidence.declared';
    case 'heuristic': return 'bim.evidence.heuristic';
    default: return null;
  }
}

/** The catalogue label for a property operator. */
export function bimOperatorKey(op: BimPropertyOp): string {
  switch (op) {
    case 'eq': return 'bim.property.op.eq';
    case 'ne': return 'bim.property.op.ne';
    case 'contains': return 'bim.property.op.contains';
  }
}

/** The catalogue label for an inferred value kind. */
export function bimValueKindKey(kind: BimValueKind): string {
  switch (kind) {
    case 'text': return 'bim.property.kind.text';
    case 'real': return 'bim.property.kind.real';
    case 'integer': return 'bim.property.kind.integer';
    case 'bool': return 'bim.property.kind.bool';
  }
}

/** A frozen empty filter (the summary's own request, and the clear target). */
export const EMPTY_BIM_FILTER: BimFilter = Object.freeze({
  categories: Object.freeze([]) as readonly string[],
  levels: Object.freeze([]) as readonly string[],
  types: Object.freeze([]) as readonly string[],
  materials: Object.freeze([]) as readonly string[],
  property: null,
  evidence: null,
});

/** An empty filter for a form's draft. */
export function emptyBimFilter(): BimFilter {
  return EMPTY_BIM_FILTER;
}

/** A plain JSON object, or `null` for anything else (arrays included). */
export function recordOf(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null;
}

/** A non-negative safe integer, or the fallback. */
export function countOf(value: unknown, fallback = 0): number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 ? value : fallback;
}

/** A finite number (the id fields are integers, but nothing is trusted to be). */
export function safeNumber(value: unknown): number | null {
  return typeof value === 'number' && Number.isFinite(value) && Number.isSafeInteger(value) ? value : null;
}

/** A trimmed non-empty string, or `null` (an empty cell is not a label). */
export function textOrNull(value: unknown): string | null {
  if (typeof value !== 'string') return null;
  const text = value.trim();
  return text.length > 0 ? text : null;
}

// --------------------------------------------------------------- inference ---

/** A whole decimal literal (the sign is part of the user's input). */
const INTEGER_RE = /^[+-]?\d+$/;

/** A decimal literal with a fraction and/or an exponent. */
const REAL_RE = /^[+-]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][+-]?\d+)?$/;

/**
 * Infer one typed value from the form's text.
 *
 * The order is deliberate: `true`/`false` (any case) first, then an integer that
 * JavaScript can represent exactly, then any other finite decimal, then text.
 * A literal too large for a safe integer is sent as a real (its numeric value is
 * still finite) rather than silently truncated; an empty or blank field answers
 * `null`, which is what makes the request's property filter invalid instead of
 * sending an empty string.
 */
export function inferBimValue(raw: unknown): BimValue | null {
  const text = typeof raw === 'string' ? raw.trim() : '';
  if (text.length === 0) return null;
  const lower = text.toLowerCase();
  if (lower === 'true') return { kind: 'bool', value: true };
  if (lower === 'false') return { kind: 'bool', value: false };
  if (INTEGER_RE.test(text)) {
    const number = Number(text);
    if (Number.isSafeInteger(number)) return { kind: 'integer', value: number === 0 ? 0 : number };
  }
  if (REAL_RE.test(text)) {
    const number = Number(text);
    if (Number.isFinite(number)) return { kind: 'real', value: number === 0 ? 0 : number };
  }
  return { kind: 'text', value: text };
}

/** A validated property value, or `null` when `kind`/`value` disagree. */
function parseBimValue(value: unknown): BimValue | null {
  const fields = recordOf(value);
  if (!fields) return null;
  const kind = fields.kind;
  const raw = fields.value;
  switch (kind) {
    case 'text':
      return typeof raw === 'string' ? { kind, value: raw } : null;
    case 'bool':
      return typeof raw === 'boolean' ? { kind, value: raw } : null;
    case 'integer':
      return typeof raw === 'number' && Number.isSafeInteger(raw) ? { kind, value: raw } : null;
    case 'real':
      return typeof raw === 'number' && Number.isFinite(raw) ? { kind, value: raw } : null;
    default:
      return null;
  }
}

// ------------------------------------------------------------ filter build ---

/** Trim, drop blanks and de-duplicate one facet selection, keeping its order. */
export function facetTerms(values: unknown): string[] {
  if (!Array.isArray(values)) return [];
  const seen = new Set<string>();
  const terms: string[] = [];
  for (const raw of values) {
    if (typeof raw !== 'string') continue;
    const key = raw.trim();
    if (key.length === 0 || seen.has(key)) continue;
    seen.add(key);
    terms.push(key);
  }
  return terms;
}

/** One property filter as the wire spells it, or `null` when unusable. */
export function parseBimPropertyFilter(value: unknown): BimPropertyFilter | null {
  const fields = recordOf(value);
  if (!fields) return null;
  const pset = textOrNull(fields.pset);
  const property = textOrNull(fields.property);
  if (!pset || !property) return null;
  const op = fields.op;
  if (op !== 'eq' && op !== 'ne' && op !== 'contains') return null;
  const typed = parseBimValue(fields.value);
  if (!typed) return null;
  return { pset, property, op, value: typed };
}

/** The property-filter draft the form holds (all strings, before inference). */
export interface BimPropertyDraft {
  readonly pset: string;
  readonly property: string;
  readonly op: BimPropertyOp;
  readonly value: string;
}

/** A blank draft. */
export const EMPTY_BIM_PROPERTY_DRAFT: BimPropertyDraft = Object.freeze({
  pset: '',
  property: '',
  op: 'eq',
  value: '',
});

/**
 * The kind the form's live tag shows and the wire will carry for one draft.
 *
 * `contains` is a **substring test**, which the host only ever answers for text
 * values ("never true for a non-text value", ADR-0042 D11), so a numeric or
 * boolean draft is sent as text under that operator. `eq`/`ne` keep the inferred
 * kind, because there a number really is compared numerically.
 */
export function bimDraftValueKind(draft: BimPropertyDraft | null | undefined): BimValueKind | null {
  const value = inferBimValue(draft?.value);
  if (!value) return null;
  return draft?.op === 'contains' && value.kind !== 'text' ? 'text' : value.kind;
}

/**
 * Build one property filter from the form's draft.
 *
 * A blank `pset`, `property` or value answers `null` (the form refuses locally;
 * no request whose only possible answer is a refusal is sent). The value's kind
 * comes from [`bimDraftValueKind`], which is also what the form shows as a small
 * "text / integer / real / bool" tag, so the tag and the wire cannot drift.
 */
export function buildBimPropertyFilter(draft: BimPropertyDraft | null | undefined): BimPropertyFilter | null {
  if (!draft) return null;
  const pset = draft.pset.trim();
  const property = draft.property.trim();
  if (!pset || !property) return null;
  const value = inferBimValue(draft.value);
  if (!value) return null;
  const op = draft.op === 'ne' || draft.op === 'contains' ? draft.op : 'eq';
  const typed: BimValue = op === 'contains' && value.kind !== 'text'
    ? { kind: 'text', value: draft.value.trim() }
    : value;
  return { pset, property, op, value: typed };
}

/** The draft a form opens with: the applied filter's own values as text. */
export function bimPropertyDraft(filter: BimPropertyFilter | null): BimPropertyDraft {
  if (!filter) return EMPTY_BIM_PROPERTY_DRAFT;
  return {
    pset: filter.pset,
    property: filter.property,
    op: filter.op,
    value: String(filter.value.value),
  };
}

/**
 * Build one command payload from the panel's filter and page.
 *
 * The property and evidence keys are **always present** (as `null` when unset):
 * the wire shape is explicit, so an omitted key is not a second spelling of
 * "no filter". Facet lists are normalised by [`facetTerms`]; an unusable
 * property filter becomes `null` rather than a half-filled term.
 */
