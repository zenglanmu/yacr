// The staged draft: lookups, client-side validation and the write diff.
import type { Translator } from '../i18n.ts';
import { fieldVisible } from './gpu-fields.ts';
import { unitPairError } from './unit-fields.ts';
import type { OptionField } from './unit-fields.ts';
import {
  FIELD_BY_ID, HEX_COLOUR, LOCALE_CHOICES, OPTIONS_FIELDS, OPTIONS_KEYS, OPTIONS_TAB_ALIASES,
  OPTIONS_TABS, SETTINGS_ERROR,
} from './options-tables.ts';
import type { OptionTab } from './options-tables.ts';

export type SettingsSnapshot = Readonly<Record<string, unknown>>;

/** One staged control value: the draft's own text/boolean, or `null`. */
export type OptionsDraft = Record<string, string | boolean | null>;

/** One changed settings write, in table order. */
export interface SettingWrite {
  readonly field: string;
  readonly key: string;
  readonly value: string | boolean | number;
}

/** The `invoke` handle this module needs (the Tauri IPC). */
export type Invoke = (command: string, args?: Record<string, unknown>) => Promise<unknown>;

/** One field descriptor by id, or `null`. */
export function fieldById(id: string): OptionField | null {
  return FIELD_BY_ID.get(id) ?? null;
}

/** One tab descriptor by id, or `null`. */
export function tabById(id: string): OptionTab | null {
  return OPTIONS_TABS.find(tab => tab.id === id) ?? null;
}

/**
 * Resolve a requested page id to a tab this build renders.
 *
 * An exact tab id wins; then the legacy alias table (a semantic entry such as
 * `unitsFiles` that no longer names one tab); anything else is `null`, so the
 * dialog falls back to the first tab instead of rendering an empty panel.
 */
export function resolveOptionsTabId(id: string | null | undefined): string | null {
  if (typeof id !== 'string' || id.length === 0) return null;
  const mapped = OPTIONS_TAB_ALIASES[id] ?? id;
  return tabById(mapped) ? mapped : null;
}

/** The fields of one tab, in declaration order. */
export function fieldsForTab(tabId: string): OptionField[] {
  return OPTIONS_FIELDS.filter(field => field.tab === tabId);
}

/**
 * The tabs the dialog renders: tabs that own at least one field, the pending
 * shells (`system`, `modeling3d`, `profiles`) that state the unmodelled
 * boundary, plus the self-rendered tabs (`plugins`), which draw their own
 * content. A settings tab with no backend control and no pending statement is
 * dropped, never shown as an empty page.
 */
export function optionsTabs(): OptionTab[] {
  return OPTIONS_TABS.filter(
    tab => tab.selfRendered === true || tab.pending === true || fieldsForTab(tab.id).length > 0,
  );
}

/** The initial draft for a settings snapshot (string-valued text controls). */
export function draftFromSettings(
  settings: SettingsSnapshot | null | undefined,
  locale: string | null = null,
): OptionsDraft {
  const draft: OptionsDraft = {};
  for (const field of OPTIONS_FIELDS) {
    if (field.kind === 'locale') {
      draft[field.id] = typeof locale === 'string' && LOCALE_CHOICES.includes(locale) ? locale : null;
      continue;
    }
    const value = settings?.[field.wire];
    if (field.kind === 'bool') {
      draft[field.id] = typeof value === 'boolean' ? value : null;
    } else if (field.kind === 'number') {
      const number = parseIntegerText(value);
      draft[field.id] = number === null ? null : String(number);
    } else if (field.kind === 'real') {
      // Seeded under the host's own rule only (finite, `> 0`): a reported value
      // the field's typo guard dislikes still shows as what the host has, and is
      // then refused by the validator instead of being rewritten to "not
      // reported".
      const number = parseRealText(value);
      draft[field.id] = number === null ? null : String(number);
    } else if (field.kind === 'color') {
      draft[field.id] = typeof value === 'string' && HEX_COLOUR.test(value)
        ? value.trim().toLowerCase()
        : null;
    } else if (field.kind === 'select') {
      draft[field.id] = typeof value === 'string' && field.choices.includes(value) ? value : null;
    } else if (field.kind === 'path') {
      // `""` **is** the host's "no override" value, so a host that reports no
      // choice seeds the same editable empty row instead of the "not reported"
      // state: nothing is invented, the empty string is the documented unset
      // state and it is never written unless the draft actually changes.
      draft[field.id] = typeof value === 'string' ? value : '';
    } else {
      // `readonly` / `locale`: verbatim display data, `null` when absent.
      draft[field.id] = typeof value === 'string' ? value : null;
    }
  }
  return draft;
}

/** A trimmed, unsigned integer from draft text (or a number), else `null`. */
export function parseIntegerText(value: unknown): number | null {
  if (typeof value === 'number') return Number.isInteger(value) ? value : null;
  if (typeof value !== 'string') return null;
  const text = value.trim();
  if (!/^\d+$/.test(text)) return null;
  const number = Number(text);
  return Number.isSafeInteger(number) ? number : null;
}

/**
 * A trimmed decimal number from draft text (or a number), else `null`.
 *
 * This is the `real` counterpart of [`parseIntegerText`], and it mirrors the
 * host's `SNAPUNIT` rule (`snap_spacing_is_valid`: finite **and** strictly
 * positive) rather than a range of its own: `2.5`, `0.5` and `10` all parse,
 * while `0`, `-1`, `abc`, hex/`Infinity` spellings and anything non-finite are
 * `null`. Exponent spellings are accepted because the snapshot is re-seeded from
 * `String(number)`, which renders small doubles as `1e-7`.
 *
 * `range` adds the field's inclusive bounds; `validateField` passes them, the
 * draft seeder does not (the host's own snapshot is never re-judged as absent).
 */
export function parseRealText(
  value: unknown,
  range?: { readonly min: number; readonly max: number },
): number | null {
  if (typeof value === 'number') {
    if (!Number.isFinite(value) || value <= 0) return null;
    return inRange(value, range) ? value : null;
  }
  if (typeof value !== 'string') return null;
  const text = value.trim();
  // Plain decimal or decimal-with-exponent: never hex, binary, `Infinity`, `NaN`
  // or a bare sign. A trailing/leading point (`2.`, `.5`) is a real the user may
  // be typing, so it parses.
  if (!/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(text)) return null;
  const number = Number(text);
  if (!Number.isFinite(number) || number <= 0) return null;
  return inRange(number, range) ? number : null;
}

function inRange(
  number: number,
  range: { readonly min: number; readonly max: number } | undefined,
): boolean {
  return !range || (number >= range.min && number <= range.max);
}

/**
 * Validate one control value against the host's rules.
 *
 * Returns a stable error code (`settings.*`) or `null` when the value is
 * acceptable. This is a mirror, not an authority: the host validates again and
 * its refusal is what the dialog reports.
 */
export function validateField(id: string, value: unknown): string | null {
  const field = fieldById(id);
  if (!field) return SETTINGS_ERROR.unknownKey;
  switch (field.kind) {
    case 'bool':
      return typeof value === 'boolean' ? null : SETTINGS_ERROR.invalidValue;
    case 'number': {
      const number = parseIntegerText(value);
      if (number === null) return SETTINGS_ERROR.invalidValue;
      return number >= field.min && number <= field.max ? null : SETTINGS_ERROR.invalidValue;
    }
    case 'real':
      // The decimal mirror: the host's `snap_spacing_is_valid` (finite, `> 0`)
      // plus this field's declared bounds (see the `snapSpacing` descriptor).
      return parseRealText(value, field) === null ? SETTINGS_ERROR.invalidValue : null;
    case 'color':
      return typeof value === 'string' && HEX_COLOUR.test(value.trim())
        ? null
        : SETTINGS_ERROR.invalidValue;
    case 'select':
      if (typeof value === 'string' && field.choices.includes(value)) return null;
      // The host's own code for this control (the plot format has a dedicated
      // one); a plain enum mismatch is the generic invalid value.
      return field.errorCode ?? SETTINGS_ERROR.invalidValue;
    case 'path':
      // Any string is a legal path here, the empty one included (it clears the
      // override). Whether the directory exists is the host's answer, reported
      // as a warning on the row, never as a client-side refusal.
      return typeof value === 'string' ? null : SETTINGS_ERROR.invalidValue;
    case 'locale':
      return typeof value === 'string' && LOCALE_CHOICES.includes(value)
        ? null
        : SETTINGS_ERROR.invalidValue;
    case 'readonly':
      return null;
    default:
      return SETTINGS_ERROR.unknownKey;
  }
}

/**
 * Every error in the draft, keyed by field id.
 *
 * A field the host does not report (`null`) is skipped: there is nothing to
 * validate and nothing to send, and blocking Apply on it would make an older
 * host impossible to use.
 */
export function validateDraft(draft: OptionsDraft | null | undefined): Record<string, string> {
  const errors: Record<string, string> = {};
  if (!draft) return errors;
  for (const field of OPTIONS_FIELDS) {
    if (field.kind === 'readonly' || field.kind === 'locale' || !field.key) continue;
    if (!fieldVisible(field, draft)) continue;
    const value = draft[field.id];
    if (value === undefined || value === null) continue;
    const code = validateField(field.id, value);
    if (code) errors[field.id] = code;
  }
  if (unitPairError(draft)) errors.displayUnit = SETTINGS_ERROR.invalidValue;
  return errors;
}

/**
 * A comparable form of one value: the wire's canonical shape, or `null` when
 * the value is absent/not representable. Used for both diffing and the
 * "has the host caught up" check, so the two can never disagree.
 */
export function normalizeValue(id: string, value: unknown): string | boolean | number | null {
  const field = fieldById(id);
  if (!field) return null;
  switch (field.kind) {
    case 'bool':
      return typeof value === 'boolean' ? value : null;
    case 'number':
      return parseIntegerText(value);
    case 'real':
      // One canonical JSON real per value, so the diff and the settle check
      // cannot disagree (`'2.50'` and `2.5` are the same setting).
      return parseRealText(value);
    case 'color':
      return typeof value === 'string' && HEX_COLOUR.test(value.trim())
        ? value.trim().toLowerCase()
        : null;
    case 'select':
      return typeof value === 'string' && field.choices.includes(value) ? value : null;
    case 'path':
      // Surrounding whitespace is never part of a path, and the empty answer is
      // the canonical "no override" — including for a host that reports `null`.
      // Returning `''` (not `null`) is what lets the diff see "cleared" as a
      // value while an untouched empty row stays equal to its baseline.
      return typeof value === 'string' ? value.trim() : '';
    case 'locale':
      return typeof value === 'string' && LOCALE_CHOICES.includes(value) ? value : null;
    default:
      return typeof value === 'string' ? value : null;
  }
}

/**
 * The ids whose draft differs from the host snapshot (in table order).
 *
 * The language control is compared against `locale`, the dialog's current UI
 * language, because it is not a `cad_settings` key. A value that does not
 * normalise (still being typed, or unreported) is never dirty.
 */
export function dirtyFields(
  draft: OptionsDraft | null | undefined,
  settings: SettingsSnapshot | null | undefined,
  locale: string | null = null,
): string[] {
  if (!draft) return [];
  const dirty: string[] = [];
  for (const field of OPTIONS_FIELDS) {
    if (field.kind === 'readonly') continue;
    if (!fieldVisible(field, draft)) continue;
    if (field.kind === 'locale') {
      const next = normalizeValue(field.id, draft[field.id]);
      if (next !== null && locale !== null && next !== locale) dirty.push(field.id);
      continue;
    }
    const next = normalizeValue(field.id, draft[field.id]);
    const current = normalizeValue(field.id, settings?.[field.wire]);
    if (next !== null && next !== current) dirty.push(field.id);
  }
  return dirty;
}

/** The tab ids that contain at least one staged change, in first-seen order. */
export function dirtyTabs(dirtyFieldIds: readonly string[]): string[] {
  const tabs: string[] = [];
  for (const id of dirtyFieldIds) {
    const field = FIELD_BY_ID.get(id);
    if (!field) continue;
    if (!tabs.includes(field.tab)) tabs.push(field.tab);
  }
  return tabs;
}

/**
 * The `cad_set_setting` calls for a draft, one per changed settings key.
 *
 * Order is the table order (stable across sessions). Each entry carries the
 * **write** key (`crosshairSize`, not the wire field `crosshairPercent`) and a
 * typed value: boolean, integer, real or string. The language control and the
 * read-only effective fonts directory are never part of this payload.
 */
export function applyPayload(
  draft: OptionsDraft | null | undefined,
  settings: SettingsSnapshot | null | undefined,
): SettingWrite[] {
  const dirty = new Set(dirtyFields(draft, settings, null));
  const entries: SettingWrite[] = [];
  for (const field of OPTIONS_FIELDS) {
    if (field.kind === 'readonly' || field.kind === 'locale' || !field.key) continue;
    if (!dirty.has(field.id)) continue;
    const value = normalizeValue(field.id, draft?.[field.id]);
    if (value === null) continue;
    entries.push({ field: field.id, key: field.key, value });
  }
  return entries;
}

/** Whether the staged UI language differs from the running one. */
export function languageChanged(draft: OptionsDraft | null | undefined, locale: string | null): boolean {
  const next = normalizeValue('language', draft?.language);
  return next !== null && locale !== null && next !== locale;
}

/** Extract a stable `settings.*` code from an IPC failure, or the raw text. */
export function settingErrorCode(error: unknown): string {
  const text = String(error ?? '');
  const match = text.match(/settings\.[a-z_]+/);
  return match ? match[0] : text;
}

/**
 * The localized message for one error code, with the code kept separately.
 *
 * The visible text is catalog copy only (`options.error.<code>`); an unknown or
 * host-only message falls back to `options.error.generic`. The code travels
 * alongside for a `title` attribute, never into the visible sentence.
 */
export function optionsErrorView(
  code: unknown,
  t: Translator,
): { code: string; text: string } {
  const key = typeof code === 'string' ? code : '';
  const lookup = `options.error.${key}`;
  const text = t(lookup);
  if (text !== lookup) return { code: key, text };
  return { code: key, text: t(OPTIONS_KEYS.errorGeneric) };
}
