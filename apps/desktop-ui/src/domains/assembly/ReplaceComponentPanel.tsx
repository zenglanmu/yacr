// The assembly PropertyManager's "Replace Component" panel.
//
// It replaces the selected components with one block definition through the
// typed `REPLACECOMPONENT <name>` line. The block list is the document's real
// `cad_status.blocks` definitions, the selection count is the same slice the
// shortcut menu reads, and the outcome is re-read from `cad_status` like every
// other panel: this module keeps no copy of the model and never guesses that a
// replacement happened.
//
// The button is disabled without a document, without a selection or without a
// block definition, and the panel says which prerequisite is missing instead of
// inviting a command the host would refuse.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { blocksOf } from '../../cad/cad-status.ts';
import { selectionCount } from '../../cad/selection-wire.ts';
import { replaceComponentCommand } from './replace.ts';

export function ReplaceComponentPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const hasDocument = documentLabel !== null;
  const selected = selectionCount(shell.status?.selection);
  // A definition without a stored name cannot be addressed by the command, so
  // it is not offered. Names are deduplicated to keep the select unambiguous.
  const names = [...new Set(
    blocksOf(shell.status)
      .map(block => block.name)
      .filter((name): name is string => typeof name === 'string' && name.trim() !== ''),
  )];
  const [choice, setChoice] = useState<string | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const name = choice !== null && names.includes(choice) ? choice : (names[0] ?? '');
  const ready = hasDocument && selected > 0 && name !== '' && !busy;

  const apply = async () => {
    setError('');
    const command = replaceComponentCommand(name);
    if (command === null) {
      setError(t('assembly.replace.invalid'));
      return;
    }
    setBusy(true);
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error('CAD_COMMAND_NOT_ACCEPTED');
      }
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="assembly-mates">
      <p className="concept-panel__hint">{t('assembly.replace.hint')}</p>
      <div className="assembly-mates__apply">
        <label className="assembly-mates__field">
          <span>{t('assembly.replace.block')}</span>
          <select
            value={name}
            aria-label={t('assembly.replace.block')}
            disabled={!hasDocument || names.length === 0}
            onChange={event => setChoice(event.currentTarget.value)}
          >
            {names.map(block => (
              <option key={block} value={block}>{block}</option>
            ))}
          </select>
        </label>
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={!ready}
          onClick={() => void apply()}
        >
          {t('assembly.replace.apply')}
        </button>
      </div>
      {hasDocument && selected > 0 ? null
        : <p className="concept-panel__hint">{t('assembly.replace.invalid')}</p>}
      {hasDocument && names.length === 0
        ? <p className="concept-panel__hint">{t('assembly.replace.no_blocks')}</p>
        : null}
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
    </div>
  );
}
