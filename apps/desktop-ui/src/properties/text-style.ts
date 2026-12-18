// Text Style model (pure data, no React/DOM).
//
// The bare STYLE command opens the Text Style dialog; the typed table forms
// (`?`/LIST, NEW, RENAME, DELETE, SET <name> FONT|KEYS|ADDKEY|REMOVEKEY <value>)
// are the real host writes. Each stored style row has a name plus logical font
// resource keys, and the session `TEXTSTYLE` token (`currentProperties.textStyle`)
// names the current style. Font family/style, size and effects have no host
// field, so the dialog shows them as reference-only pending placeholders.
import { textStyleSetCommand } from '../ribbon/gallery.ts';
import type { CadStatus, CadTextStyleStatus } from '../cad/cad-status.ts';

export interface TextStyleModifyPlan {
  readonly keys: readonly string[];
  readonly errorKey: string | null;
  readonly changed: boolean;
}

const CONTROL = /[\u0000-\u001f\u007f]/;
const INVALID_KEY = /[\s,]/;

/** Whether typed text is the bare `STYLE` dialog selector. */
export function isTextStyleDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'STYLE';
}

/** The stored text styles, tolerating an older host's omission. */
export function textStyleRows(
  status: Partial<CadStatus> | null | undefined,
): readonly CadTextStyleStatus[] {
  return Array.isArray(status?.textStyles) ? status.textStyles : [];
}

/** Local validation key for a style name, or `null` when it can be sent. */
export function textStyleNameErrorKey(
  rawName: unknown,
  existingNames: readonly string[],
  allowSame: string | null = null,
): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0) return 'text_style.error.required';
  if (CONTROL.test(name) || name.includes('"')) return 'text_style.error.invalid_name';
  const lower = name.toLowerCase();
  const same = allowSame === null ? null : allowSame.trim().toLowerCase();
  for (const existing of existingNames) {
    const candidate = existing.trim().toLowerCase();
    if (candidate !== lower) continue;
    if (same !== null && candidate === same) continue;
    return 'text_style.error.duplicate';
  }
  return null;
}

/** One token for the host's quoted-token parser (names with spaces are quoted). */
export function textStyleNameToken(rawName: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0 || CONTROL.test(name) || name.includes('"')) return null;
  return /\s/.test(name) ? `"${name}"` : name;
}

/** `STYLE NEW <name> [<base>]`. */
export function textStyleNewCommand(rawName: unknown, rawBase: unknown = null): string | null {
  const name = textStyleNameToken(rawName);
  if (name === null) return null;
  if (rawBase === null || rawBase === undefined || String(rawBase).trim() === '') {
    return `STYLE NEW ${name}`;
  }
  const base = textStyleNameToken(rawBase);
  return base === null ? null : `STYLE NEW ${name} ${base}`;
}

/** `STYLE RENAME <old> <new>`. */
export function textStyleRenameCommand(rawOld: unknown, rawNew: unknown): string | null {
  const old = textStyleNameToken(rawOld);
  const next = textStyleNameToken(rawNew);
  return old === null || next === null ? null : `STYLE RENAME ${old} ${next}`;
}

/** `STYLE DELETE <name>`. */
export function textStyleDeleteCommand(rawName: unknown): string | null {
  const name = textStyleNameToken(rawName);
  return name === null ? null : `STYLE DELETE ${name}`;
}

/** Local validation key for one font resource key, or `null` when usable. */
export function textStyleKeyErrorKey(rawKey: unknown): string | null {
  const key = String(rawKey ?? '').trim();
  if (key.length === 0) return 'text_style.error.key_required';
  if (CONTROL.test(key) || INVALID_KEY.test(key)) return 'text_style.error.key_invalid';
  return null;
}

/** Normalize a draft key list (trim, drop blanks, preserve first occurrence). */
export function normalizeTextStyleKeys(keys: readonly unknown[] | null | undefined): string[] {
  const result: string[] = [];
  for (const raw of Array.isArray(keys) ? keys : []) {
    const key = String(raw ?? '').trim();
    if (key.length === 0 || result.includes(key)) continue;
    result.push(key);
  }
  return result;
}

/** The key-list changes for one selected style, or the first invalid key. */
export function textStyleModifyPlan(
  style: CadTextStyleStatus,
  keys: readonly unknown[] | null | undefined,
): TextStyleModifyPlan {
  for (const raw of Array.isArray(keys) ? keys : []) {
    const errorKey = textStyleKeyErrorKey(raw);
    if (errorKey !== null) return { keys: [], errorKey, changed: false };
  }
  const next = normalizeTextStyleKeys(keys);
  const current = normalizeTextStyleKeys(style.resourceKeys);
  const changed = next.length !== current.length || next.some((key, index) => key !== current[index]);
  return { keys: next, errorKey: null, changed };
}

/** `STYLE SET <name> KEYS <key1,key2,...>` for a changed key list. */
export function textStyleKeysCommand(
  rawName: unknown,
  keys: readonly unknown[] | null | undefined,
): string | null {
  const name = textStyleNameToken(rawName);
  if (name === null) return null;
  for (const raw of Array.isArray(keys) ? keys : []) {
    if (textStyleKeyErrorKey(raw) !== null) return null;
  }
  const normalized = normalizeTextStyleKeys(keys);
  const value = normalized.length === 0 ? '""' : normalized.join(',');
  return `STYLE SET ${name} KEYS ${value}`;
}

/** The host-projected current text style token, or `null` when not reported. */
export function textStyleCurrentName(status: Partial<CadStatus> | null | undefined): string | null {
  const value = status?.currentProperties?.textStyle;
  return typeof value === 'string' && value.trim() !== '' ? value : null;
}

/** Whether `styleName` names the host's current text style. */
export function textStyleIsCurrent(styleName: string, currentName: string | null): boolean {
  return currentName !== null && styleName.trim().toLowerCase() === currentName.trim().toLowerCase();
}

/** The style the dialog selects on open: the current one, else the first row. */
export function textStyleInitialName(
  styles: readonly CadTextStyleStatus[],
  currentName: string | null,
): string | null {
  if (currentName !== null) {
    const match = styles.find(style => textStyleIsCurrent(style.name, currentName));
    if (match) return match.name;
  }
  return styles[0]?.name ?? null;
}

/** `SETVAR TEXTSTYLE <name>`, spelled exactly like the ribbon's Text Style list. */
export function textStyleCurrentCommand(rawName: unknown): string | null {
  return textStyleSetCommand(rawName);
}

export interface TextStyleSetCurrentPlan {
  readonly command: string | null;
  readonly enabled: boolean;
  readonly reasonKey: string | null;
}

/**
 * The Set Current decision for the selected row. The host's `TEXTSTYLE` token
 * (`currentProperties.textStyle`) is the only current indicator: no optimistic
 * local flag is kept, and an absent token disables the button instead of
 * guessing. `SETVAR TEXTSTYLE <name>` validates the style table on the host.
 */
export function textStyleSetCurrentPlan(
  selectedName: string | null,
  currentName: string | null,
): TextStyleSetCurrentPlan {
  if (selectedName === null || selectedName.trim() === '') {
    return { command: null, enabled: false, reasonKey: 'text_style.set_current.no_selection' };
  }
  const command = textStyleCurrentCommand(selectedName);
  if (command === null) {
    return { command: null, enabled: false, reasonKey: 'text_style.set_current.invalid_name' };
  }
  if (currentName === null) {
    return { command, enabled: false, reasonKey: 'text_style.set_current.no_current' };
  }
  if (textStyleIsCurrent(selectedName, currentName)) {
    return { command, enabled: false, reasonKey: 'text_style.set_current.already_current' };
  }
  return { command, enabled: true, reasonKey: null };
}

export type TextStylePendingControl = 'select' | 'checkbox' | 'text';

/** One unmodelled reference field (shown disabled with `data-pending`). */
export interface TextStylePendingField {
  readonly id: string;
  readonly labelKey: string;
  readonly control: TextStylePendingControl;
  /** Reference display value of the disabled control; never written. */
  readonly reference: string | null;
  readonly referenceChecked: boolean;
  readonly pendingKey: string;
}

/** One reference grouping of pending fields (Font / Size / Effects). */
export interface TextStylePendingGroup {
  readonly id: 'font' | 'size' | 'effects';
  readonly labelKey: string;
  readonly fields: readonly TextStylePendingField[];
}

/**
 * The reference dialog's Font / Size / Effects fields in display order. Every
 * field here is not modelled by the host: the dialog renders each disabled with
 * `data-pending="true"` at the reference value and never writes it.
 */
export const TEXT_STYLE_PENDING_GROUPS: readonly TextStylePendingGroup[] = [
  {
    id: 'font',
    labelKey: 'text_style.group.font',
    fields: [
      { id: 'fontName', labelKey: 'text_style.field.font_name', control: 'select', reference: 'Arial', referenceChecked: false, pendingKey: 'text_style.pending.tip' },
      { id: 'fontStyle', labelKey: 'text_style.field.font_style', control: 'select', reference: 'Regular', referenceChecked: false, pendingKey: 'text_style.pending.tip' },
      { id: 'useBigFont', labelKey: 'text_style.field.use_big_font', control: 'checkbox', reference: null, referenceChecked: false, pendingKey: 'text_style.pending.tip' },
    ],
  },
  {
    id: 'size',
    labelKey: 'text_style.group.size',
    fields: [
      { id: 'annotative', labelKey: 'text_style.field.annotative', control: 'checkbox', reference: null, referenceChecked: false, pendingKey: 'text_style.pending.tip' },
      { id: 'matchOrientation', labelKey: 'text_style.field.match_orientation', control: 'checkbox', reference: null, referenceChecked: false, pendingKey: 'text_style.pending.tip' },
      { id: 'height', labelKey: 'text_style.field.height', control: 'text', reference: '0.0000', referenceChecked: false, pendingKey: 'text_style.pending.tip' },
    ],
  },
  {
    id: 'effects',
    labelKey: 'text_style.group.effects',
    fields: [
      { id: 'upsideDown', labelKey: 'text_style.field.upside_down', control: 'checkbox', reference: null, referenceChecked: false, pendingKey: 'text_style.pending.tip' },
      { id: 'backwards', labelKey: 'text_style.field.backwards', control: 'checkbox', reference: null, referenceChecked: false, pendingKey: 'text_style.pending.tip' },
      { id: 'vertical', labelKey: 'text_style.field.vertical', control: 'checkbox', reference: null, referenceChecked: false, pendingKey: 'text_style.pending.tip' },
      { id: 'widthFactor', labelKey: 'text_style.field.width_factor', control: 'text', reference: '1.0000', referenceChecked: false, pendingKey: 'text_style.pending.tip' },
      { id: 'obliqueAngle', labelKey: 'text_style.field.oblique_angle', control: 'text', reference: '0', referenceChecked: false, pendingKey: 'text_style.pending.tip' },
    ],
  },
];

/** The static sample text in the (unmodelled) preview box. */
export const TEXT_STYLE_PREVIEW_SAMPLE = 'AaBb123';
