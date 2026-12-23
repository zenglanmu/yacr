// Preferences > Drawing: the Selection, Grips & Snapping group.
//
// The four numeric fields are exact text drafts read from their same-named root
// numbers (`apertureSize`, `gripSize`, `gripObjLimit` and `snapSpacing`) and
// parsed by the window before any write. This module only renders the staged
// draft and forwards edits to the window callbacks; a missing setting is
// disabled with the neutral reason. No state, host access, command or write
// lives here.
import React from 'react';
import type { Translator } from '../../i18n.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import {
  APERTURE_SIZE_MAX,
  APERTURE_SIZE_MIN,
  GRIP_OBJ_LIMIT_MAX,
  GRIP_OBJ_LIMIT_MIN,
  GRIP_SIZE_MAX,
  GRIP_SIZE_MIN,
  SNAP_SPACING_MAX,
  SNAP_SPACING_MIN,
} from './preferences-draft-defaults.ts';
import { unavailable } from './ConceptPreferencesStaticPages.tsx';

export function DrawingPreferencesSelection({
  t,
  draft,
  busy,
  settingsReady,
  onApertureSizeText,
  onGripSizeText,
  onGripObjLimitText,
  onSnapSpacingText,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onApertureSizeText: (value: string) => void;
  readonly onGripSizeText: (value: string) => void;
  readonly onGripObjLimitText: (value: string) => void;
  readonly onSnapSpacingText: (value: string) => void;
}) {
  const apertureAvailable = settingsReady && draft.apertureSizeText !== null;
  const gripSizeAvailable = settingsReady && draft.gripSizeText !== null;
  const gripObjLimitAvailable = settingsReady && draft.gripObjLimitText !== null;
  const snapSpacingAvailable = settingsReady && draft.snapSpacingText !== null;
  const apertureTitle = apertureAvailable ? t('options.help.apertureSize') : unavailable(t);
  const gripSizeTitle = gripSizeAvailable ? t('options.help.gripSize') : unavailable(t);
  const gripObjLimitTitle = gripObjLimitAvailable ? t('options.help.gripObjLimit') : unavailable(t);
  const snapSpacingTitle = snapSpacingAvailable ? t('options.help.snapSpacing') : unavailable(t);
  return (
    <section className="concept-preferences__group">
      <h3 className="concept-preferences__group-title">{t('concept.preferences.drawing.selection_grips_snap')}</h3>
      <div className="concept-preferences__row">
        <label
          htmlFor="concept-preferences-aperture-size"
          className={`concept-preferences__label${apertureAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={apertureTitle}
        >
          {t('options.field.apertureSize')}
        </label>
        <span className="concept-preferences__inline">
          <input
            id="concept-preferences-aperture-size"
            type="number"
            className="concept-preferences__input concept-preferences__input--short"
            aria-label={t('options.field.apertureSize')}
            min={APERTURE_SIZE_MIN}
            max={APERTURE_SIZE_MAX}
            step={1}
            value={draft.apertureSizeText ?? ''}
            disabled={!apertureAvailable || busy}
            title={apertureTitle}
            onChange={event => onApertureSizeText(event.target.value)}
          />
          <span className="concept-preferences__unit">{t('options.unit.pixel')}</span>
        </span>
      </div>
      <div className="concept-preferences__row">
        <label
          htmlFor="concept-preferences-grip-size"
          className={`concept-preferences__label${gripSizeAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={gripSizeTitle}
        >
          {t('options.field.gripSize')}
        </label>
        <span className="concept-preferences__inline">
          <input
            id="concept-preferences-grip-size"
            type="number"
            className="concept-preferences__input concept-preferences__input--short"
            aria-label={t('options.field.gripSize')}
            min={GRIP_SIZE_MIN}
            max={GRIP_SIZE_MAX}
            step={1}
            value={draft.gripSizeText ?? ''}
            disabled={!gripSizeAvailable || busy}
            title={gripSizeTitle}
            onChange={event => onGripSizeText(event.target.value)}
          />
          <span className="concept-preferences__unit">{t('options.unit.pixel')}</span>
        </span>
      </div>
      <div className="concept-preferences__row">
        <label
          htmlFor="concept-preferences-grip-obj-limit"
          className={`concept-preferences__label${gripObjLimitAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={gripObjLimitTitle}
        >
          {t('options.field.gripObjLimit')}
        </label>
        <span className="concept-preferences__inline">
          <input
            id="concept-preferences-grip-obj-limit"
            type="number"
            className="concept-preferences__input concept-preferences__input--short"
            aria-label={t('options.field.gripObjLimit')}
            min={GRIP_OBJ_LIMIT_MIN}
            max={GRIP_OBJ_LIMIT_MAX}
            step={1}
            value={draft.gripObjLimitText ?? ''}
            disabled={!gripObjLimitAvailable || busy}
            title={gripObjLimitTitle}
            onChange={event => onGripObjLimitText(event.target.value)}
          />
          <span className="concept-preferences__unit">{t('options.unit.objects')}</span>
        </span>
      </div>
      <div className="concept-preferences__row">
        <label
          htmlFor="concept-preferences-snap-spacing"
          className={`concept-preferences__label${snapSpacingAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={snapSpacingTitle}
        >
          {t('options.field.snapSpacing')}
        </label>
        <span className="concept-preferences__inline">
          <input
            id="concept-preferences-snap-spacing"
            type="number"
            className="concept-preferences__input concept-preferences__input--short"
            aria-label={t('options.field.snapSpacing')}
            min={SNAP_SPACING_MIN}
            max={SNAP_SPACING_MAX}
            step="any"
            value={draft.snapSpacingText ?? ''}
            disabled={!snapSpacingAvailable || busy}
            title={snapSpacingTitle}
            onChange={event => onSnapSpacingText(event.target.value)}
          />
          <span className="concept-preferences__unit">{t('options.unit.drawing_units')}</span>
        </span>
      </div>
    </section>
  );
}
