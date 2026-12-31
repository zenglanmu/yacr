// QuickCalc: a non-modal, draggable calculator float.
//
// It is deliberately **not** a dialog: no scrim, no focus trap, no
// `aria-modal`. The drawing stays visible and usable around it, Escape closes it
// through the shared panel hook (`surface-focus.ts`) and the keyboard returns to
// whatever opened it. The header is the drag handle, and the window remembers
// where the user put it for the rest of the session (a module-level store, the
// same idea as the palette windows), so close/reopen restores the position.
//
// The palette follows the QuickCalc layout: a top toolbar (Clear, Clear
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
import { IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  INITIAL_CALC_STATE,
  calcCopyText,
  calcDisplay,
  calcMemoryActive,
  calcPreview,
  clearCalc,
  formatCalcNumber,
  memoryAddCalc,
  memoryStoreCalc,
  setCalcExpression,
  submitCalc,
  toggleCalcAngle,
} from '../properties/quickcalc-engine.ts';
import type { CalcState } from '../properties/quickcalc-engine.ts';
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
import { CalcKeyButton, INITIAL_PANELS, NUMBER_PAD_ROWS, PLACEMENT_LISTENERS, SCIENTIFIC_ROWS, ToolButton, fnKey, key, placement, placementSnapshot, readViewport, rememberPlacement, subscribePlacement, tokenKey, unaryKey } from "./key-tone.tsx";
import type { CalcKey, DragSession, KeyTone, PanelKey, PanelState, Placement, QuickCalcDialogProps } from "./key-tone.tsx";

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
  const angleLabel = calc.angle === 'deg' ? t('quickcalc.angle.deg') : t('quickcalc.angle.rad');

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
      onLostPointerCapture={endDrag}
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
            title={display}
            aria-label={t('quickcalc.expression')}
            aria-invalid={calc.error || undefined}
            aria-describedby={calc.error ? 'quickcalc-error' : undefined}
            inputMode="text"
            autoComplete="off"
            spellCheck={false}
            onChange={event => {
              setCalc(state => setCalcExpression(state, event.target.value));
            }}
            onKeyDown={event => {
              if (event.key !== 'Enter' || event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229) return;
              event.preventDefault();
              submit();
            }}
          />
          <div className="quickcalc__meta">
            {calc.error ? (
              <span id="quickcalc-error" className="quickcalc__error" role="alert">{t('quickcalc.error')}</span>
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
                aria-label={angleLabel}
                title={angleLabel}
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
