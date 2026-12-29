// Split out of `QuickCalcDialog.tsx` (piece 2) to keep both files within the 500-line gate.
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
export { CalcKeyButton, INITIAL_PANELS, NUMBER_PAD_ROWS, PLACEMENT_LISTENERS, SCIENTIFIC_ROWS, ToolButton, fnKey, key, placement, placementSnapshot, readViewport, rememberPlacement, subscribePlacement, tokenKey, unaryKey };
export type { CalcKey, DragSession, KeyTone, PanelKey, PanelState, Placement, QuickCalcDialogProps };
