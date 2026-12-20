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
// modelled data gets a live control; every other official 2024 field is a
// disabled placeholder (`data-pending="true"`) rendered from the pure field
// descriptors in `drafting-settings-fields.ts`, with an explicit boundary note.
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
  osnapModeAllows,
  osnapModeWithBit,
  osnapModeWithModelledBits,
  selectionCyclingAllowCommand,
  statusSelectionCycling,
  statusQpLocation,
  statusQpMode,
  statusOsnapMode,
} from '../cad/cad-status-shape.ts';
import { DraftingSettingsBoundary } from './drafting-settings-placeholders.tsx';
import {
  DEFAULT_QUICK_PROPERTIES_CONFIG,
  parseQuickPropertiesDistanceText,
  parseQuickPropertiesMinRowsText,
  statusQuickPropertiesConfig,
  statusQuickPropertiesCustomization,
} from '../cad/quick-properties-config.ts';
import { SnapGridTab } from './drafting-settings-snap-grid-tab.tsx';
import { PolarTrackingTab } from './drafting-settings-polar-tracking-tab.tsx';
import {
  parsePolarDistance,
  polarAdditionalCommand,
  polarDistanceCommand,
  polarIncrementCommand,
  polarModeCommand,
  polarTrackingCommand,
  snapTypeCommand,
  statusPolarAdditionalOn,
  statusPolarRelative,
  statusPolarSettings,
  statusPolarTrackingOn,
} from '../cad/polar-tracking.ts';
import { ObjectSnapTab } from './drafting-settings-object-snap-tab.tsx';
import { ObjectSnap3DTab } from './drafting-settings-3d-object-snap-tab.tsx';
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

/** The four Quick Properties quadrant tokens with their catalog labels. */
export const QUICK_PROPERTIES_QUADRANT_OPTIONS: readonly {
  readonly token: string;
  readonly labelKey: string;
}[] = Object.freeze([
  { token: 'top-right', labelKey: 'drafting_settings.qp.quadrant.top_right' },
  { token: 'top-left', labelKey: 'drafting_settings.qp.quadrant.top_left' },
  { token: 'bottom-right', labelKey: 'drafting_settings.qp.quadrant.bottom_right' },
  { token: 'bottom-left', labelKey: 'drafting_settings.qp.quadrant.bottom_left' },
]);

const PANEL_ID = 'drafting-settings-panel';
const TAB_ID_PREFIX = 'drafting-settings-tab-';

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
  const [polarDistanceInput, setPolarDistanceInput] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [qpDistanceInput, setQpDistanceInput] = useState<string | null>(null);
  const [qpMinRowsInput, setQpMinRowsInput] = useState<string | null>(null);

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
  // Quick Properties tokens and preferences: the checkbox mirrors "on" (QPMODE
  // 1 or 2), the two radios write QPMODE 1 (all objects) / 2 (only the object
  // types enabled in the local customization), QPLOCATION 0/1 writes placement,
  // and the four palette preferences come from the additive
  // `cad_status.uiConfig` projection (an older host omits it, disabling those
  // controls).
  const qpMode = statusQpMode(status);
  const qpLocation = statusQpLocation(status);
  const qpOn = qpMode !== null && qpMode > 0;
  const qpConfig = statusQuickPropertiesConfig(status);
  const qpCustomization = statusQuickPropertiesCustomization(status);
  const qpDistanceText = qpDistanceInput
    ?? String(qpConfig?.distancePx ?? DEFAULT_QUICK_PROPERTIES_CONFIG.distancePx);
  const qpDistanceErrorKey = qpDistanceInput !== null
    && parseQuickPropertiesDistanceText(qpDistanceText) === null
    ? 'drafting_settings.error.qp_distance_invalid'
    : null;
  const qpMinRowsText = qpMinRowsInput
    ?? String(qpConfig?.minRows ?? DEFAULT_QUICK_PROPERTIES_CONFIG.minRows);
  const qpMinRowsErrorKey = qpMinRowsInput !== null
    && parseQuickPropertiesMinRowsText(qpMinRowsText) === null
    ? 'drafting_settings.error.qp_min_rows_invalid'
    : null;
  // Selection cycling: the sysvar and the **real** overlap stack are projected
  // by the host (`cad_status.selectionCycling`). Only the "Allow selection
  // cycling" checkbox is a live control; the list box itself is drawn at a
  // fixed position from the real candidate rows, while its display toggle,
  // placement and title-bar settings stay disabled placeholders.
  const selectionCycling = statusSelectionCycling(status);
  const scOn = selectionCycling !== null && selectionCycling.value > 0;
  // The polar-tracking token block (AUTOSNAP / POLARANG / POLARADDANG /
  // POLARMODE / POLARDIST / SNAPTYPE). Every control below reads it and writes
  // through `SETVAR`; an older host that omits the block disables the whole page
  // instead of showing guessed defaults. `polarDistanceInput` is draft text only:
  // the applied value comes back from `cad_status`.
  const polarKnown = status !== null && status.polar !== undefined && status.polar !== null;
  const polar = statusPolarSettings(status);
  const polarTrackingOn = statusPolarTrackingOn(status);
  const polarAdditionalOn = statusPolarAdditionalOn(status);
  const polarRelative = statusPolarRelative(status);
  const polarDistance = polar.distance;
  const polarDistanceText = polarDistanceInput ?? String(polarDistance);
  const polarDistanceErrorKey = polarDistanceInput !== null
    && parsePolarDistance(polarDistanceText) === null
    ? 'drafting_settings.error.polar_distance_invalid'
    : null;
  const polarDistanceChanged = polarDistanceInput !== null
    && polarDistanceText.trim() !== String(polarDistance);

  const snapAdmitted = shell.canCommand('SETVAR SNAP ON');
  const gridAdmitted = shell.canCommand('SETVAR GRID ON');
  const spacingAdmitted = shell.canCommand('SETVAR SNAPUNIT 1');
  const osnapAdmitted = shell.canCommand('OSNAP');
  const osnapModeAdmitted = shell.canCommand('SETVAR OSMODE 0');
  const qpAdmitted = shell.canCommand('SETVAR QPMODE 0');
  const qpLocationAdmitted = shell.canCommand('SETVAR QPLOCATION 0');
  const polarAdmitted = shell.canCommand('SETVAR AUTOSNAP 0');
  const polarIncrementAdmitted = shell.canCommand('SETVAR POLARANG 90');
  const polarModeAdmitted = shell.canCommand('SETVAR POLARMODE 0');
  const polarDistanceAdmitted = shell.canCommand('SETVAR POLARDIST 0');
  const snapTypeAdmitted = shell.canCommand('SETVAR SNAPTYPE 0');
  const scAdmitted = shell.canCommand('SETVAR SELECTIONCYCLING 0');

  const snapDisabled = busy || !hasDocument || !snapKnown || !snapAdmitted;
  const gridDisabled = busy || !hasDocument || !gridKnown || !gridAdmitted;
  const spacingDisabled = busy || !hasDocument || snapSpacing === null;
  const spacingApplyDisabled = spacingDisabled || !spacingAdmitted
    || !spacingChanged || spacingErrorKey !== null;
  const osnapDisabled = busy || !hasDocument || !osnapKnown || !osnapAdmitted;
  const osnapModeDisabled = busy || !hasDocument || osnapMode === null || !osnapModeAdmitted;
  const dynamicDisabled = busy || !hasStatus;
  const qpDisabled = busy || !hasDocument || qpMode === null || !qpAdmitted;
  const qpSpecifiedDisabled = qpDisabled || qpCustomization === null;
  const qpLocationDisabled = busy || !hasDocument || qpLocation === null || !qpLocationAdmitted;
  const qpPrefsDisabled = busy || !hasDocument || qpConfig === null;
  const qpPlacementDisabled = qpPrefsDisabled || qpLocation !== 0;
  const polarTrackingDisabled = busy || !hasDocument || !polarKnown || !polarAdmitted;
  const polarIncrementDisabled = busy || !hasDocument || !polarKnown || !polarIncrementAdmitted;
  const polarAdditionalDisabled = busy || !hasDocument || !polarKnown || !polarModeAdmitted;
  const polarMeasurementDisabled = busy || !hasDocument || !polarKnown || !polarModeAdmitted;
  const polarDistanceDisabled = busy || !hasDocument || !polarKnown;
  const polarDistanceApplyDisabled = polarDistanceDisabled || !polarDistanceAdmitted
    || !polarDistanceChanged || polarDistanceErrorKey !== null;
  const snapTypeDisabled = busy || !hasDocument || !polarKnown || !snapTypeAdmitted;
  const scDisabled = busy || !hasDocument || selectionCycling === null || !scAdmitted;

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
    // One real SETVAR write per click: unchecking writes QPMODE 0 (off), and
    // checking turns automatic display on for all objects with QPMODE 1. The
    // next cad_status.qpMode echo is the only checked state.
    if (qpDisabled || next === qpOn) return;
    await runCommand(`SETVAR QPMODE ${next ? 1 : 0}`);
  }

  async function toggleSelectionCycling(next: boolean) {
    // One real write per click through the ordinary `SETVAR` funnel. Checking
    // restores a remembered level from the documented negative value and
    // unchecking writes `0`; the next `cad_status.selectionCycling` echo is the
    // only checked state, exactly like the other pages.
    if (scDisabled || selectionCycling === null || next === scOn) return;
    const command = selectionCyclingAllowCommand(selectionCycling.value, next);
    if (command !== null) await runCommand(command);
  }

  async function selectAllQuickObjects() {
    // The All objects radio is QPMODE 1.
    if (qpDisabled || qpMode === 1) return;
    await runCommand('SETVAR QPMODE 1');
  }

  async function selectSpecifiedQuickObjects() {
    // Only objects with specified properties is QPMODE 2: the runtime filter
    // reads the local Quick Properties customization. A host without the
    // customization projection keeps the radio disabled with a boundary note.
    if (qpDisabled || qpCustomization === null || qpMode === 2) return;
    await runCommand('SETVAR QPMODE 2');
  }

  async function selectQuickPropertiesLocation(location: 0 | 1) {
    // One real SETVAR write per click: 0 = Cursor-dependent, 1 = Static. The
    // next cad_status.qpLocation echo is the only checked state; no local
    // optimistic mirror exists.
    if (qpLocationDisabled || qpLocation === location) return;
    await runCommand(`SETVAR QPLOCATION ${location}`);
  }

  async function writeQuickPropertiesSetting(
    key: 'qpQuadrant' | 'qpDistancePx' | 'qpAutoCollapse' | 'qpMinRows',
    value: string | number | boolean,
  ): Promise<boolean> {
    if (qpPrefsDisabled) return false;
    setBusy(true);
    setError(null);
    try {
      const result = await writeSetting(invoke, key, value);
      if (result.kind !== 'accepted') {
        setError(t('drafting_settings.error.settings_refused', { reason: result.code }));
        return false;
      }
      return true;
    } catch (reason) {
      setError(t('drafting_settings.error.settings_refused', { reason: reasonText(reason) }));
      return false;
    } finally {
      setBusy(false);
    }
  }

  async function selectQuickPropertiesQuadrant(token: string) {
    if (qpPlacementDisabled || qpConfig === null || qpConfig.quadrant === token) return;
    await writeQuickPropertiesSetting('qpQuadrant', token);
  }

  async function commitQuickPropertiesDistance() {
    if (qpDistanceInput === null || qpConfig === null) return;
    const parsed = parseQuickPropertiesDistanceText(qpDistanceInput);
    if (parsed === null) return;
    if (parsed === qpConfig.distancePx) {
      setQpDistanceInput(null);
      return;
    }
    if (qpPlacementDisabled) return;
    if (await writeQuickPropertiesSetting('qpDistancePx', parsed)) {
      setQpDistanceInput(null);
    }
  }

  async function commitQuickPropertiesMinRows() {
    if (qpMinRowsInput === null || qpConfig === null) return;
    const parsed = parseQuickPropertiesMinRowsText(qpMinRowsInput);
    if (parsed === null) return;
    if (parsed === qpConfig.minRows) {
      setQpMinRowsInput(null);
      return;
    }
    if (await writeQuickPropertiesSetting('qpMinRows', parsed)) {
      setQpMinRowsInput(null);
    }
  }

  async function toggleQuickPropertiesCollapse(next: boolean) {
    if (qpPrefsDisabled || qpConfig === null || qpConfig.autoCollapse === next) return;
    await writeQuickPropertiesSetting('qpAutoCollapse', next);
  }

  // Polar tracking: F10 through the same `SETVAR AUTOSNAP <mask>` write the
  // status-bar chip uses, so the two can never disagree about the bit.
  async function togglePolarTracking(next: boolean) {
    if (polarTrackingDisabled || next === polarTrackingOn) return;
    await runCommand(polarTrackingCommand(status, next));
  }

  async function selectPolarIncrement(degrees: number) {
    if (polarIncrementDisabled || degrees === polar.incrementDegrees) return;
    await runCommand(polarIncrementCommand(degrees));
  }

  async function togglePolarAdditional(next: boolean) {
    if (polarAdditionalDisabled || next === polarAdditionalOn) return;
    await runCommand(polarModeCommand(polar.mode, 4, next));
  }

  async function setPolarAngles(angles: readonly number[]) {
    if (polarAdditionalDisabled) return;
    await runCommand(polarAdditionalCommand(angles));
  }

  async function selectPolarMeasurement(relative: boolean) {
    if (polarMeasurementDisabled || relative === polarRelative) return;
    await runCommand(polarModeCommand(polar.mode, 1, relative));
  }

  async function selectSnapType(next: number) {
    if (snapTypeDisabled || next === polar.snapType) return;
    await runCommand(snapTypeCommand(next));
  }

  async function applyPolarDistance(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (polarDistanceApplyDisabled) return;
    const distance = parsePolarDistance(polarDistanceText);
    if (distance === null) return;
    const ok = await runCommand(polarDistanceCommand(distance));
    // The echoed `cad_status.polar.distance` is the authority.
    if (ok) setPolarDistanceInput(null);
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
    if (polarDistanceInput !== null && polarDistanceErrorKey !== null) {
      setActiveTab('snapGrid');
      setError(t('drafting_settings.error.polar_distance_invalid'));
      return;
    }
    if (polarDistanceInput !== null && polarDistanceChanged
      && !polarDistanceDisabled && polarDistanceAdmitted) {
      const distance = parsePolarDistance(polarDistanceText);
      if (distance === null) return;
      const ok = await runCommand(polarDistanceCommand(distance));
      if (!ok) return;
      setPolarDistanceInput(null);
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
    <DraftingSettingsBoundary messageKey={bodyKey} />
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
              <SnapGridTab
                hasDocument={hasDocument}
                snapOn={snapOn}
                gridOn={gridOn}
                snapDisabled={snapDisabled}
                gridDisabled={gridDisabled}
                spacingText={spacingText}
                spacingDisabled={spacingDisabled}
                spacingApplyDisabled={spacingApplyDisabled}
                spacingErrorKey={spacingErrorKey}
                busy={busy}
                snapType={polar.snapType}
                snapTypeDisabled={snapTypeDisabled}
                polarDistanceText={polarDistanceText}
                polarDistanceDisabled={polarDistanceDisabled}
                polarDistanceApplyDisabled={polarDistanceApplyDisabled}
                polarDistanceErrorKey={polarDistanceErrorKey}
                onSpacingChange={value => setSpacingInput(value)}
                onSelectSnapType={next => { void selectSnapType(next); }}
                onPolarDistanceChange={value => setPolarDistanceInput(value)}
                onApplyPolarDistance={event => { void applyPolarDistance(event); }}
                onToggleSnap={next => { void toggleSnap(next); }}
                onToggleGrid={next => { void toggleGrid(next); }}
                onApplySpacing={event => { void applySnapSpacing(event); }}
              />
            ) : null}

            {activeTab === 'polarTracking' ? (
              <PolarTrackingTab
                hasDocument={hasDocument}
                polarKnown={polarKnown}
                polar={polar}
                trackingDisabled={polarTrackingDisabled}
                incrementDisabled={polarIncrementDisabled}
                additionalDisabled={polarAdditionalDisabled}
                measurementDisabled={polarMeasurementDisabled}
                busy={busy}
                onToggleTracking={next => { void togglePolarTracking(next); }}
                onSelectIncrement={degrees => { void selectPolarIncrement(degrees); }}
                onToggleAdditional={next => { void togglePolarAdditional(next); }}
                onSetAngles={angles => { void setPolarAngles(angles); }}
                onSelectMeasurement={relative => { void selectPolarMeasurement(relative); }}
              />
            ) : null}

            {activeTab === 'objectSnap' ? (
              <ObjectSnapTab
                hasDocument={hasDocument}
                osnapKnown={osnapKnown}
                osnapOn={osnapOn}
                osnapDisabled={osnapDisabled}
                osnapMode={osnapMode}
                osnapModeDisabled={osnapModeDisabled}
                onToggleObjectSnap={next => { void toggleObjectSnap(next); }}
                onToggleMode={(bit, next) => { void toggleOsnapMode(bit, next); }}
                onSetAllModes={next => { void setAllOsnapModes(next); }}
              />
            ) : null}

            {activeTab === 'objectSnap3d' ? <ObjectSnap3DTab /> : null}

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
                    <label className="drafting-settings__radio-row">
                      <input id="drafting-settings-qp-specified" type="radio" name="drafting-settings-qp-display"
                        checked={qpMode === 2} disabled={qpSpecifiedDisabled}
                        onChange={() => { void selectSpecifiedQuickObjects(); }} />
                      <span>{t('drafting_settings.qp.specified_properties')}</span>
                    </label>
                    {qpCustomization === null ? (
                      <p className="drafting-settings__note">{t('drafting_settings.qp.pending_display')}</p>
                    ) : null}
                    {qpMode === 2 && qpCustomization !== null ? (
                      <p className="drafting-settings__note">{t('drafting_settings.qp.mode_two_note')}</p>
                    ) : null}
                    <h3 className="drafting-settings__section">{t('drafting_settings.qp.palette_location')}</h3>
                    <label className="drafting-settings__radio-row">
                      <input id="drafting-settings-qp-cursor-dependent" type="radio"
                        name="drafting-settings-qp-location" checked={qpLocation === 0}
                        disabled={qpLocationDisabled}
                        onChange={() => { void selectQuickPropertiesLocation(0); }} />
                      <span>{t('drafting_settings.qp.cursor_dependent')}</span>
                    </label>
                    <div className="drafting-settings__qp-subrow">
                      <label htmlFor="drafting-settings-qp-quadrant">{t('drafting_settings.qp.quadrant')}</label>
                      <select id="drafting-settings-qp-quadrant" className="drafting-settings__inline-input"
                        value={qpConfig?.quadrant ?? DEFAULT_QUICK_PROPERTIES_CONFIG.quadrant}
                        disabled={qpPlacementDisabled}
                        onChange={event => { void selectQuickPropertiesQuadrant(event.target.value); }}>
                        {QUICK_PROPERTIES_QUADRANT_OPTIONS.map(option => (
                          <option key={option.token} value={option.token}>{t(option.labelKey)}</option>
                        ))}
                      </select>
                    </div>
                    <div className="drafting-settings__qp-subrow">
                      <label htmlFor="drafting-settings-qp-distance">{t('drafting_settings.qp.distance_pixels')}</label>
                      <input id="drafting-settings-qp-distance" className="drafting-settings__inline-input"
                        type="text" inputMode="numeric" value={qpDistanceText}
                        disabled={qpPlacementDisabled}
                        aria-invalid={qpDistanceErrorKey !== null}
                        onChange={event => setQpDistanceInput(event.target.value)}
                        onKeyDown={event => {
                          if (event.key === 'Enter') {
                            event.preventDefault();
                            void commitQuickPropertiesDistance();
                          } else if (event.key === 'Escape') setQpDistanceInput(null);
                        }}
                        onBlur={() => { void commitQuickPropertiesDistance(); }} />
                      {qpDistanceErrorKey ? (
                        <p className="drafting-settings__error" role="alert">{t(qpDistanceErrorKey)}</p>
                      ) : null}
                    </div>
                    <label className="drafting-settings__radio-row">
                      <input id="drafting-settings-qp-static" type="radio"
                        name="drafting-settings-qp-location" checked={qpLocation === 1}
                        disabled={qpLocationDisabled}
                        onChange={() => { void selectQuickPropertiesLocation(1); }} />
                      <span>{t('drafting_settings.qp.static')}</span>
                    </label>
                    <p className="drafting-settings__note">{t('drafting_settings.qp.location_note')}</p>
                    <h3 className="drafting-settings__section">{t('drafting_settings.qp.palette_behavior')}</h3>
                    <label className="drafting-settings__check">
                      <input id="drafting-settings-qp-collapse" type="checkbox"
                        checked={qpConfig?.autoCollapse ?? false} disabled={qpPrefsDisabled}
                        onChange={event => { void toggleQuickPropertiesCollapse(event.target.checked); }} />
                      <span>{t('drafting_settings.qp.collapse_automatically')}</span>
                    </label>
                    <div className="drafting-settings__qp-subrow">
                      <label htmlFor="drafting-settings-qp-min-rows">{t('drafting_settings.qp.minimum_rows')}</label>
                      <input id="drafting-settings-qp-min-rows" className="drafting-settings__inline-input"
                        type="text" inputMode="numeric" value={qpMinRowsText}
                        disabled={qpPrefsDisabled}
                        aria-invalid={qpMinRowsErrorKey !== null}
                        onChange={event => setQpMinRowsInput(event.target.value)}
                        onKeyDown={event => {
                          if (event.key === 'Enter') {
                            event.preventDefault();
                            void commitQuickPropertiesMinRows();
                          } else if (event.key === 'Escape') setQpMinRowsInput(null);
                        }}
                        onBlur={() => { void commitQuickPropertiesMinRows(); }} />
                      {qpMinRowsErrorKey ? (
                        <p className="drafting-settings__error" role="alert">{t(qpMinRowsErrorKey)}</p>
                      ) : null}
                    </div>
                    {qpConfig === null ? (
                      <p className="drafting-settings__notice" role="status">
                        {t('drafting_settings.qp.preferences_unavailable')}
                      </p>
                    ) : null}
                    <p className="drafting-settings__note">{t('drafting_settings.qp.hint')}</p>
                  </section>
                )}
                {boundary('drafting_settings.unmodelled.quick_properties')}
              </>
            ) : null}

            {activeTab === 'selectionCycling' ? (
              <>
                {/* SELECTIONCYCLING is a real session variable: "Allow selection
                    cycling" writes it through `SETVAR` and reads the host echo.
                    The list box and its placement/title-bar settings are not
                    modelled, so they stay disabled placeholders. */}
                {!hasDocument ? noDocumentNotice : selectionCycling === null ? (
                  <p className="drafting-settings__notice" role="status">{t('drafting_settings.sc.unavailable')}</p>
                ) : (
                  <section className="drafting-settings__group">
                    <label className="drafting-settings__check">
                      <input id="drafting-settings-sc-allow" type="checkbox" checked={scOn}
                        disabled={scDisabled}
                        onChange={event => { void toggleSelectionCycling(event.target.checked); }} />
                      <span>{t('drafting_settings.sc.allow')}</span>
                    </label>
                    <p className="drafting-settings__note">
                      {t('drafting_settings.sc.status', {
                        value: selectionCycling.value,
                        count: selectionCycling.candidates,
                      })}
                    </p>
                    <p className="drafting-settings__note">{t('drafting_settings.sc.pending_behavior')}</p>
                    <h3 className="drafting-settings__section">{t('drafting_settings.sc.group')}</h3>
                    <div className="drafting-settings__pending-group" data-pending="true">
                      <label className="drafting-settings__check" data-pending="true">
                        <input id="drafting-settings-sc-list-box" type="checkbox" checked={false}
                          disabled data-pending="true" onChange={() => {}} />
                        <span>{t('drafting_settings.sc.list_box')}</span>
                      </label>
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
                      <label className="drafting-settings__check" data-pending="true">
                        <input id="drafting-settings-sc-title-bar" type="checkbox" checked={false}
                          disabled data-pending="true" onChange={() => {}} />
                        <span>{t('drafting_settings.sc.show_title_bar')}</span>
                      </label>
                      <span className="drafting-settings__pending-tag">{t('drafting_settings.pending_tag')}</span>
                    </div>
                  </section>
                )}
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
