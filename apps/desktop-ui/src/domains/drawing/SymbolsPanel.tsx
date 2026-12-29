// The drawing Symbols tray panel.
//
// The already-implemented typed commands place static paper annotations:
// `BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION] [SIZE TIGHT|<mm>]`,
// `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]`,
// `GEOMTOL <x> <y> [LEADER <tx> <ty>] <text>`,
// `SURFACEFINISH <x> <y> [LEADER <tx> <ty>] <text>` and
// `HOLECALLOUT <x> <y> [LEADER <tx> <ty>] <text>`. The sixth, `WELDSYMBOL <kind> <length> <angle>
// [LEADER <x> <y>]`, attaches one of the six real weld-symbol kinds to the
// single selected weld bead and prints it on the first drawing sheet; unlike
// the other five its symbol placement takes no paper coordinates, though an
// optional paper leader target may be supplied. The seventh, `BALLOONSTACK
// <x> <y> <item>... [DIRECTION ...] [SPACING ...] [SHAPE ...] [SIZE ...]
// [LEADER <tx> <ty> ...]`, stacks 1..64 item balloons in one transaction; the
// stack section reuses the balloon shape and size controls and adds items,
// direction, spacing and optional per-item leader targets. This panel is only a writer:
// it builds the line through the pure builders in `symbols.ts` and dispatches
// it on the one `cad_command` funnel, showing the host's refusal verbatim.
//
// Symbols are insertable only on a paper sheet; in model space the insert
// buttons are disabled and the panel names the missing step instead of firing a
// command the host refuses. The annotations are not associative, the weld kinds
// are the only real symbol library (six kinds) and there is no general symbol
// library or hole chart, SURFACEFINISH just adds an 8 mm underline and
// HOLECALLOUT adds one short fixed leader unless an explicit leader target is
// given; the hint says so once.
//
// A Markup-tab symbol button can ask for one tool only: the session store in
// `symbol-tool.ts` names the requested section and the seven sections render
// with `hidden` when it is another tool. `null` (a fresh session or the
// general Symbols button) shows every section, as before.
import React, { useState, useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { activeSpaceOf } from '../../cad/cad-status.ts';
import {
  BALLOON_STACK_DIRECTIONS,
  WELD_SYMBOL_KINDS,
  balloonCommand,
  balloonStackCommand,
  datumFeatureCommand,
  geomTolCommand,
  holeCalloutCommand,
  surfaceFinishCommand,
  weldSymbolCommand,
} from './symbols.ts';
import {
  currentDrawingSymbolTool,
  subscribeDrawingSymbolToolStore,
} from './symbol-tool.ts';
import type { BalloonShape, BalloonStackDirection } from './symbols.ts';

const BALLOON_SHAPE_OPTIONS: ReadonlyArray<{ token: BalloonShape; labelKey: string }> = [
  { token: 'CIRCLE', labelKey: 'drawing.balloon.shape.circle' },
  { token: 'SQUARE', labelKey: 'drawing.balloon.shape.square' },
  { token: 'TRIANGLE', labelKey: 'drawing.balloon.shape.triangle' },
  { token: 'HEXAGON', labelKey: 'drawing.balloon.shape.hexagon' },
  { token: 'DIAMOND', labelKey: 'drawing.balloon.shape.diamond' },
  { token: 'FLAG', labelKey: 'drawing.balloon.shape.flag' },
  { token: 'PENTAGON', labelKey: 'drawing.balloon.shape.pentagon' },
  { token: 'FLAG_TRIANGLE', labelKey: 'drawing.balloon.shape.flag_triangle' },
  { token: 'CIRCULAR_SPLIT_LINE', labelKey: 'drawing.balloon.shape.circular_split_line' },
  { token: 'BOX', labelKey: 'drawing.balloon.shape.box' },
  { token: 'SQUARE_SPLIT_LINE', labelKey: 'drawing.balloon.shape.square_split_line' },
  { token: 'NONE', labelKey: 'drawing.balloon.shape.none' },
  { token: 'UNDERLINE', labelKey: 'drawing.balloon.shape.underline' },
  { token: 'SQUARE_CIRCLE_INSPECTION', labelKey: 'drawing.balloon.shape.square_circle_inspection' },
];

const BALLOON_STACK_DIRECTION_OPTIONS: ReadonlyArray<{ token: BalloonStackDirection; labelKey: string }> = [
  { token: 'UP', labelKey: 'drawing.balloon_stack.direction.up' },
  { token: 'DOWN', labelKey: 'drawing.balloon_stack.direction.down' },
  { token: 'LEFT', labelKey: 'drawing.balloon_stack.direction.left' },
  { token: 'RIGHT', labelKey: 'drawing.balloon_stack.direction.right' },
];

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

export function SymbolsPanelBody() {
  const { t } = useI18n();
  const shell = useShell();
  const canInsert = activeSpaceOf(shell.status).kind === 'paper';
  const [x, setX] = useState('35');
  const [y, setY] = useState('200');
  const [item, setItem] = useState('1');
  const [balloonLeaderX, setBalloonLeaderX] = useState('');
  const [balloonLeaderY, setBalloonLeaderY] = useState('');
  const [balloonShape, setBalloonShape] = useState<BalloonShape>('CIRCLE');
  const [balloonSize, setBalloonSize] = useState('');
  const [stackItems, setStackItems] = useState('1 2 3');
  const [stackDirection, setStackDirection] = useState<BalloonStackDirection>(BALLOON_STACK_DIRECTIONS[0]);
  const [stackSpacing, setStackSpacing] = useState('2');
  const [stackShape, setStackShape] = useState<BalloonShape>('CIRCLE');
  const [stackSize, setStackSize] = useState('');
  const [stackLeaders, setStackLeaders] = useState('');
  const [letter, setLetter] = useState('A');
  const [datumGuideX, setDatumGuideX] = useState('');
  const [datumGuideY, setDatumGuideY] = useState('');
  const [text, setText] = useState('0.05');
  const [geoTolGuideX, setGeoTolGuideX] = useState('');
  const [geoTolGuideY, setGeoTolGuideY] = useState('');
  const [finishText, setFinishText] = useState('Ra 3.2');
  const [surfaceGuideX, setSurfaceGuideX] = useState('');
  const [surfaceGuideY, setSurfaceGuideY] = useState('');
  const [holeText, setHoleText] = useState('M6 x 1 - 6H');
  const [holeGuideX, setHoleGuideX] = useState('');
  const [holeGuideY, setHoleGuideY] = useState('');
  const [weldKind, setWeldKind] = useState<string>(WELD_SYMBOL_KINDS[0]);
  const [weldLength, setWeldLength] = useState('40');
  const [weldAngle, setWeldAngle] = useState('45');
  const [weldLeaderX, setWeldLeaderX] = useState('');
  const [weldLeaderY, setWeldLeaderY] = useState('');
  const [error, setError] = useState('');
  const activeTool = useSyncExternalStore(subscribeDrawingSymbolToolStore, currentDrawingSymbolTool);

  const run = async (command: string | null, invalidKey = 'drawing.symbols.invalid') => {
    setError('');
    if (command === null) {
      setError(t(invalidKey));
      return;
    }
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(refusalText(answer, command));
      }
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  const stackCommand = balloonStackCommand({
    x,
    y,
    items: stackItems,
    direction: stackDirection,
    spacing: stackSpacing,
    shape: stackShape,
    size: stackSize,
    leaders: stackLeaders,
  });

  return (
    <div className="drawing-fields">
      <p className="concept-panel__hint">{t('drawing.symbols.hint')}</p>
      {canInsert ? null : <p className="concept-panel__hint">{t('drawing.symbols.no_sheet')}</p>}
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}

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

      <section
        className="drawing-symbols__tool"
        data-symbol-tool="balloon"
        hidden={activeTool !== null && activeTool !== 'balloon'}
      >
      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.item')}</span>
        <input
          type="number"
          min="1"
          step="1"
          value={item}
          onChange={event => setItem(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__field">
        <span>{t('drawing.balloon.shape')}</span>
        <select
          value={balloonShape}
          onChange={event => setBalloonShape(event.currentTarget.value as BalloonShape)}
        >
          {BALLOON_SHAPE_OPTIONS.map(option => (
            <option key={option.token} value={option.token}>{t(option.labelKey)}</option>
          ))}
        </select>
      </label>
      <div className="drawing-fields__coords">
        <label className="drawing-fields__coord">
          <span>{t('drawing.symbols.balloon_leader_x')}</span>
          <input type="number" step="any" value={balloonLeaderX} onChange={event => setBalloonLeaderX(event.currentTarget.value)} />
        </label>
        <label className="drawing-fields__coord">
          <span>{t('drawing.symbols.balloon_leader_y')}</span>
          <input type="number" step="any" value={balloonLeaderY} onChange={event => setBalloonLeaderY(event.currentTarget.value)} />
        </label>
      </div>
      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.balloon_size')}</span>
        <input
          type="text"
          value={balloonSize}
          onChange={event => setBalloonSize(event.currentTarget.value)}
        />
      </label>
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={!canInsert}
        onClick={() => void run(balloonCommand(item, x, y, balloonLeaderX, balloonLeaderY, balloonShape, balloonSize))}
      >
        {t('drawing.symbols.balloon')}
      </button>
      </section>

      <section
        className="drawing-symbols__tool"
        data-symbol-tool="balloon_stack"
        hidden={activeTool !== null && activeTool !== 'balloon_stack'}
      >
      <label className="drawing-fields__field">
        <span>{t('drawing.balloon_stack.items')}</span>
        <input
          type="text"
          value={stackItems}
          onChange={event => setStackItems(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__field">
        <span>{t('drawing.balloon_stack.direction')}</span>
        <select
          value={stackDirection}
          onChange={event => setStackDirection(event.currentTarget.value as BalloonStackDirection)}
        >
          {BALLOON_STACK_DIRECTION_OPTIONS.map(option => (
            <option key={option.token} value={option.token}>{t(option.labelKey)}</option>
          ))}
        </select>
      </label>
      <label className="drawing-fields__field">
        <span>{t('drawing.balloon_stack.spacing')}</span>
        <input
          type="number"
          min="0"
          max="1000"
          step="any"
          value={stackSpacing}
          onChange={event => setStackSpacing(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__field">
        <span>{t('drawing.balloon.shape')}</span>
        <select
          value={stackShape}
          onChange={event => setStackShape(event.currentTarget.value as BalloonShape)}
        >
          {BALLOON_SHAPE_OPTIONS.map(option => (
            <option key={option.token} value={option.token}>{t(option.labelKey)}</option>
          ))}
        </select>
      </label>
      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.balloon_size')}</span>
        <input
          type="text"
          value={stackSize}
          onChange={event => setStackSize(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__field">
        <span>{t('drawing.balloon_stack.leader')}</span>
        <input
          type="text"
          value={stackLeaders}
          onChange={event => setStackLeaders(event.currentTarget.value)}
        />
      </label>
      {stackCommand === null ? (
        <p className="concept-panel__hint">{t('drawing.balloon_stack.invalid')}</p>
      ) : null}
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={!canInsert || stackCommand === null}
        onClick={() => void run(stackCommand, 'drawing.balloon_stack.invalid')}
      >
        {t('drawing.balloon_stack.add')}
      </button>
      </section>

      <section
        className="drawing-symbols__tool"
        data-symbol-tool="datum_feature"
        hidden={activeTool !== null && activeTool !== 'datum_feature'}
      >
      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.letter')}</span>
        <input
          type="text"
          maxLength={2}
          value={letter}
          onChange={event => setLetter(event.currentTarget.value)}
        />
      </label>
      <div className="drawing-fields__coords">
        <label className="drawing-fields__coord">
          <span>{t('drawing.symbols.datum_leader_x')}</span>
          <input type="number" step="any" value={datumGuideX} onChange={event => setDatumGuideX(event.currentTarget.value)} />
        </label>
        <label className="drawing-fields__coord">
          <span>{t('drawing.symbols.datum_leader_y')}</span>
          <input type="number" step="any" value={datumGuideY} onChange={event => setDatumGuideY(event.currentTarget.value)} />
        </label>
      </div>
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={!canInsert}
        onClick={() => void run(datumFeatureCommand(letter, x, y, datumGuideX, datumGuideY))}
      >
        {t('drawing.symbols.datum')}
      </button>
      </section>

      <section
        className="drawing-symbols__tool"
        data-symbol-tool="geom_tol"
        hidden={activeTool !== null && activeTool !== 'geom_tol'}
      >
      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.text')}</span>
        <input
          type="text"
          maxLength={128}
          value={text}
          onChange={event => setText(event.currentTarget.value)}
        />
      </label>
      <div className="drawing-fields__coords">
        <label className="drawing-fields__coord">
          <span>{t('drawing.symbols.geomtol_leader_x')}</span>
          <input type="number" step="any" value={geoTolGuideX} onChange={event => setGeoTolGuideX(event.currentTarget.value)} />
        </label>
        <label className="drawing-fields__coord">
          <span>{t('drawing.symbols.geomtol_leader_y')}</span>
          <input type="number" step="any" value={geoTolGuideY} onChange={event => setGeoTolGuideY(event.currentTarget.value)} />
        </label>
      </div>
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={!canInsert}
        onClick={() => void run(geomTolCommand(x, y, text, geoTolGuideX, geoTolGuideY))}
      >
        {t('drawing.symbols.geomtol')}
      </button>
      </section>

      <section
        className="drawing-symbols__tool"
        data-symbol-tool="surface_finish"
        hidden={activeTool !== null && activeTool !== 'surface_finish'}
      >
      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.surface_text')}</span>
        <input
          type="text"
          maxLength={64}
          value={finishText}
          onChange={event => setFinishText(event.currentTarget.value)}
        />
      </label>
      <div className="drawing-fields__coords">
        <label className="drawing-fields__coord">
          <span>{t('drawing.symbols.surfacefinish_leader_x')}</span>
          <input type="number" step="any" value={surfaceGuideX} onChange={event => setSurfaceGuideX(event.currentTarget.value)} />
        </label>
        <label className="drawing-fields__coord">
          <span>{t('drawing.symbols.surfacefinish_leader_y')}</span>
          <input type="number" step="any" value={surfaceGuideY} onChange={event => setSurfaceGuideY(event.currentTarget.value)} />
        </label>
      </div>
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={!canInsert}
        onClick={() => void run(surfaceFinishCommand(x, y, finishText, surfaceGuideX, surfaceGuideY))}
      >
        {t('drawing.symbols.surface')}
      </button>
      </section>

      <section
        className="drawing-symbols__tool"
        data-symbol-tool="hole_callout"
        hidden={activeTool !== null && activeTool !== 'hole_callout'}
      >
      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.hole_text')}</span>
        <input
          type="text"
          maxLength={128}
          value={holeText}
          onChange={event => setHoleText(event.currentTarget.value)}
        />
      </label>
      <div className="drawing-fields__coords">
        <label className="drawing-fields__coord">
          <span>{t('drawing.symbols.holecallout_leader_x')}</span>
          <input type="number" step="any" value={holeGuideX} onChange={event => setHoleGuideX(event.currentTarget.value)} />
        </label>
        <label className="drawing-fields__coord">
          <span>{t('drawing.symbols.holecallout_leader_y')}</span>
          <input type="number" step="any" value={holeGuideY} onChange={event => setHoleGuideY(event.currentTarget.value)} />
        </label>
      </div>
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={!canInsert}
        onClick={() => void run(holeCalloutCommand(x, y, holeText, holeGuideX, holeGuideY))}
      >
        {t('drawing.symbols.hole')}
      </button>
      </section>

      <section
        className="drawing-symbols__tool"
        data-symbol-tool="weld_symbol"
        hidden={activeTool !== null && activeTool !== 'weld_symbol'}
      >
      <p className="concept-panel__hint">{t('drawing.symbols.weld_title')}</p>
      <p className="concept-panel__hint">{t('drawing.symbols.weld_hint')}</p>

      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.weld_kind')}</span>
        <select value={weldKind} onChange={event => setWeldKind(event.currentTarget.value)}>
          {WELD_SYMBOL_KINDS.map(kind => (
            <option key={kind} value={kind}>{kind}</option>
          ))}
        </select>
      </label>
      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.weld_length')}</span>
        <input
          type="number"
          min="0"
          max="1000"
          step="any"
          value={weldLength}
          onChange={event => setWeldLength(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.weld_angle')}</span>
        <input
          type="number"
          min="0"
          max="90"
          step="any"
          value={weldAngle}
          onChange={event => setWeldAngle(event.currentTarget.value)}
        />
      </label>
      <div className="drawing-fields__coords">
        <label className="drawing-fields__coord">
          <span>{t('drawing.symbols.weld_leader_x')}</span>
          <input type="number" step="any" value={weldLeaderX} onChange={event => setWeldLeaderX(event.currentTarget.value)} />
        </label>
        <label className="drawing-fields__coord">
          <span>{t('drawing.symbols.weld_leader_y')}</span>
          <input type="number" step="any" value={weldLeaderY} onChange={event => setWeldLeaderY(event.currentTarget.value)} />
        </label>
      </div>
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={!canInsert}
        onClick={() => void run(
          weldSymbolCommand(weldKind, weldLength, weldAngle, weldLeaderX, weldLeaderY),
          'drawing.symbols.weld_invalid',
        )}
      >
        {t('drawing.symbols.weld')}
      </button>
      </section>
    </div>
  );
}
