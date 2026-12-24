// Shared state, settings flow and page controls for the concept profile's
// Preferences window.
//
// This hook owns the sidebar page subscription, the draft and its baseline,
// the host settings read (waiting retry, failure and success), the write plan,
// the per-key `cad_set_setting` writes, the read-back settle, the confirmed
// theme apply, the Reset Workspace action, the loading/error flags, the page
// order and keyboard navigation, the focus refs, the Escape listener, the
// shortcut-capture guard and the page controls builder. The window module
// renders the layer, title bar, sidebar, notices, page content and footer from
// this single state owner; the page modules never own dialog state, a command,
// a host call or storage.
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import type { KeyboardEvent as ReactKeyboardEvent } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { readSettings, writeSetting } from '../../options/options.ts';
import { canPickDirectory } from '../../options/fonts-dir.ts';
import { applyConfirmedTheme } from '../../theme/theme.ts';
import {
  closeConceptPreferencesDialog,
  conceptPreferencesDialogPage,
  selectConceptPreferencesPage,
  subscribeConceptPreferencesDialog,
} from './preferences-dialog.ts';
import type { ConceptPreferencesPageId } from './preferences-dialog.ts';
import {
  applyConceptPreferencesToolbarDraft,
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
  withConceptPreferencesAcisVersion,
  withConceptPreferencesDxfVersion,
  withConceptPreferencesFontsDirOverride,
  withConceptPreferencesFormatNotice,
  withConceptPreferencesGpuBudgetPercentText,
  withConceptPreferencesGpuStorageDisabled,
  withConceptPreferencesGrid,
  withConceptPreferencesGripObjLimitText,
  withConceptPreferencesGripSizeText,
  withConceptPreferencesHoverPreview,
  withConceptPreferencesLeftDragPans,
  withConceptPreferencesLargeToolIcons,
  withConceptPreferencesMsaaMode,
  withConceptPreferencesNavbarVisible,
  withConceptPreferencesOrbitPoleMode,
  withConceptPreferencesOrbitSensitivityText,
  withConceptPreferencesPinchPanDeadzoneText,
  withConceptPreferencesPinchSwitchChannel,
  withConceptPreferencesPinchZoomDeadzoneText,
  withConceptPreferencesPickboxSizeText,
  withConceptPreferencesPlotFormat,
  withConceptPreferencesRecoverySecondsText,
  withConceptPreferencesRefPathType,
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
import {
  withConceptPreferencesImportMaxMeshEdgesText,
  withConceptPreferencesPdfIncludeLayers,
} from './preferences-draft-io-defaults.ts';
import { settleConceptPreferencesSettings } from './preferences-settings.ts';
import type { PreferencesPageControls } from './ConceptPreferencesPageContent.tsx';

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
  orbitPoleMode: null,
  pinchPanDeadzonePx: null,
  pinchZoomDeadzonePx: null,
  pinchSwitchChannel: null,
  navbarVisible: null,
  viewCubeIn2d: null,
  viewCubeIn3d: null,
  wgpuBackend: null,
  msaaMode: null,
  gpuStorageDisabled: null,
  gpuBudgetPercent: null,
  theme: null,
  backgroundModel: null,
  backgroundPaper: null,
  fontsDir: null,
  fontsDirOverride: null,
  fontsDirMissing: false,
  refPathType: null,
  plotFormat: null,
  dxfVersion: null,
  acisVersion: null,
  pdfIncludeLayers: null,
  importMaxMeshEdges: null,
});

export function useConceptPreferencesDialog() {
  const { t } = useI18n();
  const shell = useShell();
  const canPick = canPickDirectory(shell);
  const page = useSyncExternalStore(
    subscribeConceptPreferencesDialog,
    conceptPreferencesDialogPage,
    conceptPreferencesDialogPage,
  );
  // Shared dialog state and refs. Every read, write, settle, theme apply and
  // page navigation stays in this hook; the window and page content render.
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

  function onPageKeyDown(event: ReactKeyboardEvent<HTMLButtonElement>, current: PageId): void {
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
        invalid_gpu_budget_percent: 'options.error.settings.invalid_value',
        invalid_import_max_mesh_edges: 'options.error.settings.invalid_value',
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

  // Page content receives the draft, the flags and the staging callbacks only.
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
    onOrbitPoleMode: value => setDraft(current => withConceptPreferencesOrbitPoleMode(current, value)),
    onOrbitSensitivityText: value => setDraft(current => withConceptPreferencesOrbitSensitivityText(current, value)),
    onPinchPanDeadzoneText: value => setDraft(current => withConceptPreferencesPinchPanDeadzoneText(current, value)),
    onPinchZoomDeadzoneText: value => setDraft(current => withConceptPreferencesPinchZoomDeadzoneText(current, value)),
    onPinchSwitchChannel: value => setDraft(current => withConceptPreferencesPinchSwitchChannel(current, value)),
    onSupportPaths: paths => setDraft(current => withConceptPreferencesSupportPaths(current, paths)),
    canPick,
    onFontsDirOverride: value => setDraft(current => withConceptPreferencesFontsDirOverride(current, value)),
    onRefPathType: value => setDraft(current => withConceptPreferencesRefPathType(current, value)),
    onPlotFormat: value => setDraft(current => withConceptPreferencesPlotFormat(current, value)),
    onDxfVersion: value => setDraft(current => withConceptPreferencesDxfVersion(current, value)),
    onAcisVersion: value => setDraft(current => withConceptPreferencesAcisVersion(current, value)),
    onPdfIncludeLayers: value => setDraft(current => withConceptPreferencesPdfIncludeLayers(current, value)),
    onImportMaxMeshEdgesText: value =>
      setDraft(current => withConceptPreferencesImportMaxMeshEdgesText(current, value)),
    onNavbarVisible: value => setDraft(current => withConceptPreferencesNavbarVisible(current, value)),
    onViewCubeIn2d: value => setDraft(current => withConceptPreferencesViewCubeIn2d(current, value)),
    onViewCubeIn3d: value => setDraft(current => withConceptPreferencesViewCubeIn3d(current, value)),
    onWgpuBackend: value => setDraft(current => withConceptPreferencesWgpuBackend(current, value)),
    onMsaaMode: value => setDraft(current => withConceptPreferencesMsaaMode(current, value)),
    onGpuStorageDisabled: value =>
      setDraft(current => withConceptPreferencesGpuStorageDisabled(current, value)),
    onGpuBudgetPercentText: value =>
      setDraft(current => withConceptPreferencesGpuBudgetPercentText(current, value)),
    onReset: resetWorkspace,
  };

  return {
    t,
    page,
    pages: PAGES,
    active,
    draft,
    busy,
    error,
    loadPhase,
    loadError,
    pageRefs,
    controls,
    onPageKeyDown,
    confirm,
  };
}
