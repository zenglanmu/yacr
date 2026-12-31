// The properties palette's per-row editor, split out of `PropertiesPalette.tsx`
// so that file stays under the code-file ceiling. One row's editor: a read-only
// value, a select, or a text/number field (plus the colour chooser on the colour
// row). The draft/queued-write bookkeeping lives in the palette; this module owns
// only the row's own `EditEntry` shape and its markup.
import React from 'react';
import { ColorField } from './ColorChooser.tsx';
import { ENTITY_COLOR_SYMBOLS } from '../color/color-value.ts';
import type { ComposingKeyEvent } from './key-events.ts';
import type { Translator } from '../i18n.ts';
import type { PropertyRowView } from '../properties/properties-view.ts';

/** One row's local edit: the draft, the baseline it was typed against, the queued write. */
export interface EditEntry {
  readonly draft: string | null;
  readonly base: string | null;
  readonly sent: string | null;
  readonly polls: number;
  readonly error: string | null;
  readonly errorAtStart: string | null;
}

export const EMPTY_ENTRY: EditEntry = Object.freeze({
  draft: null,
  base: null,
  sent: null,
  polls: 0,
  error: null,
  errorAtStart: null,
});

/** The choices of a select-type row, in the order the host delivered them. */
function selectChoices(row: PropertyRowView, current: string, t: Translator) {
  if (row.kind === 'bool') {
    const values = ['true', 'false'];
    if (current !== '' && !values.includes(current)) values.unshift(current);
    return values.map(value => ({
      value,
      label: value === 'true'
        ? t('properties.value.true')
        : value === 'false' ? t('properties.value.false') : value,
    }));
  }
  const values = row.options.slice();
  // The host's table is the source; a stale current value is still shown
  // verbatim rather than silently snapped to a neighbouring option.
  if (current !== '' && !values.includes(current)) values.unshift(current);
  return values.map(value => ({ value, label: value }));
}

/** One row's editor: a read-only value, a select, or a text/number field. */
interface RowEditorProps {
  readonly row: PropertyRowView;
  readonly entry: EditEntry;
  readonly t: Translator;
  readonly onChange: (row: PropertyRowView, value: string) => void;
  readonly onCommit: (row: PropertyRowView) => void;
  readonly onCancel: (row: PropertyRowView) => void;
  /** A chooser pick: one value straight through the same commit path. */
  readonly onPick: (row: PropertyRowView, value: string) => void;
}

export function RowEditor({ row, entry, t, onChange, onCommit, onCancel, onPick }: RowEditorProps) {
  const id = `properties-value-${row.key}`;
  const saving = entry.sent !== null;
  const mixedTitle = row.mixed ? row.mixedHelp : null;
  const current = entry.draft !== null
    ? entry.draft
    : (row.mixed ? '' : row.rawValue ?? '');
  // The row's tooltip always carries the complete text: the mixed-scope help
  // while a mixed row is untouched, the pending hint while a write is queued,
  // and otherwise the full current value (editable cells clip a long string).
  const title = saving
    ? t('properties.edit.pending')
    : mixedTitle ?? (current !== '' ? current : undefined);

  if (row.editor === 'value') {
    return (
      <span
        className={['properties__readonly', row.mixed ? 'is-mixed' : ''].filter(Boolean).join(' ')}
        title={mixedTitle ?? row.value ?? undefined}
      >
        {row.value}
      </span>
    );
  }

  if (row.editor === 'select') {
    const choices = selectChoices(row, current, t);
    const placeholder = row.mixed && current === '' ? row.mixedText : null;
    return (
      <select
        id={id}
        className="select properties__select"
        value={current}
        disabled={saving}
        title={title}
        aria-invalid={entry.error ? true : undefined}
        onChange={event => {
          const value = event.target.value;
          // Re-selecting the mixed placeholder is not a value.
          if (row.mixed && value === '') return;
          onChange(row, value);
          onCommit(row);
        }}
      >
        {placeholder ? <option value="">{placeholder}</option> : null}
        {choices.map(choice => (
          <option key={choice.value} value={choice.value}>{choice.label}</option>
        ))}
      </select>
    );
  }

  const common = {
    id,
    className: 'properties__input',
    value: current,
    disabled: saving,
    // The mixed placeholder is the field's value until the user types a real
    // one; it is never sent, and a blur without typing stays "untouched".
    placeholder: (row.mixed && entry.draft === null ? row.mixedText : null) ?? undefined,
    title,
    autoComplete: 'off',
    spellCheck: false,
    'aria-invalid': entry.error ? true : undefined,
  };
  const keyHandler = (event: ComposingKeyEvent<HTMLInputElement>) => {
    // An IME owns its Enter (including the legacy keyCode 229): never commit a
    // half-composed value.
    if (event.isComposing || event.keyCode === 229) return;
    if (event.key === 'Escape') {
      // Drop the draft instead of letting the global Escape blur the field —
      // a blur would commit exactly what the user just asked to discard.
      event.preventDefault();
      event.stopPropagation();
      onCancel(row);
      return;
    }
    if (event.key === 'Enter') {
      event.preventDefault();
      onCommit(row);
    }
  };

  if (row.editor === 'number') {
    return (
      <input
        {...common}
        type="number"
        inputMode="numeric"
        step={1}
        min={row.range ? row.range.min : undefined}
        max={row.range ? row.range.max : undefined}
        onChange={event => onChange(row, event.target.value)}
        onBlur={() => onCommit(row)}
        onKeyDown={keyHandler}
      />
    );
  }

  const textField = (
    <input
      {...common}
      type="text"
      onChange={event => onChange(row, event.target.value)}
      onBlur={() => onCommit(row)}
      onKeyDown={keyHandler}
    />
  );

  // The colour row keeps its text field (the fallback for any syntax the grid
  // cannot say) and gains the chooser beside it: the swatch trigger opens the
  // standard indexed palette and the entity grammar's two symbolic entries. A pick
  // is one value straight through `onPick` — the same commit path Enter uses, so
  // there is one write per choice and one refusal vocabulary.
  if (row.key === 'color') {
    return (
      <ColorField
        value={current}
        label={t('properties.row.color')}
        symbols={ENTITY_COLOR_SYMBOLS}
        busy={saving}
        onPick={value => onPick(row, value)}
      >
        {textField}
      </ColorField>
    );
  }

  return textField;
}
