// The concept/BIM tray bodies: entity info, components, styles, tags, instructor,
// the BIM query launcher and the named `pending` panel. Split out of
// `DomainTray.tsx` so that file stays under the code-file ceiling; every one reads
// the host through `cad_status`/`useShell` and dispatches ordinary commands.
import React from 'react';
import { useI18n, useShell } from '../../context.ts';
import { ComponentsPanel } from '../concept/ComponentsPanel.tsx';
import {
  DEFAULT_GUIDE_COLOR,
  DEFAULT_GUIDE_DASHED,
  STYLE_TOKENS,
  guideStyleColorCommand,
  guideStyleDashCommand,
  guideStyleHex,
  parseGuideStyleHex,
  styleCommand,
  styleLabelKey,
} from '../concept/styles.ts';
import { toolLabelKey } from '../../commands/commands.ts';
import { toolStepPromptKey } from '../../cad/cad.ts';
import { ThemeToggle } from '../../components/ThemeToggle.tsx';
import { BIM_ACTION } from '../../ribbon/bim-panel.ts';
import { EntityInfoPanel } from '../concept/EntityInfoPanel.tsx';
import type { TrayPanel } from './slots.ts';

export function EntityInfoBody() {
  return <EntityInfoPanel />;
}

export function ComponentsBody() {
  return <ComponentsPanel />;
}

export function StylesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const current = shell.status?.visualStyle ?? null;
  const available = shell.canCommand('VSCURRENT');
  return (
    <div className="concept-panel__styles">
      <p className="concept-panel__hint">{t('concept.styles.hint')}</p>
      {STYLE_TOKENS.map(token => (
        <button
          key={token}
          type="button"
          className="concept-panel__action"
          aria-pressed={current === token}
          disabled={!available}
          onClick={() => shell.runCommand(styleCommand(token))}
        >
          {t(styleLabelKey(token))}
          {current === token ? ` · ${t('concept.styles.active')}` : ''}
        </button>
      ))}
      <p className="concept-panel__name">{t('concept.styles.guides')}</p>
      {(() => {
        const style = shell.status?.guideStyle ?? null;
        const color = style?.color ?? DEFAULT_GUIDE_COLOR;
        const dashed = style?.dashed ?? DEFAULT_GUIDE_DASHED;
        const guideAvailable = shell.canCommand('GUIDE') && shell.status?.documentLabel != null;
        return (
          <>
            <div className="concept-panel__guide">
              <label htmlFor="concept-guide-color">{t('concept.styles.guide_color')}</label>
              <input
                id="concept-guide-color"
                type="color"
                value={guideStyleHex(color)}
                disabled={!guideAvailable}
                aria-label={t('concept.styles.guide_color')}
                onChange={event => {
                  const rgb = parseGuideStyleHex(event.currentTarget.value);
                  if (rgb !== null) shell.runCommand(guideStyleColorCommand(rgb));
                }}
              />
            </div>
            <button
              type="button"
              className="concept-panel__action"
              aria-pressed={dashed}
              disabled={!guideAvailable}
              onClick={() => shell.runCommand(guideStyleDashCommand(!dashed))}
            >
              {t('concept.styles.guide_dashed')}
            </button>
            <p className="concept-panel__hint">{t('concept.styles.guide_hint')}</p>
          </>
        );
      })()}
      <button
        type="button"
        className="concept-panel__action"
        aria-pressed={shell.status?.bodyEdges ?? true}
        disabled={!shell.canCommand('EDGES')}
        onClick={() => shell.runCommand('EDGES')}
      >
        {t('concept.styles.body_edges')}
      </button>
      <p className="concept-panel__hint">{t('concept.styles.body_edges_hint')}</p>
      <div className="concept-panel__guide">
        <label htmlFor="concept-edge-color">{t('concept.styles.edge_color')}</label>
        <input
          id="concept-edge-color"
          type="color"
          value={guideStyleHex(shell.status?.bodyEdgeColor ?? [255, 255, 255])}
          disabled={!shell.canCommand('EDGECOLOR') || shell.status?.bodyEdges === false}
          aria-label={t('concept.styles.edge_color')}
          onChange={event => {
            const rgb = parseGuideStyleHex(event.currentTarget.value);
            if (rgb !== null) shell.runCommand(`EDGECOLOR ${rgb[0]} ${rgb[1]} ${rgb[2]}`);
          }}
        />
      </div>
      <button
        type="button"
        className="concept-panel__action"
        disabled={!shell.canCommand('EDGECOLOR')}
        onClick={() => shell.runCommand('EDGECOLOR DEFAULT')}
      >
        {t('concept.styles.edge_color_default')}
      </button>
      <p className="concept-panel__hint">{t('concept.styles.edge_color_hint')}</p>
      <p className="concept-panel__hint">{t('concept.styles.theme')}</p>
      <ThemeToggle />
    </div>
  );
}

export function TagsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const available = shell.canCommand('LAYER');
  return (
    <>
      <p className="concept-panel__hint">{t('concept.tags.hint')}</p>
      <button
        type="button"
        className="concept-panel__action"
        disabled={!available}
        title={available ? undefined : t('concept.tags.no_document')}
        onClick={() => shell.runCommand('LAYER')}
      >
        {t('concept.tags.open')}
      </button>
    </>
  );
}

export function InstructorBody() {
  const { t } = useI18n();
  const shell = useShell();
  const tool = shell.status?.tool ?? null;
  if (!tool) return <p className="concept-panel__hint">{t('concept.instructor.idle')}</p>;
  const step = toolStepPromptKey(tool);
  const nameKey = toolLabelKey(tool.key);
  return (
    <>
      <p className="concept-panel__name">{t(nameKey ?? 'concept.instructor.active')}</p>
      <p className="concept-panel__hint">{step ? t(step) : t('concept.instructor.active')}</p>
    </>
  );
}

export function BimQueryBody() {
  const { t } = useI18n();
  const shell = useShell();
  return (
    <>
      <p className="concept-panel__hint">{t('bim.tray.query_hint')}</p>
      <button type="button" className="concept-panel__action" onClick={() => shell.runAction(BIM_ACTION)}>
        {t('bim.panel')}
      </button>
    </>
  );
}

export function PendingBody({ panel }: { readonly panel: TrayPanel }) {
  const { t } = useI18n();
  return <p className="concept-panel__hint">{panel.pendingText ?? t(panel.pendingKey ?? 'concept.pending.panel')}</p>;
}
