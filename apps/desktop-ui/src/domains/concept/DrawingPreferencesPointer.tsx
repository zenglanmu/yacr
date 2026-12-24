// Preferences > Drawing: the Pointer & Navigation group.
//
// The group binds the real root settings `leftDragPans` and
// `pinchSwitchChannel` booleans, the `orbitSensitivityPercent` rate, the
// `orbitPoleMode` token and the `pinchPanDeadzonePx` / `pinchZoomDeadzonePx`
// whole-pixel deadzones through the window draft; the label, help, choice and
// unit copy reuses the Options keys. This
// module only renders the staged draft and forwards edits to the window
// callbacks; a missing setting is disabled with the neutral reason. No state,
// host access, command or write lives here.
import React from 'react';
import type { Translator } from '../../i18n.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import {
  ORBIT_SENSITIVITY_MAX,
  ORBIT_SENSITIVITY_MIN,
  ORBIT_POLE_MODE_CHOICES,
  PINCH_PAN_DEADZONE_MAX,
  PINCH_PAN_DEADZONE_MIN,
  PINCH_ZOOM_DEADZONE_MAX,
  PINCH_ZOOM_DEADZONE_MIN,
} from './preferences-draft-defaults.ts';
import { unavailable } from './ConceptPreferencesStaticPages.tsx';

export function DrawingPreferencesPointer({
  t,
  draft,
  busy,
  settingsReady,
  onLeftDragPans,
  onOrbitPoleMode,
  onOrbitSensitivityText,
  onPinchPanDeadzoneText,
  onPinchZoomDeadzoneText,
  onPinchSwitchChannel,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onLeftDragPans: (value: boolean) => void;
  readonly onOrbitPoleMode: (value: string) => void;
  readonly onOrbitSensitivityText: (value: string) => void;
  readonly onPinchPanDeadzoneText: (value: string) => void;
  readonly onPinchZoomDeadzoneText: (value: string) => void;
  readonly onPinchSwitchChannel: (value: boolean) => void;
}) {
  const leftDragPansAvailable = settingsReady && draft.leftDragPans !== null;
  const orbitSensitivityAvailable = settingsReady && draft.orbitSensitivityText !== null;
  const orbitPoleModeAvailable = settingsReady && draft.orbitPoleMode !== null;
  const pinchPanDeadzoneAvailable = settingsReady && draft.pinchPanDeadzoneText !== null;
  const pinchZoomDeadzoneAvailable = settingsReady && draft.pinchZoomDeadzoneText !== null;
  const pinchSwitchChannelAvailable = settingsReady && draft.pinchSwitchChannel !== null;
  const leftDragPansTitle = leftDragPansAvailable ? t('options.help.leftDragPans') : unavailable(t);
  const orbitSensitivityTitle = orbitSensitivityAvailable
    ? t('options.help.orbitSensitivity')
    : unavailable(t);
  const orbitPoleModeTitle = orbitPoleModeAvailable
    ? t('options.help.orbitPoleMode')
    : unavailable(t);
  const pinchPanDeadzoneTitle = pinchPanDeadzoneAvailable
    ? t('options.help.pinchPanDeadzone')
    : unavailable(t);
  const pinchZoomDeadzoneTitle = pinchZoomDeadzoneAvailable
    ? t('options.help.pinchZoomDeadzone')
    : unavailable(t);
  const pinchSwitchChannelTitle = pinchSwitchChannelAvailable
    ? t('options.help.pinchSwitchChannel')
    : unavailable(t);
  return (
    <section className="concept-preferences__group">
      <h3 className="concept-preferences__group-title">{t('concept.preferences.drawing.pointer_navigation')}</h3>
      <div className="concept-preferences__row">
        <input
          id="concept-preferences-left-drag-pans"
          type="checkbox"
          className="concept-preferences__check"
          checked={draft.leftDragPans === true}
          disabled={!leftDragPansAvailable || busy}
          title={leftDragPansTitle}
          onChange={event => onLeftDragPans(event.target.checked)}
        />
        <label
          htmlFor="concept-preferences-left-drag-pans"
          className={`concept-preferences__label${leftDragPansAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={leftDragPansTitle}
        >
          {t('options.field.leftDragPans')}
        </label>
      </div>
      <div className="concept-preferences__row">
        <label
          htmlFor="concept-preferences-orbit-sensitivity"
          className={`concept-preferences__label${orbitSensitivityAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={orbitSensitivityTitle}
        >
          {t('options.field.orbitSensitivity')}
        </label>
        <span className="concept-preferences__inline">
          <input
            id="concept-preferences-orbit-sensitivity"
            type="number"
            className="concept-preferences__input concept-preferences__input--short"
            aria-label={t('options.field.orbitSensitivity')}
            min={ORBIT_SENSITIVITY_MIN}
            max={ORBIT_SENSITIVITY_MAX}
            step="any"
            value={draft.orbitSensitivityText ?? ''}
            disabled={!orbitSensitivityAvailable || busy}
            title={orbitSensitivityTitle}
            onChange={event => onOrbitSensitivityText(event.target.value)}
          />
          <span className="concept-preferences__unit">{t('options.unit.percent')}</span>
        </span>
      </div>
      <div className="concept-preferences__row">
        <label
          htmlFor="concept-preferences-orbit-pole-mode"
          className={`concept-preferences__label${orbitPoleModeAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={orbitPoleModeTitle}
        >
          {t('options.field.orbitPoleMode')}
        </label>
        <select
          id="concept-preferences-orbit-pole-mode"
          className="concept-preferences__select"
          aria-label={t('options.field.orbitPoleMode')}
          value={draft.orbitPoleMode ?? ''}
          disabled={!orbitPoleModeAvailable || busy}
          title={orbitPoleModeTitle}
          onChange={event => onOrbitPoleMode(event.target.value)}
        >
          {draft.orbitPoleMode === null && (
            <option value="" disabled>{t('concept.preferences.unavailable')}</option>
          )}
          {ORBIT_POLE_MODE_CHOICES.map(choice => (
            <option key={choice} value={choice}>{t(`options.orbitPoleMode.${choice}`)}</option>
          ))}
        </select>
      </div>
      <div className="concept-preferences__row">
        <label
          htmlFor="concept-preferences-pinch-pan-deadzone"
          className={`concept-preferences__label${pinchPanDeadzoneAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={pinchPanDeadzoneTitle}
        >
          {t('options.field.pinchPanDeadzone')}
        </label>
        <span className="concept-preferences__inline">
          <input
            id="concept-preferences-pinch-pan-deadzone"
            type="number"
            className="concept-preferences__input concept-preferences__input--short"
            aria-label={t('options.field.pinchPanDeadzone')}
            min={PINCH_PAN_DEADZONE_MIN}
            max={PINCH_PAN_DEADZONE_MAX}
            step={1}
            value={draft.pinchPanDeadzoneText ?? ''}
            disabled={!pinchPanDeadzoneAvailable || busy}
            title={pinchPanDeadzoneTitle}
            onChange={event => onPinchPanDeadzoneText(event.target.value)}
          />
          <span className="concept-preferences__unit">{t('options.unit.pixel')}</span>
        </span>
      </div>
      <div className="concept-preferences__row">
        <label
          htmlFor="concept-preferences-pinch-zoom-deadzone"
          className={`concept-preferences__label${pinchZoomDeadzoneAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={pinchZoomDeadzoneTitle}
        >
          {t('options.field.pinchZoomDeadzone')}
        </label>
        <span className="concept-preferences__inline">
          <input
            id="concept-preferences-pinch-zoom-deadzone"
            type="number"
            className="concept-preferences__input concept-preferences__input--short"
            aria-label={t('options.field.pinchZoomDeadzone')}
            min={PINCH_ZOOM_DEADZONE_MIN}
            max={PINCH_ZOOM_DEADZONE_MAX}
            step={1}
            value={draft.pinchZoomDeadzoneText ?? ''}
            disabled={!pinchZoomDeadzoneAvailable || busy}
            title={pinchZoomDeadzoneTitle}
            onChange={event => onPinchZoomDeadzoneText(event.target.value)}
          />
          <span className="concept-preferences__unit">{t('options.unit.pixel')}</span>
        </span>
      </div>
      <div className="concept-preferences__row">
        <input
          id="concept-preferences-pinch-switch-channel"
          type="checkbox"
          className="concept-preferences__check"
          checked={draft.pinchSwitchChannel === true}
          disabled={!pinchSwitchChannelAvailable || busy}
          title={pinchSwitchChannelTitle}
          onChange={event => onPinchSwitchChannel(event.target.checked)}
        />
        <label
          htmlFor="concept-preferences-pinch-switch-channel"
          className={`concept-preferences__label${pinchSwitchChannelAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={pinchSwitchChannelTitle}
        >
          {t('options.field.pinchSwitchChannel')}
        </label>
      </div>
    </section>
  );
}
