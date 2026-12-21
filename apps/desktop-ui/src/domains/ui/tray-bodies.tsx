// The concept/BIM tray bodies: entity info, components, styles, tags, instructor,
// the BIM query launcher and the named `pending` panel. Split out of
// `DomainTray.tsx` so that file stays under the code-file ceiling; every one reads
// the host through `cad_status`/`useShell` and dispatches ordinary commands.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { blocksOf } from '../../cad/cad-status.ts';
import { selectionCount } from '../../cad/selection-wire.ts';
import { invoke } from '../../host/invoke.ts';
import {
  componentDefineCommand,
  componentInsertCommand,
  componentMakeUniqueCommand,
  componentReplaceCommand,
} from '../concept/components.ts';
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
import { propertyRowLabel } from '../../properties/property-labels.ts';
import { ThemeToggle } from '../../components/ThemeToggle.tsx';
import { BIM_ACTION } from '../../ribbon/bim-panel.ts';
import type { TrayPanel } from './slots.ts';

/** The host's own sentence for a non-ack answer, never a re-worded refusal. */
function refusalText(answer: unknown, command: string): string {
  if (answer && typeof answer === 'object') {
    const record = answer as Record<string, unknown>;
    for (const key of ['error', 'reason', 'message']) {
      const value = record[key];
      if (typeof value === 'string' && value !== '') return value;
    }
  }
  return command;
}

export function EntityInfoBody() {
  const { t } = useI18n();
  const shell = useShell();
  const selection = shell.status?.selection;
  if (!selection || selection.empty) {
    return <p className="concept-panel__hint">{t('concept.entity_info.empty')}</p>;
  }
  return (
    <>
      <p className="concept-panel__hint">{t('concept.entity_info.count', { count: selection.count })}</p>
      <ul className="concept-rows">
        {selection.rows.slice(0, 10).map((row: { readonly key: string; readonly value: string | null; readonly mixed: boolean }) => (
          <li key={row.key}>
            <span className="concept-rows__label">{propertyRowLabel(t, row.key)}</span>
            <span className="concept-rows__value" title={row.value ?? undefined}>
              {row.mixed || row.value === null ? '\u2014' : row.value}
            </span>
          </li>
        ))}
      </ul>
      <button type="button" className="concept-panel__action" onClick={() => shell.runAction('properties')}>
        {t('concept.entity_info.open')}
      </button>
    </>
  );
}

export function ComponentsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [name, setName] = useState('');
  const [replaceError, setReplaceError] = useState('');
  const documentLabel = shell.status?.documentLabel ?? null;
  const blocks = blocksOf(shell.status);
  const selected = selectionCount(shell.status?.selection);
  if (documentLabel === null) {
    return <p className="concept-panel__hint">{t('concept.components.no_document')}</p>;
  }
  const defineCommand = componentDefineCommand(name);
  const canDefine = defineCommand !== null && shell.canCommand('BLOCK');
  const canInsert = shell.canCommand('INSERT');
  const canMakeUnique = shell.canCommand('MAKEUNIQUE');
  // Replace acts on the current selection with the chosen block definition.
  // The chrome only knows a selection exists; whether it is a component is the
  // host's call, and its refusal sentence is shown verbatim below.
  const canReplace = shell.canCommand('REPLACECOMPONENT') && selected > 0;

  const replaceSelected = async (command: string | null) => {
    setReplaceError('');
    if (command === null) {
      setReplaceError(t('concept.components.replace_invalid'));
      return;
    }
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(refusalText(answer, command));
      }
    } catch (reason: unknown) {
      setReplaceError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  return (
    <>
      <p className="concept-panel__hint">{t('concept.components.hint')}</p>
      <p className="concept-panel__hint">{t('concept.components.replace_hint')}</p>
      {selected === 0 ? (
        <p className="concept-panel__hint">{t('concept.components.replace_no_selection')}</p>
      ) : null}
      {replaceError !== '' ? (
        <p className="concept-panel__hint" role="alert">{replaceError}</p>
      ) : null}
      <div className="concept-scenes__save">
        <input
          type="text"
          className="concept-scenes__name"
          value={name}
          placeholder={t('concept.components.name')}
          aria-label={t('concept.components.name')}
          onChange={event => setName(event.currentTarget.value)}
        />
        <button
          type="button"
          className="concept-panel__action"
          disabled={!canDefine}
          onClick={() => {
            if (defineCommand !== null) {
              shell.runCommand(defineCommand);
              setName('');
            }
          }}
        >
          {t('concept.components.create')}
        </button>
      </div>
      <button
        type="button"
        className="concept-panel__action"
        disabled={!canMakeUnique}
        onClick={() => shell.runCommand(componentMakeUniqueCommand())}
      >
        {t('concept.components.make_unique')}
      </button>
      <p className="concept-panel__hint">{t('concept.components.make_unique_hint')}</p>
      {blocks.length === 0 ? (
        <p className="concept-panel__hint">{t('concept.components.empty')}</p>
      ) : (
        <ul className="concept-rows">
          {blocks.slice(0, 12).map((block, index) => {
            const command = componentInsertCommand(block.name);
            const replaceCommand = componentReplaceCommand(block.name);
            return (
              <li key={`${block.name ?? 'unnamed'}-${index}`}>
                <span className="concept-rows__label">
                  {block.name ?? t('classicinsert.unnamed')}
                </span>
                <span className="concept-rows__value">
                  {t('concept.components.members', { count: block.memberCount })}
                </span>
                <button
                  type="button"
                  className="concept-panel__action"
                  title={t('concept.components.insert')}
                  disabled={command === null || !canInsert}
                  onClick={() => {
                    if (command !== null) shell.runCommand(command);
                  }}
                >
                  {t('concept.components.insert')}
                </button>
                <button
                  type="button"
                  className="concept-panel__action"
                  title={t('concept.components.replace')}
                  disabled={replaceCommand === null || !canReplace}
                  onClick={() => {
                    void replaceSelected(replaceCommand);
                  }}
                >
                  {t('concept.components.replace')}
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </>
  );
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
      <p className="concept-panel__hint">{t('concept.styles.boundary')}</p>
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
