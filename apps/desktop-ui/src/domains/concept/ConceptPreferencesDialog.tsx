// The concept profile's Preferences window.
//
// The category sidebar follows the documented category order. General edits the
// real `recoveryInterval` seconds and `formatNoticeEnabled` switch,
// Compatibility edits the real boolean `zoomWheel`, Files edits the real
// `supportFileSearchPaths` list, and Workspace edits the local toolbar
// preferences plus the real root navigation/ViewCube switches and interface
// theme. The settings values are read from `cad_settings` on open into a local
// draft; OK writes each changed real key through `cad_set_setting` and only
// closes after the host confirms the read-back. A confirmed theme write is
// applied through the shared theme module. Cancel, the title-bar X
// and a backdrop click discard the draft. Reset Workspace is an action: it
// resets the real toolbar/tray stores immediately and keeps the staged settings
// fields. The Workspace Getting Started / Large Tool Set checkboxes write the
// shared toolbar store immediately, like the Toolbars window, and subscribe to
// it; OK/Cancel therefore do not revert those visibility changes. The Shortcuts
// page edits the chrome-local shortcut store immediately (custom bindings,
// clear, reset all); OK/Cancel therefore do not revert those edits either.
// Pages without a real backend keep disabled controls with a neutral title.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import { invoke } from '../../host/invoke.ts';
import { readSettings, writeSetting } from '../../options/options.ts';
import { canPickDirectory } from '../../options/fonts-dir.ts';
import { applyConfirmedTheme } from '../../theme/theme.ts';
import {
  closeConceptPreferencesDialog,
  conceptPreferencesDialogPage,
  conceptPreferencesDialogOpen,
  selectConceptPreferencesPage,
  subscribeConceptPreferencesDialog,
} from './preferences-dialog.ts';
import type { ConceptPreferencesPageId } from './preferences-dialog.ts';
import {
  applyConceptPreferencesToolbarDraft,
  conceptPreferencesAutoSaveEnabled,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  resetConceptWorkspace,
  THEME_SETTING,
  withConceptPreferencesApertureSizeText,
  withConceptPreferencesAxes,
  withConceptPreferencesAutoSave,
  withConceptPreferencesBackgroundModelText,
  withConceptPreferencesBackgroundPaperText,
  withConceptPreferencesCrosshairSizeText,
  withConceptPreferencesFontsDirOverride,
  withConceptPreferencesFormatNotice,
  withConceptPreferencesGrid,
  withConceptPreferencesGripObjLimitText,
  withConceptPreferencesGripSizeText,
  withConceptPreferencesHoverPreview,
  withConceptPreferencesLeftDragPans,
  withConceptPreferencesLargeToolIcons,
  withConceptPreferencesMsaaMode,
  withConceptPreferencesNavbarVisible,
  withConceptPreferencesOrbitSensitivityText,
  withConceptPreferencesPinchPanDeadzoneText,
  withConceptPreferencesPinchSwitchChannel,
  withConceptPreferencesPinchZoomDeadzoneText,
  withConceptPreferencesPickboxSizeText,
  withConceptPreferencesRecoverySecondsText,
  withConceptPreferencesSelectionHighlight,
  withConceptPreferencesSettings,
  withConceptPreferencesSnapSpacingText,
  withConceptPreferencesSnapEnabled,
  withConceptPreferencesSnapHints,
  withConceptPreferencesSupportPaths,
  withConceptPreferencesTheme,
  withConceptPreferencesViewCubeIn2d,
  withConceptPreferencesViewCubeIn3d,
  withConceptPreferencesWgpuBackend,
  withConceptPreferencesZoomWheel,
} from './preferences-draft.ts';
import type { ConceptPreferencesDraft, ConceptPreferencesSettings } from './preferences-draft.ts';
import { settleConceptPreferencesSettings } from './preferences-settings.ts';
import { ConceptPreferencesDrawingPage } from './ConceptPreferencesDrawingPage.tsx';
import { ConceptPreferencesFilesPage } from './ConceptPreferencesFilesPage.tsx';
import { ConceptPreferencesGraphicsPage } from './ConceptPreferencesGraphicsPage.tsx';
import {
  AccessibilityPage,
  ApplicationsPage,
  DisabledCheck,
  TemplatePage,
  unavailable,
} from './ConceptPreferencesStaticPages.tsx';
import { ConceptShortcutsPage } from './ConceptShortcutsPage.tsx';
import { ConceptWorkspacePage } from './ConceptWorkspacePage.tsx';
import './concept-preferences.css';

type PageId = ConceptPreferencesPageId;

interface PageEntry {
  readonly id: PageId;
  readonly labelKey: string;
  readonly tall: boolean;
}

const PAGES: readonly PageEntry[] = Object.freeze([
  { id: 'accessibility', labelKey: 'concept.preferences.page.accessibility', tall: false },
  { id: 'applications', labelKey: 'concept.preferences.page.applications', tall: false },
  { id: 'compatibility', labelKey: 'concept.preferences.page.compatibility', tall: false },
  { id: 'drawing', labelKey: 'concept.preferences.page.drawing', tall: true },
  { id: 'files', labelKey: 'concept.preferences.page.files', tall: true },
  { id: 'general', labelKey: 'concept.preferences.page.general', tall: true },
  { id: 'graphics', labelKey: 'concept.preferences.page.graphics', tall: true },
  { id: 'shortcuts', labelKey: 'concept.preferences.page.shortcuts', tall: true },
  { id: 'template', labelKey: 'concept.preferences.page.template', tall: false },
  { id: 'workspace', labelKey: 'concept.preferences.page.workspace', tall: true },
]);

const EMPTY_SETTINGS: ConceptPreferencesSettings = Object.freeze({
  recoverySeconds: null,
  zoomWheel: null,
  formatNoticeEnabled: null,
  supportPaths: null,
  grid: null,
  axes: null,
  selectionHighlight: null,
  snapHints: null,
  snapEnabled: null,
  hoverPreview: null,
  crosshairSize: null,
  pickboxSize: null,
  apertureSize: null,
  gripSize: null,
  gripObjLimit: null,
  snapSpacing: null,
  leftDragPans: null,
  orbitSensitivityPercent: null,
  pinchPanDeadzonePx: null,
  pinchZoomDeadzonePx: null,
  pinchSwitchChannel: null,
  navbarVisible: null,
  viewCubeIn2d: null,
  viewCubeIn3d: null,
  wgpuBackend: null,
  msaaMode: null,
  theme: null,
  backgroundModel: null,
  backgroundPaper: null,
  fontsDir: null,
  fontsDirOverride: null,
  fontsDirMissing: false,
});

function CompatibilityPage({
  t,
  draft,
  busy,
  settingsReady,
  onZoomWheel,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onZoomWheel: (value: boolean) => void;
}) {
  const available = settingsReady && draft.zoomWheel !== null;
  const title = available
    ? t('concept.preferences.compatibility.invert_wheel_hint')
    : unavailable(t);
  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.compatibility.highlighting')}</h3>
        <DisabledCheck t={t} id="concept-preferences-bounding-box" labelKey="concept.preferences.compatibility.bounding_box" />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.compatibility.mouse_wheel')}</h3>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-invert-wheel"
            type="checkbox"
            className="concept-preferences__check"
            checked={draft.zoomWheel === true}
            disabled={!available || busy}
            title={title}
            onChange={event => onZoomWheel(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-invert-wheel"
            className={`concept-preferences__label${available ? '' : ' concept-preferences__label--disabled'}`}
            title={title}
          >
            {t('concept.preferences.compatibility.invert_wheel')}
          </label>
        </div>
        {available && (
          <p className="concept-preferences__hint">{t('concept.preferences.compatibility.invert_wheel_hint')}</p>
        )}
      </section>
    </div>
  );
}

function GeneralPage({
  t,
  draft,
  busy,
  settingsReady,
  onRecoverySecondsText,
  onAutoSave,
  onFormatNotice,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onRecoverySecondsText: (value: string) => void;
  readonly onAutoSave: (enabled: boolean) => void;
  readonly onFormatNotice: (enabled: boolean) => void;
}) {
  const secondsText = draft.recoverySecondsText;
  const available = settingsReady && secondsText !== null;
  const title = available ? t('concept.preferences.general.auto_save_hint') : unavailable(t);
  const noticeAvailable = settingsReady && draft.formatNoticeEnabled !== null;
  const noticeTitle = noticeAvailable
    ? t('concept.preferences.general.format_notice_hint')
    : unavailable(t);
  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.saving')}</h3>
        <DisabledCheck t={t} id="concept-preferences-create-backup" labelKey="concept.preferences.general.create_backup" checked />
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-auto-save"
            type="checkbox"
            className="concept-preferences__check"
            checked={conceptPreferencesAutoSaveEnabled(draft)}
            disabled={!available || busy}
            title={title}
            onChange={event => onAutoSave(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-auto-save"
            className={`concept-preferences__label${available ? '' : ' concept-preferences__label--disabled'}`}
            title={title}
          >
            {t('concept.preferences.general.auto_save')}
          </label>
          <span className="concept-preferences__inline">
            <input
              id="concept-preferences-auto-save-seconds"
              type="number"
              className="concept-preferences__input concept-preferences__input--short"
              aria-label={t('concept.preferences.general.auto_save_interval')}
              min={0}
              max={3600}
              step={1}
              value={secondsText ?? ''}
              disabled={!available || busy}
              title={title}
              onChange={event => onRecoverySecondsText(event.target.value)}
            />
            <label htmlFor="concept-preferences-auto-save-seconds" title={title}>
              {t('concept.preferences.general.auto_save_interval')}
            </label>
          </span>
        </div>
        {available && (
          <p className="concept-preferences__hint">{t('concept.preferences.general.auto_save_hint')}</p>
        )}
        <DisabledCheck t={t} id="concept-preferences-purge" labelKey="concept.preferences.general.ask_purge" checked />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.check_problems')}</h3>
        <DisabledCheck t={t} id="concept-preferences-auto-fix" labelKey="concept.preferences.general.auto_fix" checked />
        <DisabledCheck t={t} id="concept-preferences-notify-fixed" labelKey="concept.preferences.general.notify_fixed" />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.messages')}</h3>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-format-notice"
            type="checkbox"
            className="concept-preferences__check"
            checked={draft.formatNoticeEnabled === true}
            disabled={!noticeAvailable || busy}
            title={noticeTitle}
            onChange={event => onFormatNotice(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-format-notice"
            className={`concept-preferences__label${noticeAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={noticeTitle}
          >
            {t('concept.preferences.general.format_notice')}
          </label>
        </div>
        {noticeAvailable && (
          <p className="concept-preferences__hint">{t('concept.preferences.general.format_notice_hint')}</p>
        )}
        <div className="concept-preferences__row">
          <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
            {t('concept.preferences.general.reset_warnings')}
          </button>
        </div>
        <DisabledCheck t={t} id="concept-preferences-urgent-only" labelKey="concept.preferences.general.urgent_only" />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.software_updates')}</h3>
        <DisabledCheck t={t} id="concept-preferences-check-updates" labelKey="concept.preferences.general.check_updates" checked />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.welcome_window')}</h3>
        <DisabledCheck t={t} id="concept-preferences-show-welcome" labelKey="concept.preferences.general.show_welcome" checked />
        <DisabledCheck t={t} id="concept-preferences-show-last-closed" labelKey="concept.preferences.general.show_last_model_closed" checked />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.thumbnails')}</h3>
        <DisabledCheck t={t} id="concept-preferences-show-preview" labelKey="concept.preferences.general.show_preview" checked />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.library')}</h3>
        <DisabledCheck t={t} id="concept-preferences-close-library" labelKey="concept.preferences.general.close_library" />
      </section>
    </div>
  );
}

interface PreferencesPageControls {
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onLargeToolIcons: (value: boolean) => void;
  readonly onRecoverySecondsText: (value: string) => void;
  readonly onAutoSave: (enabled: boolean) => void;
  readonly onFormatNotice: (enabled: boolean) => void;
  readonly onZoomWheel: (value: boolean) => void;
  readonly onGrid: (value: boolean) => void;
  readonly onAxes: (value: boolean) => void;
  readonly onSelectionHighlight: (value: boolean) => void;
  readonly onSnapHints: (value: boolean) => void;
  readonly onSnapEnabled: (value: boolean) => void;
  readonly onHoverPreview: (value: boolean) => void;
  readonly onCrosshairSizeText: (value: string) => void;
  readonly onPickboxSizeText: (value: string) => void;
  readonly onApertureSizeText: (value: string) => void;
  readonly onGripSizeText: (value: string) => void;
  readonly onGripObjLimitText: (value: string) => void;
  readonly onSnapSpacingText: (value: string) => void;
  readonly onLeftDragPans: (value: boolean) => void;
  readonly onOrbitSensitivityText: (value: string) => void;
  readonly onPinchPanDeadzoneText: (value: string) => void;
  readonly onPinchZoomDeadzoneText: (value: string) => void;
  readonly onPinchSwitchChannel: (value: boolean) => void;
  readonly onSupportPaths: (paths: readonly string[]) => void;
  readonly canPick: boolean;
  readonly onFontsDirOverride: (value: string) => void;
  readonly onNavbarVisible: (value: boolean) => void;
  readonly onViewCubeIn2d: (value: boolean) => void;
  readonly onViewCubeIn3d: (value: boolean) => void;
  readonly onWgpuBackend: (value: string) => void;
  readonly onMsaaMode: (value: string) => void;
  readonly onTheme: (value: string) => void;
  readonly onBackgroundModelText: (value: string) => void;
  readonly onBackgroundPaperText: (value: string) => void;
  readonly onReset: () => void;
}

function renderPage(
  page: PageId,
  t: Translator,
  draft: ConceptPreferencesDraft,
  controls: PreferencesPageControls,
) {
  switch (page) {
    case 'accessibility': return <AccessibilityPage t={t} />;
    case 'applications': return <ApplicationsPage t={t} />;
    case 'compatibility':
      return (
        <CompatibilityPage
          t={t}
          draft={draft}
          busy={controls.busy}
          settingsReady={controls.settingsReady}
          onZoomWheel={controls.onZoomWheel}
        />
      );
    case 'drawing':
      return (
        <ConceptPreferencesDrawingPage
          t={t}
          draft={draft}
          busy={controls.busy}
          settingsReady={controls.settingsReady}
          onGrid={controls.onGrid}
          onCrosshairSizeText={controls.onCrosshairSizeText}
          onPickboxSizeText={controls.onPickboxSizeText}
          onAxes={controls.onAxes}
          onSelectionHighlight={controls.onSelectionHighlight}
          onSnapHints={controls.onSnapHints}
          onSnapEnabled={controls.onSnapEnabled}
          onHoverPreview={controls.onHoverPreview}
          onApertureSizeText={controls.onApertureSizeText}
          onGripSizeText={controls.onGripSizeText}
          onGripObjLimitText={controls.onGripObjLimitText}
          onSnapSpacingText={controls.onSnapSpacingText}
          onLeftDragPans={controls.onLeftDragPans}
          onOrbitSensitivityText={controls.onOrbitSensitivityText}
          onPinchPanDeadzoneText={controls.onPinchPanDeadzoneText}
          onPinchZoomDeadzoneText={controls.onPinchZoomDeadzoneText}
          onPinchSwitchChannel={controls.onPinchSwitchChannel}
        />
      );
    case 'files':
      return (
        <ConceptPreferencesFilesPage
          t={t}
          draft={draft}
          busy={controls.busy}
          settingsReady={controls.settingsReady}
          canPick={controls.canPick}
          onSupportPaths={controls.onSupportPaths}
          onFontsDirOverride={controls.onFontsDirOverride}
        />
      );
    case 'general':
      return (
        <GeneralPage
          t={t}
          draft={draft}
          busy={controls.busy}
          settingsReady={controls.settingsReady}
          onRecoverySecondsText={controls.onRecoverySecondsText}
          onAutoSave={controls.onAutoSave}
          onFormatNotice={controls.onFormatNotice}
        />
      );
    case 'graphics':
      return (
        <ConceptPreferencesGraphicsPage
          t={t}
          draft={draft}
          busy={controls.busy}
          settingsReady={controls.settingsReady}
          onWgpuBackend={controls.onWgpuBackend}
          onMsaaMode={controls.onMsaaMode}
        />
      );
    case 'shortcuts': return <ConceptShortcutsPage t={t} />;
    case 'template': return <TemplatePage t={t} />;
    case 'workspace':
      return (
        <ConceptWorkspacePage
          t={t}
          draft={draft}
          busy={controls.busy}
          settingsReady={controls.settingsReady}
          onLargeToolIcons={controls.onLargeToolIcons}
          onTheme={controls.onTheme}
          onBackgroundModelText={controls.onBackgroundModelText}
          onBackgroundPaperText={controls.onBackgroundPaperText}
          onNavbarVisible={controls.onNavbarVisible}
          onViewCubeIn2d={controls.onViewCubeIn2d}
          onViewCubeIn3d={controls.onViewCubeIn3d}
          onReset={controls.onReset}
        />
      );
  }
}

function PreferencesWindow() {
  const { t } = useI18n();
  const shell = useShell();
  const canPick = canPickDirectory(shell);
  const page = useSyncExternalStore(
    subscribeConceptPreferencesDialog,
    conceptPreferencesDialogPage,
    conceptPreferencesDialogPage,
  );
  const [draft, setDraft] = useState<ConceptPreferencesDraft>(() => conceptPreferencesDraftFrom(EMPTY_SETTINGS));
  const [baseline, setBaseline] = useState<ConceptPreferencesSettings | null>(null);
  const [loadPhase, setLoadPhase] = useState<'loading' | 'ready' | 'failed'>('loading');
  const [loadError, setLoadError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pageRefs = useRef<Partial<Record<PageId, HTMLButtonElement | null>>>({});
  const statusErrorRef = useRef<string | null>(null);

  useEffect(() => {
    const statusError = shell.status?.error;
    statusErrorRef.current = typeof statusError === 'string' && statusError.length > 0
      ? statusError
      : null;
  }, [shell.status?.error]);

  useEffect(() => {
    let alive = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const load = async (): Promise<void> => {
      const read = await readSettings(invoke);
      if (!alive) return;
      if (read.kind === 'ok') {
        const settings = conceptPreferencesSettingsFrom(read.settings);
        setBaseline(settings);
        setDraft(current => withConceptPreferencesSettings(current, settings));
        setLoadError(null);
        setLoadPhase('ready');
        return;
      }
      if (read.kind === 'waiting') {
        timer = setTimeout(() => { void load(); }, 250);
        return;
      }
      setLoadError(read.error);
      setLoadPhase('failed');
    };
    void load();
    return () => {
      alive = false;
      if (timer !== undefined) clearTimeout(timer);
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing || busy) return;
      // The Shortcuts capture field owns Escape while it is waiting for a key;
      // its own handler cancels the capture instead of closing the window.
      if (document.activeElement instanceof HTMLElement && document.activeElement.dataset.shortcutCapture === 'true') {
        return;
      }
      event.preventDefault();
      event.stopPropagation();
      closeConceptPreferencesDialog();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [busy]);

  useEffect(() => {
    const previous = document.activeElement;
    pageRefs.current[page]?.focus();
    return () => {
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    };
  }, []);

  const active = PAGES.find(entry => entry.id === page) ?? PAGES[0];

  function onPageKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, current: PageId): void {
    const index = PAGES.findIndex(entry => entry.id === current);
    let next = index;
    if (event.key === 'ArrowDown' || event.key === 'ArrowRight') next = (index + 1) % PAGES.length;
    else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') next = (index - 1 + PAGES.length) % PAGES.length;
    else if (event.key === 'Home') next = 0;
    else if (event.key === 'End') next = PAGES.length - 1;
    else return;
    event.preventDefault();
    const target = PAGES[next].id;
    selectConceptPreferencesPage(target);
    pageRefs.current[target]?.focus();
  }

  async function confirm(): Promise<void> {
    if (busy) return;
    if (baseline === null) {
      applyConceptPreferencesToolbarDraft(draft);
      closeConceptPreferencesDialog();
      return;
    }
    const planned = conceptPreferencesWrites(draft, baseline);
    if (planned.error !== null) {
      const errorKey = {
        invalid_recovery_seconds: 'concept.preferences.error.invalid_interval',
        invalid_crosshair_size: 'concept.preferences.error.invalid_crosshair_size',
        invalid_pickbox_size: 'concept.preferences.error.invalid_pickbox_size',
        invalid_aperture_size: 'concept.preferences.error.invalid_aperture_size',
        invalid_grip_size: 'concept.preferences.error.invalid_grip_size',
        invalid_grip_obj_limit: 'concept.preferences.error.invalid_grip_obj_limit',
        invalid_snap_spacing: 'concept.preferences.error.invalid_snap_spacing',
        invalid_orbit_sensitivity: 'concept.preferences.error.invalid_orbit_sensitivity',
        invalid_pinch_pan_deadzone: 'concept.preferences.error.invalid_pinch_pan_deadzone',
        invalid_pinch_zoom_deadzone: 'concept.preferences.error.invalid_pinch_zoom_deadzone',
        invalid_background_model: 'concept.preferences.error.invalid_background_model',
        invalid_background_paper: 'concept.preferences.error.invalid_background_paper',
      } as const;
      setError(t(errorKey[planned.error]));
      return;
    }
    if (planned.writes.length === 0) {
      applyConceptPreferencesToolbarDraft(draft);
      closeConceptPreferencesDialog();
      return;
    }
    setBusy(true);
    setError(null);
    try {
      for (const write of planned.writes) {
        const result = await writeSetting(invoke, write.key, write.value);
        if (result.kind !== 'accepted') {
          setError(t('concept.preferences.error.write_failed', { reason: result.code }));
          return;
        }
      }
      const settled = await settleConceptPreferencesSettings(invoke, planned.writes);
      if (settled.kind !== 'ok') {
        const reason = settled.kind === 'failed'
          ? settled.error
          : (statusErrorRef.current ?? t('concept.preferences.error.unconfirmed'));
        setError(t('concept.preferences.error.confirm_failed', { reason }));
        return;
      }
      const next = conceptPreferencesSettingsFrom(settled.settings);
      if (planned.writes.some(write => write.key === THEME_SETTING)) {
        applyConfirmedTheme(settled.settings.theme);
      }
      setBaseline(next);
      setDraft(current => withConceptPreferencesSettings(current, next));
      applyConceptPreferencesToolbarDraft(draft);
      closeConceptPreferencesDialog();
    } finally {
      setBusy(false);
    }
  }

  function resetWorkspace(): void {
    setDraft(current => resetConceptWorkspace(current));
    setError(null);
  }

  const controls: PreferencesPageControls = {
    busy,
    settingsReady: loadPhase === 'ready' && baseline !== null,
    onLargeToolIcons: value => setDraft(current => withConceptPreferencesLargeToolIcons(current, value)),
    onTheme: value => setDraft(current => withConceptPreferencesTheme(current, value)),
    onBackgroundModelText: value =>
      setDraft(current => withConceptPreferencesBackgroundModelText(current, value)),
    onBackgroundPaperText: value =>
      setDraft(current => withConceptPreferencesBackgroundPaperText(current, value)),
    onRecoverySecondsText: value => setDraft(current => withConceptPreferencesRecoverySecondsText(current, value)),
    onAutoSave: enabled => setDraft(current => withConceptPreferencesAutoSave(current, enabled)),
    onFormatNotice: enabled => setDraft(current => withConceptPreferencesFormatNotice(current, enabled)),
    onZoomWheel: value => setDraft(current => withConceptPreferencesZoomWheel(current, value)),
    onGrid: value => setDraft(current => withConceptPreferencesGrid(current, value)),
    onAxes: value => setDraft(current => withConceptPreferencesAxes(current, value)),
    onSelectionHighlight: value => setDraft(current => withConceptPreferencesSelectionHighlight(current, value)),
    onSnapHints: value => setDraft(current => withConceptPreferencesSnapHints(current, value)),
    onSnapEnabled: value => setDraft(current => withConceptPreferencesSnapEnabled(current, value)),
    onHoverPreview: value => setDraft(current => withConceptPreferencesHoverPreview(current, value)),
    onCrosshairSizeText: value => setDraft(current => withConceptPreferencesCrosshairSizeText(current, value)),
    onPickboxSizeText: value => setDraft(current => withConceptPreferencesPickboxSizeText(current, value)),
    onApertureSizeText: value => setDraft(current => withConceptPreferencesApertureSizeText(current, value)),
    onGripSizeText: value => setDraft(current => withConceptPreferencesGripSizeText(current, value)),
    onGripObjLimitText: value => setDraft(current => withConceptPreferencesGripObjLimitText(current, value)),
    onSnapSpacingText: value => setDraft(current => withConceptPreferencesSnapSpacingText(current, value)),
    onLeftDragPans: value => setDraft(current => withConceptPreferencesLeftDragPans(current, value)),
    onOrbitSensitivityText: value => setDraft(current => withConceptPreferencesOrbitSensitivityText(current, value)),
    onPinchPanDeadzoneText: value => setDraft(current => withConceptPreferencesPinchPanDeadzoneText(current, value)),
    onPinchZoomDeadzoneText: value => setDraft(current => withConceptPreferencesPinchZoomDeadzoneText(current, value)),
    onPinchSwitchChannel: value => setDraft(current => withConceptPreferencesPinchSwitchChannel(current, value)),
    onSupportPaths: paths => setDraft(current => withConceptPreferencesSupportPaths(current, paths)),
    canPick,
    onFontsDirOverride: value => setDraft(current => withConceptPreferencesFontsDirOverride(current, value)),
    onNavbarVisible: value => setDraft(current => withConceptPreferencesNavbarVisible(current, value)),
    onViewCubeIn2d: value => setDraft(current => withConceptPreferencesViewCubeIn2d(current, value)),
    onViewCubeIn3d: value => setDraft(current => withConceptPreferencesViewCubeIn3d(current, value)),
    onWgpuBackend: value => setDraft(current => withConceptPreferencesWgpuBackend(current, value)),
    onMsaaMode: value => setDraft(current => withConceptPreferencesMsaaMode(current, value)),
    onReset: resetWorkspace,
  };

  return (
    <div
      className="concept-preferences-layer"
      onPointerDown={event => {
        if (event.target === event.currentTarget && !busy) closeConceptPreferencesDialog();
      }}
    >
      <section
        className={`concept-preferences${active.tall ? ' concept-preferences--tall' : ''}`}
        role="dialog"
        aria-modal="true"
        aria-labelledby="concept-preferences-title"
      >
        <header className="concept-preferences__titlebar">
          <span className="concept-preferences__title-icon" aria-hidden="true">
            <Icon name="app" size={16} />
          </span>
          <h2 id="concept-preferences-title" className="concept-preferences__title">
            {t('concept.preferences.title')}
          </h2>
          <button
            type="button"
            className="concept-preferences__close-x"
            aria-label={t('concept.preferences.close')}
            title={t('concept.preferences.close')}
            onClick={closeConceptPreferencesDialog}
            disabled={busy}
          >
            <Icon name="close" size={14} />
          </button>
        </header>

        <div className="concept-preferences__body">
          <nav className="concept-preferences__sidebar" aria-label={t('concept.preferences.pages_label')}>
            {PAGES.map(entry => (
              <button
                key={entry.id}
                ref={node => { pageRefs.current[entry.id] = node; }}
                type="button"
                className={`concept-preferences__page${page === entry.id ? ' is-selected' : ''}`}
                aria-current={page === entry.id ? 'page' : undefined}
                onClick={() => selectConceptPreferencesPage(entry.id)}
                onKeyDown={event => onPageKeyDown(event, entry.id)}
              >
                {t(entry.labelKey)}
              </button>
            ))}
          </nav>

          <div className="concept-preferences__content" role="region" aria-label={t(active.labelKey)}>
            {loadPhase === 'loading' && (
              <p className="concept-preferences__notice" role="status">
                {t('concept.preferences.loading')}
              </p>
            )}
            {loadError !== null && (
              <p className="concept-preferences__notice concept-preferences__notice--error" role="alert">
                {t('concept.preferences.error.load_failed', { reason: loadError })}
              </p>
            )}
            {error !== null && (
              <p className="concept-preferences__notice concept-preferences__notice--error" role="alert">
                {error}
              </p>
            )}
            {renderPage(page, t, draft, controls)}
          </div>
        </div>

        <footer className="concept-preferences__footer">
          <button
            type="button"
            className="concept-preferences__button concept-preferences__button--default"
            onClick={() => { void confirm(); }}
            disabled={busy}
          >
            {t('concept.preferences.ok')}
          </button>
          <button
            type="button"
            className="concept-preferences__button concept-preferences__button--cancel"
            onClick={closeConceptPreferencesDialog}
            disabled={busy}
          >
            {t('concept.preferences.cancel')}
          </button>
        </footer>
      </section>
    </div>
  );
}

/** The concept profile's Preferences window; mounted by the dialog host. */
export function ConceptPreferencesDialog() {
  const open = useSyncExternalStore(
    subscribeConceptPreferencesDialog,
    conceptPreferencesDialogOpen,
    conceptPreferencesDialogOpen,
  );
  if (!open) return null;
  return <PreferencesWindow />;
}
