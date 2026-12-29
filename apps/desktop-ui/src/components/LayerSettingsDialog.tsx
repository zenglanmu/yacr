// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Layer Settings dialog: two-column layout matching the reference dialog.
//
// Left column: `New Layer Notification`, `Isolate Layer Settings`.
// Right column: `Xref Layer Settings`, `Override Display Settings`, `Dialog Settings`.
// Every field, label, control type and pair of columns follows that layout.
//
// The modelled controls read seven system variables from the live status
// (`LAYEREVALCTL`, `LAYEREVAL`, `LAYERNOTIFY`, `VISRETAIN`, `VISRETAINMODE`,
// `XREFOVERRIDE`, `SHOWLAYERUSAGE`) and edit a local draft. `OK` writes only the changed rows
// through `SETVAR NAME VALUE`, one awaited command at a time; a failure keeps
// the dialog open with the host's own message. Controls whose row is missing
// or malformed stay disabled with a short neutral "Currently unavailable"
// title, and fields without a model stay disabled. `Cancel`, Escape, the
// backdrop and the header close button discard the draft.
//
// Portalled to `document.body` like the other layer dialogs: the palette window
// animates with a transform and clips children with `overflow: hidden`. Initial
// focus lands on the default `OK` button, and the palette hands focus back to
// the Settings gear on close.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  LAYER_NOTIFY_BITS,
  VISRETAIN_MODE_BITS,
  layerSettingsDraft,
  layerSettingsFromStatus,
  layerSettingsSetCommands,
  setEvalCtl,
  setEvalEnabled,
  setEvalMode,
  setNotifyEnabled,
  setRetain,
  setShowUsage,
  setVisRetainReloadEnabled,
  setXrefOverride,
  toggleNotifyBit,
  toggleVisRetainModeBit,
  visRetainReloadEnabled,
} from '../layers/layer-settings.ts';
import type {
  LayerSettingsDraft,
  LayerSettingsValueKey,
} from '../layers/layer-settings.ts';
import './layer-settings-dialog.css';

/** Swatch color shown in both disabled override color combos. */
export const LAYER_SETTINGS_OVERRIDE_COLOR = '#6AB6E2';

const UNAVAILABLE_NOTE_ID = 'layer-settings-unavailable';

export interface LayerSettingsToggleSpec {
  readonly id: string;
  readonly labelKey: string;
  /** Spans both columns of the two-column property grid. */
  readonly wide?: boolean;
  /** `LAYEREVAL` mode written by an evaluation radio. */
  readonly mode?: 1 | 2;
  /** `LAYERNOTIFY` bit toggled by an event checkbox. */
  readonly bit?: number;
  /** Modelled sysvar field edited by a live checkbox. */
  readonly field?: 'showUsage';
}

/**
 * `Evaluate new xref layers only` / `Evaluate all new layers`: the xref-only
 * radio is selected under the evaluation checkbox when evaluation is on.
 */
export const LAYER_SETTINGS_NEW_LAYER_RADIOS: readonly LayerSettingsToggleSpec[] = [
  { id: 'evaluate-xref-only', labelKey: 'layers.settings.new_layer.evaluate_xref_only', mode: 1 },
  { id: 'evaluate-all', labelKey: 'layers.settings.new_layer.evaluate_all', mode: 2 },
];

/** The notification event checkboxes, in layout row order. */
export const LAYER_SETTINGS_NEW_LAYER_CHECKS: readonly LayerSettingsToggleSpec[] = [
  { id: 'open', labelKey: 'layers.settings.new_layer.open', bit: LAYER_NOTIFY_BITS.open },
  { id: 'save', labelKey: 'layers.settings.new_layer.save', bit: LAYER_NOTIFY_BITS.save },
  {
    id: 'attach-reload-xrefs',
    labelKey: 'layers.settings.new_layer.attach_reload_xrefs',
    bit: LAYER_NOTIFY_BITS.attachReloadXrefs,
  },
  { id: 'insert', labelKey: 'layers.settings.new_layer.insert', bit: LAYER_NOTIFY_BITS.insert },
  {
    id: 'restore-layer-state',
    labelKey: 'layers.settings.new_layer.restore_layer_state',
    bit: LAYER_NOTIFY_BITS.restoreLayerState,
  },
  {
    id: 'display-alert-plot',
    labelKey: 'layers.settings.new_layer.display_alert_plot',
    bit: LAYER_NOTIFY_BITS.plot,
    wide: true,
  },
];

/**
 * The 11 Xref-layer property checkboxes in reading order: two per row, left
 * then right, with `Description` alone in the final left cell.
 */
export const LAYER_SETTINGS_XREF_PROPERTIES: readonly LayerSettingsToggleSpec[] = [
  {
    id: 'on-off',
    labelKey: 'layers.settings.xref.prop.on_off',
    bit: VISRETAIN_MODE_BITS.onOff,
  },
  {
    id: 'color',
    labelKey: 'layers.settings.xref.prop.color',
    bit: VISRETAIN_MODE_BITS.color,
  },
  {
    id: 'freeze-thaw',
    labelKey: 'layers.settings.xref.prop.freeze_thaw',
    bit: VISRETAIN_MODE_BITS.freezeThaw,
  },
  {
    id: 'linetype',
    labelKey: 'layers.settings.xref.prop.linetype',
    bit: VISRETAIN_MODE_BITS.linetype,
  },
  {
    id: 'lock-unlock',
    labelKey: 'layers.settings.xref.prop.lock_unlock',
    bit: VISRETAIN_MODE_BITS.lockUnlock,
  },
  {
    id: 'lineweight',
    labelKey: 'layers.settings.xref.prop.lineweight',
    bit: VISRETAIN_MODE_BITS.lineweight,
  },
  {
    id: 'plot-no-plot',
    labelKey: 'layers.settings.xref.prop.plot_no_plot',
    bit: VISRETAIN_MODE_BITS.plotNoPlot,
  },
  {
    id: 'transparency',
    labelKey: 'layers.settings.xref.prop.transparency',
    bit: VISRETAIN_MODE_BITS.transparency,
  },
  {
    id: 'new-vp-freeze',
    labelKey: 'layers.settings.xref.prop.new_vp_freeze',
    bit: VISRETAIN_MODE_BITS.newVpFreeze,
  },
  {
    id: 'plot-style',
    labelKey: 'layers.settings.xref.prop.plot_style',
    bit: VISRETAIN_MODE_BITS.plotStyle,
  },
  // Description has no layer field in this database: no bit is wired and the
  // checkbox stays disabled with the short neutral reason.
  { id: 'description', labelKey: 'layers.settings.xref.prop.description' },
];

/** Dialog Settings checkboxes, in layout order; only usage indication is live. */
export const LAYER_SETTINGS_DIALOG_CHECKS: readonly LayerSettingsToggleSpec[] = [
  { id: 'apply-filter-toolbar', labelKey: 'layers.settings.dialog.apply_filter_toolbar' },
  { id: 'indicate-in-use', labelKey: 'layers.settings.dialog.indicate_in_use', field: 'showUsage' },
];

export interface LayerSettingsDialogProps {
  /** Header close button, Escape, backdrop press, OK and Cancel call this. */
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function LayerSettingsDialog({ onClose }: LayerSettingsDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const okRef = useRef<HTMLButtonElement | null>(null);

  const live = useMemo(
    () => layerSettingsFromStatus(shell.status),
    [shell.status?.systemVariables],
  );
  const [draft, setDraft] = useState<LayerSettingsDraft | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const activeDraft = draft ?? (live ? layerSettingsDraft(live) : null);
  const commands = live !== null && activeDraft !== null
    ? layerSettingsSetCommands(live.live, activeDraft)
    : [];

  // Initial focus lands on the default OK button.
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

  const unavailable = t('layers.settings.unavailable');
  const helpUnavailable = t('layers.settings.help_unavailable');
  const describedBy = UNAVAILABLE_NOTE_ID;

  const fieldDisabled = (key: LayerSettingsValueKey): boolean =>
    busy || activeDraft === null || activeDraft[key] === null;
  const fieldTitle = (key: LayerSettingsValueKey): string | undefined =>
    fieldDisabled(key) ? unavailable : undefined;
  const fieldDescribedBy = (key: LayerSettingsValueKey): string | undefined =>
    fieldDisabled(key) ? describedBy : undefined;
  const evalEnabled = activeDraft !== null
    && (activeDraft.eval === 1 || activeDraft.eval === 2);
  const notifyEnabled = activeDraft !== null
    && activeDraft.notify !== null
    && activeDraft.notify !== 0;
  // `VISRETAINMODE` only applies while `VISRETAIN` keeps overrides; its group
  // stays disabled when the user picks "Don't retain" (the value is kept in
  // the draft and becomes editable again when "Retain" is selected).
  const visRetainMissing = fieldDisabled('visRetainMode');
  const retainMissing = fieldDisabled('retain');
  const reloadDisabled = visRetainMissing
    || retainMissing
    || activeDraft?.retain === false;
  const reloadTitle = visRetainMissing || retainMissing
    ? unavailable
    : activeDraft?.retain === false
      ? t('layers.settings.xref.reload_retain_hint')
      : undefined;
  const reloadDescribedBy = visRetainMissing || retainMissing ? describedBy : undefined;
  const reloadChecked = activeDraft !== null
    && visRetainReloadEnabled(activeDraft.visRetainMode);

  function update(next: (current: LayerSettingsDraft) => LayerSettingsDraft) {
    if (live === null) return;
    const base = layerSettingsDraft(live);
    setError(null);
    setDraft(previous => next(previous ?? base));
  }

  async function apply() {
    if (busy) { onClose(); return; }
    if (commands.length === 0) { onClose(); return; }
    setBusy(true);
    setError(null);
    try {
      for (const command of commands) {
        await shell.submitCommand(command);
      }
      onClose();
    } catch (reason) {
      setError(reasonText(reason));
    } finally {
      setBusy(false);
    }
  }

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
          {/* Short neutral description referenced by the disabled controls. */}
          <p id={UNAVAILABLE_NOTE_ID} className="sr-only">{unavailable}</p>

          <div className="layer-settings__columns">
            <div className="layer-settings__column">
              {/* Left top: New Layer Notification */}
              <fieldset className="layer-settings__group">
                <legend className="layer-settings__legend">
                  <label className="layer-settings__check layer-settings__group-toggle" title={fieldTitle('evalCtl')}>
                    <input
                      type="checkbox"
                      checked={activeDraft?.evalCtl === true}
                      disabled={fieldDisabled('evalCtl')}
                      title={fieldTitle('evalCtl')}
                      aria-describedby={fieldDescribedBy('evalCtl')}
                      onChange={event => update(draft => setEvalCtl(draft, event.target.checked))}
                    />
                    <span>{t('layers.settings.group.new_layer_notification')}</span>
                  </label>
                </legend>
                <label className="layer-settings__check" title={fieldTitle('eval')}>
                  <input
                    type="checkbox"
                    checked={evalEnabled}
                    disabled={fieldDisabled('eval')}
                    title={fieldTitle('eval')}
                    aria-describedby={fieldDescribedBy('eval')}
                    onChange={event => update(draft => setEvalEnabled(draft, event.target.checked))}
                  />
                  <span>{t('layers.settings.new_layer.evaluate_added')}</span>
                </label>
                <div className="layer-settings__stack layer-settings__stack--indent" role="radiogroup" aria-label={t('layers.settings.new_layer.evaluate_added')}>
                  {LAYER_SETTINGS_NEW_LAYER_RADIOS.map(item => {
                    const disabled = fieldDisabled('eval') || !evalEnabled;
                    return (
                      <label key={item.id} className="layer-settings__check layer-settings__radio" title={fieldTitle('eval')}>
                        <input
                          type="radio"
                          name="layer-settings-evaluate"
                          value={item.id}
                          checked={activeDraft?.eval === item.mode}
                          disabled={disabled}
                          title={fieldTitle('eval')}
                          aria-describedby={fieldDescribedBy('eval')}
                          onChange={() => update(draft => setEvalMode(draft, item.mode ?? 1))}
                        />
                        <span>{t(item.labelKey)}</span>
                      </label>
                    );
                  })}
                </div>
                <label className="layer-settings__check layer-settings__notify" title={fieldTitle('notify')}>
                  <input
                    type="checkbox"
                    checked={notifyEnabled}
                    disabled={fieldDisabled('notify')}
                    title={fieldTitle('notify')}
                    aria-describedby={fieldDescribedBy('notify')}
                    onChange={event => update(draft => setNotifyEnabled(draft, event.target.checked))}
                  />
                  <span>{t('layers.settings.new_layer.notify')}</span>
                </label>
                <div className="layer-settings__grid layer-settings__grid--indent">
                  {LAYER_SETTINGS_NEW_LAYER_CHECKS.map(item => {
                    const disabled = fieldDisabled('notify') || !notifyEnabled;
                    const checked = activeDraft !== null
                      && activeDraft.notify !== null
                      && item.bit !== undefined
                      && (activeDraft.notify & item.bit) !== 0;
                    return (
                      <label
                        key={item.id}
                        className={['layer-settings__check', item.wide ? 'layer-settings__check--wide' : ''].filter(Boolean).join(' ')}
                        title={fieldTitle('notify')}
                      >
                        <input
                          type="checkbox"
                          checked={checked}
                          disabled={disabled}
                          title={fieldTitle('notify')}
                          aria-describedby={fieldDescribedBy('notify')}
                          onChange={() => update(draft => toggleNotifyBit(draft, item.bit ?? 0))}
                        />
                        <span>{t(item.labelKey)}</span>
                      </label>
                    );
                  })}
                </div>
              </fieldset>

              {/* Left bottom: Isolate Layer Settings */}
              <fieldset className="layer-settings__group">
                <legend className="layer-settings__legend">{t('layers.settings.group.isolate')}</legend>
                <p className="layer-settings__sublabel">{t('layers.settings.isolate.setting_for_layers')}</p>
                <label className="layer-settings__check layer-settings__radio" title={unavailable}>
                  <input
                    type="radio"
                    name="layer-settings-isolate"
                    value="lock-and-fade"
                    disabled
                    defaultChecked
                    title={unavailable}
                    aria-describedby={describedBy}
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
                    title={unavailable}
                    aria-describedby={describedBy}
                  />
                  <input
                    type="text"
                    className="layer-settings__fade-value"
                    value={t('layers.settings.isolate.fade_value')}
                    readOnly
                    disabled
                    aria-label={t('layers.settings.isolate.fade_value_label')}
                    title={unavailable}
                    aria-describedby={describedBy}
                  />
                </div>
                <label className="layer-settings__check layer-settings__radio" title={unavailable}>
                  <input
                    type="radio"
                    name="layer-settings-isolate"
                    value="off"
                    disabled
                    title={unavailable}
                    aria-describedby={describedBy}
                  />
                  <span>{t('layers.settings.isolate.off')}</span>
                </label>
                <p className="layer-settings__sublabel layer-settings__sublabel--spaced">
                  {t('layers.settings.isolate.paper_space_use')}
                </p>
                <div className="layer-settings__stack layer-settings__stack--indent-small" role="radiogroup" aria-label={t('layers.settings.isolate.paper_space_use')}>
                  <label className="layer-settings__check layer-settings__radio" title={unavailable}>
                    <input
                      type="radio"
                      name="layer-settings-paper"
                      value="off"
                      disabled
                      title={unavailable}
                      aria-describedby={describedBy}
                    />
                    <span>{t('layers.settings.isolate.vp_off')}</span>
                  </label>
                  <label className="layer-settings__check layer-settings__radio" title={unavailable}>
                    <input
                      type="radio"
                      name="layer-settings-paper"
                      value="vp-freeze"
                      disabled
                      title={unavailable}
                      aria-describedby={describedBy}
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
                <label className="layer-settings__check layer-settings__radio" title={fieldTitle('retain')}>
                  <input
                    type="radio"
                    name="layer-settings-xref"
                    value="retain"
                    checked={activeDraft?.retain === true}
                    disabled={fieldDisabled('retain')}
                    title={fieldTitle('retain')}
                    aria-describedby={fieldDescribedBy('retain')}
                    onChange={() => update(draft => setRetain(draft, true))}
                  />
                  <span>{t('layers.settings.xref.retain')}</span>
                </label>
                <label className="layer-settings__check layer-settings__indent" title={reloadTitle}>
                  <input
                    type="checkbox"
                    checked={reloadChecked}
                    disabled={reloadDisabled}
                    title={reloadTitle}
                    aria-describedby={reloadDescribedBy}
                    onChange={event => update(draft => setVisRetainReloadEnabled(draft, event.target.checked))}
                  />
                  <span>{t('layers.settings.xref.reload_except_overrides')}</span>
                </label>
                <div className="layer-settings__grid layer-settings__grid--indent">
                  {LAYER_SETTINGS_XREF_PROPERTIES.map(item => {
                    const unsupported = item.bit === undefined;
                    const checked = !unsupported
                      && activeDraft !== null
                      && activeDraft.visRetainMode !== null
                      && (activeDraft.visRetainMode & (item.bit ?? 0)) !== 0;
                    const disabled = unsupported || reloadDisabled;
                    const title = unsupported
                      ? unavailable
                      : reloadTitle;
                    return (
                      <label
                        key={item.id}
                        className={['layer-settings__check', item.wide ? 'layer-settings__check--wide' : ''].filter(Boolean).join(' ')}
                        title={title}
                      >
                        <input
                          type="checkbox"
                          checked={checked}
                          disabled={disabled}
                          title={title}
                          aria-describedby={unsupported ? describedBy : reloadDescribedBy}
                          onChange={() => update(draft => toggleVisRetainModeBit(draft, item.bit ?? 0))}
                        />
                        <span>{t(item.labelKey)}</span>
                      </label>
                    );
                  })}
                </div>
                <label className="layer-settings__check layer-settings__radio layer-settings__radio--group-end" title={fieldTitle('retain')}>
                  <input
                    type="radio"
                    name="layer-settings-xref"
                    value="dont-retain"
                    checked={activeDraft?.retain === false}
                    disabled={fieldDisabled('retain')}
                    title={fieldTitle('retain')}
                    aria-describedby={fieldDescribedBy('retain')}
                    onChange={() => update(draft => setRetain(draft, false))}
                  />
                  <span>{t('layers.settings.xref.dont_retain')}</span>
                </label>
                <label className="layer-settings__check layer-settings__notify" title={fieldTitle('xrefOverride')}>
                  <input
                    type="checkbox"
                    checked={activeDraft?.xrefOverride === true}
                    disabled={fieldDisabled('xrefOverride')}
                    title={fieldTitle('xrefOverride')}
                    aria-describedby={fieldDescribedBy('xrefOverride')}
                    onChange={event => update(draft => setXrefOverride(draft, event.target.checked))}
                  />
                  <span>{t('layers.settings.xref.treat_by_layer')}</span>
                </label>
              </fieldset>

              {/* Right middle: Override Display Settings */}
              <fieldset className="layer-settings__group">
                <legend className="layer-settings__legend">{t('layers.settings.group.override_display')}</legend>
                <label className="layer-settings__check" title={unavailable}>
                  <input
                    type="checkbox"
                    disabled
                    defaultChecked
                    title={unavailable}
                    aria-describedby={describedBy}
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
                    title={unavailable}
                    aria-describedby={describedBy}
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
                    title={unavailable}
                    aria-describedby={describedBy}
                  >
                    <option>{t('layers.settings.override.color_value')}</option>
                  </select>
                  <Icon name="chevronDown" size={12} />
                </div>
              </fieldset>

              {/* Right bottom: Dialog Settings */}
              <fieldset className="layer-settings__group">
                <legend className="layer-settings__legend">{t('layers.settings.group.dialog')}</legend>
                {LAYER_SETTINGS_DIALOG_CHECKS.map(item => item.field === 'showUsage' ? (
                  <label key={item.id} className="layer-settings__check" title={fieldTitle('showUsage')}>
                    <input
                      type="checkbox"
                      checked={activeDraft?.showUsage === true}
                      disabled={fieldDisabled('showUsage')}
                      title={fieldTitle('showUsage')}
                      aria-describedby={fieldDescribedBy('showUsage')}
                      onChange={event => update(draft => setShowUsage(draft, event.target.checked))}
                    />
                    <span>{t(item.labelKey)}</span>
                  </label>
                ) : (
                  <label key={item.id} className="layer-settings__check" title={unavailable}>
                    <input
                      type="checkbox"
                      disabled
                      title={unavailable}
                      aria-describedby={describedBy}
                    />
                    <span>{t(item.labelKey)}</span>
                  </label>
                ))}
              </fieldset>
            </div>
          </div>

          {error !== null ? <p className="layer-settings__error" role="alert">{error}</p> : null}
        </div>

        <footer className="layer-settings__footer">
          <span className="layer-settings__spacer" />
          <Button
            ref={okRef}
            variant="ghost"
            size="xs"
            className="layer-settings__ok"
            onClick={() => { void apply(); }}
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
            title={helpUnavailable}
            aria-describedby={UNAVAILABLE_NOTE_ID}
          >
            {t('layers.settings.help')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
