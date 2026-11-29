// The detail-view panel: a circular boundary in model coordinates, applied as a
// real `DETAILVIEW` command. The host clips the top-model geometry to the disc,
// adds a `DETAIL_` layer, a viewport and a `DETAIL A` label.
import React, { useState } from 'react';
import { useI18n } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { detailViewCommand } from './detail.ts';

export function DrawingDetailBody() {
  const { t } = useI18n();
  const [cx, setCx] = useState('75');
  const [cy, setCy] = useState('40');
  const [radius, setRadius] = useState('18');
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');

  const apply = async () => {
    setError('');
    setNotice('');
    const command = detailViewCommand(cx, cy, radius);
    if (command === null) {
      setError(t('drawing.detail_panel.invalid'));
      return;
    }
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(command);
      }
      setNotice(command);
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  return (
    <div className="drawing-detail">
      <p className="concept-panel__hint">{t('drawing.detail_panel.hint')}</p>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
      {notice !== '' ? <p className="concept-panel__hint">{notice}</p> : null}
      <div className="drawing-fields__coords">
        {([
          ['CX', cx, setCx],
          ['CY', cy, setCy],
          ['R', radius, setRadius],
        ] as const).map(([key, value, setter]) => (
          <label key={key} className="drawing-fields__coord">
            <span>{key}</span>
            <input type="number" step="any" value={value} onChange={event => setter(event.currentTarget.value)} />
          </label>
        ))}
      </div>
      <button type="button" className="assembly-mates__apply-button" onClick={() => void apply()}>
        {t('drawing.detail_panel.add')}
      </button>
    </div>
  );
}
