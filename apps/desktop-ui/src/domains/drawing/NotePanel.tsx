// The note panel: free-text paper annotations placed by paper coordinates.
import React, { useState } from 'react';
import { useI18n } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { drawNoteCommand } from './note.ts';

export function DrawingNoteBody() {
  const { t } = useI18n();
  const [x, setX] = useState('35');
  const [y, setY] = useState('200');
  const [leaderX, setLeaderX] = useState('');
  const [leaderY, setLeaderY] = useState('');
  const [text, setText] = useState('ROUGH MACHINED FINISH');
  const [border, setBorder] = useState(false);
  const [height, setHeight] = useState('');
  const [angle, setAngle] = useState('');
  const [justify, setJustify] = useState('');
  const [padding, setPadding] = useState('');
  const [borderShape, setBorderShape] = useState('');
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');

  const apply = async () => {
    setError('');
    setNotice('');
    const command = drawNoteCommand(x, y, text, leaderX, leaderY, border, height, angle, justify, padding, borderShape);
    if (command === null) {
      setError(t('drawing.note_panel.invalid'));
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
    <div className="drawing-note">
      <p className="concept-panel__hint">{t('drawing.note_panel.hint')}</p>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
      {notice !== '' ? <p className="concept-panel__hint">{notice}</p> : null}
      <div className="drawing-fields__coords">
        {([
          ['X', x, setX],
          ['Y', y, setY],
        ] as const).map(([key, value, setter]) => (
          <label key={key} className="drawing-fields__coord">
            <span>{key}</span>
            <input type="number" step="any" value={value} onChange={event => setter(event.currentTarget.value)} />
          </label>
        ))}
      </div>
      <div className="drawing-fields__coords">
        <label className="drawing-fields__coord">
          <span>{t('drawing.note_panel.leader_x')}</span>
          <input type="number" step="any" value={leaderX} onChange={event => setLeaderX(event.currentTarget.value)} />
        </label>
        <label className="drawing-fields__coord">
          <span>{t('drawing.note_panel.leader_y')}</span>
          <input type="number" step="any" value={leaderY} onChange={event => setLeaderY(event.currentTarget.value)} />
        </label>
      </div>
      <label className="drawing-fields__field">
        <span>{t('drawing.note_panel.text')}</span>
        <input
          type="text"
          maxLength={256}
          value={text}
          onChange={event => setText(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__field">
        <span>{t('drawing.note_panel.height')}</span>
        <input type="number" step="any" value={height} onChange={event => setHeight(event.currentTarget.value)} />
      </label>
      <label className="drawing-fields__field">
        <span>{t('drawing.note_panel.angle')}</span>
        <input type="number" step="any" value={angle} onChange={event => setAngle(event.currentTarget.value)} />
      </label>
      <label className="drawing-fields__field">
        <span>{t('drawing.note_panel.justify')}</span>
        <select value={justify} onChange={event => setJustify(event.currentTarget.value)}>
          <option value="">{t('drawing.note_panel.justify_default')}</option>
          <option value="left">{t('drawing.note_panel.justify_left')}</option>
          <option value="center">{t('drawing.note_panel.justify_center')}</option>
          <option value="right">{t('drawing.note_panel.justify_right')}</option>
        </select>
      </label>
      <label className="drawing-fields__field">
        <span>{t('drawing.note_panel.padding')}</span>
        <input type="number" step="any" value={padding} onChange={event => setPadding(event.currentTarget.value)} />
      </label>
      <label className="drawing-fields__field">
        <span>{t('drawing.note.border')}</span>
        <input
          type="checkbox"
          checked={border}
          onChange={event => {
            const next = event.currentTarget.checked;
            setBorder(next);
            if (!next) setBorderShape('');
          }}
        />
      </label>
      <label className="drawing-fields__field">
        <span>{t('drawing.note_panel.border_style')}</span>
        <select
          value={borderShape}
          onChange={event => {
            const next = event.currentTarget.value;
            setBorderShape(next);
            if (next !== '') setBorder(true);
          }}
        >
          <option value="">{t('drawing.note_panel.justify_default')}</option>
          <option value="box">{t('drawing.balloon.shape.box')}</option>
          <option value="circle">{t('drawing.balloon.shape.circle')}</option>
          <option value="triangle">{t('drawing.balloon.shape.triangle')}</option>
          <option value="hexagon">{t('drawing.balloon.shape.hexagon')}</option>
          <option value="diamond">{t('drawing.balloon.shape.diamond')}</option>
          <option value="pentagon">{t('drawing.balloon.shape.pentagon')}</option>
        </select>
      </label>
      <button type="button" className="assembly-mates__apply-button" onClick={() => void apply()}>
        {t('drawing.note_panel.add')}
      </button>
    </div>
  );
}
