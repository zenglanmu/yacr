// The floating tool-options panel.
//
// The 26px status bar shows the drafting aids, the coordinate readout, the tool
// chip and the right-hand utilities before the parameter strip, so a command with
// three or more parameter rows cannot keep all of them reachable there: the strip
// scrolls horizontally with no visible scrollbar. Those tools (HATCH's ten fill
// settings, ARRAYRECT's four grid values, ARRAYPOLAR's three, MOVE's distance +
// array rows, DIVIDE's three, MTEXT's three, WELDSYMBOL's three — see
// `tools/tool-options.ts`) render their whole parameter set in this panel
// instead. It opens with the capture and closes when the capture ends.
//
// Nothing here mirrors a value or calls IPC directly — every step/toggle goes
// through the shell's one parameter channel, and the rows read the
// host's real `cad_status.tool.params` projection.
//
// The HATCH family also shows the session's `HPGAPTOL` gap tolerance here: it
// is not a tool parameter (no `cad_status.tool.params` row exists for it), so
// it reads the modelled `cad_status.systemVariables[]` HPGAPTOL row and writes
// `SETVAR HPGAPTOL <value>` through the shared field's one command funnel.
import React from 'react';
import { Icon } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import type { ToolParameterPending } from '../tools/tool-parameters.ts';
import { toolParameterViews } from '../tools/tool-parameters.ts';
import type { ToolParameterView } from '../tools/tool-parameters.ts';
import { hatchOptionsActive } from '../tools/tool-options.ts';
import {
  ParameterChoices,
  ParameterFlag,
  ParameterGridChoices,
  ParameterStepper,
  ParameterSwatch,
} from './ParameterControls.tsx';
import { HatchGapToleranceField } from './HatchGapToleranceField.tsx';

export interface ToolOptionsPanelProps {
  /** `floating` is the compact bottom sheet (the desktop palette window wraps it). */
  readonly variant?: 'window' | 'floating';
}

export function ToolOptionsPanel({ variant = 'window' }: ToolOptionsPanelProps) {
  const { t } = useI18n();
  const shell = useShell();
  const floating = variant === 'floating';
  const hatch = hatchOptionsActive(shell.status?.tool);
  const views = toolParameterViews(
    shell.status,
    shell.canCommand,
    shell.toolParameterPending as ToolParameterPending | null,
  );
  const control = (view: ToolParameterView): React.ReactNode => {
    if (view.kind === 'flag') {
      return <ParameterFlag view={view} onToggle={shell.toggleToolParameter} />;
    }
    if (view.choiceLayout === 'grid') {
      return <ParameterGridChoices view={view} onChoose={shell.stepToolParameter} />;
    }
    if (view.choices) {
      return <ParameterChoices view={view} onChoose={shell.stepToolParameter} />;
    }
    if (view.swatch) {
      return <ParameterSwatch view={view} onChoose={shell.stepToolParameter} />;
    }
    return <ParameterStepper view={view} onStep={shell.stepToolParameter} />;
  };
  const titleKey = hatch ? 'hatch.options.title' : 'tool.options.title';
  const hintKey = hatch ? 'hatch.options.hint' : 'tool.options.hint';
  return (
    <section
      className={['palette', 'tool-options', floating ? 'tool-options--floating' : ''].filter(Boolean).join(' ')}
      aria-label={t(titleKey)}
      role={floating ? 'dialog' : undefined}
    >
      <header className="palette__head">
        <h2><Icon name={hatch ? 'hatch' : 'settings'} size={15} />{t(titleKey)}</h2>
      </header>
      <div className="palette__body tool-options__body">
        <p className="tool-options__hint">{t(hintKey)}</p>
        {views.length === 0 && !hatch ? (
          <p className="palette__empty">{t('tool.options.unavailable')}</p>
        ) : (
          <div className="tool-options__rows">
            {views.map(view => (
              <div
                key={view.key}
                className={['tool-options__row', view.inactive ? 'is-inactive' : ''].filter(Boolean).join(' ')}
              >
                {control(view)}
              </div>
            ))}
            {hatch ? (
              <div className="tool-options__row tool-options__row--hatch-gap">
                <HatchGapToleranceField showLabel />
              </div>
            ) : null}
          </div>
        )}
      </div>
    </section>
  );
}
