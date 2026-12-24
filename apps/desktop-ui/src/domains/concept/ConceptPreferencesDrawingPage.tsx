// Preferences > Drawing: the page mounts the real drawing-aid groups and the
// disabled official reference rows.
//
// The page owns no state: the window draft, the ready/busy flags and the
// staging callbacks arrive as props. The Cursor & Grid group (grid, crosshair
// size and pickbox size), the five Display helpers switches, the Selection,
// Grips & Snapping numeric fields and the Pointer & Navigation settings live in
// their own display-only modules; the page mounts them in order and keeps the
// disabled click-style, lasso-direction and miscellaneous groups. Values stay
// in the window draft until OK writes the changed keys and the host confirms
// the read-back; a missing setting is disabled with the neutral reason. No
// state, host access, command, write or storage lives here.
import React from 'react';
import type { Translator } from '../../i18n.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import { DrawingPreferencesGrid } from './DrawingPreferencesGrid.tsx';
import { DrawingPreferencesHelpers } from './DrawingPreferencesHelpers.tsx';
import { DrawingPreferencesSelection } from './DrawingPreferencesSelection.tsx';
import { DrawingPreferencesPointer } from './DrawingPreferencesPointer.tsx';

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
  onAxes,
  onSelectionHighlight,
  onSnapHints,
  onSnapEnabled,
  onHoverPreview,
  onApertureSizeText,
  onGripSizeText,
  onGripObjLimitText,
  onSnapSpacingText,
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
  readonly onGrid: (value: boolean) => void;
  readonly onCrosshairSizeText: (value: string) => void;
  readonly onPickboxSizeText: (value: string) => void;
  readonly onAxes: (value: boolean) => void;
  readonly onSelectionHighlight: (value: boolean) => void;
  readonly onSnapHints: (value: boolean) => void;
  readonly onSnapEnabled: (value: boolean) => void;
  readonly onHoverPreview: (value: boolean) => void;
  readonly onApertureSizeText: (value: string) => void;
  readonly onGripSizeText: (value: string) => void;
  readonly onGripObjLimitText: (value: string) => void;
  readonly onSnapSpacingText: (value: string) => void;
  readonly onLeftDragPans: (value: boolean) => void;
  readonly onOrbitPoleMode: (value: string) => void;
  readonly onOrbitSensitivityText: (value: string) => void;
  readonly onPinchPanDeadzoneText: (value: string) => void;
  readonly onPinchZoomDeadzoneText: (value: string) => void;
  readonly onPinchSwitchChannel: (value: boolean) => void;
}) {
  return (
    <div>
      <DrawingPreferencesGrid
        t={t}
        draft={draft}
        busy={busy}
        settingsReady={settingsReady}
        onGrid={onGrid}
        onCrosshairSizeText={onCrosshairSizeText}
        onPickboxSizeText={onPickboxSizeText}
      />
      <DrawingPreferencesHelpers
        t={t}
        draft={draft}
        busy={busy}
        settingsReady={settingsReady}
        onAxes={onAxes}
        onSelectionHighlight={onSelectionHighlight}
        onSnapHints={onSnapHints}
        onSnapEnabled={onSnapEnabled}
        onHoverPreview={onHoverPreview}
      />
      <DrawingPreferencesSelection
        t={t}
        draft={draft}
        busy={busy}
        settingsReady={settingsReady}
        onApertureSizeText={onApertureSizeText}
        onGripSizeText={onGripSizeText}
        onGripObjLimitText={onGripObjLimitText}
        onSnapSpacingText={onSnapSpacingText}
      />
      <DrawingPreferencesPointer
        t={t}
        draft={draft}
        busy={busy}
        settingsReady={settingsReady}
        onLeftDragPans={onLeftDragPans}
        onOrbitPoleMode={onOrbitPoleMode}
        onOrbitSensitivityText={onOrbitSensitivityText}
        onPinchPanDeadzoneText={onPinchPanDeadzoneText}
        onPinchZoomDeadzoneText={onPinchZoomDeadzoneText}
        onPinchSwitchChannel={onPinchSwitchChannel}
      />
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
