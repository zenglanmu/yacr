// Preferences > Drawing: the real drawing-aid settings (grid, crosshair size
// and pickbox size), the Display helpers switches (axes, selection highlight,
// snap hints, object snap and hover preview), the Selection, Grips & Snapping
// numeric settings (aperture size, grip size, grip limit and snap spacing)
// plus the disabled reference rows.
//
// The three drawing aids are real `cad_settings` keys: the grid checkbox binds
// `grid`, the crosshair size binds the read field `crosshairPercent` (written
// as `crosshairSize`) and the pickbox size binds `pickboxSize`. Values stay in
// the window draft until OK writes the changed keys and the host confirms the
// read-back; an unavailable setting is disabled with the neutral reason. The
// five Display helpers switches bind the same-named root booleans (`axes`,
// `selectionHighlight`, `snapHints`, `snapEnabled` and `hoverPreview`) with the
// same draft/confirm rules; their copy reuses the Options field and help keys.
// The four selection/grip/snap fields are exact text drafts read strictly from
// their same-named root numbers and parsed to whole pixels/objects or a finite
// positive drawing-unit spacing before any write.
// The Pointer & Navigation group adds five real root settings: the
// `leftDragPans` and `pinchSwitchChannel` booleans, the `orbitSensitivityPercent`
// rate (25..200, decimals accepted like the Options real field) and the
// `pinchPanDeadzonePx` / `pinchZoomDeadzonePx` whole-pixel deadzones (2..48).
// Their label, help and unit copy reuses the Options keys.
import React from 'react';
import type { Translator } from '../../i18n.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import {
  APERTURE_SIZE_MAX,
  APERTURE_SIZE_MIN,
  CROSSHAIR_SIZE_MAX,
  CROSSHAIR_SIZE_MIN,
  GRIP_OBJ_LIMIT_MAX,
  GRIP_OBJ_LIMIT_MIN,
  GRIP_SIZE_MAX,
  GRIP_SIZE_MIN,
  ORBIT_SENSITIVITY_MAX,
  ORBIT_SENSITIVITY_MIN,
  PINCH_PAN_DEADZONE_MAX,
  PINCH_PAN_DEADZONE_MIN,
  PINCH_ZOOM_DEADZONE_MAX,
  PINCH_ZOOM_DEADZONE_MIN,
  PICKBOX_SIZE_MAX,
  PICKBOX_SIZE_MIN,
  SNAP_SPACING_MAX,
  SNAP_SPACING_MIN,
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
  readonly onOrbitSensitivityText: (value: string) => void;
  readonly onPinchPanDeadzoneText: (value: string) => void;
  readonly onPinchZoomDeadzoneText: (value: string) => void;
  readonly onPinchSwitchChannel: (value: boolean) => void;
}) {
  const gridAvailable = settingsReady && draft.grid !== null;
  const crosshairAvailable = settingsReady && draft.crosshairSizeText !== null;
  const pickboxAvailable = settingsReady && draft.pickboxSizeText !== null;
  const axesAvailable = settingsReady && draft.axes !== null;
  const selectionHighlightAvailable = settingsReady && draft.selectionHighlight !== null;
  const snapHintsAvailable = settingsReady && draft.snapHints !== null;
  const snapEnabledAvailable = settingsReady && draft.snapEnabled !== null;
  const hoverPreviewAvailable = settingsReady && draft.hoverPreview !== null;
  const apertureAvailable = settingsReady && draft.apertureSizeText !== null;
  const gripSizeAvailable = settingsReady && draft.gripSizeText !== null;
  const gripObjLimitAvailable = settingsReady && draft.gripObjLimitText !== null;
  const snapSpacingAvailable = settingsReady && draft.snapSpacingText !== null;
  const leftDragPansAvailable = settingsReady && draft.leftDragPans !== null;
  const orbitSensitivityAvailable = settingsReady && draft.orbitSensitivityText !== null;
  const pinchPanDeadzoneAvailable = settingsReady && draft.pinchPanDeadzoneText !== null;
  const pinchZoomDeadzoneAvailable = settingsReady && draft.pinchZoomDeadzoneText !== null;
  const pinchSwitchChannelAvailable = settingsReady && draft.pinchSwitchChannel !== null;
  const gridTitle = gridAvailable
    ? t('concept.preferences.drawing.show_grid')
    : unavailable(t);
  const crosshairTitle = crosshairAvailable
    ? t('concept.preferences.drawing.crosshair_size')
    : unavailable(t);
  const pickboxTitle = pickboxAvailable
    ? t('concept.preferences.drawing.pickbox_size')
    : unavailable(t);
  const axesTitle = axesAvailable ? t('options.help.axes') : unavailable(t);
  const selectionHighlightTitle = selectionHighlightAvailable
    ? t('options.help.selectionHighlight')
    : unavailable(t);
  const snapHintsTitle = snapHintsAvailable ? t('options.help.snapHints') : unavailable(t);
  const snapEnabledTitle = snapEnabledAvailable ? t('options.help.snapEnabled') : unavailable(t);
  const hoverPreviewTitle = hoverPreviewAvailable ? t('options.help.hoverPreview') : unavailable(t);
  const apertureTitle = apertureAvailable ? t('options.help.apertureSize') : unavailable(t);
  const gripSizeTitle = gripSizeAvailable ? t('options.help.gripSize') : unavailable(t);
  const gripObjLimitTitle = gripObjLimitAvailable ? t('options.help.gripObjLimit') : unavailable(t);
  const snapSpacingTitle = snapSpacingAvailable ? t('options.help.snapSpacing') : unavailable(t);
  const leftDragPansTitle = leftDragPansAvailable ? t('options.help.leftDragPans') : unavailable(t);
  const orbitSensitivityTitle = orbitSensitivityAvailable
    ? t('options.help.orbitSensitivity')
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
        <h3 className="concept-preferences__group-title">{t('concept.preferences.drawing.display_helpers')}</h3>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-axes"
            type="checkbox"
            className="concept-preferences__check"
            checked={draft.axes === true}
            disabled={!axesAvailable || busy}
            title={axesTitle}
            onChange={event => onAxes(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-axes"
            className={`concept-preferences__label${axesAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={axesTitle}
          >
            {t('options.field.axes')}
          </label>
        </div>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-selection-highlight"
            type="checkbox"
            className="concept-preferences__check"
            checked={draft.selectionHighlight === true}
            disabled={!selectionHighlightAvailable || busy}
            title={selectionHighlightTitle}
            onChange={event => onSelectionHighlight(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-selection-highlight"
            className={`concept-preferences__label${selectionHighlightAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={selectionHighlightTitle}
          >
            {t('options.field.selectionHighlight')}
          </label>
        </div>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-snap-hints"
            type="checkbox"
            className="concept-preferences__check"
            checked={draft.snapHints === true}
            disabled={!snapHintsAvailable || busy}
            title={snapHintsTitle}
            onChange={event => onSnapHints(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-snap-hints"
            className={`concept-preferences__label${snapHintsAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={snapHintsTitle}
          >
            {t('options.field.snapHints')}
          </label>
        </div>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-snap-enabled"
            type="checkbox"
            className="concept-preferences__check"
            checked={draft.snapEnabled === true}
            disabled={!snapEnabledAvailable || busy}
            title={snapEnabledTitle}
            onChange={event => onSnapEnabled(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-snap-enabled"
            className={`concept-preferences__label${snapEnabledAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={snapEnabledTitle}
          >
            {t('options.field.snapEnabled')}
          </label>
        </div>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-hover-preview"
            type="checkbox"
            className="concept-preferences__check"
            checked={draft.hoverPreview === true}
            disabled={!hoverPreviewAvailable || busy}
            title={hoverPreviewTitle}
            onChange={event => onHoverPreview(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-hover-preview"
            className={`concept-preferences__label${hoverPreviewAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={hoverPreviewTitle}
          >
            {t('options.field.hoverPreview')}
          </label>
        </div>
      </section>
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
