// The floating HATCH options panel.
//
// HATCH is a pre-selection tool: the user picks boundary objects (or an internal
// point with HATCHPOINT) and the ten fill parameters describe the entity that
// Enter creates. Those ten rows used to live in the 26px status bar, where only
// the first few fit and the hidden horizontal scroller made the rest
// unreachable. This panel is the same host-projected values in a readable,
// movable surface: it opens with the HATCH/HATCHPOINT capture and closes when
// the capture ends. Nothing here mirrors a value or calls IPC directly — every
// step/toggle goes through the shell's one parameter channel.
import React from 'react';
import { Icon } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import type { ToolParameterPending } from '../tools/tool-parameters.ts';
import { toolParameterViews } from '../tools/tool-parameters.ts';
import type { ToolParameterView } from '../tools/tool-parameters.ts';
import {
  ParameterChoices,
  ParameterFlag,
  ParameterGridChoices,
  ParameterStepper,
  ParameterSwatch,
} from './ParameterControls.tsx';

export interface HatchOptionsPanelProps {
  /** `floating` is the compact bottom sheet (the desktop palette window wraps it). */
  readonly variant?: 'window' | 'floating';
}

export function HatchOptionsPanel({ variant = 'window' }: HatchOptionsPanelProps) {
  const { t } = useI18n();
  const shell = useShell();
  const floating = variant === 'floating';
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
  return (
    <section
      className={['palette', 'hatch-options', floating ? 'hatch-options--floating' : ''].filter(Boolean).join(' ')}
      aria-label={t('hatch.options.title')}
      role={floating ? 'dialog' : undefined}
    >
      <header className="palette__head">
        <h2><Icon name="hatch" size={15} />{t('hatch.options.title')}</h2>
      </header>
      <div className="palette__body hatch-options__body">
        <p className="hatch-options__hint">{t('hatch.options.hint')}</p>
        {views.length === 0 ? (
          <p className="palette__empty">{t('hatch.options.unavailable')}</p>
        ) : (
          <div className="hatch-options__rows">
            {views.map(view => (
              <div
                key={view.key}
                className={['hatch-options__row', view.inactive ? 'is-inactive' : ''].filter(Boolean).join(' ')}
              >
                {control(view)}
              </div>
            ))}
          </div>
        )}
      </div>
    </section>
  );
}
