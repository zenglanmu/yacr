// AutoCAD 2024-style Drafting Settings dialog (bare DSETTINGS).
//
// Chrome-local modal: the host reports the drafting switches in `cad_status`
// and owns every write. Snap/Grid/Object Snap write through the real typed
// command funnel (`SETVAR SNAP|GRID ON|OFF`, `SETVAR SNAPUNIT <spacing>` and the
// toggling `OSNAP` selector); Dynamic Input writes the persisted `dynMode` and
// `dynamicPrompt` settings through `cad_set_setting`. No control mirrors a local
// value: after a write the next `cad_status` echo decides what is checked.
//
// The dialog mirrors the AutoCAD 2024 page list exactly (seven tabs). Only
// modelled data gets a control. Grid X/Y spacing, snap type, polar tracking,
// object snap tracking, 3D object snap, Quick Properties and Selection Cycling
// are not modelled by this host, so those pages show an explicit boundary
// sentence instead of disabled or fake controls.
import React, { useEffect, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import { writeSetting } from '../options/options.ts';
import { statusDynamicPrompt, statusDynMode } from '../cad/dynamic-input.ts';
import {
  OSNAP_MODE_BITS,
  osnapModeAllows,
  osnapModeWithBit,
  osnapModeWithModelledBits,
  statusQpLocation,
  statusQpMode,
  statusOsnapMode,
} from '../cad/cad-status-shape.ts';
import './drafting-settings.css';

/** The seven AutoCAD 2024 pages, in the official order. */
export type DraftingSettingsTabId =
  | 'snapGrid'
  | 'polarTracking'
  | 'objectSnap'
  | 'objectSnap3d'
  | 'dynamicInput'
  | 'quickProperties'
  | 'selectionCycling';

/** One page of the tab strip. */
export interface DraftingSettingsTab {
  readonly id: DraftingSettingsTabId;
  readonly labelKey: string;
  readonly icon: IconName;
}

export const DRAFTING_SETTINGS_TABS: readonly DraftingSettingsTab[] = Object.freeze([
  { id: 'snapGrid', labelKey: 'drafting_settings.tab.snap_grid', icon: 'snap' },
  { id: 'polarTracking', labelKey: 'drafting_settings.tab.polar_tracking', icon: 'angle' },
  { id: 'objectSnap', labelKey: 'drafting_settings.tab.object_snap', icon: 'point' },
  { id: 'objectSnap3d', labelKey: 'drafting_settings.tab.object_snap_3d', icon: 'orbit' },
  { id: 'dynamicInput', labelKey: 'drafting_settings.tab.dynamic_input', icon: 'terminal' },
  { id: 'quickProperties', labelKey: 'drafting_settings.tab.quick_properties', icon: 'properties' },
  { id: 'selectionCycling', labelKey: 'drafting_settings.tab.selection_cycling', icon: 'select' },
]);

const PANEL_ID = 'drafting-settings-panel';
const TAB_ID_PREFIX = 'drafting-settings-tab-';

/** One object snap mode row on the AutoCAD 2024 Object Snap page. */
export interface ObjectSnapModeItem {
  readonly id: string;
  readonly labelKey: string;
  /** The AutoCAD 2024 `OSMODE` bit for this mode. */
  readonly bit: number;
  /**
   * Whether the host snap engine produces candidates for this mode. The eight
   * unmodelled rows stay disabled: their stored `OSMODE` bit is shown, but the
   * engine never honours it.
   */
  readonly modelled: boolean;
}

/**
 * The official AutoCAD 2024 Object Snap page order, two columns of seven.
 *
 * Left: Endpoint, Midpoint, Center, Geometric Center, Node, Quadrant,
 * Intersection. Right: Extension, Insertion, Perpendicular, Tangent, Nearest,
 * Apparent intersection, Parallel.
 */
export const OBJECT_SNAP_MODE_COLUMNS: readonly (readonly ObjectSnapModeItem[])[] = Object.freeze([
  Object.freeze([
    { id: 'endpoint', labelKey: 'drafting_settings.osnap.endpoint', bit: OSNAP_MODE_BITS.endpoint, modelled: true },
    { id: 'midpoint', labelKey: 'drafting_settings.osnap.midpoint', bit: OSNAP_MODE_BITS.midpoint, modelled: true },
    { id: 'center', labelKey: 'drafting_settings.osnap.center', bit: OSNAP_MODE_BITS.center, modelled: true },
    { id: 'geometric_center', labelKey: 'drafting_settings.osnap.geometric_center', bit: 1024, modelled: false },
    { id: 'node', labelKey: 'drafting_settings.osnap.node', bit: 8, modelled: false },
    { id: 'quadrant', labelKey: 'drafting_settings.osnap.quadrant', bit: OSNAP_MODE_BITS.quadrant, modelled: true },
    { id: 'intersection', labelKey: 'drafting_settings.osnap.intersection', bit: OSNAP_MODE_BITS.intersection, modelled: true },
  ]),
  Object.freeze([
    { id: 'extension', labelKey: 'drafting_settings.osnap.extension', bit: 4096, modelled: false },
    { id: 'insertion', labelKey: 'drafting_settings.osnap.insertion', bit: 64, modelled: false },
    { id: 'perpendicular', labelKey: 'drafting_settings.osnap.perpendicular', bit: OSNAP_MODE_BITS.perpendicular, modelled: true },
    { id: 'tangent', labelKey: 'drafting_settings.osnap.tangent', bit: 256, modelled: false },
    { id: 'nearest', labelKey: 'drafting_settings.osnap.nearest', bit: 512, modelled: false },
    { id: 'apparent_intersection', labelKey: 'drafting_settings.osnap.apparent_intersection', bit: 2048, modelled: false },
    { id: 'parallel', labelKey: 'drafting_settings.osnap.parallel', bit: 8192, modelled: false },
  ]),
]);

export interface DraftingSettingsDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

/**
 * The host's `SNAPUNIT` grammar: unsigned plain decimal (`digits[.digits]`)
 * with a strictly positive finite value. Signs, exponents, `5.`, `.5`, zero and
 * non-numeric text are refused locally before IPC; the host still re-validates.
 */
export function isPositiveSnapSpacing(text: string): boolean {
  if (!/^\d+(?:\.\d+)?$/.test(text)) return false;
  const value = Number(text);
  return Number.isFinite(value) && value > 0;
}

export function DraftingSettingsDialog({ onClose }: DraftingSettingsDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const status = shell.status;
  const [activeTab, setActiveTab] = useState<DraftingSettingsTabId>('snapGrid');
  const [spacingInput, setSpacingInput] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Every control below reads the host report; nothing is seeded from a local
  // mirror. An absent field disables its control (or the page) instead of
  // guessing false.
  const hasStatus = status !== null;
  const hasDocument = Boolean(status?.documentLabel) && !status?.loading;
  const snapKnown = typeof status?.snapGridEnabled === 'boolean';
  const gridKnown = typeof status?.gridEnabled === 'boolean';
  const osnapKnown = typeof status?.snapEnabled === 'boolean';
  const osnapMode = statusOsnapMode(status);
  const snapOn = snapKnown && status?.snapGridEnabled === true;
  const gridOn = gridKnown && status?.gridEnabled === true;
  const osnapOn = osnapKnown && status?.snapEnabled === true;
  const reportedSpacing = status?.snapSpacing;
  const snapSpacing = typeof reportedSpacing === 'number'
    && Number.isFinite(reportedSpacing) && reportedSpacing > 0
    ? reportedSpacing
    : null;
  const spacingText = spacingInput ?? (snapSpacing === null ? '' : String(snapSpacing));
  const spacingErrorKey = spacingInput !== null && !isPositiveSnapSpacing(spacingText.trim())
    ? 'drafting_settings.error.snap_spacing_invalid'
    : null;
  const spacingChanged = spacingInput !== null
    && snapSpacing !== null
    && spacingText.trim() !== String(snapSpacing);

  const mode = statusDynMode(status);
  const pointerInput = (mode & 1) !== 0;
  const dimensionInput = (mode & 2) !== 0;
  const dynamicPrompt = statusDynamicPrompt(status);
  // Quick Properties session tokens: the checkbox mirrors QPMODE > 0 (so 2,
  // the CUI-supported mode, reads as on for all objects here), and QPLOCATION
  // is only echoed into the disabled placement radios.
  const qpMode = statusQpMode(status);
  const qpLocation = statusQpLocation(status);
  const qpOn = qpMode !== null && qpMode > 0;

  const snapAdmitted = shell.canCommand('SETVAR SNAP ON');
  const gridAdmitted = shell.canCommand('SETVAR GRID ON');
  const spacingAdmitted = shell.canCommand('SETVAR SNAPUNIT 1');
  const osnapAdmitted = shell.canCommand('OSNAP');
  const osnapModeAdmitted = shell.canCommand('SETVAR OSMODE 0');
  const qpAdmitted = shell.canCommand('SETVAR QPMODE 0');

  const snapDisabled = busy || !hasDocument || !snapKnown || !snapAdmitted;
  const gridDisabled = busy || !hasDocument || !gridKnown || !gridAdmitted;
  const spacingDisabled = busy || !hasDocument || snapSpacing === null;
  const spacingApplyDisabled = spacingDisabled || !spacingAdmitted
    || !spacingChanged || spacingErrorKey !== null;
  const osnapDisabled = busy || !hasDocument || !osnapKnown || !osnapAdmitted;
  const osnapModeDisabled = busy || !hasDocument || osnapMode === null || !osnapModeAdmitted;
  const dynamicDisabled = busy || !hasStatus;
  const qpDisabled = busy || !hasDocument || qpMode === null || !qpAdmitted;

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

  async function runCommand(line: string): Promise<boolean> {
    if (busy) return false;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      return true;
    } catch (reason) {
      setError(t('drafting_settings.error.command_failed', { reason: reasonText(reason) }));
      return false;
    } finally {
      setBusy(false);
    }
  }

  async function toggleSnap(next: boolean) {
    if (snapDisabled || next === snapOn) return;
    await runCommand(next ? 'SETVAR SNAP ON' : 'SETVAR SNAP OFF');
  }

  async function toggleGrid(next: boolean) {
    if (gridDisabled || next === gridOn) return;
    await runCommand(next ? 'SETVAR GRID ON' : 'SETVAR GRID OFF');
  }

  async function applySnapSpacing(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (spacingApplyDisabled) return;
    const ok = await runCommand(`SETVAR SNAPUNIT ${spacingText.trim()}`);
    // The echoed `cad_status.snapSpacing` is the authority: dropping the local
    // draft shows the host's value again until the next status arrives.
    if (ok) setSpacingInput(null);
  }

  async function toggleObjectSnap(next: boolean) {
    // `OSNAP` is a toggle, so it is only sent when the requested state differs
    // from the host-reported one; the host echo then paints the checkbox.
    if (osnapDisabled || next === osnapOn) return;
    await runCommand('OSNAP');
  }

  async function toggleOsnapMode(bit: number, next: boolean) {
    // One real write per click: compute the next OSMODE mask and send it. The
    // host echo (cad_status.osnapMode) is the only checked state, so no local
    // optimistic mirror exists.
    if (osnapModeDisabled || osnapMode === null) return;
    if (osnapModeAllows(osnapMode, bit) === next) return;
    await runCommand(`SETVAR OSMODE ${osnapModeWithBit(osnapMode, bit, next)}`);
  }

  async function setAllOsnapModes(next: boolean) {
    // Select All / Clear All write the six modelled bits only; unmodelled
    // bits already stored in OSMODE are preserved verbatim.
    if (osnapModeDisabled || osnapMode === null) return;
    await runCommand(`SETVAR OSMODE ${osnapModeWithModelledBits(osnapMode, next)}`);
  }

  async function writeInteraction(key: 'dynMode' | 'dynamicPrompt', value: number | boolean) {
    if (dynamicDisabled) return;
    setBusy(true);
    setError(null);
    try {
      const result = await writeSetting(invoke, key, value);
      if (result.kind !== 'accepted') {
        setError(t('drafting_settings.error.settings_refused', { reason: result.code }));
      }
    } catch (reason) {
      setError(t('drafting_settings.error.settings_refused', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  function setPointerInput(next: boolean) {
    void writeInteraction('dynMode', next ? (mode | 1) : (mode & ~1));
  }

  function setDimensionInput(next: boolean) {
    void writeInteraction('dynMode', next ? (mode | 2) : (mode & ~2));
  }

  function setDynamicPrompts(next: boolean) {
    void writeInteraction('dynamicPrompt', next);
  }

  async function toggleQuickProperties(next: boolean) {
    // One real SETVAR write per click: checking turns automatic display on
    // with QPMODE 1, unchecking writes QPMODE 0. The next cad_status.qpMode
    // echo is the only checked state; an existing QPMODE 2 stays stored until
    // the user changes it.
    if (qpDisabled || next === qpOn) return;
    await runCommand(`SETVAR QPMODE ${next ? 1 : 0}`);
  }

  async function selectAllQuickObjects() {
    // The All objects radio is QPMODE 1. QPMODE 2 (CUI-supported objects) is
    // shown as checked-disabled on the second radio and is normalised to 1
    // only when the user picks All objects.
    if (qpDisabled || qpMode === 1) return;
    await runCommand('SETVAR QPMODE 1');
  }

  async function confirmOk() {
    if (busy) return;
    if (spacingInput !== null && !isPositiveSnapSpacing(spacingText.trim())) {
      setActiveTab('snapGrid');
      setError(t('drafting_settings.error.snap_spacing_invalid'));
      return;
    }
    if (spacingInput !== null && spacingChanged && !spacingDisabled && spacingAdmitted) {
      const ok = await runCommand(`SETVAR SNAPUNIT ${spacingText.trim()}`);
      if (!ok) return;
      setSpacingInput(null);
    }
    onClose();
  }

  function onTabKeyDown(event: React.KeyboardEvent<HTMLDivElement>) {
    const index = DRAFTING_SETTINGS_TABS.findIndex(tab => tab.id === activeTab);
    if (index === -1) return;
    const last = DRAFTING_SETTINGS_TABS.length - 1;
    let nextIndex: number | null = null;
    if (event.key === 'ArrowRight' || event.key === 'ArrowDown') nextIndex = index === last ? 0 : index + 1;
    else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') nextIndex = index === 0 ? last : index - 1;
    else if (event.key === 'Home') nextIndex = 0;
    else if (event.key === 'End') nextIndex = last;
    if (nextIndex === null) return;
    event.preventDefault();
    const target = DRAFTING_SETTINGS_TABS[nextIndex];
    setActiveTab(target.id);
    document.getElementById(`${TAB_ID_PREFIX}${target.id}`)?.focus();
  }

  const noDocumentNotice = (
    <p className="drafting-settings__notice" role="status">{t('drafting_settings.no_document')}</p>
  );

  const boundary = (bodyKey: string) => (
    <section className="drafting-settings__boundary">
      <h3 className="drafting-settings__section">{t('drafting_settings.unmodelled.title')}</h3>
      <p className="drafting-settings__note">{t(bodyKey)}</p>
    </section>
  );

  return createPortal(
    <div
      className="drafting-settings__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="drafting-settings"
        role="dialog"
        aria-modal="true"
        aria-labelledby="drafting-settings-heading"
        data-testid="drafting-settings"
      >
        <header className="drafting-settings__head">
          <h2 id="drafting-settings-heading">
            <Icon name="settings" size={15} />
            {t('drafting_settings.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="drafting-settings__body">
          <p className="drafting-settings__hint">{t('drafting_settings.hint')}</p>
          <div
            className="drafting-settings__tabs"
            role="tablist"
            aria-label={t('drafting_settings.tabs_label')}
            onKeyDown={onTabKeyDown}
          >
            {DRAFTING_SETTINGS_TABS.map(tab => {
              const selected = tab.id === activeTab;
              return (
                <button
                  key={tab.id}
                  id={`${TAB_ID_PREFIX}${tab.id}`}
                  type="button"
                  role="tab"
                  aria-selected={selected}
                  aria-controls={PANEL_ID}
                  tabIndex={selected ? 0 : -1}
                  className={['drafting-settings__tab', selected ? 'is-active' : ''].filter(Boolean).join(' ')}
                  onClick={() => setActiveTab(tab.id)}
                >
                  <Icon name={tab.icon} size={13} />
                  <span>{t(tab.labelKey)}</span>
                </button>
              );
            })}
          </div>
          <div
            id={PANEL_ID}
            className="drafting-settings__panel"
            role="tabpanel"
            aria-labelledby={`${TAB_ID_PREFIX}${activeTab}`}
            tabIndex={-1}
          >
            {activeTab === 'snapGrid' ? (
              <>
                {!hasDocument ? noDocumentNotice : (
                  <>
                    <section className="drafting-settings__group">
                      <label className="drafting-settings__check">
                        <input
                          id="drafting-settings-snap-on"
                          type="checkbox"
                          checked={snapOn}
                          disabled={snapDisabled}
                          onChange={event => { void toggleSnap(event.target.checked); }}
                        />
                        <span>{t('drafting_settings.snap_on')}</span>
                      </label>
                      <label className="drafting-settings__check">
                        <input
                          id="drafting-settings-grid-on"
                          type="checkbox"
                          checked={gridOn}
                          disabled={gridDisabled}
                          onChange={event => { void toggleGrid(event.target.checked); }}
                        />
                        <span>{t('drafting_settings.grid_on')}</span>
                      </label>
                    </section>
                    <form
                      className="drafting-settings__spacing"
                      onSubmit={event => { void applySnapSpacing(event); }}
                    >
                      <label className="drafting-settings__field" htmlFor="drafting-settings-snap-spacing">
                        <span>{t('drafting_settings.snap_spacing')}</span>
                      </label>
                      <div className="drafting-settings__spacing-row">
                        <input
                          id="drafting-settings-snap-spacing"
                          type="text"
                          inputMode="decimal"
                          value={spacingText}
                          autoComplete="off"
                          spellCheck={false}
                          disabled={spacingDisabled}
                          aria-invalid={spacingErrorKey !== null ? true : undefined}
                          onChange={event => setSpacingInput(event.target.value)}
                        />
                        <span className="drafting-settings__unit">
                          {t('drafting_settings.snap_spacing_unit')}
                        </span>
                        <Button
                          type="submit"
                          variant="solid"
                          size="xs"
                          icon="check"
                          iconSize={13}
                          disabled={spacingApplyDisabled}
                          aria-busy={busy || undefined}
                        >
                          {t('drafting_settings.snap_spacing_apply')}
                        </Button>
                      </div>
                      {spacingErrorKey !== null ? (
                        <p className="drafting-settings__error" role="alert">{t(spacingErrorKey)}</p>
                      ) : null}
                    </form>
                  </>
                )}
                {boundary('drafting_settings.unmodelled.grid_spacing')}
              </>
            ) : null}

            {activeTab === 'polarTracking' ? (
              <>
                {boundary('drafting_settings.unmodelled.polar_tracking')}
                {boundary('drafting_settings.unmodelled.object_snap_tracking_settings')}
              </>
            ) : null}

            {activeTab === 'objectSnap' ? (
              <>
                {!hasDocument ? noDocumentNotice : (
                  <section className="drafting-settings__group">
                    <div className="drafting-settings__osnap-top">
                      {!osnapKnown ? (
                        <p className="drafting-settings__notice" role="status">
                          {t('drafting_settings.osnap_unavailable')}
                        </p>
                      ) : (
                        <label className="drafting-settings__check">
                          <input
                            id="drafting-settings-osnap-on"
                            type="checkbox"
                            checked={osnapOn}
                            disabled={osnapDisabled}
                            onChange={event => { void toggleObjectSnap(event.target.checked); }}
                          />
                          <span>{t('drafting_settings.object_snap_on')}</span>
                        </label>
                      )}
                      <p className="drafting-settings__note">
                        {t('drafting_settings.unmodelled.object_snap_tracking')}
                      </p>
                    </div>
                    {osnapMode === null ? (
                      <p className="drafting-settings__notice" role="status">
                        {t('drafting_settings.osnap.mode_unavailable')}
                      </p>
                    ) : (
                      <div className="drafting-settings__osnap-modes">
                        <h3 className="drafting-settings__section">
                          {t('drafting_settings.osnap.modes_title')}
                        </h3>
                        <div className="drafting-settings__osnap-layout">
                          {OBJECT_SNAP_MODE_COLUMNS.map((column, columnIndex) => (
                            <div
                              className="drafting-settings__osnap-column"
                              key={`drafting-settings-osnap-col-${columnIndex}`}
                            >
                              {column.map(item => {
                                const checked = osnapModeAllows(osnapMode, item.bit);
                                const disabled = !item.modelled || osnapModeDisabled;
                                return (
                                  <label
                                    key={item.id}
                                    className="drafting-settings__check drafting-settings__osnap-mode"
                                    title={item.modelled
                                      ? undefined
                                      : t('drafting_settings.osnap.not_modelled_hint')}
                                  >
                                    <input
                                      id={`drafting-settings-osnap-${item.id}`}
                                      type="checkbox"
                                      checked={checked}
                                      disabled={disabled}
                                      onChange={event => {
                                        if (item.modelled) {
                                          void toggleOsnapMode(item.bit, event.target.checked);
                                        }
                                      }}
                                    />
                                    <span>{t(item.labelKey)}</span>
                                    {item.modelled ? null : (
                                      <span className="drafting-settings__mode-pending">
                                        {t('drafting_settings.osnap.not_modelled')}
                                      </span>
                                    )}
                                  </label>
                                );
                              })}
                            </div>
                          ))}
                          <div className="drafting-settings__osnap-actions">
                            <Button
                              size="xs"
                              disabled={osnapModeDisabled}
                              onClick={() => { void setAllOsnapModes(true); }}
                            >
                              {t('drafting_settings.osnap.select_all')}
                            </Button>
                            <Button
                              size="xs"
                              disabled={osnapModeDisabled}
                              onClick={() => { void setAllOsnapModes(false); }}
                            >
                              {t('drafting_settings.osnap.clear_all')}
                            </Button>
                          </div>
                        </div>
                        <p className="drafting-settings__note">
                          {t('drafting_settings.osnap.modes_hint')}
                        </p>
                      </div>
                    )}
                    <p className="drafting-settings__note">{t('drafting_settings.object_snap_hint')}</p>
                  </section>
                )}
                {boundary('drafting_settings.unmodelled.object_snap_modes')}
                {boundary('drafting_settings.unmodelled.object_snap_tracking')}
              </>
            ) : null}

            {activeTab === 'objectSnap3d' ? boundary('drafting_settings.unmodelled.object_snap_3d') : null}

            {activeTab === 'dynamicInput' ? (
              <>
                {!hasStatus ? (
                  <p className="drafting-settings__notice" role="status">
                    {t('drafting_settings.waiting')}
                  </p>
                ) : (
                  <section className="drafting-settings__group">
                    {/* Official AutoCAD 2024 Dynamic Input page order: the
                        three real DYNMODE/DYNPROMPT switches stay live and the
                        remaining previews/settings are disabled placeholders. */}
                    <label className="drafting-settings__check">
                      <input
                        id="drafting-settings-dyn-pointer"
                        type="checkbox"
                        checked={pointerInput}
                        disabled={dynamicDisabled}
                        onChange={event => setPointerInput(event.target.checked)}
                      />
                      <span>{t('drafting_settings.dynamic_pointer')}</span>
                    </label>
                    <div className="drafting-settings__pending-row" data-pending="true">
                      <span className="drafting-settings__pending-label">
                        {t('drafting_settings.dyn.pointer_preview')}
                      </span>
                      <span className="drafting-settings__preview-box" aria-hidden="true">
                        {t('drafting_settings.dyn.preview')}
                      </span>
                      <span data-pending="true">
                        <Button size="xs" disabled>{t('drafting_settings.dyn.settings')}</Button>
                      </span>
                      <span className="drafting-settings__pending-tag">
                        {t('drafting_settings.pending_tag')}
                      </span>
                    </div>
                    <label className="drafting-settings__check">
                      <input
                        id="drafting-settings-dyn-dimension"
                        type="checkbox"
                        checked={dimensionInput}
                        disabled={dynamicDisabled}
                        onChange={event => setDimensionInput(event.target.checked)}
                      />
                      <span>{t('drafting_settings.dynamic_dimension')}</span>
                    </label>
                    <div className="drafting-settings__pending-row" data-pending="true">
                      <span className="drafting-settings__pending-label">
                        {t('drafting_settings.dyn.dimension_preview')}
                      </span>
                      <span className="drafting-settings__preview-box" aria-hidden="true">
                        {t('drafting_settings.dyn.preview')}
                      </span>
                      <span data-pending="true">
                        <Button size="xs" disabled>{t('drafting_settings.dyn.settings')}</Button>
                      </span>
                      <span className="drafting-settings__pending-tag">
                        {t('drafting_settings.pending_tag')}
                      </span>
                    </div>
                    <div className="drafting-settings__pending-row" data-pending="true">
                      <span className="drafting-settings__pending-label">
                        {t('drafting_settings.dyn.dynamic_prompts')}
                      </span>
                      <span className="drafting-settings__preview-box" aria-hidden="true">
                        {t('drafting_settings.dyn.preview')}
                      </span>
                      <span data-pending="true">
                        <Button size="xs" disabled>{t('drafting_settings.dyn.settings')}</Button>
                      </span>
                      <span className="drafting-settings__pending-tag">
                        {t('drafting_settings.pending_tag')}
                      </span>
                    </div>
                    <label className="drafting-settings__check">
                      <input
                        id="drafting-settings-dyn-prompts"
                        type="checkbox"
                        checked={dynamicPrompt}
                        disabled={dynamicDisabled}
                        onChange={event => setDynamicPrompts(event.target.checked)}
                      />
                      <span>{t('drafting_settings.dynamic_prompts')}</span>
                    </label>
                    <label className="drafting-settings__check" data-pending="true">
                      <input
                        id="drafting-settings-dyn-tips"
                        type="checkbox"
                        checked={false}
                        disabled
                        data-pending="true"
                        onChange={() => {}}
                      />
                      <span>{t('drafting_settings.dyn.additional_tips')}</span>
                      <span className="drafting-settings__pending-tag">
                        {t('drafting_settings.pending_tag')}
                      </span>
                    </label>
                    <div className="drafting-settings__pending-row" data-pending="true">
                      <span data-pending="true">
                        <Button size="xs" disabled>
                          {t('drafting_settings.dyn.tooltip_appearance')}
                        </Button>
                      </span>
                      <span className="drafting-settings__pending-tag">
                        {t('drafting_settings.pending_tag')}
                      </span>
                    </div>
                    <p className="drafting-settings__note">{t('drafting_settings.dynamic_hint')}</p>
                    <p className="drafting-settings__note">{t('drafting_settings.dyn.pending')}</p>
                  </section>
                )}
                {boundary('drafting_settings.unmodelled.dynamic_input')}
              </>
            ) : null}

            {activeTab === 'quickProperties' ? (
              <>
                {!hasDocument ? noDocumentNotice : qpMode === null ? (
                  <p className="drafting-settings__notice" role="status">{t('drafting_settings.qp.unavailable')}</p>
                ) : (
                  <section className="drafting-settings__group">
                    <label className="drafting-settings__check">
                      <input id="drafting-settings-qp-display" type="checkbox" checked={qpOn} disabled={qpDisabled}
                        onChange={event => { void toggleQuickProperties(event.target.checked); }} />
                      <span>{t('drafting_settings.qp.display_on_selection')}</span>
                    </label>
                    <h3 className="drafting-settings__section">{t('drafting_settings.qp.palette_display')}</h3>
                    <label className="drafting-settings__radio-row">
                      <input id="drafting-settings-qp-all-objects" type="radio" name="drafting-settings-qp-display"
                        checked={qpMode === 1} disabled={qpDisabled}
                        onChange={() => { void selectAllQuickObjects(); }} />
                      <span>{t('drafting_settings.qp.all_objects')}</span>
                    </label>
                    <label className="drafting-settings__radio-row" data-pending="true">
                      <input id="drafting-settings-qp-specified" type="radio" name="drafting-settings-qp-display"
                        checked={qpMode === 2} disabled data-pending="true" onChange={() => {}} />
                      <span>{t('drafting_settings.qp.specified_properties')}</span>
                      <span className="drafting-settings__pending-tag">{t('drafting_settings.pending_tag')}</span>
                    </label>
                    <p className="drafting-settings__note">{t('drafting_settings.qp.pending_display')}</p>
                    {qpMode === 2 ? (
                      <p className="drafting-settings__note">{t('drafting_settings.qp.mode_two_note')}</p>
                    ) : null}
                    <h3 className="drafting-settings__section">{t('drafting_settings.qp.palette_location')}</h3>
                    <div className="drafting-settings__pending-group" data-pending="true">
                      <label className="drafting-settings__radio-row" data-pending="true">
                        <input type="radio" name="drafting-settings-qp-location" checked={qpLocation === 0}
                          disabled data-pending="true" onChange={() => {}} />
                        <span>{t('drafting_settings.qp.cursor_dependent')}</span>
                      </label>
                      <label className="drafting-settings__radio-row" data-pending="true">
                        <input type="radio" name="drafting-settings-qp-location" checked={false}
                          disabled data-pending="true" onChange={() => {}} />
                        <span>{t('drafting_settings.qp.quadrant')}</span>
                        <input className="drafting-settings__inline-input" type="text" value="Top-Right"
                          readOnly disabled aria-label={t('drafting_settings.qp.quadrant')} data-pending="true" />
                      </label>
                      <label className="drafting-settings__radio-row" data-pending="true">
                        <input type="radio" name="drafting-settings-qp-location" checked={false}
                          disabled data-pending="true" onChange={() => {}} />
                        <span>{t('drafting_settings.qp.distance_pixels')}</span>
                        <input className="drafting-settings__inline-input" type="text" value="50"
                          readOnly disabled aria-label={t('drafting_settings.qp.distance_pixels')}
                          data-pending="true" />
                      </label>
                      <label className="drafting-settings__radio-row" data-pending="true">
                        <input type="radio" name="drafting-settings-qp-location" checked={qpLocation === 1}
                          disabled data-pending="true" onChange={() => {}} />
                        <span>{t('drafting_settings.qp.static')}</span>
                      </label>
                      <span className="drafting-settings__pending-tag">{t('drafting_settings.pending_tag')}</span>
                    </div>
                    <p className="drafting-settings__note">{t('drafting_settings.qp.pending_location')}</p>
                    <h3 className="drafting-settings__section">{t('drafting_settings.qp.palette_behavior')}</h3>
                    <div className="drafting-settings__pending-group" data-pending="true">
                      <label className="drafting-settings__check" data-pending="true">
                        <input type="checkbox" checked={false} disabled data-pending="true" onChange={() => {}} />
                        <span>{t('drafting_settings.qp.collapse_automatically')}</span>
                      </label>
                      <label className="drafting-settings__radio-row" data-pending="true">
                        <span>{t('drafting_settings.qp.minimum_rows')}</span>
                        <input className="drafting-settings__inline-input" type="text" value="3"
                          readOnly disabled aria-label={t('drafting_settings.qp.minimum_rows')}
                          data-pending="true" />
                      </label>
                      <span className="drafting-settings__pending-tag">{t('drafting_settings.pending_tag')}</span>
                    </div>
                    <p className="drafting-settings__note">{t('drafting_settings.qp.pending_behavior')}</p>
                    <p className="drafting-settings__note">{t('drafting_settings.qp.hint')}</p>
                  </section>
                )}
                {boundary('drafting_settings.unmodelled.quick_properties')}
              </>
            ) : null}

            {activeTab === 'selectionCycling' ? (
              <>
                {/* SELECTIONCYCLING is not modelled: every official field is a
                    disabled placeholder with the pending marker; no sysvar is
                    invented. */}
                <section className="drafting-settings__group" data-pending="true">
                  <label className="drafting-settings__check" data-pending="true">
                    <input id="drafting-settings-sc-allow" type="checkbox" checked={false}
                      disabled data-pending="true" onChange={() => {}} />
                    <span>{t('drafting_settings.sc.allow')}</span>
                    <span className="drafting-settings__pending-tag">{t('drafting_settings.pending_tag')}</span>
                  </label>
                  <h3 className="drafting-settings__section">{t('drafting_settings.sc.group')}</h3>
                  <label className="drafting-settings__check" data-pending="true">
                    <input id="drafting-settings-sc-list-box" type="checkbox" checked={false}
                      disabled data-pending="true" onChange={() => {}} />
                    <span>{t('drafting_settings.sc.list_box')}</span>
                  </label>
                  <div className="drafting-settings__pending-group" data-pending="true">
                    <label className="drafting-settings__radio-row" data-pending="true">
                      <input type="radio" name="drafting-settings-sc-location" checked={false}
                        disabled data-pending="true" onChange={() => {}} />
                      <span>{t('drafting_settings.sc.cursor_dependent')}</span>
                    </label>
                    <label className="drafting-settings__radio-row" data-pending="true">
                      <input type="radio" name="drafting-settings-sc-location" checked={false}
                        disabled data-pending="true" onChange={() => {}} />
                      <span>{t('drafting_settings.sc.quadrant')}</span>
                      <input className="drafting-settings__inline-input" type="text" value="Bottom-Right"
                        readOnly disabled aria-label={t('drafting_settings.sc.quadrant')} data-pending="true" />
                    </label>
                    <label className="drafting-settings__radio-row" data-pending="true">
                      <input type="radio" name="drafting-settings-sc-location" checked={false}
                        disabled data-pending="true" onChange={() => {}} />
                      <span>{t('drafting_settings.sc.distance_pixels')}</span>
                      <input className="drafting-settings__inline-input" type="text" value="25"
                        readOnly disabled aria-label={t('drafting_settings.sc.distance_pixels')}
                        data-pending="true" />
                    </label>
                    <label className="drafting-settings__radio-row" data-pending="true">
                      <input type="radio" name="drafting-settings-sc-location" checked={false}
                        disabled data-pending="true" onChange={() => {}} />
                      <span>{t('drafting_settings.sc.static')}</span>
                    </label>
                    <span className="drafting-settings__pending-tag">{t('drafting_settings.pending_tag')}</span>
                  </div>
                  <label className="drafting-settings__check" data-pending="true">
                    <input id="drafting-settings-sc-title-bar" type="checkbox" checked={false}
                      disabled data-pending="true" onChange={() => {}} />
                    <span>{t('drafting_settings.sc.show_title_bar')}</span>
                    <span className="drafting-settings__pending-tag">{t('drafting_settings.pending_tag')}</span>
                  </label>
                </section>
                {boundary('drafting_settings.unmodelled.selection_cycling')}
              </>
            ) : null}
          </div>
          {error !== null ? <p className="drafting-settings__error" role="alert">{error}</p> : null}
        </div>
        <footer className="drafting-settings__footer">
          <Button size="xs" onClick={() => shell.openOptionsPopup()}>
            {t('drafting_settings.options_button')}
          </Button>
          <div className="drafting-settings__footer-right">
            <Button
              size="xs"
              variant="solid"
              icon="check"
              iconSize={13}
              disabled={busy}
              onClick={() => { void confirmOk(); }}
            >
              {t('drafting_settings.ok')}
            </Button>
            <Button size="xs" onClick={onClose}>{t('drafting_settings.cancel')}</Button>
            <Button size="xs" disabled title={t('drafting_settings.help_unavailable')}>
              {t('drafting_settings.help')}
            </Button>
          </div>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
