// The assembly PropertyManager's mate list.
//
// The rows come from the host's existing `cad_mechanical_tree` projection
// (`kind: "mate"`); this panel only lists them, selects their components through
// the shared selection seam, flips one row through `MATEFLIP <index>` and deletes
// one through the shared DELMATE command. The row order is the host's
// `session.assembly_mates` order and each projected mate row carries the
// 0-based session mate index as its `id`; `mateSessionIndex` turns that id into
// the 1-based session index the host validates, falling back to the list
// position only when the row has no usable id.
//
// The mate-type rows come from `mate-types.ts`: exactly the nine kinds this
// build implements, including tangent on a cylinder face plus a plane face and
// symmetric on two planar faces plus a symmetry plane.
import React, { useEffect, useState } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { selectionCount } from '../../cad/selection-wire.ts';
import { readMechanicalTree } from '../mechanical/tree.ts';
import { mateSessionIndex } from './mate-index.ts';
import { mateKindKey } from './mate-kind.ts';
import { PENDING_MATE_KINDS, mateTypeCommands } from './mate-types.ts';
import type { MateTypeCommand } from './mate-types.ts';
import type { MechanicalRow } from '../mechanical/tree.ts';

export function AssemblyMatesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  // The same rule the shortcut menu and command admission use: a mate needs
  // exactly two selected components/faces/edges; the symmetric mate needs three
  // planar face references (two faces plus the symmetry plane). The host still
  // owns the authoritative refusal; this only keeps the panel from inviting a
  // doomed command.
  const ready = selectionCount(shell.status?.selection) === 2;
  const symmetricReady = selectionCount(shell.status?.selection) === 3;
  const [mates, setMates] = useState<readonly MechanicalRow[]>([]);
  const [error, setError] = useState('');
  const [distance, setDistance] = useState('10');
  const [angle, setAngle] = useState('45');

  useEffect(() => {
    if (documentLabel === null) {
      setMates([]);
      return undefined;
    }
    let live = true;
    readMechanicalTree(invoke)
      .then(tree => {
        if (live) setMates(tree.rows.filter(row => row.kind === 'mate'));
      })
      .catch((reason: unknown) => {
        if (live) setError(reason instanceof Error ? reason.message : String(reason));
      });
    return () => { live = false; };
  }, [documentLabel, commandCount]);

  const select = async (row: MechanicalRow) => {
    setError('');
    try {
      await invoke('cad_select_entities', { entityIds: [...row.members] });
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };
  const apply = async (command: string) => {
    setError('');
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(`${command} was not accepted`);
      }
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };
  const applyDistance = () => {
    const value = Number(distance);
    if (!Number.isFinite(value) || value < 0) {
      setError(t('assembly.mates.distance_invalid'));
      return;
    }
    void apply(`MATE DISTANCE ${value}`);
  };
  const applyAngle = () => {
    const value = Number(angle);
    if (!Number.isFinite(value) || value < 0 || value > 180) {
      setError(t('assembly.mates.angle_invalid'));
      return;
    }
    void apply(`MATE ANGLE ${value}`);
  };
  const applyType = (row: MateTypeCommand) => {
    if (row.value === 'distance') applyDistance();
    else if (row.value === 'angle') applyAngle();
    else void apply(row.command);
  };
  const remove = async (row: MechanicalRow) => {
    setError('');
    try {
      await invoke('cad_select_entities', { entityIds: [...row.members] });
      const answer = await invoke('cad_command', { command: 'DELMATE' });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error('DELMATE was not accepted');
      }
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  return (
    <div className="assembly-mates">
      <div className="sw-tree__toolbar">
        <span className="sw-tree__count">{t('assembly.mates.count', { count: mates.length })}</span>
      </div>
      <p className="assembly-mates__kind">{t('assembly.mates.kind')}</p>
      <div className="assembly-mates__apply">
        {mateTypeCommands().map(row => (
          <React.Fragment key={row.id}>
            {row.value === 'distance' ? (
              <label className="assembly-mates__field">
                <span>{t('assembly.mates.distance')}</span>
                <input
                  type="number"
                  min={0}
                  step="any"
                  value={distance}
                  onChange={event => setDistance(event.currentTarget.value)}
                />
              </label>
            ) : null}
            {row.value === 'angle' ? (
              <label className="assembly-mates__field">
                <span>{t('assembly.mates.angle')}</span>
                <input
                  type="number"
                  min={0}
                  max={180}
                  step="any"
                  value={angle}
                  onChange={event => setAngle(event.currentTarget.value)}
                />
              </label>
            ) : null}
            <button
              type="button"
              className="assembly-mates__apply-button"
              disabled={row.id === 'symmetric' ? !symmetricReady : !ready}
              onClick={() => applyType(row)}
            >
              {t(row.labelKey)}
            </button>
          </React.Fragment>
        ))}
      </div>
      {ready || symmetricReady ? null : <p className="concept-panel__hint">{t('assembly.mates.selection_hint')}</p>}
      <p className="concept-panel__hint">{t('assembly.mates.hint')}</p>
      {PENDING_MATE_KINDS.length > 0 ? (
        <p className="concept-panel__hint">{t('assembly.mates.pending')}</p>
      ) : null}
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
      {mates.length === 0 ? <p className="concept-panel__hint">{t('assembly.mates.empty')}</p> : null}
      <ul className="sw-tree">
        {mates.map((row, idx) => {
          const index = mateSessionIndex(row, idx);
          return (
            <li key={`mate:${row.id}`} className="sw-tree__row">
              <Icon name="align" size={13} />
              <button
                type="button"
                className="assembly-mates__select"
                onClick={() => void select(row)}
              >
                {mateKindKey(row.token) ? t(mateKindKey(row.token) as string) : row.token}
              </button>
              <span className="sw-tree__meta">{row.members.map(id => `#${id}`).join(' · ')}</span>
              <button
                type="button"
                className="assembly-mates__flip-button"
                title={t('assembly.mates.flip')}
                aria-label={t('assembly.mates.flip_row', { index })}
                onClick={() => void apply(`MATEFLIP ${index}`)}
              >
                {t('assembly.mates.flip')}
              </button>
              <button
                type="button"
                className="assembly-mates__delete"
                title={t('assembly.mates.delete')}
                aria-label={t('assembly.mates.delete')}
                onClick={() => void remove(row)}
              >
                <Icon name="erase" size={12} />
              </button>
            </li>
          );
        })}
      </ul>
    </div>
  );
}
