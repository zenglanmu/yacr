// Preferences window page routing: the page switch and the Compatibility page.
//
// This module only selects the page component and forwards the window's draft,
// ready/busy flags and staging callbacks. The window keeps every shared state
// owner, the read/write/settle path, the focus refs and the page order; the
// page modules stay presentational.
import React from 'react';
import type { Translator } from '../../i18n.ts';
import type { ConceptPreferencesPageId } from './preferences-dialog.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import { ConceptPreferencesDrawingPage } from './ConceptPreferencesDrawingPage.tsx';
import { ConceptPreferencesFilesPage } from './ConceptPreferencesFilesPage.tsx';
import { ConceptPreferencesGeneralPage } from './ConceptPreferencesGeneralPage.tsx';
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

type PageId = ConceptPreferencesPageId;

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

export interface PreferencesPageControls {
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
  readonly onOrbitPoleMode: (value: string) => void;
  readonly onOrbitSensitivityText: (value: string) => void;
  readonly onPinchPanDeadzoneText: (value: string) => void;
  readonly onPinchZoomDeadzoneText: (value: string) => void;
  readonly onPinchSwitchChannel: (value: boolean) => void;
  readonly onSupportPaths: (paths: readonly string[]) => void;
  readonly canPick: boolean;
  readonly onFontsDirOverride: (value: string) => void;
  readonly onRefPathType: (value: string) => void;
  readonly onPlotFormat: (value: string) => void;
  readonly onDxfVersion: (value: string) => void;
  readonly onAcisVersion: (value: string) => void;
  readonly onPdfIncludeLayers: (value: boolean) => void;
  readonly onImportMaxMeshEdgesText: (value: string) => void;
  readonly onNavbarVisible: (value: boolean) => void;
  readonly onViewCubeIn2d: (value: boolean) => void;
  readonly onViewCubeIn3d: (value: boolean) => void;
  readonly onWgpuBackend: (value: string) => void;
  readonly onMsaaMode: (value: string) => void;
  readonly onGpuStorageDisabled: (value: boolean) => void;
  readonly onGpuBudgetPercentText: (value: string) => void;
  readonly onTheme: (value: string) => void;
  readonly onBackgroundModelText: (value: string) => void;
  readonly onBackgroundPaperText: (value: string) => void;
  readonly onReset: () => void;
}

export function ConceptPreferencesPageContent({
  page,
  t,
  draft,
  controls,
}: {
  readonly page: PageId;
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly controls: PreferencesPageControls;
}) {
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
          onOrbitPoleMode={controls.onOrbitPoleMode}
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
          onRefPathType={controls.onRefPathType}
          onPlotFormat={controls.onPlotFormat}
          onDxfVersion={controls.onDxfVersion}
          onAcisVersion={controls.onAcisVersion}
          onPdfIncludeLayers={controls.onPdfIncludeLayers}
          onImportMaxMeshEdgesText={controls.onImportMaxMeshEdgesText}
        />
      );
    case 'general':
      return (
        <ConceptPreferencesGeneralPage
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
          onGpuStorageDisabled={controls.onGpuStorageDisabled}
          onGpuBudgetPercentText={controls.onGpuBudgetPercentText}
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
