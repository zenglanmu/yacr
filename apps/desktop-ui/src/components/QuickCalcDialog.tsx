// QuickCalc: a non-modal, draggable calculator float.
//
// It is deliberately **not** a dialog: no scrim, no focus trap, no
// `aria-modal`. The drawing stays visible and usable around it, Escape closes it
// through the shared panel hook (`surface-focus.ts`) and the keyboard returns to
// whatever opened it. The header is the drag handle, and the window remembers
// where the user put it for the rest of the session (a module-level store, the
// same idea as the palette windows), so close/reopen restores the position.
//
// The palette follows the 2024 QuickCalc layout: a top toolbar (Clear, Clear
// History, Paste value to command line, the geometry tools and Help), the
// History area above the input box, a Basic Calculator Mode bar, then four
// collapsible function areas — Number Pad, Scientific, Units Conversion and
// Variables. Every key on screen is implemented by the engine; unmodelled
// geometry tools are disabled with a short neutral title, never fake buttons.
//
// The pure pieces live outside the chrome:
//   * `properties/quickcalc-engine.ts` extends the base arithmetic with
//     variables and the scientific functions (Angle/History aware);
//   * `properties/quickcalc-history.ts`, `quickcalc-variables.ts` and
//     `quickcalc-units.ts` own the History, Variables and Units models;
//   * `layout/quick-calc-window.ts` owns placement/clamping (pure, no DOM);
//   * this file owns the chrome, the pointer session and the keyboard.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  INITIAL_CALC_STATE,
  appendCalcToken,
  applyCalcUnary,
  backspaceCalc,
  calcCopyText,
  calcDisplay,
  calcMemoryActive,
  calcPreview,
  clearCalc,
  evaluateCalc,
  formatCalcNumber,
  memoryAddCalc,
  memoryClearCalc,
  memoryRecallCalc,
  memoryStoreCalc,
  setCalcExpression,
  submitCalc,
  toggleCalcAngle,
} from '../properties/quickcalc-engine.ts';
import type { CalcState, CalcUnaryKind } from '../properties/quickcalc-engine.ts';
import {
  calcHistorySnapshot,
  clearCalcHistory,
  pushCalcHistory,
  recallCalcHistory,
  subscribeCalcHistory,
} from '../properties/quickcalc-history.ts';
import type { CalcHistoryEntry } from '../properties/quickcalc-history.ts';
import {
  subscribeVariables,
  variableBindings,
  variablesSnapshot,
} from '../properties/quickcalc-variables.ts';
import {
  QuickCalcHistoryPanel,
  QuickCalcPanelHeader,
  QuickCalcUnitsPanel,
  QuickCalcVariablesPanel,
} from './quickcalc-panels.tsx';
import {
  clampQuickCalc,
  defaultQuickCalcGeometry,
  moveQuickCalc,
  quickCalcNominalHeight,
  quickCalcWidth,
} from '../layout/quick-calc-window.ts';
import { isDragHandleTarget } from '../layout/palette-window.ts';
import type { DragTargetLike, PaletteGeometry, PaletteLayerSize } from '../layout/palette-window.ts';
import { useSurfacePanelFocus } from './surface-focus.ts';

/** The surface tone of one key; `digit` keys stay plain. */
type KeyTone = 'digit' | 'action' | 'equals' | 'func';

/** One keypad key: a face, its accessible name and the transition it runs. */
interface CalcKey {
  readonly id: string;
  /** What the key shows: a digit, a glyph or a short math name. */
  readonly face: string;
  /** Catalog key for the accessible name; `null` means the face is the name. */
  readonly labelKey: string | null;
  readonly tone: KeyTone;
  readonly run: (state: CalcState) => CalcState;
}

/** Build one key. The id is the label key (or the face for digits). */
function key(
  face: string,
  labelKey: string | null,
  run: (state: CalcState) => CalcState,
  tone: KeyTone,
): CalcKey {
  return { id: labelKey === null ? face : labelKey, face, labelKey, tone, run };
}

/** A key that inserts one engine token. */
function tokenKey(face: string, labelKey: string | null, value: string, tone: KeyTone = 'action'): CalcKey {
  return key(face, labelKey, state => appendCalcToken(state, value), tone);
}

/** A scientific key that inserts a function head or a constant. */
function fnKey(face: string, labelKey: string, value: string): CalcKey {
  return key(face, labelKey, state => appendCalcToken(state, value), 'func');
}

/** A key that transforms the current operand. */
function unaryKey(face: string, labelKey: string, kind: CalcUnaryKind): CalcKey {
  return key(face, labelKey, state => applyCalcUnary(state, kind), 'func');
}

/**
 * The five-column Number Pad in its official row order: clear / backspace /
 * square root / divide / reciprocal, digits with the operator column and the
 * power keys, then 0 . pi ( ), and the memory row.
 */
const NUMBER_PAD_ROWS: readonly (readonly CalcKey[])[] = Object.freeze([
  Object.freeze([
    key('C', 'quickcalc.clear', clearCalc, 'action'),
    key('⌫', 'quickcalc.backspace', backspaceCalc, 'action'),
    tokenKey('√', 'quickcalc.sci.sqrt', 'sqrt(', 'action'),
    tokenKey('/', 'quickcalc.divide', '/'),
    unaryKey('1/x', 'quickcalc.sci.inverse', 'inverse'),
  ]),
  Object.freeze([
    tokenKey('7', null, '7', 'digit'),
    tokenKey('8', null, '8', 'digit'),
    tokenKey('9', null, '9', 'digit'),
    tokenKey('*', 'quickcalc.multiply', '*'),
    unaryKey('x²', 'quickcalc.sci.square', 'square'),
  ]),
  Object.freeze([
    tokenKey('4', null, '4', 'digit'),
    tokenKey('5', null, '5', 'digit'),
    tokenKey('6', null, '6', 'digit'),
    tokenKey('+', 'quickcalc.plus', '+'),
    unaryKey('x³', 'quickcalc.sci.cube', 'cube'),
  ]),
  Object.freeze([
    tokenKey('1', null, '1', 'digit'),
    tokenKey('2', null, '2', 'digit'),
    tokenKey('3', null, '3', 'digit'),
    tokenKey('-', 'quickcalc.minus', '-'),
    fnKey('x^y', 'quickcalc.sci.power', '^'),
  ]),
  Object.freeze([
    tokenKey('0', null, '0', 'digit'),
    tokenKey('.', 'quickcalc.decimal', '.'),
    fnKey('pi', 'quickcalc.sci.pi', 'pi'),
    tokenKey('(', 'quickcalc.open_paren', '('),
    tokenKey(')', 'quickcalc.close_paren', ')'),
  ]),
  Object.freeze([
    key('=', 'quickcalc.equals', evaluateCalc, 'equals'),
    key('MS', 'quickcalc.memory_store', memoryStoreCalc, 'action'),
    key('M+', 'quickcalc.memory_add', memoryAddCalc, 'action'),
    key('MR', 'quickcalc.memory_recall', memoryRecallCalc, 'action'),
    key('MC', 'quickcalc.memory_clear', memoryClearCalc, 'action'),
  ]),
]);

/** The five-column Scientific area in its official three-row order. */
const SCIENTIFIC_ROWS: readonly (readonly CalcKey[])[] = Object.freeze([
  Object.freeze([
    fnKey('sin', 'quickcalc.sci.sin', 'sin('),
    fnKey('cos', 'quickcalc.sci.cos', 'cos('),
    fnKey('tan', 'quickcalc.sci.tan', 'tan('),
    fnKey('log', 'quickcalc.sci.log', 'log('),
    fnKey('10^', 'quickcalc.sci.ten_pow', '10^('),
  ]),
  Object.freeze([
    fnKey('asin', 'quickcalc.sci.asin', 'asin('),
    fnKey('acos', 'quickcalc.sci.acos', 'acos('),
    fnKey('atan', 'quickcalc.sci.atan', 'atan('),
    fnKey('ln', 'quickcalc.sci.ln', 'ln('),
    fnKey('e^x', 'quickcalc.sci.exp', 'exp('),
  ]),
  Object.freeze([
    fnKey('r2d', 'quickcalc.sci.r2d', 'r2d('),
    fnKey('d2r', 'quickcalc.sci.d2r', 'd2r('),
    fnKey('abs', 'quickcalc.sci.abs', 'abs('),
    fnKey('rnd', 'quickcalc.sci.rnd', 'rnd('),
    fnKey('trunc', 'quickcalc.sci.trunc', 'trunc('),
  ]),
]);

type PanelKey = 'numberPad' | 'scientific' | 'units' | 'variables';
type PanelState = Readonly<Record<PanelKey, boolean>>;

const INITIAL_PANELS: PanelState = Object.freeze({
  numberPad: true,
  scientific: true,
  units: true,
  variables: true,
});

// --- Session placement store ---------------------------------------------
// One QuickCalc window exists per document, so the store is a single value
// rather than the palette layer's keyed map. `moved` distinguishes "the user
// dragged it" (their position wins from now on) from "still at the default".

interface Placement {
  readonly geometry: PaletteGeometry;
  readonly moved: boolean;
}

let placement: Placement | null = null;
const PLACEMENT_LISTENERS = new Set<() => void>();

function placementSnapshot(): Placement | null {
  return placement;
}

function subscribePlacement(listener: () => void): () => void {
  PLACEMENT_LISTENERS.add(listener);
  return () => { PLACEMENT_LISTENERS.delete(listener); };
}

/** Remember a user-chosen position for the rest of the document's lifetime. */
function rememberPlacement(geometry: PaletteGeometry): void {
  placement = { geometry, moved: true };
  for (const listener of [...PLACEMENT_LISTENERS]) listener();
}

/** The viewport in CSS px; a host without `window` gets a desktop-sized guess. */
function readViewport(): PaletteLayerSize {
  if (typeof window === 'undefined') return { width: 1280, height: 800 };
  return { width: window.innerWidth, height: window.innerHeight };
}

interface DragSession {
  readonly pointerId: number;
  readonly startX: number;
  readonly startY: number;
  readonly origin: PaletteGeometry;
  readonly viewport: PaletteLayerSize;
}

/** One keypad button. The accessible name is the translated label, always. */
function CalcKeyButton({ item, onRun }: {
  readonly item: CalcKey;
  readonly onRun: (item: CalcKey) => void;
}) {
  const { t } = useI18n();
  const label = item.labelKey === null ? item.face : t(item.labelKey);
  return (
    <button
      type="button"
      className={['quickcalc__key', item.tone === 'digit' ? '' : `is-${item.tone}`].filter(Boolean).join(' ')}
      aria-label={label}
      onClick={() => onRun(item)}
    >
      {item.face}
    </button>
  );
}

/** One toolbar icon button; disabled tools carry the short "Unavailable" title. */
function ToolButton({
  icon,
  label,
  title,
  disabled,
  onClick,
}: {
  readonly icon: IconName;
  readonly label: string;
  readonly title?: string;
  readonly disabled?: boolean;
  readonly onClick?: () => void;
}) {
  return (
    <button
      type="button"
      className="quickcalc__tool"
      aria-label={label}
      title={title ?? label}
      disabled={disabled}
      onClick={disabled ? undefined : onClick}
    >
      <Icon name={icon} size={16} />
    </button>
  );
}

interface QuickCalcDialogProps {
  readonly onClose: () => void;
}

export function QuickCalcDialog({ onClose }: QuickCalcDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const [calc, setCalc] = useState<CalcState>(INITIAL_CALC_STATE);
  const [panels, setPanels] = useState<PanelState>(INITIAL_PANELS);
  const [dragging, setDragging] = useState(false);
  const [viewport, setViewport] = useState<PaletteLayerSize>(readViewport);
  const inputRef = useRef<HTMLInputElement | null>(null);
  const dragRef = useRef<DragSession | null>(null);
  const { panelRef } = useSurfacePanelFocus(onClose);
  const stored = useSyncExternalStore(subscribePlacement, placementSnapshot, placementSnapshot);
  const historyEntries = useSyncExternalStore(subscribeCalcHistory, calcHistorySnapshot, calcHistorySnapshot);
  const variables = useSyncExternalStore(subscribeVariables, variablesSnapshot, variablesSnapshot);
  const bindings = variableBindings(variables);

  // Tracking the viewport (not the drawing area) keeps the window on-screen
  // when the OS window is resized or the mobile breakpoint is crossed.
  useEffect(() => {
    if (typeof window === 'undefined') return;
    const refresh = () => setViewport(readViewport());
    window.addEventListener('resize', refresh);
    return () => window.removeEventListener('resize', refresh);
  }, []);

  // The shared panel hook focuses the first control; QuickCalc wants the
  // expression field. Declared after the hook so this effect runs last.
  useEffect(() => {
    inputRef.current?.focus({ preventScroll: true });
  }, []);

  const width = quickCalcWidth('basic', viewport.width);
  const height = quickCalcNominalHeight('basic');
  const placed = stored !== null && stored.moved
    ? stored.geometry
    : defaultQuickCalcGeometry(viewport, width, height);
  // Width follows the card, never the stored geometry (the card is not
  // resizable), and the whole placement is clamped for the current viewport.
  const view = clampQuickCalc({ ...placed, width }, viewport);

  const preview = calcPreview(calc, bindings);
  const display = calcDisplay(calc);
  const allOpen = panels.numberPad && panels.scientific && panels.units && panels.variables;
  const unavailable = t('quickcalc.unavailable');

  function togglePanel(panel: PanelKey): void {
    setPanels(current => ({ ...current, [panel]: !current[panel] }));
  }

  function toggleAllPanels(): void {
    const next = !allOpen;
    setPanels({ numberPad: next, scientific: next, units: next, variables: next });
  }

  function submit(): void {
    const submission = submitCalc(calc, bindings);
    if (submission.entry) pushCalcHistory(submission.entry.expression, submission.entry.result);
    setCalc(submission.state);
  }

  function recallHistory(entry: CalcHistoryEntry): void {
    setCalc(state => setCalcExpression(state, recallCalcHistory(entry)));
    inputRef.current?.focus();
  }

  function insertVariable(name: string): void {
    setCalc(state => {
      const base = state.expression !== '' ? state.expression : '';
      return setCalcExpression(state, base + name);
    });
    inputRef.current?.focus();
  }

  function clearEntry(): void {
    setCalc(state => clearCalc(state));
    inputRef.current?.focus();
  }

  function pasteToCommandLine(): void {
    shell.setCommand(calcCopyText(calc, bindings));
    shell.setCommandLineOpen(true);
  }

  function run(item: CalcKey): void {
    if (item.tone === 'equals') {
      submit();
      return;
    }
    if (item.id === 'quickcalc.memory_add') {
      setCalc(state => memoryAddCalc(state, bindings));
      return;
    }
    if (item.id === 'quickcalc.memory_store') {
      setCalc(state => memoryStoreCalc(state, bindings));
      return;
    }
    setCalc(state => item.run(state));
  }

  function onPointerDown(event: React.PointerEvent<HTMLElement>): void {
    if (event.button !== 0) return;
    // A press on a header control stays a click; only header chrome drags.
    if (!isDragHandleTarget(event.target as unknown as DragTargetLike)) return;
    event.preventDefault();
    panelRef.current?.setPointerCapture?.(event.pointerId);
    dragRef.current = {
      pointerId: event.pointerId,
      startX: event.clientX,
      startY: event.clientY,
      origin: view,
      viewport,
    };
    setDragging(true);
  }

  function onPointerMove(event: React.PointerEvent<HTMLDivElement>): void {
    const session = dragRef.current;
    if (!session || session.pointerId !== event.pointerId) return;
    event.preventDefault();
    rememberPlacement(moveQuickCalc(
      session.origin,
      event.clientX - session.startX,
      event.clientY - session.startY,
      session.viewport,
    ));
  }

  function endDrag(event: React.PointerEvent<HTMLDivElement>): void {
    const session = dragRef.current;
    if (!session || session.pointerId !== event.pointerId) return;
    dragRef.current = null;
    setDragging(false);
    const node = panelRef.current;
    if (node?.hasPointerCapture?.(event.pointerId)) node.releasePointerCapture(event.pointerId);
  }

  // Positioning is inline; the viewport cap lives in CSS (`vh` fallback then
  // `dvh`) using the measured top edge, so a short viewport never overflows.
  const windowStyle: React.CSSProperties & { readonly '--quickcalc-top': string } = {
    left: view.left,
    top: view.top,
    '--quickcalc-top': `${view.top}px`,
  };

  const body = (
    <div
      ref={panelRef}
      className={[
        'quickcalc-window',
        dragging ? 'is-dragging' : '',
      ].filter(Boolean).join(' ')}
      style={windowStyle}
      data-yacr-dialog="quickcalc"
      role="dialog"
      aria-label={t('quickcalc.title')}
      tabIndex={-1}
      onPointerMove={onPointerMove}
      onPointerUp={endDrag}
      onPointerCancel={endDrag}
    >
      <header
        className="quickcalc-window__head"
        title={t('quickcalc.drag_hint')}
        onPointerDown={onPointerDown}
      >
        <h2 className="quickcalc-window__title">
          <Icon name="settings" size={14} />
          {t('quickcalc.title')}
        </h2>
        <IconButton icon="close" size="xs" label={t('quickcalc.close')} onClick={onClose} />
      </header>
      <div className="quickcalc-window__body">
        <div className="quickcalc">
          <div className="quickcalc__toolbar" role="toolbar" aria-label={t('quickcalc.title')}>
            <ToolButton
              icon="erase"
              label={t('quickcalc.clear')}
              onClick={clearEntry}
            />
            <ToolButton
              icon="clearSelection"
              label={t('quickcalc.history.clear')}
              onClick={clearCalcHistory}
            />
            <ToolButton
              icon="paste"
              label={t('quickcalc.paste_command_line')}
              onClick={pasteToCommandLine}
            />
            <span className="quickcalc__tool-sep" aria-hidden="true" />
            <ToolButton
              icon="point"
              label={t('quickcalc.tool.get_coordinates')}
              title={unavailable}
              disabled
            />
            <ToolButton
              icon="distance"
              label={t('quickcalc.tool.distance')}
              title={unavailable}
              disabled
            />
            <ToolButton
              icon="angle"
              label={t('quickcalc.tool.angle')}
              title={unavailable}
              disabled
            />
            <ToolButton
              icon="reference"
              label={t('quickcalc.tool.intersection')}
              title={unavailable}
              disabled
            />
            <span className="quickcalc__tool-sep" aria-hidden="true" />
            <ToolButton
              icon="info"
              label={t('quickcalc.tool.help')}
              title={unavailable}
              disabled
            />
          </div>
          <QuickCalcHistoryPanel
            entries={historyEntries}
            onRecall={recallHistory}
          />
          <input
            ref={inputRef}
            className="quickcalc__display"
            value={display}
            placeholder="0"
            aria-label={t('quickcalc.expression')}
            inputMode="text"
            autoComplete="off"
            spellCheck={false}
            onChange={event => {
              setCalc(state => setCalcExpression(state, event.target.value));
            }}
            onKeyDown={event => {
              if (event.key === 'Enter') {
                event.preventDefault();
                submit();
              }
            }}
          />
          <div className="quickcalc__meta">
            {calc.error ? (
              <span className="quickcalc__error" role="alert">{t('quickcalc.error')}</span>
            ) : preview !== null ? (
              <span className="quickcalc__preview" aria-live="polite">= {preview}</span>
            ) : (
              <span className="quickcalc__preview is-empty" aria-hidden="true">&nbsp;</span>
            )}
            <span className={['quickcalc__memory', calcMemoryActive(calc) ? 'is-active' : ''].filter(Boolean).join(' ')}>
              {calcMemoryActive(calc) ? `M ${formatCalcNumber(calc.memory)}` : t('quickcalc.memory_empty')}
            </span>
          </div>
          <div className="quickcalc__modebar">
            <span className="quickcalc__mode-label">{t('quickcalc.basic_mode')}</span>
            <button
              type="button"
              className="quickcalc__more-less"
              aria-label={t('quickcalc.panel.more_less')}
              aria-expanded={allOpen}
              title={t('quickcalc.panel.more_less')}
              onClick={toggleAllPanels}
            >
              <Icon name={allOpen ? 'chevronUp' : 'chevronDown'} size={13} />
            </button>
          </div>
          <section
            className="quickcalc__section quickcalc__panel quickcalc__panel--number-pad"
            aria-label={t('quickcalc.panel.number_pad')}
          >
            <QuickCalcPanelHeader
              titleKey="quickcalc.panel.number_pad"
              open={panels.numberPad}
              onToggle={() => togglePanel('numberPad')}
            />
            {panels.numberPad ? (
              <div className="quickcalc__keys">
                {NUMBER_PAD_ROWS.flat().map(item => (
                  <CalcKeyButton key={item.id} item={item} onRun={run} />
                ))}
              </div>
            ) : null}
          </section>
          <section
            className="quickcalc__section quickcalc__panel quickcalc__panel--scientific"
            aria-label={t('quickcalc.panel.scientific')}
          >
            <QuickCalcPanelHeader
              titleKey="quickcalc.panel.scientific"
              open={panels.scientific}
              onToggle={() => togglePanel('scientific')}
            >
              <button
                type="button"
                className="quickcalc__angle"
                aria-label={calc.angle === 'deg' ? t('quickcalc.angle.deg') : t('quickcalc.angle.rad')}
                onClick={() => setCalc(state => toggleCalcAngle(state))}
              >
                {calc.angle === 'deg' ? 'DEG' : 'RAD'}
              </button>
            </QuickCalcPanelHeader>
            {panels.scientific ? (
              <div className="quickcalc__funcs">
                {SCIENTIFIC_ROWS.flat().map(item => (
                  <CalcKeyButton key={item.id} item={item} onRun={run} />
                ))}
              </div>
            ) : null}
          </section>
          <QuickCalcUnitsPanel
            open={panels.units}
            onToggle={() => togglePanel('units')}
          />
          <QuickCalcVariablesPanel
            open={panels.variables}
            onToggle={() => togglePanel('variables')}
            onInsert={insertVariable}
          />
        </div>
      </div>
    </div>
  );

  return typeof document === 'undefined' ? body : createPortal(body, document.body);
}
