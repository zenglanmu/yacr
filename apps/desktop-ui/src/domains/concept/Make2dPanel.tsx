// The concept profile's Make2D panel.
//
// A Rhino-style Make2D is one real host command (`MAKE2D`): project the model
// along a chosen view, optionally cut it at a world coordinate and write visible
// and hidden lines to dedicated layers. The panel never computes geometry; it
// only writes the documented command line, so the same command remains
// available to the mechanical and BIM profiles.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { make2dProgressView } from '../../cad/make2d-progress.ts';
import { MAKE2D_DIRECTIONS, make2dCommand } from './make2d.ts';

export function Make2dBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [direction, setDirection] = useState<string>('TOP');
  const [cut, setCut] = useState('');
  const [hidden, setHidden] = useState(true);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const progress = make2dProgressView(shell.status?.make2dProgress, t);

  const apply = async () => {
    setError('');
    setNotice('');
    const command = make2dCommand({ direction, cut, hidden });
    if (command === null) {
      setError(t('concept.make2d.invalid'));
      return;
    }
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(command);
      }
      // Admission only: the geometry runs in the background, so this is a
      // "started" notice, never a fake completion. The status bar carries the
      // live progress and the host's own done/stale message.
      setNotice(t('concept.make2d.started'));
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  return (
    <div className="make2d">
      <p className="concept-panel__hint">{t('concept.make2d.hint')}</p>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
      {progress !== null ? <p className="concept-panel__hint">{progress.label}</p> : null}
      {notice !== '' ? <p className="concept-panel__hint">{notice}</p> : null}
      <label className="drawing-fields__field">
        <span>{t('concept.make2d.direction')}</span>
        <select
          className="make2d__select"
          value={direction}
          onChange={event => setDirection(event.currentTarget.value)}
        >
          {MAKE2D_DIRECTIONS.map(entry => (
            <option key={entry} value={entry}>{entry}</option>
          ))}
        </select>
      </label>
      <label className="drawing-fields__field">
        <span>{t('concept.make2d.cut')}</span>
        <input
          type="number"
          step="any"
          placeholder={t('concept.make2d.cut_hint')}
          value={cut}
          onChange={event => setCut(event.currentTarget.value)}
        />
      </label>
      <label className="make2d__check">
        <input
          type="checkbox"
          checked={hidden}
          onChange={event => setHidden(event.currentTarget.checked)}
        />
        <span>{t('concept.make2d.hidden')}</span>
      </label>
      <button type="button" className="assembly-mates__apply-button" onClick={() => void apply()}>
        {t('concept.make2d.create')}
      </button>
    </div>
  );
}
