// The near-cursor dynamic input: the active prompt, the value fields and the live
// world coordinate.
//
// The reference application repeats the current prompt and the coordinate next to the crosshair.
// The command window carries the full prompt now, but a readout at the pointer is
// the affordance a capture actually uses. This is a display-only overlay: it
// reads the host's own `cursorWorld` (through the volatile leaf store), the
// active tool's step prompt and the host's `dynamicInput` projection, and never
// sends input or invents a coordinate.
//
// The host's persisted `DYNMODE` selects the halves (`0` off, `1` pointer input,
// `2` dimensional input, `3` both) and `DYNPROMPT` switches the prompt text off
// independently while dynamic input is on. Both are read from `cad_status`,
// never mirrored locally; the full sentence remains in the command window's
// prompt row either way.
//
// # The value fields are read-only, and there is no input element
//
// The field set is the host's own projection (`fields`/`base`/`delta`/
// `pickOnly`), so the overlay never decides which value a step accepts. It draws
// one box per projected field — `X`/`Y` for a pointer-input point entry,
// `Distance`/`Angle` for a dimensional-input point entry, or `Distance` alone for
// CIRCLE's radius — with the value the chrome already holds:
//
//   * the command line's field machine entry, once it is published to
//     `dynFieldEntryStore` (that entry is what carries the focus and the `Tab`
//     lock, and it is the only source that can highlight a box);
//   * otherwise the host's own numbers: its formatted planar readout for an
//     absolute entry, and its `delta` (distance/angle) for a relative one.
//
// A relative point entry projects no per-axis pair, so those two boxes stay empty
// rather than showing a chrome-computed offset. No DOM input element is created: the
// `.native-input` surface is contractually childless (it owns the pointer, the
// IME and paste), and key ownership stays with `dynFieldOwnsKey` in the command
// line — the overlay only ever *displays* what that machine holds.
import React, { useEffect, useState, useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../context.ts';
import { volatileStatusStore } from '../cad/status-cadence.ts';
import { toolStepPromptKey } from '../cad/cad.ts';
import {
  dynFieldEntryFor,
  dynFieldEntryStore,
  dynFieldHostLocks,
  dynFieldProjection,
  dynFieldRows,
  dynFieldSignature,
  dynInputFieldsEnabled,
  dynPointerFormat,
  dynPointerInputVisible,
  dynamicInputVisibility,
} from '../cad/dynamic-input.ts';
import type { DynFieldRow } from '../cad/dynamic-input.ts';
import { dynFieldEmpty } from '../cad/dyn-field.ts';
import { unitsFormat } from '../cad/units-format.ts';
import { polarTrackingView } from '../cad/polar-tracking.ts';

/** A pointer position local to the CAD partition, in CSS px. */
export interface DynamicInputPoint {
  readonly x: number;
  readonly y: number;
}

/**
 * The focused field's highlight.
 *
 * Inline on purpose: the overlay's whole styling hook is `.dynamic-input` in
 * `style.css` (another lane's file), and a focused box needs exactly one accent
 * colour from the drafting palette.
 */
const FOCUSED_FIELD_STYLE: React.CSSProperties = { color: '#f0b429' };

/** The `Tab` lock glyph (the documented "field displays a lock icon"). */
const LOCK_GLYPH = '\u{1F512}';

/**
 * What an empty box shows.
 *
 * The em dash is this overlay's existing word for "the host reports no value
 * here" (the coordinate readout uses the same glyph), so an empty `X`/`Y` box of
 * a relative point entry reads as "no readout", never as `0`.
 */
const DYN_FIELD_NO_VALUE = '\u2014';

/** One display-only field box: its label, its value and its lock. */
function DynFieldBox({ row, label, lockedLabel }: {
  readonly row: DynFieldRow;
  readonly label: string;
  readonly lockedLabel: string;
}) {
  return (
    <span
      className="dynamic-input__field"
      data-kind={row.kind}
      data-source={row.source}
      data-focused={row.focused ? 'true' : 'false'}
      data-locked={row.locked ? 'true' : 'false'}
      data-invalid={row.invalid ? 'true' : 'false'}
      data-relative={row.relative ? 'true' : 'false'}
      data-empty={row.value === '' ? 'true' : 'false'}
      aria-label={label}
      style={row.focused ? FOCUSED_FIELD_STYLE : undefined}
    >
      <span className="dynamic-input__field-label">{label}</span>
      <span className="dynamic-input__field-value">
        {row.value === '' ? DYN_FIELD_NO_VALUE : row.value}
      </span>
      {row.locked
        ? (
          <span className="dynamic-input__lock" role="img" aria-label={lockedLabel}>
            {LOCK_GLYPH}
          </span>
        )
        : null}
    </span>
  );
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
  // The command line's field entry for the **current** step, if it published one.
  // Reading it keeps the overlay a pure consumer: the focus and the `Tab` lock are
  // the machine's, not a second copy, and a stale publication for another step is
  // discarded by the signature match.
  const dynEntry = useSyncExternalStore(
    dynFieldEntryStore.subscribe,
    dynFieldEntryStore.getSnapshot,
    dynFieldEntryStore.getSnapshot,
  );
  const tool = shell.status?.tool ?? null;
  if (pointer === null) return null;
  // The value fields belong to the input half the host projected: pointer fields
  // need `DYNMODE` bit 1 (`1`/`3`), dimensional fields need bit 2 (`2`/`3`),
  // exactly like the keystroke ownership predicate reads it.
  const projection = dynFieldProjection(shell.status);
  const entry = dynFieldEntryFor(dynEntry, dynFieldSignature(projection));
  // `DYNPIVIS` decides when pointer input is displayed: `0` only while typing
  // at a point prompt, `1` (default) automatically at a point prompt, `2`
  // always. The user is typing when the command line carries a draft or the
  // field machine owns non-empty text.
  const typing = shell.command.trim() !== '' || (entry !== null && !dynFieldEmpty(entry));
  const pointerVisible = dynPointerInputVisible(shell.status, {
    activeTool: tool !== null,
    typing,
  });
  if (tool === null && !pointerVisible) return null;
  // A placeholder readout is not a coordinate; showing the em dash next to the
  // crosshair would be noise, so the overlay stays absent until the host has a
  // real 2D world point.
  if (cursor.text.trim() === '' || cursor.text.includes('\u2014')) return null;
  const promptKey = tool === null ? null : toolStepPromptKey(tool, shell.status?.selection);
  const prompt = promptKey ? t(promptKey) : '';
  const visibility = dynamicInputVisibility(shell.status);
  // The padlock is the host's confirmation: only fields its `dynamicInput.locked`
  // projection really returned are marked locked (an older host reports none).
  const hostLocked = dynFieldHostLocks(shell.status);
  const projectedFields = projection?.fields ?? [];
  const pointerFields = projectedFields.includes('x') || projectedFields.includes('y');
  const rows = dynInputFieldsEnabled(shell.status, projection?.fields ?? [])
    && (pointerVisible || !pointerFields)
    ? dynFieldRows({
      projection,
      entry,
      // The host's live offset from its base point (volatile by design: it follows
      // the cursor, so it is the last semantic snapshot's value, never a chrome sum).
      delta: shell.status?.dynamicInput?.delta ?? null,
      units: unitsFormat(shell.status?.units ?? null),
      ordinateText: cursor.text,
      hostLocked,
      // The second/next-point pointer format (`DYNPIFORMAT`/`DYNPICOORDS`).
      format: dynPointerFormat(shell.status),
    })
    : [];
  // The live polar tracking vector (F10): the same angle and distance the next
  // click would use, projected by the host. It is independent of `DYNMODE` — a
  // tracking tooltip belongs to polar tracking, not to dynamic input — so the
  // overlay stays present when only the hint exists.
  const polar = polarTrackingView(shell.status);
  const showPrompt = visibility.prompt && tool !== null && prompt !== '';
  if (!showPrompt && !pointerVisible && polar === null && rows.length === 0) {
    return null;
  }
  // Without a published entry every row is a host readout, not an editable draft:
  // that is the one fact the marker has to state, and the tooltip names the
  // editing surface (the command line) rather than promising an edit here.
  const draftPending = entry === null && rows.length > 0;
  return (
    <div
      className="dynamic-input"
      style={{ left: pointer.x + 18, top: pointer.y + 18 }}
      aria-live="off"
    >
      {showPrompt
        ? <span className="dynamic-input__prompt">{prompt}</span>
        : null}
      {rows.length > 0
        ? (
          <span
            className="dynamic-input__fields mono"
            data-dyn-entry={draftPending ? 'pending' : 'local'}
            data-readonly={draftPending ? 'true' : 'false'}
            title={draftPending ? t('overlay.dyn_read_only_hint') : undefined}
          >
            {rows.map(row => (
              <DynFieldBox
                key={row.kind}
                row={row}
                label={t(row.labelKey)}
                lockedLabel={t('overlay.dyn_locked')}
              />
            ))}
            {draftPending
              ? <span className="dynamic-input__readonly">{t('overlay.dyn_read_only')}</span>
              : null}
          </span>
        )
        : null}
      {pointerVisible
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
