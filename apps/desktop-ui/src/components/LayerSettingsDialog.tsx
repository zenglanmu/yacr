// Layer Settings: AutoCAD 2024's Layer Properties Manager companion dialog.
//
// Layout follows the official 2024 reference dialog: the two left-hand groups
// (`New Layer Notification`, `Isolate Layer Settings`) and the three right-hand
// groups (`Xref Layer Settings`, `Override Display Settings`, `Dialog Settings`)
// in their screenshot order, with every field and label from the reference.
//
// Honest gap: the host has no model for these settings (`LAYEREVAL`,
// `LAYERNOTIFY`, `VISRETAIN`, isolate fading, xref override retention, override
// background colours, toolbar filter application). No setting is read from or
// written to the drawing, so every setting control is rendered `disabled` as a
// read-only placeholder showing the 2024 reference defaults only. The visible
// pending note says so, and no control carries an `onClick`/`onChange`. `OK`
// and `Cancel` both just close the dialog; `Help` is disabled and names its
// missing viewer.
//
// Portalled to `document.body` like the other layer dialogs: the palette window
// animates with a transform and clips children with `overflow: hidden`. Escape
// closes, the backdrop press closes, initial focus lands on the default `OK`
// button, and the palette hands focus back to the Settings gear on close.
import React, { useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import './layer-settings-dialog.css';

/** 2024 reference default swatch color shown in both override color combos. */
export const LAYER_SETTINGS_OVERRIDE_COLOR = '#6AB6E2';

const PENDING_NOTE_ID = 'layer-settings-pending-note';

export interface LayerSettingsToggleSpec {
  readonly id: string;
  readonly labelKey: string;
  /** Reference-only default: every control is disabled and nothing is stored. */
  readonly checked?: boolean;
  /** Spans both columns of the two-column property grid. */
  readonly wide?: boolean;
}

/**
 * `Evaluate new xref layers only` / `Evaluate all new layers`: the screenshot
 * shows the xref-only radio selected, disabled, under the evaluation checkbox.
 */
export const LAYER_SETTINGS_NEW_LAYER_RADIOS: readonly LayerSettingsToggleSpec[] = [
  { id: 'evaluate-xref-only', labelKey: 'layers.settings.new_layer.evaluate_xref_only', checked: true },
  { id: 'evaluate-all', labelKey: 'layers.settings.new_layer.evaluate_all' },
];

/** The notification event checkboxes, in screenshot row order. */
export const LAYER_SETTINGS_NEW_LAYER_CHECKS: readonly LayerSettingsToggleSpec[] = [
  { id: 'open', labelKey: 'layers.settings.new_layer.open' },
  { id: 'save', labelKey: 'layers.settings.new_layer.save' },
  { id: 'attach-reload-xrefs', labelKey: 'layers.settings.new_layer.attach_reload_xrefs' },
  { id: 'insert', labelKey: 'layers.settings.new_layer.insert' },
  { id: 'restore-layer-state', labelKey: 'layers.settings.new_layer.restore_layer_state' },
  { id: 'display-alert-plot', labelKey: 'layers.settings.new_layer.display_alert_plot', wide: true },
];

/**
 * The 11 Xref-layer property checkboxes in screenshot reading order: two per
 * row, left then right, with `Description` alone in the final left cell.
 */
export const LAYER_SETTINGS_XREF_PROPERTIES: readonly LayerSettingsToggleSpec[] = [
  { id: 'on-off', labelKey: 'layers.settings.xref.prop.on_off' },
  { id: 'color', labelKey: 'layers.settings.xref.prop.color' },
  { id: 'freeze-thaw', labelKey: 'layers.settings.xref.prop.freeze_thaw' },
  { id: 'linetype', labelKey: 'layers.settings.xref.prop.linetype' },
  { id: 'lock-unlock', labelKey: 'layers.settings.xref.prop.lock_unlock' },
  { id: 'lineweight', labelKey: 'layers.settings.xref.prop.lineweight' },
  { id: 'plot-no-plot', labelKey: 'layers.settings.xref.prop.plot_no_plot' },
  { id: 'transparency', labelKey: 'layers.settings.xref.prop.transparency' },
  { id: 'new-vp-freeze', labelKey: 'layers.settings.xref.prop.new_vp_freeze' },
  { id: 'plot-style', labelKey: 'layers.settings.xref.prop.plot_style' },
  { id: 'description', labelKey: 'layers.settings.xref.prop.description' },
];

/** Dialog Settings checkboxes, in screenshot order. */
export const LAYER_SETTINGS_DIALOG_CHECKS: readonly LayerSettingsToggleSpec[] = [
  { id: 'apply-filter-toolbar', labelKey: 'layers.settings.dialog.apply_filter_toolbar', checked: true },
  { id: 'indicate-in-use', labelKey: 'layers.settings.dialog.indicate_in_use' },
];

export interface LayerSettingsDialogProps {
  /** Header close button, Escape, backdrop press, OK and Cancel all call this. */
  readonly onClose: () => void;
}

export function LayerSettingsDialog({ onClose }: LayerSettingsDialogProps) {
  const { t } = useI18n();
  const okRef = useRef<HTMLButtonElement | null>(null);

  // Initial focus lands on the default OK button (the only live control apart
  // from Cancel and the close button; every setting is a disabled placeholder).
  useEffect(() => {
    okRef.current?.focus?.({ preventScroll: true });
  }, []);

  // Escape closes; the dialog owns the key while open so the shell does not
  // also cancel a tool behind it.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  const pendingTitle = t('layers.settings.pending_note');
  const pendingDescribedBy = PENDING_NOTE_ID;

  return createPortal(
    <div
      className="layer-settings__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="layer-settings"
        role="dialog"
        aria-modal="true"
        aria-labelledby="layer-settings-title"
        aria-describedby={PENDING_NOTE_ID}
        data-testid="layer-settings-dialog"
      >
        <header className="layer-settings__head">
          <h2 id="layer-settings-title">
            <Icon name="layers" size={15} />
            {t('layers.settings.title')}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('layers.settings.close')}
            onClick={onClose}
          />
        </header>

        <div className="layer-settings__body">
          {/* Visible pending statement covering every disabled control. */}
          <p id={PENDING_NOTE_ID} className="layer-settings__pending">{pendingTitle}</p>

          <div className="layer-settings__columns">
            <div className="layer-settings__column">
              {/* Left top: New Layer Notification */}
              <fieldset className="layer-settings__group">
                <legend className="layer-settings__legend">
                  <label className="layer-settings__check layer-settings__group-toggle" title={pendingTitle}>
                    <input
                      type="checkbox"
                      disabled
                      defaultChecked
                      aria-describedby={pendingDescribedBy}
                    />
                    <span>{t('layers.settings.group.new_layer_notification')}</span>
                  </label>
                </legend>
                <label className="layer-settings__check" title={pendingTitle}>
                  <input
                    type="checkbox"
                    disabled
                    aria-describedby={pendingDescribedBy}
                  />
                  <span>{t('layers.settings.new_layer.evaluate_added')}</span>
                </label>
                <div className="layer-settings__stack layer-settings__stack--indent" role="radiogroup" aria-label={t('layers.settings.new_layer.evaluate_added')}>
                  {LAYER_SETTINGS_NEW_LAYER_RADIOS.map(item => (
                    <label key={item.id} className="layer-settings__check layer-settings__radio" title={pendingTitle}>
                      <input
                        type="radio"
                        name="layer-settings-evaluate"
                        value={item.id}
                        disabled
                        defaultChecked={item.checked === true}
                        aria-describedby={pendingDescribedBy}
                      />
                      <span>{t(item.labelKey)}</span>
                    </label>
                  ))}
                </div>
                <label className="layer-settings__check layer-settings__notify" title={pendingTitle}>
                  <input
                    type="checkbox"
                    disabled
                    aria-describedby={pendingDescribedBy}
                  />
                  <span>{t('layers.settings.new_layer.notify')}</span>
                </label>
                <div className="layer-settings__grid layer-settings__grid--indent">
                  {LAYER_SETTINGS_NEW_LAYER_CHECKS.map(item => (
                    <label
                      key={item.id}
                      className={['layer-settings__check', item.wide ? 'layer-settings__check--wide' : ''].filter(Boolean).join(' ')}
                      title={pendingTitle}
                    >
                      <input
                        type="checkbox"
                        disabled
                        aria-describedby={pendingDescribedBy}
                      />
                      <span>{t(item.labelKey)}</span>
                    </label>
                  ))}
                </div>
              </fieldset>

              {/* Left bottom: Isolate Layer Settings */}
              <fieldset className="layer-settings__group">
                <legend className="layer-settings__legend">{t('layers.settings.group.isolate')}</legend>
                <p className="layer-settings__sublabel">{t('layers.settings.isolate.setting_for_layers')}</p>
                <label className="layer-settings__check layer-settings__radio" title={pendingTitle}>
                  <input
                    type="radio"
                    name="layer-settings-isolate"
                    value="lock-and-fade"
                    disabled
                    defaultChecked
                    aria-describedby={pendingDescribedBy}
                  />
                  <span>{t('layers.settings.isolate.lock_and_fade')}</span>
                </label>
                <div className="layer-settings__fade-row">
                  <span className="layer-settings__fade-icon" aria-hidden="true">
                    <Icon name="lock" size={13} />
                  </span>
                  <input
                    type="text"
                    className="layer-settings__fade-name"
                    value={t('layers.settings.isolate.locked_layer_fading')}
                    readOnly
                    disabled
                    aria-label={t('layers.settings.isolate.locked_layer_fading')}
                    title={pendingTitle}
                    aria-describedby={pendingDescribedBy}
                  />
                  <input
                    type="text"
                    className="layer-settings__fade-value"
                    value={t('layers.settings.isolate.fade_value')}
                    readOnly
                    disabled
                    aria-label={t('layers.settings.isolate.fade_value_label')}
                    title={pendingTitle}
                    aria-describedby={pendingDescribedBy}
                  />
                </div>
                <label className="layer-settings__check layer-settings__radio" title={pendingTitle}>
                  <input
                    type="radio"
                    name="layer-settings-isolate"
                    value="off"
                    disabled
                    aria-describedby={pendingDescribedBy}
                  />
                  <span>{t('layers.settings.isolate.off')}</span>
                </label>
                <p className="layer-settings__sublabel layer-settings__sublabel--spaced">
                  {t('layers.settings.isolate.paper_space_use')}
                </p>
                <div className="layer-settings__stack layer-settings__stack--indent-small" role="radiogroup" aria-label={t('layers.settings.isolate.paper_space_use')}>
                  <label className="layer-settings__check layer-settings__radio" title={pendingTitle}>
                    <input
                      type="radio"
                      name="layer-settings-paper"
                      value="off"
                      disabled
                      aria-describedby={pendingDescribedBy}
                    />
                    <span>{t('layers.settings.isolate.vp_off')}</span>
                  </label>
                  <label className="layer-settings__check layer-settings__radio" title={pendingTitle}>
                    <input
                      type="radio"
                      name="layer-settings-paper"
                      value="vp-freeze"
                      disabled
                      aria-describedby={pendingDescribedBy}
                    />
                    <span>{t('layers.settings.isolate.vp_freeze')}</span>
                  </label>
                </div>
              </fieldset>
            </div>

            <div className="layer-settings__column">
              {/* Right top: Xref Layer Settings */}
              <fieldset className="layer-settings__group">
                <legend className="layer-settings__legend">{t('layers.settings.group.xref')}</legend>
                <label className="layer-settings__check layer-settings__radio" title={pendingTitle}>
                  <input
                    type="radio"
                    name="layer-settings-xref"
                    value="retain"
                    disabled
                    defaultChecked
                    aria-describedby={pendingDescribedBy}
                  />
                  <span>{t('layers.settings.xref.retain')}</span>
                </label>
                <label className="layer-settings__check layer-settings__indent" title={pendingTitle}>
                  <input
                    type="checkbox"
                    disabled
                    aria-describedby={pendingDescribedBy}
                  />
                  <span>{t('layers.settings.xref.reload_except_overrides')}</span>
                </label>
                <div className="layer-settings__grid layer-settings__grid--indent">
                  {LAYER_SETTINGS_XREF_PROPERTIES.map(item => (
                    <label
                      key={item.id}
                      className={['layer-settings__check', item.wide ? 'layer-settings__check--wide' : ''].filter(Boolean).join(' ')}
                      title={pendingTitle}
                    >
                      <input
                        type="checkbox"
                        disabled
                        aria-describedby={pendingDescribedBy}
                      />
                      <span>{t(item.labelKey)}</span>
                    </label>
                  ))}
                </div>
                <label className="layer-settings__check layer-settings__radio layer-settings__radio--group-end" title={pendingTitle}>
                  <input
                    type="radio"
                    name="layer-settings-xref"
                    value="dont-retain"
                    disabled
                    aria-describedby={pendingDescribedBy}
                  />
                  <span>{t('layers.settings.xref.dont_retain')}</span>
                </label>
                <label className="layer-settings__check layer-settings__notify" title={pendingTitle}>
                  <input
                    type="checkbox"
                    disabled
                    aria-describedby={pendingDescribedBy}
                  />
                  <span>{t('layers.settings.xref.treat_by_layer')}</span>
                </label>
              </fieldset>

              {/* Right middle: Override Display Settings */}
              <fieldset className="layer-settings__group">
                <legend className="layer-settings__legend">{t('layers.settings.group.override_display')}</legend>
                <label className="layer-settings__check" title={pendingTitle}>
                  <input
                    type="checkbox"
                    disabled
                    defaultChecked
                    aria-describedby={pendingDescribedBy}
                  />
                  <span>{t('layers.settings.override.enable_background')}</span>
                </label>
                <label className="layer-settings__combo-label" htmlFor="layer-settings-viewport-color">
                  {t('layers.settings.override.viewport_label')}
                </label>
                <div className="layer-settings__combo">
                  <span
                    className="layer-settings__swatch"
                    style={{ background: LAYER_SETTINGS_OVERRIDE_COLOR }}
                    aria-hidden="true"
                  />
                  <select
                    id="layer-settings-viewport-color"
                    className="layer-settings__select"
                    disabled
                    title={pendingTitle}
                    aria-describedby={pendingDescribedBy}
                  >
                    <option>{t('layers.settings.override.color_value')}</option>
                  </select>
                  <Icon name="chevronDown" size={12} />
                </div>
                <label className="layer-settings__combo-label" htmlFor="layer-settings-xref-color">
                  {t('layers.settings.override.xref_label')}
                </label>
                <div className="layer-settings__combo">
                  <span
                    className="layer-settings__swatch"
                    style={{ background: LAYER_SETTINGS_OVERRIDE_COLOR }}
                    aria-hidden="true"
                  />
                  <select
                    id="layer-settings-xref-color"
                    className="layer-settings__select"
                    disabled
                    title={pendingTitle}
                    aria-describedby={pendingDescribedBy}
                  >
                    <option>{t('layers.settings.override.color_value')}</option>
                  </select>
                  <Icon name="chevronDown" size={12} />
                </div>
                <p className="layer-settings__note">{t('layers.settings.override.color_hint')}</p>
              </fieldset>

              {/* Right bottom: Dialog Settings */}
              <fieldset className="layer-settings__group">
                <legend className="layer-settings__legend">{t('layers.settings.group.dialog')}</legend>
                {LAYER_SETTINGS_DIALOG_CHECKS.map(item => (
                  <label key={item.id} className="layer-settings__check" title={pendingTitle}>
                    <input
                      type="checkbox"
                      disabled
                      defaultChecked={item.checked === true}
                      aria-describedby={pendingDescribedBy}
                    />
                    <span>{t(item.labelKey)}</span>
                  </label>
                ))}
              </fieldset>
            </div>
          </div>
        </div>

        <footer className="layer-settings__footer">
          <span className="layer-settings__spacer" />
          <Button
            ref={okRef}
            variant="ghost"
            size="xs"
            className="layer-settings__ok"
            onClick={onClose}
          >
            {t('layers.settings.ok')}
          </Button>
          <Button
            variant="ghost"
            size="xs"
            className="layer-settings__cancel"
            onClick={onClose}
          >
            {t('layers.settings.cancel')}
          </Button>
          <Button
            variant="ghost"
            size="xs"
            className="layer-settings__help"
            disabled
            title={t('layers.settings.pending_help')}
            aria-describedby={PENDING_NOTE_ID}
          >
            {t('layers.settings.help')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
