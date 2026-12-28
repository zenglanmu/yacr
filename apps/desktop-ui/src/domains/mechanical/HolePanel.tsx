// The mechanical simple vertical Hole tray panel.
//
// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
// CSINK <diameter> <angle>] [THREAD <nominal>]` (or `HOLE POINT ...` when the selected sketch
// point supplies the centre, or `HOLE FACE ...` when the selected planar face
// supplies the centroid and inward normal) is an already-typed host command: it
// cuts one hole, preceded by an optional counterbore cylinder or countersink
// cone in every form, and optionally appends `THREAD <nominal>` (a cosmetic
// construction circle on the host; empty means no thread). A standard thread
// `<select>` (the 26 ISO metric coarse/fine names `M3`..`M36x3`, the 23
// unified inch UNC/UNF names `#4-40`..`1-1/4-12`, the 9 BSPP parallel pipe
// names `G1/8`..`G2`, the 9 BSPT taper pipe names `R1/8`..`R2` and the 9 NPT
// taper pipe names `NPT1/8`..`NPT2`; 76 in
// total, shown in five `<optgroup>` sections Metric, Inch, BSPP, BSPT and
// NPT via `THREAD_GROUPS`) fills the hole diameter with that standard's tap-drill
// diameter and the thread field with the designation; the user may still edit
// both freely, and the builder requires the diameter to match the tap drill.
// A custom metric `M<major>x<pitch>` or custom metric trapezoidal
// `Tr<major>x<pitch>` can be typed into the thread field directly (neither
// joins the standard select; the builder requires `major - pitch`).
// This panel only builds the line through
// `holeCommand` and dispatches it on the one `cad_command` funnel. A host
// refusal is shown verbatim; an unusable input is named locally before IPC.
// CBORE and CSINK are mutually exclusive. This slice is a simple hole, not a
// full Hole Wizard.
import React, { useState } from 'react';
import { useI18n } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { holeCommand, THREAD_GROUPS, threadStandard } from './hole.ts';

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

export function HolePanel() {
  const { t } = useI18n();
  const [x, setX] = useState('0');
  const [y, setY] = useState('0');
  const [useSelectedPoint, setUseSelectedPoint] = useState(false);
  const [useSelectedFace, setUseSelectedFace] = useState(false);
  const [diameter, setDiameter] = useState('10');
  const [depth, setDepth] = useState('10');
  const [through, setThrough] = useState(false);
  const [counterbore, setCounterbore] = useState(false);
  const [counterboreDiameter, setCounterboreDiameter] = useState('');
  const [counterboreDepth, setCounterboreDepth] = useState('');
  const [countersink, setCountersink] = useState(false);
  const [countersinkDiameter, setCountersinkDiameter] = useState('');
  const [countersinkAngle, setCountersinkAngle] = useState('');
  const [thread, setThread] = useState('');
  const [standardThread, setStandardThread] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const baseCommand = holeCommand(
    x, y, diameter, depth, through, null, null, useSelectedPoint, useSelectedFace,
  );
  const command = holeCommand(
    x, y, diameter, depth, through,
    counterbore
      ? { diameter: counterboreDiameter, depth: counterboreDepth }
      : null,
    countersink
      ? { diameter: countersinkDiameter, angle: countersinkAngle }
      : null,
    useSelectedPoint,
    useSelectedFace,
    thread,
  );
  const blank = command === null;
  const invalidKey = baseCommand === null
    ? 'hole.invalid'
    : counterbore
      ? 'hole.invalid.cbore'
      : countersink
        ? 'hole.invalid.csink'
        : thread.trim() !== ''
          ? threadStandard(thread) !== null
            ? 'hole.thread_standard_invalid'
            : 'hole.thread_invalid'
          : 'hole.invalid';

  const run = async () => {
    setError('');
    if (command === null) {
      setError(t(invalidKey));
      return;
    }
    setBusy(true);
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(refusalText(answer, command));
      }
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="drawing-fields">
      <p className="concept-panel__hint">{t('hole.hint')}</p>

      <label className="drawing-fields__field">
        <input
          type="checkbox"
          checked={useSelectedPoint}
          onChange={event => {
            const checked = event.currentTarget.checked;
            setUseSelectedPoint(checked);
            if (checked) setUseSelectedFace(false);
          }}
        />
        <span>{t('hole.use_point')}</span>
      </label>
      {useSelectedPoint
        ? <p className="concept-panel__hint">{t('hole.point_hint')}</p>
        : null}
      <label className="drawing-fields__field">
        <input
          type="checkbox"
          checked={useSelectedFace}
          onChange={event => {
            const checked = event.currentTarget.checked;
            setUseSelectedFace(checked);
            if (checked) setUseSelectedPoint(false);
          }}
        />
        <span>{t('hole.use_face')}</span>
      </label>
      {useSelectedFace
        ? <p className="concept-panel__hint">{t('hole.face_hint')}</p>
        : null}

      <div className="drawing-fields__coords">
        {([
          ['x', x, setX],
          ['y', y, setY],
          ['diameter', diameter, setDiameter],
        ] as const).map(([key, value, setter]) => (
          <label key={key} className="drawing-fields__coord">
            <span>{t(`hole.${key}`)}</span>
            <input
              type="number"
              step="any"
              value={value}
              disabled={useSelectedPoint || useSelectedFace ? key === 'x' || key === 'y' : false}
              onChange={event => setter(event.currentTarget.value)}
            />
          </label>
        ))}
      </div>

      <label className="drawing-fields__field">
        <span>{t('hole.depth')}</span>
        <input
          type="number"
          step="any"
          value={depth}
          disabled={through}
          onChange={event => setDepth(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__field">
        <input type="checkbox" checked={through} onChange={event => setThrough(event.currentTarget.checked)} />
        <span>{t('hole.through')}</span>
      </label>
      <label className="drawing-fields__field">
        <input
          type="checkbox"
          checked={counterbore}
          onChange={event => {
            const checked = event.currentTarget.checked;
            setCounterbore(checked);
            if (checked) setCountersink(false);
          }}
        />
        <span>{t('hole.counterbore')}</span>
      </label>
      <label className="drawing-fields__field">
        <span>{t('hole.counterbore_diameter')}</span>
        <input
          type="number"
          step="any"
          value={counterboreDiameter}
          disabled={!counterbore}
          onChange={event => setCounterboreDiameter(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__field">
        <span>{t('hole.counterbore_depth')}</span>
        <input
          type="number"
          step="any"
          value={counterboreDepth}
          disabled={!counterbore}
          onChange={event => setCounterboreDepth(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__field">
        <input
          type="checkbox"
          checked={countersink}
          onChange={event => {
            const checked = event.currentTarget.checked;
            setCountersink(checked);
            if (checked) setCounterbore(false);
          }}
        />
        <span>{t('hole.countersink')}</span>
      </label>
      <label className="drawing-fields__field">
        <span>{t('hole.countersink_diameter')}</span>
        <input
          type="number"
          step="any"
          value={countersinkDiameter}
          disabled={!countersink}
          onChange={event => setCountersinkDiameter(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__field">
        <span>{t('hole.countersink_angle')}</span>
        <input
          type="number"
          step="any"
          value={countersinkAngle}
          disabled={!countersink}
          onChange={event => setCountersinkAngle(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__field">
        <span>{t('hole.standard_thread_label')}</span>
        <select
          value={standardThread}
          onChange={event => {
            const value = event.currentTarget.value;
            setStandardThread(value);
            if (value === '') {
              setThread('');
              return;
            }
            const standard = threadStandard(value);
            if (standard === null) return;
            setThread(standard.name);
            setDiameter(String(standard.tapDrill));
          }}
        >
          <option value="">{t('hole.standard_thread_custom')}</option>
          {THREAD_GROUPS.map(group => (
            <optgroup key={group.labelKey} label={t(group.labelKey)}>
              {group.standards.map(entry => (
                <option key={entry.name} value={entry.name}>{entry.name}</option>
              ))}
            </optgroup>
          ))}
        </select>
      </label>
      <label className="drawing-fields__field">
        <span>{t('hole.thread_label')}</span>
        <input
          type="text"
          value={thread}
          onChange={event => setThread(event.currentTarget.value)}
        />
      </label>

      {blank ? <p className="concept-panel__hint">{t(invalidKey)}</p> : null}
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={blank || busy}
        onClick={() => void run()}
      >
        {t('hole.apply')}
      </button>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
    </div>
  );
}
