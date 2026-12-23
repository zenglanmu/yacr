// Preferences > Drawing: the real drawing-aid settings (grid, crosshair size
// and pickbox size) plus the disabled reference rows.
//
// The three drawing aids are real `cad_settings` keys: the grid checkbox binds
// `grid`, the crosshair size binds the read field `crosshairPercent` (written
// as `crosshairSize`) and the pickbox size binds `pickboxSize`. Values stay in
// the window draft until OK writes the changed keys and the host confirms the
// read-back; an unavailable setting is disabled with the neutral reason.
import React from 'react';
import type { Translator } from '../../i18n.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import {
  CROSSHAIR_SIZE_MAX,
  CROSSHAIR_SIZE_MIN,
  PICKBOX_SIZE_MAX,
  PICKBOX_SIZE_MIN,
} from './preferences-draft.ts';

function unavailable(t: Translator): string {
  return t('concept.preferences.unavailable');
}

function DisabledCheck({
  t,
  id,
  labelKey,
  checked = false,
  indent = false,
  name,
  type = 'checkbox',
}: {
  readonly t: Translator;
  readonly id: string;
  readonly labelKey: string;
  readonly checked?: boolean;
  readonly indent?: boolean;
  readonly name?: string;
  readonly type?: 'checkbox' | 'radio';
}) {
  return (
    <div className={`concept-preferences__row${indent ? ' concept-preferences__row--indent' : ''}`}>
      <input
        id={id}
        type={type}
        name={name}
        className="concept-preferences__check"
        checked={checked}
        readOnly
        disabled
        title={unavailable(t)}
      />
      <label htmlFor={id} className="concept-preferences__label concept-preferences__label--disabled" title={unavailable(t)}>
        {t(labelKey)}
      </label>
    </div>
  );
}

export function ConceptPreferencesDrawingPage({
  t,
  draft,
  busy,
  settingsReady,
  onGrid,
  onCrosshairSizeText,
  onPickboxSizeText,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onGrid: (value: boolean) => void;
  readonly onCrosshairSizeText: (value: string) => void;
  readonly onPickboxSizeText: (value: string) => void;
}) {
  const gridAvailable = settingsReady && draft.grid !== null;
  const crosshairAvailable = settingsReady && draft.crosshairSizeText !== null;
  const pickboxAvailable = settingsReady && draft.pickboxSizeText !== null;
  const gridTitle = gridAvailable
    ? t('concept.preferences.drawing.show_grid')
    : unavailable(t);
  const crosshairTitle = crosshairAvailable
    ? t('concept.preferences.drawing.crosshair_size')
    : unavailable(t);
  const pickboxTitle = pickboxAvailable
    ? t('concept.preferences.drawing.pickbox_size')
    : unavailable(t);
  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.drawing.cursor_grid')}</h3>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-show-grid"
            type="checkbox"
            className="concept-preferences__check"
            checked={draft.grid === true}
            disabled={!gridAvailable || busy}
            title={gridTitle}
            onChange={event => onGrid(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-show-grid"
            className={`concept-preferences__label${gridAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={gridTitle}
          >
            {t('concept.preferences.drawing.show_grid')}
          </label>
        </div>
        <div className="concept-preferences__row">
          <label
            htmlFor="concept-preferences-crosshair-size"
            className={`concept-preferences__label${crosshairAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={crosshairTitle}
          >
            {t('concept.preferences.drawing.crosshair_size')}
          </label>
          <span className="concept-preferences__inline">
            <input
              id="concept-preferences-crosshair-size"
              type="number"
              className="concept-preferences__input concept-preferences__input--short"
              aria-label={t('concept.preferences.drawing.crosshair_size')}
              min={CROSSHAIR_SIZE_MIN}
              max={CROSSHAIR_SIZE_MAX}
              step={1}
              value={draft.crosshairSizeText ?? ''}
              disabled={!crosshairAvailable || busy}
              title={crosshairTitle}
              onChange={event => onCrosshairSizeText(event.target.value)}
            />
            <span className="concept-preferences__unit">{t('options.unit.percent')}</span>
          </span>
        </div>
        <div className="concept-preferences__row">
          <label
            htmlFor="concept-preferences-pickbox-size"
            className={`concept-preferences__label${pickboxAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={pickboxTitle}
          >
            {t('concept.preferences.drawing.pickbox_size')}
          </label>
          <span className="concept-preferences__inline">
            <input
              id="concept-preferences-pickbox-size"
              type="number"
              className="concept-preferences__input concept-preferences__input--short"
              aria-label={t('concept.preferences.drawing.pickbox_size')}
              min={PICKBOX_SIZE_MIN}
              max={PICKBOX_SIZE_MAX}
              step={1}
              value={draft.pickboxSizeText ?? ''}
              disabled={!pickboxAvailable || busy}
              title={pickboxTitle}
              onChange={event => onPickboxSizeText(event.target.value)}
            />
            <span className="concept-preferences__unit">{t('options.unit.pixel')}</span>
          </span>
        </div>
        {(gridAvailable || crosshairAvailable || pickboxAvailable) && (
          <p className="concept-preferences__hint">{t('concept.preferences.drawing.cursor_grid_hint')}</p>
        )}
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.drawing.click_style')}</h3>
        <DisabledCheck t={t} type="radio" name="concept-preferences-click-style" id="concept-preferences-click-drag" labelKey="concept.preferences.drawing.click_drag_release" />
        <DisabledCheck t={t} type="radio" name="concept-preferences-click-style" id="concept-preferences-auto-detect" labelKey="concept.preferences.drawing.auto_detect" checked />
        <DisabledCheck t={t} type="radio" name="concept-preferences-click-style" id="concept-preferences-click-move" labelKey="concept.preferences.drawing.click_move_click" />
        <DisabledCheck t={t} id="concept-preferences-continue-line" labelKey="concept.preferences.drawing.continue_line" checked indent />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.drawing.lasso_direction')}</h3>
        <DisabledCheck t={t} type="radio" name="concept-preferences-lasso" id="concept-preferences-lasso-cw" labelKey="concept.preferences.drawing.lasso_clockwise" />
        <DisabledCheck t={t} type="radio" name="concept-preferences-lasso" id="concept-preferences-lasso-ccw" labelKey="concept.preferences.drawing.lasso_counterclockwise" checked />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.drawing.miscellaneous')}</h3>
        <DisabledCheck t={t} id="concept-preferences-crosshairs" labelKey="concept.preferences.drawing.crosshairs" />
        <DisabledCheck t={t} id="concept-preferences-disable-prepick" labelKey="concept.preferences.drawing.disable_prepick" />
        <DisabledCheck t={t} id="concept-preferences-rotation-grips" labelKey="concept.preferences.drawing.rotation_grips" />
      </section>
    </div>
  );
}
