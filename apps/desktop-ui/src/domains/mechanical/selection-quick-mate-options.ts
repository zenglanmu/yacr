// The selection context toolbar's Quick Mates follow-up options.
//
// Official behavior (`Show flip alignment and lock rotation after quick
// mates`): after a mate is created from the Quick Mates context toolbar, the
// toolbar offers Flip Alignment and Lock Rotation. The two follow-ups reuse the
// same row shape as the Quick Mates menu entries and name the real router
// commands `MATEFLIP` and `MATE LOCKROTATION`; this module never dispatches
// them, reads a host result or keeps selection state of its own.
//
// A parallel mate leaves an alignment that can be flipped, so Flip Alignment
// follows only `MATE PARALLEL`. Lock Rotation follows the coincident value, the
// concentric and the parallel quick mates. A tangent or symmetric quick mate
// offers no follow-up. Face/edge mates are not part of the Quick Mates menu.
//
// The selection identity reuses the existing single-selection identity helper
// from `selection-breadcrumb.ts` (which reads `selectionCount`); there is no
// second selection model here. Pure data: no React, DOM, global, storage, IPC
// or command dispatch.

import { breadcrumbSelectionIdentity } from './selection-breadcrumb.ts';
import type { BreadcrumbSelectionSlice } from './selection-breadcrumb.ts';
import type { SelectionQuickMateEntry } from './selection-quick-mates.ts';

/** The Quick Mates kinds the follow-up option table knows about. */
export type QuickMateKind = 'coincident' | 'concentric' | 'parallel' | 'symmetric' | 'tangent';

/** Flip Alignment: offered only after a parallel quick mate. */
export const QUICK_MATE_FLIP_ALIGNMENT_ENTRY: SelectionQuickMateEntry = Object.freeze({
  id: 'mechanical.selection_toolbar.flip_alignment',
  icon: 'align',
  labelKey: 'mechanical.context_toolbar.flip_alignment',
  command: 'MATEFLIP',
});

/** Lock Rotation: offered after coincident, concentric and parallel quick mates. */
export const QUICK_MATE_LOCK_ROTATION_ENTRY: SelectionQuickMateEntry = Object.freeze({
  id: 'mechanical.selection_toolbar.lock_rotation',
  icon: 'lock',
  labelKey: 'mechanical.context_toolbar.lock_rotation',
  command: 'MATE LOCKROTATION',
});

const PARALLEL_FOLLOW_UPS: readonly SelectionQuickMateEntry[] = Object.freeze([
  QUICK_MATE_FLIP_ALIGNMENT_ENTRY,
  QUICK_MATE_LOCK_ROTATION_ENTRY,
]);

const LOCK_ROTATION_FOLLOW_UPS: readonly SelectionQuickMateEntry[] = Object.freeze([
  QUICK_MATE_LOCK_ROTATION_ENTRY,
]);

const NO_FOLLOW_UPS: readonly SelectionQuickMateEntry[] = Object.freeze([]);

/**
 * The ordered follow-up rows for the last dispatched quick mate kind:
 * Flip Alignment first (parallel only), then Lock Rotation. Tangent and
 * symmetric have none.
 */
export function quickMateFollowUps(kind: QuickMateKind): readonly SelectionQuickMateEntry[] {
  if (kind === 'parallel') return PARALLEL_FOLLOW_UPS;
  if (kind === 'symmetric' || kind === 'tangent') return NO_FOLLOW_UPS;
  return LOCK_ROTATION_FOLLOW_UPS;
}

/** Map a dispatched Quick Mates command to its kind, or `null` for any other row. */
export function quickMateKindOfCommand(command: string): QuickMateKind | null {
  if (command === 'MATE COINCIDENT') return 'coincident';
  if (command === 'MATE CONCENTRIC') return 'concentric';
  if (command === 'MATE PARALLEL') return 'parallel';
  if (command === 'MATE SYMMETRIC') return 'symmetric';
  if (command === 'MATE TANGENT') return 'tangent';
  return null;
}

/**
 * The stable identity of the current single selection, or `null` when the
 * selection is empty, not a single object, or has neither a real type nor id.
 * Reuses the breadcrumb identity helper instead of a second selection model.
 */
export function quickMateSelectionIdentity(
  selection: BreadcrumbSelectionSlice | null | undefined,
): string | null {
  const identity = breadcrumbSelectionIdentity(selection);
  if (identity === null) return null;
  if (identity.id === null && identity.type === null) return null;
  return `${identity.type ?? ''}\u0000${identity.id ?? ''}`;
}

/** The last quick mate kind and the selection identity it was dispatched for. */
export interface QuickMateFollowUpState {
  readonly kind: QuickMateKind;
  readonly selectionIdentity: string;
}

/**
 * The follow-up state reducer.
 *
 * `kind` is the quick mate just dispatched (or `null` when only re-validating
 * the previous state); `selectionIdentity` is the current selection identity.
 * A null identity clears the state. A dispatched kind records it for the
 * current identity. Re-validating keeps the previous state only while the
 * selection identity is unchanged; an empty or different selection clears it.
 */
export function nextQuickMateFollowUp(
  previous: QuickMateFollowUpState | null,
  selectionIdentity: string | null,
  kind: QuickMateKind | null,
): QuickMateFollowUpState | null {
  if (selectionIdentity === null) return null;
  if (kind !== null) return Object.freeze({ kind, selectionIdentity });
  if (previous === null) return null;
  return previous.selectionIdentity === selectionIdentity ? previous : null;
}
