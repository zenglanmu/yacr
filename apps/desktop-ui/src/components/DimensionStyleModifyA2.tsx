// Batch A2 Modify-dialog controls: the DIMAPOST prefix/suffix pair, the
// derived Tolerances Method select and the three shared zero-suppression
// checkbox groups. Split from DimensionStyleModify.tsx for the code-size gate.
import { useI18n } from '../context.ts';
import {
  DIM_STYLE_ZERO_SUPPRESSION_OPTIONS,
  dimStyleFieldErrorKey,
} from '../properties/dimension-style.ts';
import {
  DIM_STYLE_TOLERANCE_METHOD_OPTIONS,
  dimStyleAltPostfixView,
  dimStyleApplyA2ZeroBit,
  dimStyleApplyAltPostfixPrefix,
  dimStyleApplyAltPostfixSuffix,
  dimStyleApplyToleranceMethod,
  dimStyleA2ZeroBits,
  dimStyleToleranceMethod,
} from '../properties/dimension-style-a2.ts';
import type {
  DimStyleA2ZeroField,
  DimStyleToleranceMethod,
} from '../properties/dimension-style-a2.ts';
import type { DimStyleDraft } from '../properties/dimension-style.ts';

export interface DimensionStyleModifyAltPostfixProps {
  readonly draft: DimStyleDraft;
  readonly disabled: boolean;
  readonly onDraftChange: (updater: (draft: DimStyleDraft) => DimStyleDraft) => void;
}

/** The alternate prefix/suffix pair around the `<>` `DIMAPOST` placeholder. */
export function DimensionStyleModifyAltPostfix({
  draft,
  disabled,
  onDraftChange,
}: DimensionStyleModifyAltPostfixProps) {
  const { t } = useI18n();
  const value = draft.altPost;
  const errorKey = dimStyleFieldErrorKey('altPost', value);
  const invalidClass = errorKey !== null ? 'is-invalid' : '';
  const inputId = 'dim-style-altPost';
  const view = dimStyleAltPostfixView(value);
  if (view.kind === 'custom') {
    return (
      <div className={['dim-style__postfix', invalidClass].filter(Boolean).join(' ')} data-control="altPostfix">
        <label className="dim-style__field">
          <span>{t('dim_style.postfix.custom_label')}</span>
          <input
            id={inputId}
            type="text"
            value={view.text}
            readOnly
            aria-readonly="true"
            spellCheck={false}
          />
        </label>
        <p className="dim-style__preview-note" role="status">
          {t('dim_style.alt_postfix.custom', { value: view.text })}
        </p>
      </div>
    );
  }
  return (
    <div
      className={['dim-style__postfix', invalidClass].filter(Boolean).join(' ')}
      data-control="altPostfix"
    >
      <label className="dim-style__field">
        <span>{t('dim_style.postfix.prefix')}</span>
        <input
          id={`${inputId}-prefix`}
          type="text"
          value={view.prefix}
          autoComplete="off"
          spellCheck={false}
          disabled={disabled}
          aria-invalid={errorKey !== null || undefined}
          onChange={event => onDraftChange(current =>
            dimStyleApplyAltPostfixPrefix(current, event.target.value))}
        />
      </label>
      <label className="dim-style__field">
        <span>{t('dim_style.postfix.suffix')}</span>
        <input
          id={`${inputId}-suffix`}
          type="text"
          value={view.suffix}
          autoComplete="off"
          spellCheck={false}
          disabled={disabled}
          aria-invalid={errorKey !== null || undefined}
          onChange={event => onDraftChange(current =>
            dimStyleApplyAltPostfixSuffix(current, event.target.value))}
        />
      </label>
      <p className="dim-style__preview-note dim-style__postfix-note">
        {t('dim_style.note.altPostfix')}
      </p>
    </div>
  );
}

export interface DimensionStyleModifyToleranceMethodProps {
  readonly draft: DimStyleDraft;
  readonly disabled: boolean;
  readonly onDraftChange: (updater: (draft: DimStyleDraft) => DimStyleDraft) => void;
}

/** The derived Tolerances Method select (`DIMTOL`/`DIMLIM`/negative `DIMGAP`). */
export function DimensionStyleModifyToleranceMethod({
  draft,
  disabled,
  onDraftChange,
}: DimensionStyleModifyToleranceMethodProps) {
  const { t } = useI18n();
  const method = dimStyleToleranceMethod(draft);
  return (
    <div className="dim-style__field-wrap" data-control="toleranceMethod">
      <label className="dim-style__field">
        <span>{t('dim_style.tolerance_method.label')}</span>
        <select
          id="dim-style-toleranceMethod"
          value={method}
          disabled={disabled}
          onChange={event => {
            const next = event.target.value as DimStyleToleranceMethod;
            if (next === 'custom') return;
            onDraftChange(current => dimStyleApplyToleranceMethod(current, next));
          }}
        >
          {method === 'custom' ? (
            <option value="custom">{t('dim_style.tolerance_method.custom')}</option>
          ) : null}
          {DIM_STYLE_TOLERANCE_METHOD_OPTIONS.map(option => (
            <option key={option.value} value={option.value}>{t(option.labelKey)}</option>
          ))}
        </select>
      </label>
      <p className="dim-style__preview-note">{t('dim_style.note.toleranceMethod')}</p>
    </div>
  );
}

export interface DimensionStyleModifyZeroGroupProps {
  readonly field: DimStyleA2ZeroField;
  readonly draft: DimStyleDraft;
  readonly disabled: boolean;
  readonly ariaLabelKey: string;
  readonly noteKey: string;
  readonly onDraftChange: (updater: (draft: DimStyleDraft) => DimStyleDraft) => void;
}

/** The four official zero-suppression checkboxes mapped onto one shared bit field. */
export function DimensionStyleModifyZeroGroup({
  field,
  draft,
  disabled,
  ariaLabelKey,
  noteKey,
  onDraftChange,
}: DimensionStyleModifyZeroGroupProps) {
  const { t } = useI18n();
  const bits = dimStyleA2ZeroBits(draft, field);
  return (
    <div
      className="dim-style__radio-group"
      role="group"
      aria-label={t(ariaLabelKey)}
      data-control={field}
    >
      <div className="dim-style__check-grid">
        {DIM_STYLE_ZERO_SUPPRESSION_OPTIONS.map(option => (
          <label key={option.bit} className="dim-style__check">
            <input
              type="checkbox"
              id={`dim-style-${field}-${option.bit}`}
              checked={bits[option.bit]}
              disabled={disabled}
              onChange={event => onDraftChange(current =>
                dimStyleApplyA2ZeroBit(current, field, option.bit, event.target.checked))}
            />
            <span>{t(option.labelKey)}</span>
          </label>
        ))}
      </div>
      <p className="dim-style__preview-note">{t(noteKey)}</p>
    </div>
  );
}
