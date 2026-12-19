// The near-cursor dynamic input: the active prompt and the live world coordinate.
//
// AutoCAD repeats the current prompt and the coordinate next to the crosshair.
// The command window carries the full prompt now, but a readout at the pointer is
// the affordance a capture actually uses. This is a display-only overlay: it
// reads the host's own `cursorWorld` (through the volatile leaf store) and the
// active tool's step prompt, and never sends input or invents a coordinate.
//
// The host's persisted `DYNMODE` selects the two halves (`0` off, `1` the
// coordinate, `2` the prompt, `3` both) and `DYNPROMPT` switches the prompt half
// off independently. Both are read from `cad_status`, never mirrored locally; the
// full sentence remains in the command window's prompt row either way.
import React, { useEffect, useState, useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../context.ts';
import { volatileStatusStore } from '../cad/status-cadence.ts';
import { toolStepPromptKey } from '../cad/cad.ts';
import { dynamicInputVisibility } from '../cad/dynamic-input.ts';
import { polarTrackingView } from '../cad/polar-tracking.ts';

/** A pointer position local to the CAD partition, in CSS px. */
export interface DynamicInputPoint {
  readonly x: number;
  readonly y: number;
}

export function DynamicInput() {
  const { t } = useI18n();
  const shell = useShell();
  // The overlay follows the DOM pointer without changing `.native-input`: it is a
  // pure listener on the already-existing partition element, so the partition
  // stays childless and its rect/input ownership are untouched.
  const [pointer, setPointer] = useState<DynamicInputPoint | null>(null);
  useEffect(() => {
    const surface = document.querySelector<HTMLElement>('.native-input');
    if (surface === null) return undefined;
    const move = (event: PointerEvent) => {
      const rect = surface.getBoundingClientRect();
      setPointer({ x: event.clientX - rect.x, y: event.clientY - rect.y });
    };
    const leave = () => setPointer(null);
    surface.addEventListener('pointermove', move);
    surface.addEventListener('pointerleave', leave);
    return () => {
      surface.removeEventListener('pointermove', move);
      surface.removeEventListener('pointerleave', leave);
    };
  }, []);

  const cursor = useSyncExternalStore(
    volatileStatusStore.subscribe,
    volatileStatusStore.getCursor,
    volatileStatusStore.getCursor,
  );
  const tool = shell.status?.tool ?? null;
  if (pointer === null || tool === null) return null;
  // A placeholder readout is not a coordinate; showing the em dash next to the
  // crosshair would be noise, so the overlay stays absent until the host has a
  // real 2D world point.
  if (cursor.text.trim() === '' || cursor.text.includes('\u2014')) return null;
  const promptKey = toolStepPromptKey(tool);
  const prompt = promptKey ? t(promptKey) : '';
  const visibility = dynamicInputVisibility(shell.status);
  // The live polar tracking vector (F10): the same angle and distance the next
  // click would use, projected by the host. It is independent of `DYNMODE` — a
  // tracking tooltip belongs to polar tracking, not to dynamic input — so the
  // overlay stays present when only the hint exists.
  const polar = polarTrackingView(shell.status);
  if (!visibility.prompt && !visibility.coordinates && polar === null) return null;
  return (
    <div
      className="dynamic-input"
      style={{ left: pointer.x + 18, top: pointer.y + 18 }}
      aria-live="off"
    >
      {visibility.prompt && prompt !== ''
        ? <span className="dynamic-input__prompt">{prompt}</span>
        : null}
      {visibility.coordinates
        ? <span className="dynamic-input__coords mono">{cursor.text}</span>
        : null}
      {polar !== null
        ? (
          <span className="dynamic-input__polar mono">
            {t('overlay.polar_tracking')} {polar.text}
          </span>
        )
        : null}
    </div>
  );
}
