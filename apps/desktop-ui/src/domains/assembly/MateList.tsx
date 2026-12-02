// The assembly PropertyManager's mate list.
//
// The rows come from the host's existing `cad_mechanical_tree` projection
// (`kind: "mate"`); this panel only lists them, selects their components through
// the shared selection seam and deletes them through the shared DELMATE command.
import React, { useEffect, useState } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { readMechanicalTree } from '../mechanical/tree.ts';
import { mateKindKey } from './mate-kind.ts';
import type { MechanicalRow } from '../mechanical/tree.ts';

export function AssemblyMatesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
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
      <div className="assembly-mates__apply">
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
        <button type="button" className="assembly-mates__apply-button" onClick={applyDistance}>
          {t('assembly.mates.apply_distance')}
        </button>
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
        <button type="button" className="assembly-mates__apply-button" onClick={applyAngle}>
          {t('assembly.mates.apply_angle')}
        </button>
        <button
          type="button"
          className="assembly-mates__apply-button"
          onClick={() => void apply('MATE PARALLEL')}
        >
          {t('assembly.mates.apply_parallel')}
        </button>
      </div>
      <p className="concept-panel__hint">{t('assembly.mates.hint')}</p>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
      {mates.length === 0 ? <p className="concept-panel__hint">{t('assembly.mates.empty')}</p> : null}
      <ul className="sw-tree">
        {mates.map(row => (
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
              className="assembly-mates__delete"
              title={t('assembly.mates.delete')}
              aria-label={t('assembly.mates.delete')}
              onClick={() => void remove(row)}
            >
              <Icon name="erase" size={12} />
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
