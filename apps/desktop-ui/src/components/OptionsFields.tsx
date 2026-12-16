// The Options dialog's row primitives, split out of `OptionsDialog.tsx` so that
// file stays under the code-file ceiling. One settings row: label column, control
// column, help line under the control; plus the two text-shaped editors, the
// "not reported" badge and the fonts-directory caution.
import React, { useState } from 'react';
import type { CSSProperties } from 'react';
import { Icon } from '../icons.tsx';
import { OPTIONS_KEYS } from '../options/options.ts';
import type { OptionField } from '../options/options.ts';
import type { Translator } from '../i18n.ts';
import {
  OPTIONS_BADGE,
  OPTIONS_FIELD,
  OPTIONS_FIELD_FOCUS,
  OPTIONS_FIELD_INVALID,
  OPTIONS_HELP,
  OPTIONS_HELP_INVALID,
  OPTIONS_LABEL,
  OPTIONS_LABEL_INVALID,
  OPTIONS_ROW,
  OPTIONS_ROW_RULE,
} from '../popup/popup-layout.ts';

export function fieldIds(field: OptionField) {
  return {
    input: `options-field-${field.id}`,
    help: `options-help-${field.id}`,
    error: `options-error-${field.id}`,
  };
}

/** The one catalog phrase a field's refusals render. */
interface FieldError {
  readonly code: string;
  readonly text: string;
}

export function describedBy(field: OptionField, error: FieldError | null) {
  const ids = fieldIds(field);
  return error ? `${ids.help} ${ids.error}` : ids.help;
}

/** The field surface with the transient focus ring and/or the invalid edge. */
function fieldStyle({ focused = false, invalid = false }: { readonly focused?: boolean; readonly invalid?: boolean } = {}) {
  const style = { ...OPTIONS_FIELD };
  style.flex = '1 1 auto';
  if (focused) Object.assign(style, OPTIONS_FIELD_FOCUS);
  if (invalid) style.borderColor = OPTIONS_FIELD_INVALID.borderColor;
  return style;
}

/**
 * One text-shaped editor. Its own focus state is what draws the ring: the
 * stylesheet's `:focus-visible` rule is keyboard-only, and a click into a field
 * must still read as focused (the text editor made the same decision).
 *
 * `maxWidth` keeps a three-digit number from stretching across the whole
 * control column: the field stays as wide as its value class needs, and a long
 * read-only path still uses every pixel.
 */
/** One text-shaped editor. */
interface DraftInputProps {
  readonly id: string;
  readonly value: string | boolean;
  readonly invalid: boolean;
  readonly disabled: boolean;
  readonly placeholder?: string;
  readonly describedBy: string;
  readonly inputMode?: 'numeric' | 'decimal' | 'text';
  /**
   * The declared granularity of a numeric field. The control stays `type="text"`
   * (a numeric input rewrites a half-typed `2.` into an empty value), so this is
   * declarative only: `"any"` says the value is a real, not a whole number.
   */
  readonly step?: number | 'any';
  readonly maxWidth?: number;
  readonly onChange: (value: string) => void;
  readonly title?: string;
}

export function DraftInput({
  id, value, invalid, disabled, placeholder, describedBy: description, inputMode, step, maxWidth, onChange, title,
}: DraftInputProps) {
  const [focused, setFocused] = useState(false);
  const style = fieldStyle({ focused, invalid });
  if (maxWidth) style.maxWidth = maxWidth;
  if (inputMode) style.fontVariantNumeric = 'tabular-nums';
  return (
    <input
      id={id}
      type="text"
      value={typeof value === 'boolean' ? String(value) : value}
      style={style}
      disabled={disabled}
      placeholder={placeholder}
      title={title}
      inputMode={inputMode}
      step={step}
      autoComplete="off"
      spellCheck={false}
      aria-invalid={invalid || undefined}
      aria-describedby={description}
      onFocus={() => setFocused(true)}
      onBlur={() => setFocused(false)}
      onChange={event => onChange(event.target.value)}
    />
  );
}

/** The choices of one select control. */
interface ChoiceControlProps {
  readonly id: string;
  readonly value: string | boolean | null | undefined;
  readonly choices: readonly string[];
  readonly labelFor: (choice: string) => string;
  readonly invalid: boolean;
  readonly disabled: boolean;
  readonly describedBy: string;
  readonly onChange: (value: string) => void;
}

/** A native select, styled with the shared `.select` surface. */
export function ChoiceControl({
  id, value, choices, labelFor, invalid, disabled, describedBy: description, onChange,
}: ChoiceControlProps) {
  const [focused, setFocused] = useState(false);
  const style: CSSProperties = {
    height: 24,
    minWidth: 0,
    maxWidth: '100%',
    paddingRight: 4,
    fontFamily: 'var(--font-ui)',
  };
  if (focused) {
    style.borderColor = OPTIONS_FIELD_FOCUS.borderColor;
    style.boxShadow = OPTIONS_FIELD_FOCUS.boxShadow;
    style.outline = 'none';
  }
  if (invalid) style.borderColor = OPTIONS_FIELD_INVALID.borderColor;
  return (
    <select
      id={id}
      className="select"
      style={style}
      value={value === null || value === undefined ? undefined : String(value)}
      disabled={disabled}
      aria-invalid={invalid || undefined}
      aria-describedby={description}
      onFocus={() => setFocused(true)}
      onBlur={() => setFocused(false)}
      onChange={event => onChange(event.target.value)}
    >
      {choices.map(choice => <option key={choice} value={choice}>{labelFor(choice)}</option>)}
    </select>
  );
}

/**
 * One settings row: label column, control column, help line under the control.
 * `children` is the editor; the row owns the copy, ids and error placement so
 * every field reads identically.
 */
/** One settings row: label column, control column, help line under the control. */
interface OptionsRowProps {
  readonly field: OptionField;
  readonly error: FieldError | null;
  readonly first: boolean;
  readonly t: Translator;
  /**
   * Copy override for the help line. The effective fonts directory uses it on a
   * carrier that cannot read local directories, where the stored help sentence
   * ("pick a directory…") would describe an affordance this carrier hides.
   */
  readonly helpKey?: string;
  readonly children: React.ReactNode;
}

export function OptionsRow({ field, error, first, t, helpKey, children }: OptionsRowProps) {
  const ids = fieldIds(field);
  const labelStyle = error ? { ...OPTIONS_LABEL, ...OPTIONS_LABEL_INVALID } : OPTIONS_LABEL;
  return (
    <div className="options-row" style={first ? OPTIONS_ROW : { ...OPTIONS_ROW, ...OPTIONS_ROW_RULE }}>
      {field.kind === 'readonly' ? (
        <span style={labelStyle}>
          {t(field.labelKey)}
        </span>
      ) : (
        <label
          htmlFor={ids.input}
          style={labelStyle}
        >
          {t(field.labelKey)}
        </label>
      )}
      <div style={{ display: 'flex', flexDirection: 'column', gap: 4, minWidth: 0 }}>
        {children}
        <p id={ids.help} style={error ? { ...OPTIONS_HELP, ...OPTIONS_HELP_INVALID } : OPTIONS_HELP}>
          {t(helpKey ?? field.helpKey)}
        </p>
        {error ? (
          <p
            id={ids.error}
            role="alert"
            className="palette__error"
            title={error.code}
            style={{ margin: 0, fontSize: 11 }}
          >
            {error.text}
          </p>
        ) : null}
      </div>
    </div>
  );
}

/** The "not reported by this build" marker next to a disabled control. */
export function MissingBadge({ t }: { readonly t: Translator }) {
  return <span style={OPTIONS_BADGE}>{t(OPTIONS_KEYS.missing)}</span>;
}

/**
 * The inline "the configured directory is missing" caution.
 *
 * A degraded path, not a failure: the host already fell back to its default, so
 * the line uses the accent caution (the same rule the GPU-fallback notice
 * follows) and never the danger red. It is a row line with `role="status"`,
 * never a modal, and it keeps the code out of the visible sentence.
 */
export function FontsDirWarning({ t }: { readonly t: Translator }) {
  return (
    <p
      role="status"
      className="options-warning"
      style={{
        display: 'flex', alignItems: 'flex-start', gap: 5, margin: 0,
        fontSize: 11, lineHeight: 1.45, color: 'var(--accent-text)',
      }}
    >
      <Icon name="alert" size={12} style={{ flex: '0 0 auto', marginTop: 1 }} />
      <span>{t('options.status.fontsDirMissing')}</span>
    </p>
  );
}
