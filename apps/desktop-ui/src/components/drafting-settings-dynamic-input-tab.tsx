// Drafting Settings > Dynamic Input page.
//
// Official layout: Enable Pointer Input (left) and Enable Dimension Input where
// possible (right) on top; then the Pointer Input and Dimension Input group
// boxes side by side with their preview area and Settings... button; then the
// Dynamic Prompts group with its preview area and the two prompting switches;
// then the centered Drafting Tooltip Appearance... button.
//
// The three switches are real: Enable Pointer Input and Enable Dimension Input
// write the two DYNMODE bits through the dialog's `cad_set_setting` path, and
// Show command prompting and command input near the crosshairs writes
// DYNPROMPT. The previews, Settings buttons, additional tips and tooltip
// appearance stay disabled with a short neutral reason.
import { useI18n } from '../context.ts';
import { Button } from './primitives.tsx';

export interface DynamicInputTabProps {
  readonly hasStatus: boolean;
  readonly pointerInput: boolean;
  readonly dimensionInput: boolean;
  readonly dynamicPrompt: boolean;
  readonly disabled: boolean;
  readonly onSetPointerInput: (next: boolean) => void;
  readonly onSetDimensionInput: (next: boolean) => void;
  readonly onSetDynamicPrompts: (next: boolean) => void;
}

function PreviewArea() {
  return (
    <div className="drafting-settings__preview" aria-hidden="true">
      <span className="drafting-settings__preview-cross" />
      <span className="drafting-settings__preview-tag" />
    </div>
  );
}

export function DynamicInputTab({
  hasStatus,
  pointerInput,
  dimensionInput,
  dynamicPrompt,
  disabled,
  onSetPointerInput,
  onSetDimensionInput,
  onSetDynamicPrompts,
}: DynamicInputTabProps) {
  const { t } = useI18n();
  if (!hasStatus) {
    return (
      <p className="drafting-settings__notice" role="status">
        {t('drafting_settings.waiting')}
      </p>
    );
  }
  const reason = t('drafting_settings.unavailable');
  return (
    <div className="drafting-settings__tab-body drafting-settings__dynamic-input">
      <div className="drafting-settings__top-row">
        <label className="drafting-settings__check">
          <input
            id="drafting-settings-dyn-pointer"
            type="checkbox"
            checked={pointerInput}
            disabled={disabled}
            onChange={event => onSetPointerInput(event.target.checked)}
          />
          <span>{t('drafting_settings.dynamic_pointer')}</span>
        </label>
        <label className="drafting-settings__check">
          <input
            id="drafting-settings-dyn-dimension"
            type="checkbox"
            checked={dimensionInput}
            disabled={disabled}
            onChange={event => onSetDimensionInput(event.target.checked)}
          />
          <span>{t('drafting_settings.dynamic_dimension')}</span>
        </label>
      </div>
      <div className="drafting-settings__two-columns">
        <fieldset className="drafting-settings__group-box drafting-settings__dyn-group">
          <legend>{t('drafting_settings.dyn.pointer_preview')}</legend>
          <PreviewArea />
          <Button
            id="drafting-settings-dyn-pointer-settings"
            size="xs"
            disabled
            data-pending="true"
            title={reason}
          >
            {t('drafting_settings.dyn.settings')}
          </Button>
        </fieldset>
        <fieldset className="drafting-settings__group-box drafting-settings__dyn-group">
          <legend>{t('drafting_settings.dyn.dimension_preview')}</legend>
          <PreviewArea />
          <Button
            id="drafting-settings-dyn-dimension-settings"
            size="xs"
            disabled
            data-pending="true"
            title={reason}
          >
            {t('drafting_settings.dyn.settings')}
          </Button>
        </fieldset>
      </div>
      <fieldset className="drafting-settings__group-box drafting-settings__dyn-prompts">
        <legend>{t('drafting_settings.dyn.dynamic_prompts')}</legend>
        <div className="drafting-settings__dyn-prompts-body">
          <PreviewArea />
          <div className="drafting-settings__dyn-prompts-checks">
            <label className="drafting-settings__check">
              <input
                id="drafting-settings-dyn-prompts"
                type="checkbox"
                checked={dynamicPrompt}
                disabled={disabled}
                onChange={event => onSetDynamicPrompts(event.target.checked)}
              />
              <span>{t('drafting_settings.dynamic_prompts')}</span>
            </label>
            <label
              className="drafting-settings__check"
              data-pending="true"
              title={reason}
            >
              <input
                id="drafting-settings-dyn-tips"
                type="checkbox"
                checked={false}
                disabled
                readOnly
                data-pending="true"
                title={reason}
              />
              <span>{t('drafting_settings.dyn.additional_tips')}</span>
            </label>
          </div>
        </div>
      </fieldset>
      <div className="drafting-settings__center-actions">
        <Button
          id="drafting-settings-dyn-tooltip-appearance"
          size="xs"
          disabled
          data-pending="true"
          title={reason}
        >
          {t('drafting_settings.dyn.tooltip_appearance')}
        </Button>
      </div>
    </div>
  );
}
