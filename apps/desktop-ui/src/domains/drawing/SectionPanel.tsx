// The section-view panel: a straight model-space cut line plus an optional
// hatch angle, hatch scale, view scale and hatch pattern, applied as a real
// `SECTIONVIEW` command. The host refuses diagonal lines, cuts outside the
// body and sheets that already carry a second view. A blank angle keeps the
// host default (45°); a blank hatch scale keeps 1.0; a blank view scale keeps
// the automatic fit; a blank pattern keeps the host default (ANSI31).
import React, { useState } from 'react';
import { useI18n } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import {
  sectionViewCommand,
  SECTION_HATCH_SCALE_MAX,
  SECTION_VIEW_SCALE_MAX,
} from './section.ts';

const COORDS = ['x1', 'y1', 'x2', 'y2'] as const;

export function DrawingSectionBody() {
  const { t } = useI18n();
  const [values, setValues] = useState<Record<(typeof COORDS)[number], string>>({
    x1: '0',
    y1: '30',
    x2: '100',
    y2: '30',
  });
  const [angle, setAngle] = useState('');
  const [scale, setScale] = useState('');
  const [viewScale, setViewScale] = useState('');
  const [pattern, setPattern] = useState('');
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');

  const apply = async () => {
    setError('');
    setNotice('');
    if (angle.trim() !== '' && !Number.isFinite(Number(angle))) {
      setError(t('drawing.section.angle_invalid'));
      return;
    }
    if (scale.trim() !== '') {
      const factor = Number(scale);
      if (!(Number.isFinite(factor) && factor > 0 && factor <= SECTION_HATCH_SCALE_MAX)) {
        setError(t('drawing.section.scale_invalid'));
        return;
      }
    }
    if (viewScale.trim() !== '') {
      const factor = Number(viewScale);
      if (!(Number.isFinite(factor) && factor > 0 && factor <= SECTION_VIEW_SCALE_MAX)) {
        setError(t('drawing.section.viewscale_invalid'));
        return;
      }
    }
    const command = sectionViewCommand(values.x1, values.y1, values.x2, values.y2, angle, scale, viewScale, pattern);
    if (command === null) {
      setError(t('drawing.section_panel.invalid'));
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
    <div className="drawing-section">
      <p className="concept-panel__hint">{t('drawing.section_panel.hint')}</p>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
      {notice !== '' ? <p className="concept-panel__hint">{notice}</p> : null}
      <div className="drawing-fields__coords">
        {COORDS.map(key => (
          <label key={key} className="drawing-fields__coord">
            <span>{key.toUpperCase()}</span>
            <input
              type="number"
              step="any"
              value={values[key]}
              onChange={event => setValues(current => ({ ...current, [key]: event.currentTarget.value }))}
            />
          </label>
        ))}
      </div>
      <label className="drawing-fields__coord">
        <span>{t('drawing.section.angle')}</span>
        <input
          type="number"
          step="any"
          value={angle}
          onChange={event => setAngle(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__coord">
        <span>{t('drawing.section.scale')}</span>
        <input
          type="number"
          step="any"
          value={scale}
          onChange={event => setScale(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__coord">
        <span>{t('drawing.section.viewscale')}</span>
        <input
          type="number"
          step="any"
          value={viewScale}
          onChange={event => setViewScale(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__coord">
        <span>{t('drawing.section.pattern')}</span>
        <select value={pattern} onChange={event => setPattern(event.currentTarget.value)}>
          <option value="">{t('drawing.note_panel.justify_default')}</option>
          <option value="ANSI31">{t('drawing.section.pattern_ansi31')}</option>
          <option value="ANSI32">{t('drawing.section.pattern_ansi32')}</option>
          <option value="ANSI37">{t('drawing.section.pattern_ansi37')}</option>
        </select>
      </label>
      <button type="button" className="assembly-mates__apply-button" onClick={() => void apply()}>
        {t('drawing.section_panel.add')}
      </button>
    </div>
  );
}
