// The concept profile's status bar: the SketchUp-style bottom strip.
//
// Left: the localised hint line — the active tool's real step prompt when the
// shared resolver names one, else the tool's concise default, else the Select
// hint — followed by our real background progress and the clickable error
// banner. Right: the Measurements field, which renders the active tool's real
// host-projected parameters through the shared `ParameterControls` and the
// shared shell callbacks. With no projected parameter the field stays empty:
// no free-form input is invented, and no second parameter state exists here.
import React from 'react';
import { Icon } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import { toolStepPromptKey } from '../cad/cad.ts';
import { importProgressView } from '../cad/cad-status.ts';
import type { CadImportProgress, CadSceneLoad } from '../cad/cad-status.ts';
import { make2dProgressView } from '../cad/make2d-progress.ts';
import { pointCloudAttachProgressView } from '../cad/pointcloud-progress.ts';
import { recoveryProgressView } from '../cad/recovery-progress.ts';
import { sceneLoadView } from '../cad/scene-load.ts';
import { bannerTone, statusBannerText } from '../host/notice.ts';
import { reportError } from '../errors/error-report.ts';
import { toolParameterViews } from '../tools/tool-parameters.ts';
import type { ToolParameterPending } from '../tools/tool-parameters.ts';
import {
  ParameterChoices, ParameterFlag, ParameterGridChoices, ParameterStepper, ParameterSwatch,
} from './ParameterControls.tsx';
import { conceptStatusHintKey } from '../domains/concept/status-hints.ts';
import { openConceptModelInfoDialog } from '../domains/concept/model-info-dialog.ts';
import './ConceptStatusBar.css';

interface StatusProgressChip {
  readonly id: string;
  readonly text: string;
  readonly title: string;
}

export function ConceptStatusBar() {
  const { t } = useI18n();
  const shell = useShell();
  const tool = shell.status?.tool ?? null;
  const stepKey = toolStepPromptKey(tool, shell.status?.selection);
  const hintKey = conceptStatusHintKey(tool, stepKey);
  const hint = hintKey === null ? '' : t(hintKey);

  // Live background work, read from the same projections the drafting bar uses.
  const importProgress = importProgressView(
    shell.importProgress as CadImportProgress | null,
    t,
    shell.openProgress,
  );
  const scene = sceneLoadView((shell.status?.sceneLoad ?? null) as CadSceneLoad | null, t);
  const make2d = make2dProgressView(shell.status?.make2dProgress, t);
  const pointCloudAttach = pointCloudAttachProgressView(shell.status?.pointCloudAttachProgress, t);
  const recovery = recoveryProgressView(shell.status?.recoveryProgress, t);
  const loading = shell.loading && importProgress === null && scene === null ? t('import.panel') : null;
  const chips: StatusProgressChip[] = [];
  if (importProgress !== null) {
    chips.push({
      id: 'import',
      text: `${importProgress.phase} ${importProgress.count}`,
      title: importProgress.detail,
    });
  }
  if (scene !== null) {
    chips.push({ id: 'scene', text: `${scene.phase} ${scene.count}`, title: scene.detail });
  }
  if (loading !== null) chips.push({ id: 'loading', text: loading, title: loading });
  if (make2d !== null) chips.push({ id: 'make2d', text: make2d.label, title: make2d.label });
  if (pointCloudAttach !== null) {
    chips.push({ id: 'pointcloud', text: pointCloudAttach.label, title: pointCloudAttach.label });
  }
  if (recovery !== null) chips.push({ id: 'recovery', text: recovery.label, title: recovery.label });

  // The Measurements field is the same shared projection and control set the
  // drafting strip uses; only the framing is the concept profile's own. Concept
  // tools keep their rows here even when the drafting bar would hand a
  // three-row tool to the contextual ToolOptionsPanel.
  const parameterViews = toolParameterViews(
    shell.status,
    shell.canCommand,
    shell.toolParameterPending as ToolParameterPending | null,
  );
  const parameterControls = parameterViews.map(view => {
    const key = `${tool?.key ?? ''}:${view.key}`;
    const typed = view.kind === 'number' && view.typed;
    let control: React.ReactNode;
    if (view.kind === 'flag') {
      control = <ParameterFlag key={key} view={view} onToggle={shell.toggleToolParameter} />;
    } else if (view.choiceLayout === 'grid') {
      control = <ParameterGridChoices key={key} view={view} onChoose={shell.stepToolParameter} />;
    } else if (view.choices) {
      control = <ParameterChoices key={key} view={view} onChoose={shell.stepToolParameter} />;
    } else if (view.swatch) {
      control = <ParameterSwatch key={key} view={view} onChoose={shell.stepToolParameter} />;
    } else {
      control = <ParameterStepper key={key} view={view} onStep={shell.stepToolParameter} />;
    }
    return (
      <span
        key={key}
        className="concept-statusbar__param"
        data-kind={view.kind}
        data-typed={typed ? 'true' : 'false'}
      >
        {control}
      </span>
    );
  });

  const bannerText = shell.errorText ? statusBannerText(shell.errorText, t) : '';
  const tone = shell.errorText ? bannerTone(shell.errorText) : null;

  return (
    <div
      className="region region--status statusbar concept-statusbar app-region"
      role="contentinfo"
      aria-label={t('concept.status.aria')}
    >
      {/* Geo-location pin: the reference order is pin, then the circled info
       * button, then the hint line. The click opens Model Info on its
       * Geo-location page; the page itself stays empty until the host reports
       * real location data. */}
      <button
        type="button"
        className="concept-statusbar__geo"
        aria-label={t('concept.model_info.geo.open')}
        title={t('concept.model_info.geo.open')}
        onClick={() => openConceptModelInfoDialog('geo-location')}
      >
        <Icon name="pin" size={16} />
      </button>
      <button
        type="button"
        className="concept-statusbar__model-info"
        aria-label={t('concept.model_info.open')}
        title={t('concept.model_info.open')}
        onClick={openConceptModelInfoDialog}
      >
        <Icon name="info" size={16} />
      </button>
      <div className="concept-statusbar__lead">
        {chips.map(chip => (
          <span key={chip.id} className="concept-statusbar__progress" title={chip.title}>
            {chip.text}
          </span>
        ))}
        <span
          className="concept-statusbar__hint"
          title={hint === '' ? undefined : hint}
        >
          {hint}
        </span>
        {bannerText === '' ? null : tone === 'error' ? (
          // The error line stays the trigger for the copyable report dialog,
          // exactly like the drafting bar.
          <button
            type="button"
            className="concept-statusbar__error"
            role="alert"
            title={shell.errorText}
            aria-label={t('error.status.open')}
            onClick={() => reportError({ kind: 'host', message: shell.errorText, detail: shell.errorText })}
          >
            <Icon name="alert" size={13} />
            <span className="concept-statusbar__banner-text">{bannerText}</span>
          </button>
        ) : (
          <span
            className={`concept-statusbar__notice concept-statusbar__notice--${tone}`}
            role="status"
            title={shell.errorText}
          >
            <Icon name={tone === 'success' ? 'check' : 'alert'} size={13} />
            <span className="concept-statusbar__banner-text">{bannerText}</span>
          </span>
        )}
      </div>
      <span className="concept-statusbar__divider" aria-hidden="true" />
      <div
        className="concept-statusbar__measure"
        role="group"
        aria-label={t('concept.status.measurements')}
      >
        {parameterControls}
      </div>
    </div>
  );
}
