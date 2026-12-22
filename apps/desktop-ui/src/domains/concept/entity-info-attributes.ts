// Editable "Other Attributes" rows of the Entity Info panel.
//
// Only the four display attributes the host write path accepts beyond `layer`
// are editors here: `color`, `linetype`, `lineweight` and `transparency`. Each
// selection row already carries the host's canonical, round-trippable string
// and the real option list (`linetype` from the drawing's linetype table,
// `lineweight` from the canonical millimetre list; `color` and `transparency`
// report no options and stay text fields).
//
// This module mirrors the host grammar only to check a draft before queueing a
// write and to compare a queued target with the host's echoed row: a colour can
// echo as its lowest ACI index (`#ff0000` becomes `aci:1`), a lineweight as its
// two-decimal canonical string (`1` becomes `1.00`) and symbolic names are
// case-insensitive. The host remains the authority: no value is optimistic and
// a write settles only against the host's own row, a new refusal or a
// selection/document change.
import type { Translator } from '../../i18n.ts';
import {
  ENTITY_INFO_TAG_CONFIRM_MS,
  ENTITY_INFO_TAG_CONFIRM_POLLS,
  entityInfoTagStatusError,
  entityRowValue,
} from './entity-info.ts';
import type {
  EntityInfoAttribute,
  EntityInfoTagSettlement,
  EntityInfoTagStatusSnapshot,
} from './entity-info.ts';

/** The four attribute keys this editor owns, in host row order. */
export const ENTITY_INFO_EDITABLE_ATTRIBUTE_KEYS = [
  'color', 'linetype', 'lineweight', 'transparency',
] as const;

export type EntityInfoEditableAttributeKey = (typeof ENTITY_INFO_EDITABLE_ATTRIBUTE_KEYS)[number];

/** Whether `key` is one of the four editable attribute rows. */
export function isEntityInfoEditableAttributeKey(key: string): key is EntityInfoEditableAttributeKey {
  return (ENTITY_INFO_EDITABLE_ATTRIBUTE_KEYS as readonly string[]).includes(key);
}

// The host's one ACI palette table (indices 0..=255), packed as sRGB triples.
// It is factual data from the host's palette, not an option list: the picker
// never shows it, it only recognises that `#ff0000` and `aci:1` are the same
// stored colour when the host echoes a canonical index.
const ACI_HEX = '000000ff0000ffff0000ff0000ffff0000ffff00ffffffff808080c0c0c0ff0000ff7f7fcc0000cc6666990000994c4c'
  + '7f00007f3f3f4c00004c2626ff3f00ff9f7fcc3300cc7f66992600995f4c7f1f007f4f3f4c13004c2f26ff7f00ffbf7f'
  + 'cc6600cc9966994c0099724c7f3f007f5f3f4c26004c3926ffbf00ffdf7fcc9900ccb26699720099854c7f5f007f6f3f'
  + '4c39004c4226ffff00ffff7fcccc00cccc6699990099994c7f7f007f7f3f4c4c004c4c26bfff00dfff7f99cc00b2cc66'
  + '72990085994c5f7f006f7f3f394c00424c267fff00bfff7f66cc0099cc664c990072994c3f7f005f7f3f264c00394c26'
  + '3fff009fff7f33cc007fcc662699005f994c1f7f004f7f3f134c002f4c2600ff007fff7f00cc0066cc660099004c994c'
  + '007f003f7f3f004c00264c2600ff3f7fff9f00cc3366cc7f0099264c995f007f1f3f7f4f004c13264c2f00ff7f7fffbf'
  + '00cc6666cc9900994c4c9972007f3f3f7f5f004c26264c3900ffbf7fffdf00cc9966ccb20099724c9985007f5f3f7f6f'
  + '004c39264c4200ffff7fffff00cccc66cccc0099994c9999007f7f3f7f7f004c4c264c4c00bfff7fdfff0099cc66b2cc'
  + '0072994c8599005f7f3f6f7f00394c26424c007fff7fbfff0066cc6699cc004c994c7299003f7f3f5f7f00264c26394c'
  + '003fff7f9fff0033cc667fcc0026994c5f99001f7f3f4f7f00134c262f4c0000ff7f7fff0000cc6666cc0000994c4c99'
  + '00007f3f3f7f00004c26264c3f00ff9f7fff3300cc7f66cc2600995f4c991f007f4f3f7f13004c2f264c7f00ffbf7fff'
  + '6600cc9966cc4c0099724c993f007f5f3f7f26004c39264cbf00ffdf7fff9900ccb266cc720099854c995f007f6f3f7f'
  + '39004c42264cff00ffff7fffcc00cccc66cc990099994c997f007f7f3f7f4c004c4c264cff00bfff7fdfcc0099cc66b2'
  + '990072994c857f005f7f3f6f4c00394c2642ff007fff7fbfcc0066cc669999004c994c727f003f7f3f5f4c00264c2639'
  + 'ff003fff7f9fcc0033cc667f990026994c5f7f001f7f3f4f4c00134c262f3333335b5b5b848484adadadd6d6d6ffffff';

/** The host palette's sRGB `#rrggbb` for every ACI index `0..=255`. */
export const ENTITY_INFO_ACI_COLORS: readonly string[] = Array.from(
  { length: 256 },
  (_, index) => `#${ACI_HEX.slice(index * 6, index * 6 + 6)}`,
);

/** The canonical millimetre values the host lineweight grammar accepts. */
export const ENTITY_INFO_LINEWEIGHTS_MM: readonly number[] = [
  0, 0.05, 0.09, 0.13, 0.15, 0.18, 0.2, 0.25, 0.3, 0.35, 0.4, 0.5,
  0.53, 0.6, 0.7, 0.8, 0.9, 1, 1.06, 1.2, 1.4, 1.58, 2, 2.11,
];

function asciiLower(value: string): string {
  return value.replace(/[A-Z]/g, letter => letter.toLowerCase());
}

/**
 * The stored-colour identity behind a host colour string, or `null` when the
 * string is not one the host grammar accepts.
 *
 * Symbolic `ByLayer`/`ByBlock` stay symbolic, `aci:0`/`aci:256` map to them,
 * and an ACI index or `#RRGGBB` both reduce to the palette sRGB hex. The result
 * is what the host's own canonical projection would print for that colour.
 */
export function entityInfoColorCanonical(value: string): string | null {
  if (typeof value !== 'string' || value === '') return null;
  if (/^bylayer$/i.test(value)) return 'ByLayer';
  if (/^byblock$/i.test(value)) return 'ByBlock';
  const hex = /^#([0-9a-fA-F]{6})$/.exec(value);
  if (hex !== null) return `#${hex[1].toLowerCase()}`;
  const aci = /^aci:(\d+)$/i.exec(value);
  if (aci === null) return null;
  const index = Number(aci[1]);
  if (!Number.isSafeInteger(index) || index > 256) return null;
  if (index === 0) return 'ByBlock';
  if (index === 256) return 'ByLayer';
  const rgb = ENTITY_INFO_ACI_COLORS[index];
  return typeof rgb === 'string' ? rgb : null;
}

/** The host lineweight identity: a symbolic name or a canonical millimetre value. */
export function entityInfoLineweightCanonical(value: string): string | null {
  if (typeof value !== 'string' || value === '') return null;
  const lower = asciiLower(value);
  if (lower === 'bylayer') return 'ByLayer';
  if (lower === 'byblock') return 'ByBlock';
  if (lower === 'default') return 'Default';
  // A subset of the host's float grammar: enough to accept the documented
  // decimal spellings, never hex/whitespace/underscores the host would refuse.
  if (!/^[+-]?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?$/.test(value)) return null;
  const millimetres = Number(value);
  if (!Number.isFinite(millimetres)) return null;
  const match = ENTITY_INFO_LINEWEIGHTS_MM.find(
    canonical => Math.abs(canonical - millimetres) < 1e-4,
  );
  return match === undefined ? null : match.toFixed(2);
}

/** The host transparency identity: exact symbols or an integer percent `0..=90`. */
export function entityInfoTransparencyCanonical(value: string): string | null {
  if (typeof value !== 'string' || value === '') return null;
  if (value === 'ByLayer' || value === 'ByBlock') return value;
  if (!/^\d+$/.test(value)) return null;
  const percent = Number(value);
  if (!Number.isSafeInteger(percent) || percent > 90) return null;
  return String(percent);
}

/** The host linetype identity: symbolic names and table names compare case-insensitively. */
export function entityInfoLinetypeCanonical(value: string): string | null {
  if (typeof value !== 'string' || value === '') return null;
  return asciiLower(value);
}

/** Whether the host writes `key` to the same stored value for `left` and `right`. */
export function entityInfoAttributeEquivalent(key: string, left: string, right: string): boolean {
  if (left === right) return true;
  switch (key) {
    case 'color': {
      const a = entityInfoColorCanonical(left);
      const b = entityInfoColorCanonical(right);
      return a !== null && b !== null && a === b;
    }
    case 'linetype': {
      const a = entityInfoLinetypeCanonical(left);
      const b = entityInfoLinetypeCanonical(right);
      return a !== null && b !== null && a === b;
    }
    case 'lineweight': {
      const a = entityInfoLineweightCanonical(left);
      const b = entityInfoLineweightCanonical(right);
      return a !== null && b !== null && a === b;
    }
    case 'transparency': {
      const a = entityInfoTransparencyCanonical(left);
      const b = entityInfoTransparencyCanonical(right);
      return a !== null && b !== null && a === b;
    }
    default:
      return false;
  }
}

/** Whether a host row value can be expressed by the write grammar for `key`. */
export function entityInfoAttributeValueEditable(key: string, value: string): boolean {
  if (typeof value !== 'string' || value === '') return false;
  switch (key) {
    case 'color': return entityInfoColorCanonical(value) !== null;
    case 'linetype': return entityInfoLinetypeCanonical(value) !== null;
    case 'lineweight': return entityInfoLineweightCanonical(value) !== null;
    case 'transparency': return entityInfoTransparencyCanonical(value) !== null;
    default: return false;
  }
}

/** The real option list of a row plus the current value when the cap left it out. */
export function entityInfoAttributeChoices(
  attribute: Pick<EntityInfoAttribute, 'value' | 'options'>,
): string[] {
  const choices: string[] = [];
  const seen = new Set<string>();
  for (const option of attribute.options) {
    if (typeof option !== 'string' || option === '' || seen.has(option)) continue;
    seen.add(option);
    choices.push(option);
  }
  if (attribute.value !== null && attribute.value !== '' && !seen.has(attribute.value)) {
    choices.push(attribute.value);
  }
  return choices;
}

/** How one attribute row is presented: display-only, a text field or a real option picker. */
export type EntityInfoAttributeControl = 'readonly' | 'text' | 'select';

/** One resolved attribute row. */
export interface EntityInfoAttributeField {
  readonly key: string;
  readonly control: EntityInfoAttributeControl;
  /** True only when the row exists, is unmixed, writable and its value fits the grammar. */
  readonly editable: boolean;
  readonly value: string | null;
  readonly options: readonly string[];
  /** Choices for a `select`, from the host's row options plus the real current value. */
  readonly choices: readonly string[];
  readonly titleKey: string | null;
}

function hasRealOptions(options: readonly string[]): boolean {
  return options.some(option => typeof option === 'string' && option !== '');
}

/**
 * Resolve one other-attribute row against the write grammar.
 *
 * `linetype` and `lineweight` become a picker only when the host delivered a
 * real option list; otherwise they stay a text field. `color` and `transparency`
 * stay text fields because the host grammar is free-form for them. Anything
 * else, a mixed row, an absent value, a read-only row or a value no grammar can
 * express stays display-only with a neutral title.
 */
export function entityInfoAttributeField(attribute: EntityInfoAttribute): EntityInfoAttributeField {
  const base = {
    key: attribute.key,
    value: attribute.value,
    options: attribute.options,
    choices: [] as readonly string[],
  };
  if (!isEntityInfoEditableAttributeKey(attribute.key)) {
    return {
      ...base,
      control: 'readonly',
      editable: false,
      titleKey: attribute.mixed
        ? 'concept.entity_info.mixed'
        : attribute.value === null
          ? 'concept.entity_info.unavailable'
          : null,
    };
  }
  if (attribute.mixed) {
    return { ...base, control: 'readonly', editable: false, titleKey: 'concept.entity_info.mixed' };
  }
  if (attribute.value === null) {
    return { ...base, control: 'readonly', editable: false, titleKey: 'concept.entity_info.unavailable' };
  }
  if (attribute.editable !== true || !entityInfoAttributeValueEditable(attribute.key, attribute.value)) {
    return { ...base, control: 'readonly', editable: false, titleKey: 'concept.entity_info.attr_read_only' };
  }
  const picker = attribute.key === 'linetype' || attribute.key === 'lineweight';
  if (picker && hasRealOptions(attribute.options)) {
    const choices = entityInfoAttributeChoices(attribute);
    if (choices.length > 0) {
      return { ...base, control: 'select', editable: true, choices, titleKey: null };
    }
  }
  return { ...base, control: 'text', editable: true, titleKey: null };
}

/**
 * The local grammar check for a draft: the stable `property.*` code the host
 * would refuse with, or `null` when the draft may be sent.
 *
 * A named `linetype` is checked against the delivered table options when the
 * host sent any; without a list the host's table decides. Every value still
 * travels unchanged and the host re-validates it.
 */
export function entityInfoAttributeInvalidCode(
  key: string,
  value: string,
  options: readonly string[] = [],
): string | null {
  if (typeof value !== 'string' || value === '') return 'property.invalid_value';
  switch (key) {
    case 'color':
      return entityInfoColorCanonical(value) === null ? 'property.invalid_value' : null;
    case 'linetype': {
      if (/^(?:ByLayer|ByBlock)$/i.test(value)) return null;
      const names = options.filter(option => typeof option === 'string' && option !== '');
      if (names.length === 0) return null;
      if (names.includes(value)) return null;
      const lower = asciiLower(value);
      const matches = names.filter(option => asciiLower(option) === lower);
      if (matches.length === 1) return null;
      return matches.length > 1 ? 'property.ambiguous_name' : 'property.unknown_linetype';
    }
    case 'lineweight':
      return entityInfoLineweightCanonical(value) === null ? 'property.invalid_value' : null;
    case 'transparency':
      return entityInfoTransparencyCanonical(value) === null ? 'property.invalid_value' : null;
    default:
      return null;
  }
}

/** What a draft means for one attribute row. */
export type EntityInfoAttributeCommit =
  | { readonly kind: 'skip'; readonly reason: 'read_only' | 'untouched' | 'unchanged' }
  | { readonly kind: 'invalid'; readonly code: string }
  | { readonly kind: 'send'; readonly key: string; readonly value: string };

/**
 * Whether queueing `draft` would leave the host value unchanged.
 *
 * Colour, lineweight and transparency identities are deterministic, so their
 * canonical equivalence is the answer. A linetype name is a drawing-table
 * entry: when the delivered options contain the draft verbatim as a different
 * entry, writing it is a real change even if another entry differs only by
 * case; only a unique case-insensitive resolution to the current entry is a
 * no-op.
 */
export function entityInfoAttributeUnchanged(
  field: EntityInfoAttributeField,
  draft: string,
): boolean {
  if (field.value === null) return false;
  if (draft === field.value) return true;
  if (field.key !== 'linetype') {
    return entityInfoAttributeEquivalent(field.key, draft, field.value);
  }
  if (/^(?:ByLayer|ByBlock)$/i.test(draft) && /^(?:ByLayer|ByBlock)$/i.test(field.value)) {
    return asciiLower(draft) === asciiLower(field.value);
  }
  const options = field.options.filter(option => typeof option === 'string' && option !== '');
  if (options.length === 0) return false;
  if (options.includes(draft)) return false;
  const lower = asciiLower(draft);
  const matches = options.filter(option => asciiLower(option) === lower);
  if (matches.length !== 1) return false;
  return asciiLower(field.value) === lower;
}

/**
 * Decide one draft without writing anything.
 *
 * A draft equivalent to the host's current value (the same colour spelled
 * another way, `1` for `1.00`) is skipped as unchanged; the value otherwise
 * travels verbatim, never trimmed or rewritten.
 */
export function entityInfoAttributeCommit(
  field: EntityInfoAttributeField,
  draft: unknown,
): EntityInfoAttributeCommit {
  if (!field.editable || field.value === null || field.control === 'readonly') {
    return { kind: 'skip', reason: 'read_only' };
  }
  if (draft === null || draft === undefined) return { kind: 'skip', reason: 'untouched' };
  if (typeof draft !== 'string') return { kind: 'invalid', code: 'property.invalid_value' };
  if (entityInfoAttributeUnchanged(field, draft)) {
    return { kind: 'skip', reason: 'unchanged' };
  }
  const code = entityInfoAttributeInvalidCode(field.key, draft, field.options);
  if (code !== null) return { kind: 'invalid', code };
  return { kind: 'send', key: field.key, value: draft };
}

/** One queued or confirmed attribute write's facts (kept pure for settlement tests). */
export interface EntityInfoAttributeWrite {
  readonly key: string;
  readonly target: string;
  readonly documentLabel: string | null;
  readonly selectionKey: string | null;
  readonly errorAtStart: string | null;
  readonly polls: number;
}

/** How many host status polls a queued attribute write is waited for. */
export const ENTITY_INFO_ATTR_CONFIRM_POLLS = ENTITY_INFO_TAG_CONFIRM_POLLS;

/** The wall-clock cap for a queued attribute write when status stops arriving. */
export const ENTITY_INFO_ATTR_CONFIRM_MS = ENTITY_INFO_TAG_CONFIRM_MS;

/** Whether the host echoed `value` for `key` as the target `target`. */
export function entityInfoAttributeConfirms(key: string, target: string, value: string): boolean {
  return entityInfoAttributeEquivalent(key, target, value);
}

/**
 * Settle a queued attribute write against one host status answer.
 *
 * The host's own row for `key` confirms the write when its value is the target
 * under the host's canonical spelling. A new `property.*`/`popup.*` status
 * error refuses it in the host's words, a selection/document change abandons
 * it, and a write the host never confirms is reported as unconfirmed instead
 * of being shown as success.
 */
export function entityInfoAttributeSettlement(
  write: EntityInfoAttributeWrite,
  status: EntityInfoTagStatusSnapshot,
  maxPolls: number = ENTITY_INFO_ATTR_CONFIRM_POLLS,
): EntityInfoTagSettlement {
  if (status.documentLabel !== write.documentLabel || status.selectionKey !== write.selectionKey) {
    return { kind: 'selection_changed' };
  }
  const row = status.rows.find(entry => entry.key === write.key);
  if (row !== undefined && !row.mixed) {
    const value = entityRowValue(row);
    if (value !== null && entityInfoAttributeConfirms(write.key, write.target, value)) {
      return { kind: 'confirmed' };
    }
  }
  const reason = entityInfoTagStatusError(status.error);
  if (reason !== null && reason !== write.errorAtStart) return { kind: 'refused', reason };
  if (write.polls + 1 > maxPolls) return { kind: 'unconfirmed' };
  return { kind: 'waiting' };
}

/** One failed attribute write: host refusal, local invalid draft or unconfirmed state. */
export interface EntityInfoAttributeFailure {
  readonly kind: 'host' | 'unconfirmed' | 'invalid';
  readonly key: string;
  readonly reason: string | null;
  readonly target: string | null;
}

/** The user-facing failure line for one attribute write, keeping a host reason intact. */
export function entityInfoAttributeFailureText(
  t: Translator,
  failure: EntityInfoAttributeFailure | null,
): string | null {
  if (failure === null) return null;
  if (failure.kind === 'unconfirmed') return t('concept.entity_info.attr_unconfirmed');
  if (failure.kind === 'invalid') return t('concept.entity_info.attr_invalid');
  return t('concept.entity_info.attr_write_failed', { reason: failure.reason ?? '' });
}
