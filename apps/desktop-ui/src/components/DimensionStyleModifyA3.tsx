// Batch A3 Modify-dialog control: the derived scale-for-features group
// (Annotative checkbox, Scale dimensions to layout / Use overall scale of
// radios and the linked DIMSCALE value). Split from DimensionStyleModify.tsx
// for the code-size gate.
import { useI18n } from '../context.ts';
import { dimStyleFieldErrorKey } from '../properties/dimension-style.ts';
import {
  dimStyleAnnotativeEnabled,
  dimStyleApplyAnnotative,
  dimStyleApplyScale,
  dimStyleApplyScaleMode,
  dimStyleScaleToLayout,
} from '../properties/dimension-style-a3.ts';
import type { DimStyleDraft } from '../properties/dimension-style.ts';

export interface DimensionStyleModifyScaleProps {
  readonly draft: DimStyleDraft;
  readonly disabled: boolean;
  readonly onDraftChange: (updater: (draft: DimStyleDraft) => DimStyleDraft) => void;
}

/** Annotative + scale-to-layout radios + overall scale input. */
export function DimensionStyleModifyScale({
  draft,
  disabled,
  onDraftChange,
}: DimensionStyleModifyScaleProps) {
  const { t } = useI18n();
  const annotative = dimStyleAnnotativeEnabled(draft);
  const layoutScale = dimStyleScaleToLayout(draft);
  const scaleError = dimStyleFieldErrorKey('scale', draft.scale);
  const invalidClass = scaleError !== null ? 'is-invalid' : '';
  const scaleLocked = disabled || annotative;
  return (
    <div className="dim-style__scale-group" data-control="scaleForFeatures">
      <label className="dim-style__check">
        <input
          id="dim-style-annotative"
          type="checkbox"
          checked={annotative}
          disabled={disabled}
          onChange={event => onDraftChange(current =>
            dimStyleApplyAnnotative(current, event.target.checked))}
        />
        <span>{t('dim_style.field.annotative')}</span>
      </label>
      <div role="radiogroup" aria-label={t('dim_style.group.scale')}>
        <label className="dim-style__radio">
          <input
            type="radio"
            name="dim-style-scale-mode"
            id="dim-style-scale-layout"
            checked={layoutScale}
            disabled={scaleLocked}
            onChange={() => onDraftChange(current => dimStyleApplyScaleMode(current, 'layout'))}
          />
          <span>{t('dim_style.scale.layout')}</span>
        </label>
        <div className="dim-style__scale-row">
          <label className="dim-style__radio">
            <input
              type="radio"
              name="dim-style-scale-mode"
              id="dim-style-scale-overall"
              checked={!layoutScale}
              disabled={scaleLocked}
              onChange={() => onDraftChange(current => dimStyleApplyScaleMode(current, 'overall'))}
            />
            <span>{t('dim_style.field.scale')}</span>
          </label>
          <label className={['dim-style__field', invalidClass].filter(Boolean).join(' ')}>
            <input
              id="dim-style-scale"
              type="text"
              inputMode="decimal"
              value={draft.scale}
              autoComplete="off"
              spellCheck={false}
              disabled={scaleLocked}
              aria-label={t('dim_style.field.scale')}
              aria-invalid={scaleError !== null || undefined}
              onChange={event => onDraftChange(current =>
                dimStyleApplyScale(current, event.target.value))}
            />
          </label>
        </div>
      </div>
    </div>
  );
}
