// The active tool's PropertyManager for the mechanical domain.
//
// A running host tool (`cad_status.tool`) shows the real tool name through the
// shared tool-label catalog, the shared step prompt when that tool has one, its
// real captured point count (or the host's open-ended flag), and every real
// typed parameter through the same controls and shell channel as the status
// bar. The header's check/cancel pair is the same real `CONFIRM`/`CANCEL`
// submit funnel as the Confirmation Corner and Enter/Escape: it keeps no local
// end state — the host's next `cad_status.tool` closes the panel. Nothing is
// mirrored locally and no command or IPC is added here. A tool without
// projected parameters still names itself and its step; a missing or malformed
// tool renders nothing so the PropertyManager falls back to the shared
// EntityInfo body.
import React from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { toolStepPromptKey } from '../../cad/cad.ts';
import { toolLabelKey } from '../../commands/commands.ts';
import type { ToolParameterPending } from '../../tools/tool-parameters.ts';
import { toolParameterViews } from '../../tools/tool-parameters.ts';
import {
  ParameterChoices,
  ParameterFlag,
  ParameterGridChoices,
  ParameterStepper,
  ParameterSwatch,
} from '../../components/ParameterControls.tsx';
import { activeToolForPropertyManager } from './tool-manager-transition.ts';
import './mechanical-tool-property.css';

export function MechanicalToolPropertyManager() {
  const { t } = useI18n();
  const shell = useShell();
  const tool = activeToolForPropertyManager(shell.status?.tool ?? null);
  if (tool === null) return null;

  const toolNameKey = toolLabelKey(tool.key);
  if (toolNameKey === null) return null;
  const stepKey = toolStepPromptKey(tool, shell.status?.selection);
  const points = Number.isSafeInteger(tool.points) ? tool.points : 0;
  const openEnded = tool.openEnded === true;
  const views = toolParameterViews(
    shell.status,
    shell.canCommand,
    shell.toolParameterPending as ToolParameterPending | null,
  );

  return (
    <section className="mechanical-tool-property" aria-label={t('mechanical.panel.properties')}>
      <div className="mechanical-tool-property__header">
        <span className="mechanical-tool-property__title" title={t(toolNameKey)}>{t(toolNameKey)}</span>
        <div className="mechanical-tool-property__actions">
          <button
            type="button"
            className="mechanical-tool-property__action mechanical-tool-property__confirm"
            title={t('tool.prompt.confirm')}
            aria-label={t('tool.prompt.confirm')}
            onClick={() => { void shell.submitCommand('CONFIRM'); }}
          >
            <Icon name="check" size={14} />
          </button>
          <button
            type="button"
            className="mechanical-tool-property__action mechanical-tool-property__cancel"
            title={t('tool.prompt.cancel')}
            aria-label={t('tool.prompt.cancel')}
            onClick={() => { void shell.submitCommand('CANCEL'); }}
          >
            <Icon name="close" size={14} />
          </button>
        </div>
      </div>
      {stepKey === null ? null : (
        <p className="mechanical-tool-property__step">{t(stepKey)}</p>
      )}
      <div className="mechanical-tool-property__meta">
        <span className="mechanical-tool-property__count mono">
          {openEnded ? t('tool.open_ended') : t('tool.points', { count: points })}
        </span>
      </div>
      {views.length === 0 ? null : (
        <div className="mechanical-tool-property__rows">
          {views.map(view => {
            const key = `${tool.key}:${view.key}`;
            if (view.kind === 'flag') {
              return (
                <div key={key} className="mechanical-tool-property__row">
                  <ParameterFlag view={view} onToggle={shell.toggleToolParameter} />
                </div>
              );
            }
            if (view.choiceLayout === 'grid') {
              return (
                <div key={key} className="mechanical-tool-property__row">
                  <ParameterGridChoices view={view} onChoose={shell.stepToolParameter} />
                </div>
              );
            }
            if (view.choices) {
              return (
                <div key={key} className="mechanical-tool-property__row">
                  <ParameterChoices view={view} onChoose={shell.stepToolParameter} />
                </div>
              );
            }
            if (view.swatch) {
              return (
                <div key={key} className="mechanical-tool-property__row">
                  <ParameterSwatch view={view} onChoose={shell.stepToolParameter} />
                </div>
              );
            }
            return (
              <div key={key} className="mechanical-tool-property__row">
                <ParameterStepper view={view} onStep={shell.stepToolParameter} />
              </div>
            );
          })}
        </div>
      )}
      <div className="mechanical-tool-property__prompts">
        <span className="mechanical-tool-property__prompt">
          {t('tool.prompt.confirm')} (Enter)
        </span>
        <span className="mechanical-tool-property__prompt">
          {t('tool.prompt.cancel')} (Esc)
        </span>
      </div>
    </section>
  );
}
