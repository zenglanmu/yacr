// The concept profile's Make2D panel.
//
// A Rhino-style Make2D is one real host command (`MAKE2D`): project the model
// along a chosen view, optionally cut it at a world coordinate and write visible
// and hidden lines to dedicated layers. The panel never computes geometry; it
// only writes the documented command line, so the same command remains
// available to the mechanical and BIM profiles.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { make2dProgressView } from '../../cad/make2d-progress.ts';
import { MAKE2D_DIRECTIONS, make2dCommand } from './make2d.ts';
import './concept-utility-panels.css';

export function Make2dBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const [direction, setDirection] = useState<string>('TOP');
  const [cut, setCut] = useState('');
  const [hidden, setHidden] = useState(true);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const progress = make2dProgressView(shell.status?.make2dProgress, t);
  const available = documentLabel !== null && shell.canCommand('MAKE2D');

  const apply = () => {
    setError('');
    setNotice('');
    const command = make2dCommand({ direction, cut, hidden });
    if (command === null) {
      setError(t('concept.make2d.invalid'));
      return;
    }
    // The shell's command funnel is the one host-command site: it owns
    // admission, the in-flight guard, plugin interception and the error banner.
    // This panel only builds the line; the status bar carries the live progress
    // and the host's own done/stale message.
    shell.runCommand(command);
    // Queue admission only: the geometry runs in the background, so this is a
    // "started" notice, never a fake completion.
    setNotice(t('concept.make2d.started'));
  };

  if (documentLabel === null) {
    return (
      <div className="concept-utility concept-make2d" data-state="empty">
        <p className="concept-utility__empty">{t('concept.panels.no_document')}</p>
      </div>
    );
  }

  return (
    <div className="make2d concept-utility concept-make2d">
      <p className="concept-utility__hint">{t('concept.make2d.hint')}</p>
      {error !== '' ? <p className="concept-utility__alert" role="alert">{error}</p> : null}
      {progress !== null ? (
        <p className="concept-utility__status" role="status">{progress.label}</p>
      ) : null}
      {notice !== '' ? (
        <p className="concept-utility__status" role="status">{notice}</p>
      ) : null}
      <section className="concept-utility__group">
        <h3 className="concept-utility__section-title">{t('concept.make2d.settings')}</h3>
        <div className="concept-utility__fields">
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
        </div>
      </section>
      <div className="concept-utility__actions">
        <button
          type="button"
          className="concept-panel__action"
          disabled={!available}
          title={available ? undefined : t('concept.make2d.unavailable')}
          onClick={apply}
        >
          {t('concept.make2d.create')}
        </button>
      </div>
    </div>
  );
}
