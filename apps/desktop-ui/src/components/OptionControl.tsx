// The Options dialog's per-field control, split out of `OptionsDialog.tsx` so
// that file stays under the code-file ceiling. One switch over `field.kind`: the
// checkbox, the numeric/real/colour text editors, the select, the directory row
// (with its picker and caution) and the read-only well. All state stays in the
// dialog; this component is the control surface for one field.
import React from 'react';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import {
  LOCALE_CHOICES,
  OPTIONS_KEYS,
  optionsErrorView,
} from '../options/options.ts';
import type { OptionField, OptionsDraft } from '../options/options.ts';
import { POPUP_BLANK } from '../popup/popup.ts';
import {
  OPTIONS_BADGE,
  OPTIONS_CHECKBOX,
  OPTIONS_CONTROL,
  OPTIONS_FIELD_INVALID,
  OPTIONS_SWATCH,
  OPTIONS_UNIT,
  OPTIONS_WELL,
} from '../popup/popup-layout.ts';
import {
  ChoiceControl,
  DraftInput,
  FontsDirWarning,
  MissingBadge,
  describedBy,
  fieldIds,
} from './OptionsFields.tsx';

export interface OptionControlProps {
  readonly field: OptionField;
  readonly draft: OptionsDraft | null;
  /** The client-side validation codes, by field id (a stale one is cleared on edit). */
  readonly fieldErrors: Record<string, string>;
  /** Whether a directory picker can open on this carrier. */
  readonly canPick: boolean;
  /** The host's own verdict that the configured directory is missing. */
  readonly missingDir: boolean;
  /** Whether the host names any fonts directory at all. */
  readonly fontsAvailable: boolean;
  readonly onUpdate: (id: string, value: string | boolean) => void;
  readonly onBrowse: (id: string) => void;
}

export function OptionControl({
  field,
  draft,
  fieldErrors,
  canPick,
  missingDir,
  fontsAvailable,
  onUpdate: update,
  onBrowse: browse,
}: OptionControlProps) {
  const { t } = useI18n();
  const value = draft?.[field.id];
  const missing = value === null || value === undefined;
  const error = fieldErrors[field.id] ? optionsErrorView(fieldErrors[field.id], t) : null;
  const ids = fieldIds(field);
  const description = describedBy(field, error);
  switch (field.kind) {
    case 'bool':
      return (
        <span style={OPTIONS_CONTROL}>
          <input
            id={ids.input}
            type="checkbox"
            style={OPTIONS_CHECKBOX}
            checked={typeof value === 'boolean' ? value : false}
            disabled={missing}
            aria-invalid={error ? true : undefined}
            aria-describedby={description}
            onChange={event => update(field.id, event.target.checked)}
          />
          {missing ? <MissingBadge t={t} /> : null}
        </span>
      );
    case 'number':
    case 'real': {
      // One editor for both numeric kinds. The wire shape (integer vs real) and
      // the parser behind it differ; the control, its unit suffix and its row
      // do not. A `real` gets the decimal keypad hint and an `any` step.
      const decimal = field.kind === 'real';
      return (
        <span style={OPTIONS_CONTROL}>
          <DraftInput
            id={ids.input}
            value={missing ? '' : value}
            invalid={Boolean(error)}
            disabled={missing}
            placeholder={missing ? t(OPTIONS_KEYS.missing) : undefined}
            describedBy={description}
            inputMode={decimal ? 'decimal' : 'numeric'}
            step={decimal ? 'any' : undefined}
            maxWidth={120}
            onChange={next => update(field.id, next)}
          />
          <span style={OPTIONS_UNIT}>{missing ? null : t(field.unitKey)}</span>
        </span>
      );
    }
    case 'color': {
      const valid = typeof value === 'string' && /^#[0-9a-fA-F]{6}$/.test(value.trim());
      return (
        <span style={OPTIONS_CONTROL}>
          <DraftInput
            id={ids.input}
            value={missing ? '' : value}
            invalid={Boolean(error)}
            disabled={missing}
            placeholder={missing ? t(OPTIONS_KEYS.missing) : '#rrggbb'}
            describedBy={description}
            maxWidth={170}
            onChange={next => update(field.id, next)}
          />
          <span
            aria-hidden="true"
            style={{
              ...OPTIONS_SWATCH,
              background: valid ? value.trim() : 'var(--field)',
              borderColor: error ? OPTIONS_FIELD_INVALID.borderColor : 'var(--line-soft)',
            }}
          />
        </span>
      );
    }
    case 'select': {
      // A choice with catalog copy (the WGPU backend) reads exactly like the
      // language selector; a bare enum keeps its upper-case wire spelling.
      const choiceLabel: (choice: string) => string = field.choiceKeyPrefix
        ? choice => t(`${field.choiceKeyPrefix}.${choice}`)
        : choice => choice.toUpperCase();
      return (
        <span style={OPTIONS_CONTROL}>
          <ChoiceControl
            id={ids.input}
            value={value}
            choices={field.choices}
            labelFor={choiceLabel}
            invalid={Boolean(error)}
            disabled={missing}
            describedBy={description}
            onChange={next => update(field.id, next)}
          />
          {missing ? <MissingBadge t={t} /> : null}
        </span>
      );
    }
    case 'path': {
      // The saved choice, edited as plain text with two actions: the host's
      // directory picker, and "clear" (the documented empty value that puts the
      // default directory back in charge). The placeholder is the directory the
      // host is really reading, so an empty row still says what will be used.
      //
      // The row is an *editor* only where a directory picker can open. A carrier
      // that cannot read a local directory (Web, `dom-canvas`, an unrecognised
      // mode) refuses both the pick and the write, and reports no `fontsDir`, so
      // the row keeps the **disabled/missing** shape — a disabled field with the
      // "not reported" badge and no dead picker — instead of an empty editable
      // box that would write a path the carrier refuses. A stale saved choice is
      // still editable where the picker exists: picking is the fix.
      const current = typeof value === 'string' ? value : '';
      const editable = canPick;
      // The seeded effective row is the host's own answer for what is read now.
      const seeded = draft?.fontsDirEffective;
      const effective = typeof seeded === 'string' && seeded.trim().length > 0 ? seeded : null;
      return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 5, minWidth: 0 }}>
          <span style={OPTIONS_CONTROL}>
            <DraftInput
              id={ids.input}
              value={missing ? '' : current}
              invalid={Boolean(error)}
              disabled={!editable}
              placeholder={effective ?? undefined}
              describedBy={description}
              onChange={next => update(field.id, next)}
            />
            {editable ? (
              <>
                <Button icon="open" iconSize={13} onClick={() => { void browse(field.id); }}>
                  {t('options.action.browse')}
                </Button>
                <Button
                  icon="close"
                  iconSize={13}
                  disabled={current.length === 0}
                  onClick={() => update(field.id, '')}
                >
                  {t('options.action.clear')}
                </Button>
              </>
            ) : fontsAvailable ? (
              <span style={OPTIONS_BADGE}>{t(OPTIONS_KEYS.readOnly)}</span>
            ) : (
              <MissingBadge t={t} />
            )}
          </span>
          {missingDir ? <FontsDirWarning t={t} /> : null}
        </div>
      );
    }
    case 'locale':
      return (
        <span style={OPTIONS_CONTROL}>
          <ChoiceControl
            id={ids.input}
            value={value}
            choices={LOCALE_CHOICES}
            labelFor={choice => t(`options.language.${choice}`)}
            invalid={Boolean(error)}
            disabled={missing}
            describedBy={description}
            onChange={next => update(field.id, next)}
          />
        </span>
      );
    case 'readonly':
    default: {
      // An absent answer keeps the "not reported" pattern (blank well plus the
      // missing badge) instead of an empty value that could be read as a real
      // one; a reported value keeps the "read only" badge.
      const well = (
        <span style={OPTIONS_CONTROL}>
          <span
            style={{ ...OPTIONS_WELL, flex: '1 1 auto', minWidth: 0 }}
            title={missing ? t(OPTIONS_KEYS.missing) : String(value)}
          >
            {missing ? POPUP_BLANK : value}
          </span>
          {missing
            ? <MissingBadge t={t} />
            : <span style={OPTIONS_BADGE}>{t(OPTIONS_KEYS.readOnly)}</span>}
        </span>
      );
      // The effective row is the only place the missing-directory warning can
      // appear when the editable row is unavailable, so it speaks for the same
      // host fact here.
      if (field.id === 'fontsDirEffective' && missingDir) {
        return (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 5, minWidth: 0 }}>
            {well}
            <FontsDirWarning t={t} />
          </div>
        );
      }
      return well;
    }
  }
}
