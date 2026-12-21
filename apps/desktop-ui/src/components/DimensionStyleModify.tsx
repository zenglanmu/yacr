// Modify Dimension Style: official seven-tab form. Each tab follows the
// official group order; stored host fields stay editable, unmodeled official
// fields render disabled with `data-pending="true"` and a visible note.
import React, { useRef, useState } from 'react';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import type { CadDimStyleStatus } from '../cad/cad-status.ts';
import {
  DIM_STYLE_PREVIEW_FIELDS,
  DIM_STYLE_TEXT_VERTICAL_OPTIONS,
  DIM_STYLE_UNIT_FORMAT_OPTIONS,
  DIM_STYLE_ZERO_SUPPRESSION_OPTIONS,
  dimStyleApplyCenterMarkKind,
  dimStyleApplyFitOption,
  dimStyleApplyLayoutOnly,
  dimStyleApplyPostfixPrefix,
  dimStyleApplyPostfixSuffix,
  dimStyleApplyTextAlignment,
  dimStyleApplyTextFrame,
  dimStyleApplyZeroSuppressionBit,
  dimStyleCenterMarkKind,
  dimStyleFieldErrorKey,
  dimStyleFieldInputMode,
  dimStyleFieldKind,
  dimStyleFieldLabelKey,
  dimStyleFitOption,
  dimStyleLayoutOnly,
  dimStylePostfixView,
  dimStyleTextAlignment,
  dimStyleTextFrame,
  dimStyleZeroSuppressionBits,
} from '../properties/dimension-style.ts';
import type {
  DimStyleCenterMarkKind,
  DimStyleDraft,
  DimStyleField,
  DimStyleFitOption,
  DimStyleModifyPlan,
  DimStyleTextAlignment,
} from '../properties/dimension-style.ts';
import {
  DIM_STYLE_ANGULAR_ZERO_SUPPRESSION_OPTIONS,
  DIM_STYLE_TEXT_FILL_OPTIONS,
  DIM_STYLE_TEXT_PLACEMENT_OPTIONS,
  dimStyleAngularZeroSuppressionBits,
  dimStyleApplyAngularZeroSuppressionBit,
  dimStyleApplyTextPlacement,
  dimStyleTextFillColorEnabled,
  dimStyleTextPlacement,
} from '../properties/dimension-style-a1.ts';
import {
  DIM_STYLE_TABS,
  dimStyleTabLayout,
  dimStyleTabPending,
} from '../properties/dimension-style-layout.ts';
import {
  dimStyleDisabledBy,
  dimStyleToleranceMethod,
} from '../properties/dimension-style-a2.ts';
import type { DimStyleDisabledReason } from '../properties/dimension-style-a2.ts';
import {
  DimensionStyleModifyAltPostfix,
  DimensionStyleModifyToleranceMethod,
  DimensionStyleModifyZeroGroup,
} from './DimensionStyleModifyA2.tsx';
import type {
  DimStyleFieldEntry,
  DimStyleLayoutEntry,
  DimStylePendingEntry,
  DimStyleTabId,
} from '../properties/dimension-style-layout.ts';

export interface DimensionStyleModifyProps {
  readonly style: CadDimStyleStatus;
  readonly draft: DimStyleDraft;
  readonly plan: DimStyleModifyPlan;
  readonly textStyleOptions: readonly string[];
  readonly linetypeOptions: readonly string[];
  readonly lineweightOptions: readonly string[];
  readonly blockOptions: readonly string[];
  readonly disabled: boolean;
  readonly busy: boolean;
  readonly canReset: boolean;
  readonly error: string | null;
  readonly onDraftChange: (updater: (draft: DimStyleDraft) => DimStyleDraft) => void;
  readonly onOpenTextStyle: () => void;
  readonly onOk: () => void;
  readonly onCancel: () => void;
  readonly onReset: () => void;
}

const CENTER_MARK_OPTIONS: readonly { readonly value: DimStyleCenterMarkKind; readonly labelKey: string }[] = [
  { value: 'none', labelKey: 'dim_style.center_mark.none' },
  { value: 'mark', labelKey: 'dim_style.center_mark.mark' },
  { value: 'line', labelKey: 'dim_style.center_mark.line' },
];

const ALIGNMENT_OPTIONS: readonly { readonly value: Exclude<DimStyleTextAlignment, 'mixed'>; readonly labelKey: string }[] = [
  { value: 'horizontal', labelKey: 'dim_style.alignment.horizontal' },
  { value: 'aligned', labelKey: 'dim_style.alignment.aligned' },
  { value: 'iso', labelKey: 'dim_style.alignment.iso' },
];

const FIT_OPTION_OPTIONS: readonly { readonly value: Exclude<DimStyleFitOption, 'custom'>; readonly labelKey: string }[] = [
  { value: 'either', labelKey: 'dim_style.fit_options.either' },
  { value: 'arrows', labelKey: 'dim_style.fit_options.arrows' },
  { value: 'text', labelKey: 'dim_style.fit_options.text' },
  { value: 'both', labelKey: 'dim_style.fit_options.both' },
  { value: 'between', labelKey: 'dim_style.fit_options.between' },
];

export function DimensionStyleModify({
  style,
  draft,
  plan,
  textStyleOptions,
  linetypeOptions,
  lineweightOptions,
  blockOptions,
  disabled,
  busy,
  canReset,
  error,
  onDraftChange,
  onOpenTextStyle,
  onOk,
  onCancel,
  onReset,
}: DimensionStyleModifyProps) {
  const { t } = useI18n();
  const [activeTab, setActiveTab] = useState<DimStyleTabId>('lines');
  const tabRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const layout = dimStyleTabLayout(activeTab);
  const groups = layout?.groups ?? [];
  const pending = dimStyleTabPending(activeTab);

  function setField(field: DimStyleField, value: string) {
    onDraftChange(current => {
      // Symmetrical tolerance keeps the lower value equal to the upper one so
      // the stored DIMTOL/DIMLIM/DIMTP/DIMTM pair stays in the Symmetrical state.
      if (field === 'toleranceUpper' && dimStyleToleranceMethod(current) === 'symmetrical') {
        return { ...current, toleranceUpper: value, toleranceLower: value };
      }
      return { ...current, [field]: value };
    });
  }

  function conditionDisabled(condition: DimStyleDisabledReason | undefined): boolean {
    return disabled || (condition !== undefined && dimStyleDisabledBy(condition, draft));
  }

  function onTabKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, index: number) {
    const count = DIM_STYLE_TABS.length;
    let next = -1;
    if (event.key === 'ArrowRight') next = (index + 1) % count;
    else if (event.key === 'ArrowLeft') next = (index - 1 + count) % count;
    else if (event.key === 'Home') next = 0;
    else if (event.key === 'End') next = count - 1;
    if (next < 0) return;
    event.preventDefault();
    setActiveTab(DIM_STYLE_TABS[next].id);
    tabRefs.current[next]?.focus?.({ preventScroll: true });
  }

  function renderPending(entry: DimStylePendingEntry, index: number): React.ReactNode {
    const label = t(entry.labelKey);
    const badge = <span className="dim-style__pending-tag">{t('dim_style.pending_badge')}</span>;
    const key = `${entry.id}-${index}`;
    if (entry.control === 'checkbox') {
      return (
        <label key={key} className="dim-style__check dim-style__pending" data-pending="true" title={t('dim_style.pending_tip')}>
          <input type="checkbox" defaultChecked={false} disabled data-pending="true" />
          <span>{label}</span>{badge}
        </label>
      );
    }
    if (entry.control === 'select') {
      return (
        <label key={key} className="dim-style__field dim-style__pending" data-pending="true" title={t('dim_style.pending_tip')}>
          <span>{label}{badge}</span>
          <select defaultValue="" disabled data-pending="true" aria-label={label}>
            <option value="">{entry.reference ?? t('dim_style.pending_badge')}</option>
          </select>
        </label>
      );
    }
    if (entry.control === 'radio-group' || entry.control === 'radio') {
      const options = entry.options ?? [];
      return (
        <div
          key={key}
          className="dim-style__radio-group dim-style__pending"
          role="radiogroup"
          aria-label={label}
          data-pending="true"
          title={t('dim_style.pending_tip')}
        >
          <span className="dim-style__sub-label">{label}{badge}</span>
          {options.length === 0 ? (
            <label className="dim-style__radio">
              <input type="radio" name={`dim-style-pending-${entry.id}`} defaultChecked={false} disabled data-pending="true" />
              <span>{t('dim_style.pending_badge')}</span>
            </label>
          ) : options.map(option => (
            <label key={option.labelKey} className="dim-style__radio">
              <input type="radio" name={`dim-style-pending-${entry.id}`} defaultChecked={false} disabled data-pending="true" />
              <span>{t(option.labelKey)}</span>
            </label>
          ))}
        </div>
      );
    }
    return (
      <label key={key} className="dim-style__field dim-style__pending" data-pending="true" title={t('dim_style.pending_tip')}>
        <span>{label}{badge}</span>
        <input
          type="text"
          defaultValue={entry.reference ?? ''}
          placeholder={t('dim_style.pending_badge')}
          disabled
          data-pending="true"
          aria-label={label}
        />
      </label>
    );
  }

  function renderFieldControl(entry: DimStyleFieldEntry, fieldDisabled: boolean): React.ReactNode {
    const field = entry.field;
    const labelKey = entry.labelKey ?? dimStyleFieldLabelKey(field);
    const value = draft[field];
    const errorKey = dimStyleFieldErrorKey(field, value);
    const kind = dimStyleFieldKind(field);
    const inputId = `dim-style-${field}`;
    const invalidClass = errorKey !== null ? 'is-invalid' : '';
    if (entry.control === 'postfix') {
      const view = dimStylePostfixView(value);
      if (view.kind === 'custom') {
        return (
          <div key={field} className="dim-style__postfix" data-control="postfix">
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
              {t('dim_style.postfix.custom', { value: view.text })}
            </p>
          </div>
        );
      }
      return (
        <div
          key={field}
          className={['dim-style__postfix', invalidClass].filter(Boolean).join(' ')}
          data-control="postfix"
        >
          <label className="dim-style__field">
            <span>{t('dim_style.postfix.prefix')}</span>
            <input
              id={`${inputId}-prefix`}
              type="text"
              value={view.prefix}
              autoComplete="off"
              spellCheck={false}
              disabled={fieldDisabled}
              aria-invalid={errorKey !== null || undefined}
              onChange={event => onDraftChange(current =>
                dimStyleApplyPostfixPrefix(current, event.target.value))}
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
              disabled={fieldDisabled}
              aria-invalid={errorKey !== null || undefined}
              onChange={event => onDraftChange(current =>
                dimStyleApplyPostfixSuffix(current, event.target.value))}
            />
          </label>
          <p className="dim-style__preview-note dim-style__postfix-note">
            {t('dim_style.postfix.note')}
          </p>
        </div>
      );
    }
    if (entry.control === 'select') {
      const choices = selectChoices(entry, value);
      return (
        <label key={field} className={['dim-style__field', invalidClass].filter(Boolean).join(' ')}>
          <span>{t(labelKey)}</span>
          <select
            id={inputId}
            value={value}
            disabled={fieldDisabled}
            onChange={event => setField(field, event.target.value)}
          >
            {choices.map(choice => (
              <option key={choice.value} value={choice.value}>{choice.label}</option>
            ))}
          </select>
        </label>
      );
    }
    if (kind === 'boolean') {
      return (
        <label key={field} className={['dim-style__check', invalidClass].filter(Boolean).join(' ')}>
          <input
            id={inputId}
            type="checkbox"
            checked={value === 'true'}
            disabled={fieldDisabled}
            onChange={event => setField(field, event.target.checked ? 'true' : 'false')}
          />
          <span>{t(labelKey)}</span>
        </label>
      );
    }
    if (field === 'textVertical') {
      return (
        <label key={field} className={['dim-style__field', invalidClass].filter(Boolean).join(' ')}>
          <span>{t(labelKey)}</span>
          <select
            id={inputId}
            value={value}
            disabled={fieldDisabled}
            onChange={event => setField(field, event.target.value)}
          >
            {DIM_STYLE_TEXT_VERTICAL_OPTIONS.map(option => (
              <option key={option} value={option}>{t(`dim_style.text_vertical.${option}`)}</option>
            ))}
          </select>
        </label>
      );
    }
    if (field === 'textStyleName') {
      return (
        <div key={field} className="dim-style__field-row">
          <label className={['dim-style__field', invalidClass].filter(Boolean).join(' ')}>
            <span>{t(labelKey)}</span>
            <select
              id={inputId}
              value={value}
              disabled={fieldDisabled}
              onChange={event => setField(field, event.target.value)}
            >
              {textStyleOptions.map(name => (
                <option key={name} value={name}>{name}</option>
              ))}
            </select>
          </label>
          <Button
            type="button"
            size="xs"
            disabled={fieldDisabled}
            aria-label={t('dim_style.text_style_browse')}
            title={t('dim_style.text_style_browse_title')}
            onClick={onOpenTextStyle}
          >
            ...
          </Button>
        </div>
      );
    }
    if (entry.control === 'unitFormat' && field === 'linearUnitFormat') {
      const options = DIM_STYLE_UNIT_FORMAT_OPTIONS.includes(value)
        ? DIM_STYLE_UNIT_FORMAT_OPTIONS
        : [...DIM_STYLE_UNIT_FORMAT_OPTIONS, value];
      return (
        <label key={field} className={['dim-style__field', invalidClass].filter(Boolean).join(' ')}>
          <span>{t(labelKey)}</span>
          <select
            id={inputId}
            value={value}
            disabled={fieldDisabled}
            onChange={event => setField(field, event.target.value)}
          >
            {options.map(option => (
              <option key={option} value={option}>
                {DIM_STYLE_UNIT_FORMAT_OPTIONS.includes(option)
                  ? t(`dim_style.unit_format.${option}`)
                  : t('dim_style.unit_format.custom', { value: option })}
              </option>
            ))}
          </select>
        </label>
      );
    }
    return (
      <label key={field} className={['dim-style__field', invalidClass].filter(Boolean).join(' ')}>
        <span>{t(labelKey)}</span>
        <input
          id={inputId}
          type="text"
          inputMode={dimStyleFieldInputMode(field)}
          value={value}
          autoComplete="off"
          spellCheck={false}
          disabled={fieldDisabled}
          aria-invalid={errorKey !== null || undefined}
          onChange={event => setField(field, event.target.value)}
        />
      </label>
    );
  }

  function renderField(entry: DimStyleFieldEntry): React.ReactNode {
    const control = renderFieldControl(entry, conditionDisabled(entry.disabledWhen));
    if (entry.noteKey === undefined) return control;
    return (
      <div key={entry.field} className="dim-style__field-wrap" data-mapping-note={entry.field}>
        {control}
        <p className="dim-style__preview-note">{t(entry.noteKey)}</p>
      </div>
    );
  }

  /**
   * One `select` control's choices. The stored value is always representable:
   * a value outside the drawing list (or outside the labeled fixed set) is
   * appended as a custom entry instead of being silently snapped.
   */
  function selectChoices(
    entry: DimStyleFieldEntry,
    value: string,
  ): Array<{ readonly value: string; readonly label: string }> {
    if (entry.options !== undefined || entry.optionSource === 'fixed') {
      const choices = (entry.options ?? []).map(option => ({
        value: option.value,
        label: t(option.labelKey),
      }));
      if (value !== '' && !choices.some(choice => choice.value === value)) {
        choices.push({ value, label: t('dim_style.option.custom', { value }) });
      }
      return choices;
    }
    const source = entry.optionSource === 'linetype'
      ? linetypeOptions
      : entry.optionSource === 'lineweight' ? lineweightOptions : blockOptions;
    const choices: Array<{ value: string; label: string }> = source.map(name => ({ value: name, label: name }));
    if (entry.optionSource === 'block') {
      choices.unshift({ value: '', label: t('dim_style.arrow.default') });
    }
    if (value !== '' && !source.includes(value)) {
      choices.push({ value, label: t('dim_style.option.custom', { value }) });
    }
    return choices;
  }

  function renderCenterMarkType(): React.ReactNode {
    const current = dimStyleCenterMarkKind(draft);
    return (
      <div
        className="dim-style__radio-group"
        role="radiogroup"
        aria-label={t('dim_style.center_mark.type')}
        data-control="centerMarkType"
      >
        <span className="dim-style__sub-label">{t('dim_style.center_mark.type')}</span>
        {CENTER_MARK_OPTIONS.map(option => (
          <label key={option.value} className="dim-style__radio">
            <input
              type="radio"
              name="dim-style-center-mark-type"
              id={`dim-style-centerMarkType-${option.value}`}
              checked={current === option.value}
              disabled={disabled}
              onChange={() => onDraftChange(value => dimStyleApplyCenterMarkKind(value, option.value))}
            />
            <span>{t(option.labelKey)}</span>
          </label>
        ))}
        <span className="dim-style__preview-note">{t('dim_style.center_mark.note')}</span>
      </div>
    );
  }

  function renderTextAlignment(): React.ReactNode {
    const current = dimStyleTextAlignment(draft);
    return (
      <div
        className="dim-style__radio-group"
        role="radiogroup"
        aria-label={t('dim_style.group.text_alignment')}
        data-control="textAlignment"
      >
        {ALIGNMENT_OPTIONS.map(option => (
          <label key={option.value} className="dim-style__radio">
            <input
              type="radio"
              name="dim-style-text-alignment"
              id={`dim-style-alignment-${option.value}`}
              checked={current === option.value}
              disabled={disabled}
              onChange={() => onDraftChange(value => dimStyleApplyTextAlignment(value, option.value))}
            />
            <span>{t(option.labelKey)}</span>
          </label>
        ))}
        {current === 'mixed' ? (
          <span className="dim-style__preview-note">{t('dim_style.alignment.mixed')}</span>
        ) : null}
      </div>
    );
  }

  function renderFitOptions(): React.ReactNode {
    const current = dimStyleFitOption(draft);
    return (
      <div
        className="dim-style__radio-group"
        role="radiogroup"
        aria-label={t('dim_style.group.fit_options')}
        data-control="fitOptions"
      >
        {FIT_OPTION_OPTIONS.map(option => (
          <label key={option.value} className="dim-style__radio">
            <input
              type="radio"
              name="dim-style-fit-option"
              id={`dim-style-fit-${option.value}`}
              checked={current === option.value}
              disabled={disabled}
              onChange={() => onDraftChange(value => dimStyleApplyFitOption(value, option.value))}
            />
            <span>{t(option.labelKey)}</span>
          </label>
        ))}
        {current === 'custom' ? (
          <span className="dim-style__preview-note">{t('dim_style.fit_options.custom')}</span>
        ) : null}
      </div>
    );
  }

  function renderZeroSuppression(): React.ReactNode {
    const bits = dimStyleZeroSuppressionBits(draft);
    return (
      <div
        className="dim-style__radio-group"
        role="group"
        aria-label={t('dim_style.group.zero_suppression')}
        data-control="zeroSuppression"
      >
        <div className="dim-style__check-grid">
          {DIM_STYLE_ZERO_SUPPRESSION_OPTIONS.map(option => (
            <label key={option.bit} className="dim-style__check">
              <input
                type="checkbox"
                id={`dim-style-zero-${option.bit}`}
                checked={bits[option.bit]}
                disabled={disabled}
                onChange={event => onDraftChange(current =>
                  dimStyleApplyZeroSuppressionBit(current, option.bit, event.target.checked))}
              />
              <span>{t(option.labelKey)}</span>
            </label>
          ))}
        </div>
      </div>
    );
  }

  function renderTextFrame(): React.ReactNode {
    return (
      <label className="dim-style__check" data-control="textFrame">
        <input
          type="checkbox"
          id="dim-style-textFrame"
          checked={dimStyleTextFrame(draft)}
          disabled={disabled}
          onChange={event => onDraftChange(current =>
            dimStyleApplyTextFrame(current, event.target.checked))}
        />
        <span>{t('dim_style.frame_text')}</span>
      </label>
    );
  }

  function renderLayoutFactor(): React.ReactNode {
    return (
      <label className="dim-style__check" data-control="layoutFactor">
        <input
          type="checkbox"
          id="dim-style-layoutOnly"
          checked={dimStyleLayoutOnly(draft)}
          disabled={disabled}
          onChange={event => onDraftChange(current =>
            dimStyleApplyLayoutOnly(current, event.target.checked))}
        />
        <span>{t('dim_style.layout_only')}</span>
      </label>
    );
  }

  function renderTextFill(): React.ReactNode {
    const mode = String(draft.textFill ?? '0');
    const colorError = dimStyleFieldErrorKey('textFillColor', draft.textFillColor);
    const colorEnabled = dimStyleTextFillColorEnabled(draft);
    const modeKnown = DIM_STYLE_TEXT_FILL_OPTIONS.some(option => option.value === mode);
    return (
      <div className="dim-style__text-fill" data-control="textFill">
        <div className="dim-style__text-fill-row">
          <label className="dim-style__field">
            <span>{t('dim_style.fill.label')}</span>
            <select
              id="dim-style-textFill"
              value={mode}
              disabled={disabled}
              onChange={event => setField('textFill', event.target.value)}
            >
              {DIM_STYLE_TEXT_FILL_OPTIONS.map(option => (
                <option key={option.value} value={option.value}>{t(option.labelKey)}</option>
              ))}
              {modeKnown ? null : (
                <option value={mode}>{t('dim_style.option.custom', { value: mode })}</option>
              )}
            </select>
          </label>
          <label className={['dim-style__field', colorError !== null ? 'is-invalid' : ''].filter(Boolean).join(' ')}>
            <span>{t('dim_style.fill.color_label')}</span>
            <input
              id="dim-style-textFillColor"
              type="text"
              inputMode="numeric"
              value={draft.textFillColor}
              autoComplete="off"
              spellCheck={false}
              disabled={disabled || !colorEnabled}
              aria-invalid={colorError !== null || undefined}
              onChange={event => setField('textFillColor', event.target.value)}
            />
          </label>
        </div>
        <p className="dim-style__preview-note">{t('dim_style.note.textFill')}</p>
      </div>
    );
  }

  function renderTextPlacement(): React.ReactNode {
    const current = dimStyleTextPlacement(draft);
    return (
      <div
        className="dim-style__radio-group"
        role="radiogroup"
        aria-label={t('dim_style.field.textMove')}
        data-control="textPlacement"
      >
        {DIM_STYLE_TEXT_PLACEMENT_OPTIONS.map(option => (
          <label key={option.value} className="dim-style__radio">
            <input
              type="radio"
              name="dim-style-text-placement"
              id={`dim-style-textPlacement-${option.value}`}
              checked={current === option.value}
              disabled={disabled}
              onChange={() => onDraftChange(value => dimStyleApplyTextPlacement(value, option.value))}
            />
            <span>{t(option.labelKey)}</span>
          </label>
        ))}
        {current === 'custom' ? (
          <span className="dim-style__preview-note">{t('dim_style.text_placement.custom')}</span>
        ) : null}
        <p className="dim-style__preview-note">{t('dim_style.note.textPlacement')}</p>
      </div>
    );
  }

  function renderAngularZeroSuppression(): React.ReactNode {
    const bits = dimStyleAngularZeroSuppressionBits(draft);
    return (
      <div
        className="dim-style__radio-group"
        role="group"
        aria-label={t('dim_style.group.zero_suppression')}
        data-control="angularZeroSuppression"
      >
        <div className="dim-style__check-grid">
          {DIM_STYLE_ANGULAR_ZERO_SUPPRESSION_OPTIONS.map(option => (
            <label key={option.bit} className="dim-style__check">
              <input
                type="checkbox"
                id={`dim-style-angular-zero-${option.bit}`}
                checked={bits[option.bit]}
                disabled={disabled}
                onChange={event => onDraftChange(current =>
                  dimStyleApplyAngularZeroSuppressionBit(current, option.bit, event.target.checked))}
              />
              <span>{t(option.labelKey)}</span>
            </label>
          ))}
        </div>
        <p className="dim-style__preview-note">{t('dim_style.note.angularUnits')}</p>
      </div>
    );
  }

  function renderEntry(entry: DimStyleLayoutEntry, index: number): React.ReactNode {
    if (entry.kind === 'pending') return renderPending(entry, index);
    if (entry.kind === 'field') return renderField(entry);
    if (entry.kind === 'centerMarkType') return <React.Fragment key="centerMarkType">{renderCenterMarkType()}</React.Fragment>;
    if (entry.kind === 'textAlignment') return <React.Fragment key="textAlignment">{renderTextAlignment()}</React.Fragment>;
    if (entry.kind === 'fitOptions') return <React.Fragment key="fitOptions">{renderFitOptions()}</React.Fragment>;
    if (entry.kind === 'zeroSuppression') return <React.Fragment key="zeroSuppression">{renderZeroSuppression()}</React.Fragment>;
    if (entry.kind === 'textFrame') return <React.Fragment key="textFrame">{renderTextFrame()}</React.Fragment>;
    if (entry.kind === 'layoutFactor') return <React.Fragment key="layoutFactor">{renderLayoutFactor()}</React.Fragment>;
    if (entry.kind === 'textFill') return <React.Fragment key="textFill">{renderTextFill()}</React.Fragment>;
    if (entry.kind === 'textPlacement') return <React.Fragment key="textPlacement">{renderTextPlacement()}</React.Fragment>;
    if (entry.kind === 'angularZeroSuppression') {
      return <React.Fragment key="angularZeroSuppression">{renderAngularZeroSuppression()}</React.Fragment>;
    }
    if (entry.kind === 'altPostfix') {
      return (
        <React.Fragment key="altPostfix">
          <DimensionStyleModifyAltPostfix
            draft={draft}
            disabled={conditionDisabled(entry.disabledWhen)}
            onDraftChange={onDraftChange}
          />
        </React.Fragment>
      );
    }
    if (entry.kind === 'toleranceMethod') {
      return (
        <React.Fragment key="toleranceMethod">
          <DimensionStyleModifyToleranceMethod
            draft={draft}
            disabled={disabled}
            onDraftChange={onDraftChange}
          />
        </React.Fragment>
      );
    }
    if (entry.kind === 'altZeroSuppression'
      || entry.kind === 'toleranceZeroSuppression'
      || entry.kind === 'altToleranceZeroSuppression') {
      return (
        <React.Fragment key={entry.kind}>
          <DimensionStyleModifyZeroGroup
            field={entry.kind}
            draft={draft}
            disabled={conditionDisabled(entry.disabledWhen)}
            ariaLabelKey="dim_style.group.zero_suppression"
            noteKey={entry.noteKey ?? 'dim_style.note.altZero'}
            onDraftChange={onDraftChange}
          />
        </React.Fragment>
      );
    }
    return null;
  }

  return (
    <form
      className="dim-style__modify"
      aria-label={t('dim_style.modify_title', { name: style.name })}
      onSubmit={event => { event.preventDefault(); onOk(); }}
    >
      <div className="dim-style__tabs" role="tablist" aria-label={t('dim_style.tabs_label')}>
        {DIM_STYLE_TABS.map((tab, index) => {
          const selected = tab.id === activeTab;
          return (
            <button
              key={tab.id}
              ref={node => { tabRefs.current[index] = node; }}
              type="button"
              role="tab"
              id={`dim-style-tab-${tab.id}`}
              aria-selected={selected}
              aria-controls="dim-style-tabpanel"
              tabIndex={selected ? 0 : -1}
              className={['dim-style__tab', selected ? 'is-active' : ''].filter(Boolean).join(' ')}
              data-tab={tab.id}
              disabled={disabled}
              onClick={() => setActiveTab(tab.id)}
              onKeyDown={event => onTabKeyDown(event, index)}
            >
              {t(tab.labelKey)}
            </button>
          );
        })}
      </div>
      <div className="dim-style__modify-body">
        <div className="dim-style__modify-main">
          <div
            className="dim-style__tabpanel"
            role="tabpanel"
            id="dim-style-tabpanel"
            aria-labelledby={`dim-style-tab-${activeTab}`}
            tabIndex={0}
          >
            {groups.map(group => (
              <fieldset key={group.id} className="dim-style__group">
                <legend>{t(group.labelKey)}</legend>
                <div className="dim-style__group-grid">
                  {group.entries.map((entry, index) => renderEntry(entry, index))}
                </div>
              </fieldset>
            ))}
            {pending.length > 0 ? (
              <p className="dim-style__pending-note" data-pending="true">
                {/* The sentence keeps its `{items}` slot (one catalog entry, both
                    locales) but the list itself is rendered item by item: every
                    label is an unbreakable unit, so a short label never leaves
                    a lone character on the next line. */}
                <span className="dim-style__pending-note-lead">
                  {t('dim_style.pending_note', { items: '' })}
                </span>
                {pending.map((entry, index) => (
                  <React.Fragment key={`${entry.id}-note`}>
                    {index > 0 ? ', ' : null}
                    <span className="dim-style__pending-note-item">{t(entry.labelKey)}</span>
                  </React.Fragment>
                ))}
              </p>
            ) : null}
            {plan.errorKey !== null ? (
              <p className="dim-style__error" role="alert">{t(plan.errorKey)}</p>
            ) : null}
          </div>
        </div>
        <aside className="dim-style__preview">
          <h3 className="dim-style__preview-title">{t('dim_style.preview_of', { name: style.name })}</h3>
          <div className="dim-style__preview-box">
            <dl className="dim-style__preview-grid">
              {DIM_STYLE_PREVIEW_FIELDS.map(field => (
                <React.Fragment key={field}>
                  <dt>{t(dimStyleFieldLabelKey(field))}</dt>
                  <dd>{draft[field]}</dd>
                </React.Fragment>
              ))}
            </dl>
            <p className="dim-style__preview-note">{t('dim_style.preview_note')}</p>
          </div>
          <p className="dim-style__preview-note">{t('dim_style.reset_note')}</p>
        </aside>
      </div>
      {error !== null ? <p className="dim-style__error dim-style__error--modify" role="alert">{error}</p> : null}
      <footer className="dim-style__footer dim-style__footer--modify">
        <Button size="xs" disabled={disabled || !canReset} onClick={onReset}>{t('dim_style.reset')}</Button>
        <span className="dim-style__footer-spacer" />
        <Button
          type="submit"
          variant="solid"
          size="xs"
          disabled={disabled || !plan.changed || plan.errorKey !== null}
          aria-busy={busy || undefined}
        >
          {t('dim_style.ok')}
        </Button>
        <Button size="xs" onClick={onCancel} disabled={busy}>{t('dialog.options.cancel')}</Button>
        <Button size="xs" disabled data-pending="true" title={t('dim_style.pending_tip')}>{t('dim_style.help')}</Button>
      </footer>
    </form>
  );
}
