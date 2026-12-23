// Preferences > Drawing: the Cursor & Grid group.
//
// The grid checkbox binds the real `grid` setting, the crosshair size binds the
// read field `crosshairPercent` (written as `crosshairSize`) and the pickbox
// size binds `pickboxSize`. The values stay in the window draft: this module
// only renders the staged draft and forwards edits to the window callbacks; a
// missing setting is disabled with the neutral reason. No state, host access,
// command or write lives here.
import React from 'react';
import type { Translator } from '../../i18n.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import {
  CROSSHAIR_SIZE_MAX,
  CROSSHAIR_SIZE_MIN,
  PICKBOX_SIZE_MAX,
  PICKBOX_SIZE_MIN,
} from './preferences-draft-defaults.ts';
import { unavailable } from './ConceptPreferencesStaticPages.tsx';

export function DrawingPreferencesGrid({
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
  );
}
