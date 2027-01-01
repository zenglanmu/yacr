// The model-document view tray panel: the typed entry points for `VIEWBASE`,
// `VIEWPROJ`, `VIEWUPDATE`, `VIEWDETAIL` and `VIEWSECTION`.
//
// The panel owns the direction, scale, hidden-line switch, detail-disc and
// cut-line inputs and builds the command line through the pure builders in
// `model-view.ts`; it dispatches on the one `cad_command` funnel and shows the
// host's refusal verbatim. The host still decides the selection, the active
// paper sheet, the parent recorded view, the exact-body sources, the A-Z
// letters and the budgets.
//
// A drawing-band model-view button can ask for one tool only: the session
// store in `model-view-tool.ts` names the requested section and the sections
// render with `hidden` when it is another tool. `null` shows every section.
import React, { useState, useSyncExternalStore } from 'react';
import { useI18n } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import {
  MODEL_VIEW_DIRECTION_OPTIONS,
  MODEL_VIEW_UPDATE_COMMAND,
  modelViewBaseCommand,
  modelViewDetailCommand,
  modelViewProjCommand,
  modelViewSectionCommand,
} from './model-view.ts';
import type { ModelViewDirection } from './model-view.ts';
import {
  currentModelViewTool,
  subscribeModelViewToolStore,
} from './model-view-tool.ts';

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

export function DrawingModelViewsBody() {
  const { t } = useI18n();
  const activeTool = useSyncExternalStore(subscribeModelViewToolStore, currentModelViewTool);
  const [direction, setDirection] = useState<ModelViewDirection>('FRONT');
  const [scaleText, setScaleText] = useState('');
  const [hidden, setHidden] = useState(false);
  const [detailX, setDetailX] = useState('0');
  const [detailY, setDetailY] = useState('0');
  const [detailRadius, setDetailRadius] = useState('10');
  const [x1, setX1] = useState('0');
  const [y1, setY1] = useState('0');
  const [x2, setX2] = useState('10');
  const [y2, setY2] = useState('0');
  const [angleText, setAngleText] = useState('');
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');

  const run = async (command: string | null) => {
    setError('');
    setNotice('');
    if (command === null) {
      setError(t('drawing.model_views.invalid'));
      return;
    }
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(refusalText(answer, command));
      }
      setNotice(command);
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  const shows = (tool: 'base' | 'proj' | 'update' | 'detail' | 'section'): boolean =>
    activeTool === null || activeTool === tool;

  const directionField = (
    <label className="drawing-fields__coord">
      <span>{t('concept.make2d.direction')}</span>
      <select
        value={direction}
        onChange={event => setDirection(event.currentTarget.value as ModelViewDirection)}
      >
        {MODEL_VIEW_DIRECTION_OPTIONS.map(option => (
          <option key={option.direction} value={option.direction}>{t(option.labelKey)}</option>
        ))}
      </select>
    </label>
  );

  const scaleField = (
    <label className="drawing-fields__coord">
      <span>{t('drawing.view_palette.scale_label')}</span>
      <input
        type="number"
        step="any"
        value={scaleText}
        onChange={event => setScaleText(event.currentTarget.value)}
      />
    </label>
  );

  const hiddenField = (
    <label className="drawing-fields__coord">
      <span>{t('concept.make2d.hidden')}</span>
      <input
        type="checkbox"
        checked={hidden}
        onChange={event => setHidden(event.currentTarget.checked)}
      />
    </label>
  );

  const applyButton = (labelKey: string, command: string | null) => (
    <button
      type="button"
      className="assembly-mates__apply-button"
      onClick={() => void run(command)}
    >
      {t(labelKey)}
    </button>
  );

  return (
    <div className="drawing-model-views">
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
      {notice !== '' ? <p className="concept-panel__hint">{notice}</p> : null}

      <section className="drawing-model-views__section" hidden={!shows('base')}>
        <p className="concept-panel__name">{t('draw.kind.viewbase')}</p>
        <p className="concept-panel__hint">{t('draw.kind.viewbase.hint')}</p>
        <div className="drawing-fields__coords">
          {directionField}
          {scaleField}
          {hiddenField}
        </div>
        {applyButton(
          'drawing.model_views.apply',
          modelViewBaseCommand(direction, scaleText, hidden),
        )}
      </section>

      <section className="drawing-model-views__section" hidden={!shows('proj')}>
        <p className="concept-panel__name">{t('draw.kind.viewproj')}</p>
        <p className="concept-panel__hint">{t('draw.kind.viewproj.hint')}</p>
        <div className="drawing-fields__coords">
          {directionField}
          {scaleField}
          {hiddenField}
        </div>
        {applyButton(
          'drawing.model_views.apply',
          modelViewProjCommand(direction, scaleText, hidden),
        )}
      </section>

      <section className="drawing-model-views__section" hidden={!shows('update')}>
        <p className="concept-panel__name">{t('draw.kind.viewupdate')}</p>
        <p className="concept-panel__hint">{t('draw.kind.viewupdate.hint')}</p>
        {applyButton('draw.kind.viewupdate', MODEL_VIEW_UPDATE_COMMAND)}
      </section>

      <section className="drawing-model-views__section" hidden={!shows('detail')}>
        <p className="concept-panel__name">{t('draw.kind.viewdetail')}</p>
        <p className="concept-panel__hint">{t('draw.kind.viewdetail.hint')}</p>
        <div className="drawing-fields__coords">
          <label className="drawing-fields__coord">
            <span>X</span>
            <input
              type="number"
              step="any"
              value={detailX}
              onChange={event => setDetailX(event.currentTarget.value)}
            />
          </label>
          <label className="drawing-fields__coord">
            <span>Y</span>
            <input
              type="number"
              step="any"
              value={detailY}
              onChange={event => setDetailY(event.currentTarget.value)}
            />
          </label>
          <label className="drawing-fields__coord">
            <span>R</span>
            <input
              type="number"
              step="any"
              value={detailRadius}
              onChange={event => setDetailRadius(event.currentTarget.value)}
            />
          </label>
          {scaleField}
          {hiddenField}
        </div>
        {applyButton(
          'drawing.model_views.apply',
          modelViewDetailCommand(detailX, detailY, detailRadius, scaleText, hidden),
        )}
      </section>

      <section className="drawing-model-views__section" hidden={!shows('section')}>
        <p className="concept-panel__name">{t('draw.kind.viewsection')}</p>
        <p className="concept-panel__hint">{t('draw.kind.viewsection.hint')}</p>
        <div className="drawing-fields__coords">
          <label className="drawing-fields__coord">
            <span>X1</span>
            <input
              type="number"
              step="any"
              value={x1}
              onChange={event => setX1(event.currentTarget.value)}
            />
          </label>
          <label className="drawing-fields__coord">
            <span>Y1</span>
            <input
              type="number"
              step="any"
              value={y1}
              onChange={event => setY1(event.currentTarget.value)}
            />
          </label>
          <label className="drawing-fields__coord">
            <span>X2</span>
            <input
              type="number"
              step="any"
              value={x2}
              onChange={event => setX2(event.currentTarget.value)}
            />
          </label>
          <label className="drawing-fields__coord">
            <span>Y2</span>
            <input
              type="number"
              step="any"
              value={y2}
              onChange={event => setY2(event.currentTarget.value)}
            />
          </label>
          <label className="drawing-fields__coord">
            <span>{t('componentpattern.angle')}</span>
            <input
              type="number"
              step="any"
              value={angleText}
              onChange={event => setAngleText(event.currentTarget.value)}
            />
          </label>
          {scaleField}
          {hiddenField}
        </div>
        {applyButton(
          'drawing.model_views.apply',
          modelViewSectionCommand(x1, y1, x2, y2, angleText, scaleText, hidden),
        )}
      </section>
    </div>
  );
}
