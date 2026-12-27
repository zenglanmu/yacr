// The detail-view panel: a circular, axis-aligned rectangular, polygonal or
// (optionally rotated) elliptical boundary in model coordinates, applied as a
// real `DETAILVIEW` command. The host clips the top-model geometry to the
// boundary, adds a `DETAIL_` layer, a viewport and a `DETAIL A` label.
import React, { useState } from 'react';
import { useI18n } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { detailEllipseCommand, detailPolyCommand, detailRectCommand, detailScale, detailViewCommand } from './detail.ts';

export function DrawingDetailBody() {
  const { t } = useI18n();
  const [cx, setCx] = useState('75');
  const [cy, setCy] = useState('40');
  const [radius, setRadius] = useState('18');
  const [rectX1, setRectX1] = useState('');
  const [rectY1, setRectY1] = useState('');
  const [rectX2, setRectX2] = useState('');
  const [rectY2, setRectY2] = useState('');
  const [polyText, setPolyText] = useState('');
  const [ellipseCx, setEllipseCx] = useState('');
  const [ellipseCy, setEllipseCy] = useState('');
  const [ellipseRx, setEllipseRx] = useState('');
  const [ellipseRy, setEllipseRy] = useState('');
  const [ellipseAngle, setEllipseAngle] = useState('');
  const [scale, setScale] = useState('');
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');

  const run = async (command: string | null, invalid: string) => {
    setError('');
    setNotice('');
    if (command === null) {
      setError(invalid);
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

  const apply = async () => {
    if (detailScale(scale) === null) {
      await run(null, t('drawing.detail_panel.scale_invalid'));
      return;
    }
    await run(detailViewCommand(cx, cy, radius, scale), t('drawing.detail_panel.invalid'));
  };

  const applyRect = async () => {
    if (detailScale(scale) === null) {
      await run(null, t('drawing.detail_panel.scale_invalid'));
      return;
    }
    await run(
      detailRectCommand(rectX1, rectY1, rectX2, rectY2, scale),
      t('drawing.detail_panel.rect_invalid'),
    );
  };

  const applyPoly = async () => {
    if (detailScale(scale) === null) {
      await run(null, t('drawing.detail_panel.scale_invalid'));
      return;
    }
    await run(detailPolyCommand(polyText, scale), t('drawing.detail_panel.poly_invalid'));
  };

  const applyEllipse = async () => {
    if (detailScale(scale) === null) {
      await run(null, t('drawing.detail_panel.scale_invalid'));
      return;
    }
    await run(
      detailEllipseCommand(ellipseCx, ellipseCy, ellipseRx, ellipseRy, ellipseAngle, scale),
      t('drawing.detail_panel.ellipse_invalid'),
    );
  };

  return (
    <div className="drawing-detail">
      <p className="concept-panel__hint">{t('drawing.detail_panel.hint')}</p>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
      {notice !== '' ? <p className="concept-panel__hint">{notice}</p> : null}
      <label className="drawing-fields__coord">
        <span>{t('drawing.detail_panel.scale')}</span>
        <input
          type="number"
          step="any"
          value={scale}
          onChange={event => setScale(event.currentTarget.value)}
        />
      </label>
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
      <fieldset className="drawing-detail__rect">
        <legend>{t('drawing.detail_panel.rect_title')}</legend>
        <div className="drawing-fields__coords">
          <label className="drawing-fields__coord">
            <span>{t('drawing.detail_panel.rect_x1')}</span>
            <input
              type="number"
              step="any"
              value={rectX1}
              onChange={event => setRectX1(event.currentTarget.value)}
            />
          </label>
          <label className="drawing-fields__coord">
            <span>{t('drawing.detail_panel.rect_y1')}</span>
            <input
              type="number"
              step="any"
              value={rectY1}
              onChange={event => setRectY1(event.currentTarget.value)}
            />
          </label>
          <label className="drawing-fields__coord">
            <span>{t('drawing.detail_panel.rect_x2')}</span>
            <input
              type="number"
              step="any"
              value={rectX2}
              onChange={event => setRectX2(event.currentTarget.value)}
            />
          </label>
          <label className="drawing-fields__coord">
            <span>{t('drawing.detail_panel.rect_y2')}</span>
            <input
              type="number"
              step="any"
              value={rectY2}
              onChange={event => setRectY2(event.currentTarget.value)}
            />
          </label>
        </div>
        <button type="button" className="assembly-mates__apply-button" onClick={() => void applyRect()}>
          {t('drawing.detail_panel.rect_button')}
        </button>
      </fieldset>
      <fieldset className="drawing-detail__poly">
        <legend>{t('drawing.detail_panel.poly_title')}</legend>
        <label className="drawing-fields__coord">
          <span>{t('drawing.detail_panel.poly_label')}</span>
          <input
            type="text"
            value={polyText}
            placeholder={t('drawing.detail_panel.poly_placeholder')}
            spellCheck={false}
            onChange={event => setPolyText(event.currentTarget.value)}
          />
        </label>
        <button type="button" className="assembly-mates__apply-button" onClick={() => void applyPoly()}>
          {t('drawing.detail_panel.poly_button')}
        </button>
      </fieldset>
      <fieldset className="drawing-detail__ellipse">
        <legend>{t('drawing.detail_panel.ellipse_title')}</legend>
        <div className="drawing-fields__coords">
          <label className="drawing-fields__coord">
            <span>{t('drawing.detail_panel.ellipse_cx')}</span>
            <input
              type="number"
              step="any"
              value={ellipseCx}
              onChange={event => setEllipseCx(event.currentTarget.value)}
            />
          </label>
          <label className="drawing-fields__coord">
            <span>{t('drawing.detail_panel.ellipse_cy')}</span>
            <input
              type="number"
              step="any"
              value={ellipseCy}
              onChange={event => setEllipseCy(event.currentTarget.value)}
            />
          </label>
          <label className="drawing-fields__coord">
            <span>{t('drawing.detail_panel.ellipse_rx')}</span>
            <input
              type="number"
              step="any"
              value={ellipseRx}
              onChange={event => setEllipseRx(event.currentTarget.value)}
            />
          </label>
          <label className="drawing-fields__coord">
            <span>{t('drawing.detail_panel.ellipse_ry')}</span>
            <input
              type="number"
              step="any"
              value={ellipseRy}
              onChange={event => setEllipseRy(event.currentTarget.value)}
            />
          </label>
        </div>
        <label className="drawing-fields__coord">
          <span>{t('drawing.detail_panel.ellipse_angle')}</span>
          <input
            type="number"
            step="any"
            value={ellipseAngle}
            onChange={event => setEllipseAngle(event.currentTarget.value)}
          />
        </label>
        <button type="button" className="assembly-mates__apply-button" onClick={() => void applyEllipse()}>
          {t('drawing.detail_panel.ellipse_button')}
        </button>
      </fieldset>
    </div>
  );
}
