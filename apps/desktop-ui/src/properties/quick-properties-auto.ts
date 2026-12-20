// Quick Properties automatic display state machine (pure, no React/DOM).
//
// QPMODE controls whether the Quick Properties palette appears on selection:
// 0 and negative values are off (negative retained), 1 is on for all objects
// and 2 is on for the object types enabled in the local Quick Properties
// customization (with at least one enabled property key). `QPMODE=2` requires
// the host's customization projection; an older host that omits it keeps the
// previous "2 does not auto-show" boundary (never silently treated as 1). A
// mixed-type selection or an unsupported type does not auto-show under 2 (the
// official reference does not define that case; this build's definition is
// explicit and tested). Clearing the selection hides the automatic palette
// again. This build also does not model PICKFIRST, so automatic display is
// gated by QPMODE and the real selection only.
//
// Ownership is split explicitly so automatic display never fights the manual
// `QUICKPROPERTIES` toggle:
//
//   * `manualOpen` is the existing explicit toggle (command or palette open),
//     independent of QPMODE and kept until the user closes the palette;
//   * automatic display is derived from the host `cad_status.qpMode` and the
//     current selection key, and closing the palette while it is automatic
//     records a *keyed dismissal* for that selection so the next status poll
//     does not immediately reopen it. A different selection (or toggling
//     QPMODE between on and off) clears that dismissal.
//
// The selection key is derived from the real selection block (`count` plus the
// row key/value pairs, which include the entity `id`/`handle` rows), so two
// different objects never share a key and an unchanged selection is stable
// across polls.

import {
  quickPropertiesTypeEnabled,
  sameQuickPropertiesCustomization,
} from './quick-properties-custom.ts';
import type { QuickPropertiesCustomizationProjection } from './quick-properties-custom.ts';

/** The pure state of the Quick Properties palette visibility. */
export interface QuickPropertiesAutoState {
  /** Host `cad_status.qpMode`, or `null` when this host does not report it. */
  readonly qpMode: number | null;
  /** Stable key of the current selection, or `null` when nothing is selected. */
  readonly selectionKey: string | null;
  /** Explicit user open (QUICKPROPERTIES); independent of QPMODE. */
  readonly manualOpen: boolean;
  /** Selection key the user manually closed the automatic palette for. */
  readonly dismissedSelectionKey: string | null;
  /** The selected object's `type` row value, or `null` when mixed/absent. */
  readonly selectionType: string | null;
  /** Whether the selection's `type` row is mixed across object types. */
  readonly selectionTypeMixed: boolean;
  /** Host customization projection, or `null` on an older host. */
  readonly customization: QuickPropertiesCustomizationProjection | null;
}

/** Structural slice of `cad_status.selection` the key derivation reads. */
export interface QuickPropertiesSelectionLike {
  readonly count?: unknown;
  readonly rows?: readonly {
    readonly key?: unknown;
    readonly value?: unknown;
    readonly mixed?: unknown;
  }[];
}

export function initialQuickPropertiesAutoState(): QuickPropertiesAutoState {
  return {
    qpMode: null,
    selectionKey: null,
    manualOpen: false,
    dismissedSelectionKey: null,
    selectionType: null,
    selectionTypeMixed: false,
    customization: null,
  };
}

/**
 * Whether a reported QPMODE is eligible to auto-show for the current selection.
 *
 * - `1` enables every object (selection presence is checked by the caller);
 * - `2` enables only a single, non-mixed type that is supported, enabled in
 *   the host customization and keeps at least one property key;
 * - without a customization projection (older host), `2` never auto-shows;
 * - `0`, negative and other values are off.
 */
export function quickPropertiesAutoEligible(
  qpMode: number | null,
  customization: QuickPropertiesCustomizationProjection | null = null,
  selectionType: string | null = null,
  selectionTypeMixed = false,
): boolean {
  if (qpMode === 1) return true;
  if (qpMode !== 2) return false;
  if (customization === null) return false;
  return quickPropertiesTypeEnabled(customization, selectionType, selectionTypeMixed);
}

/**
 * The selection's object type facts read from its `type` row.
 *
 * A single type row carries the real host `type_key` (for example
 * `AcDbLine`); a mixed-type selection marks that row mixed with no single
 * value (this build's explicit definition: such a selection does not
 * auto-show under `QPMODE=2` and its manual palette shows the General list).
 */
export function quickPropertiesSelectionType(
  selection: QuickPropertiesSelectionLike | null | undefined,
): { readonly type: string | null; readonly mixed: boolean } {
  if (!selection || typeof selection !== 'object') return { type: null, mixed: false };
  const rows = Array.isArray(selection.rows) ? selection.rows : [];
  const row = rows.find(candidate => candidate && candidate.key === 'type');
  if (!row) return { type: null, mixed: false };
  if (row.mixed === true || typeof row.value !== 'string' || row.value.length === 0) {
    return { type: null, mixed: true };
  }
  return { type: row.value, mixed: false };
}

/** The selection's custom-type facts folded from a host status object. */
export interface QuickPropertiesSelectionFacts {
  readonly customization?: QuickPropertiesCustomizationProjection | null;
  readonly selectionType?: string | null;
  readonly selectionTypeMixed?: boolean;
}

function autoEligibleForState(state: QuickPropertiesAutoState): boolean {
  return quickPropertiesAutoEligible(
    state.qpMode,
    state.customization,
    state.selectionType,
    state.selectionTypeMixed,
  );
}

/**
 * Stable identity of the current selection, or `null` when nothing is
 * selected. Only a positive safe integer counts as a selection.
 */
export function quickPropertiesSelectionKey(
  selection: QuickPropertiesSelectionLike | null | undefined,
  identity?: unknown,
): string | null {
  if (!selection || typeof selection !== 'object') return null;
  const count = selection.count;
  if (typeof count !== 'number' || !Number.isSafeInteger(count) || count <= 0) return null;
  // The host's stable selection identity (`cad_status.selectionKey`) wins when
  // present: it is independent of the selected objects' property values, so
  // editing a property never looks like a new selection. An older host omits
  // it and the row-derived key below is the fallback.
  if (typeof identity === 'string' && identity.length > 0) return identity;
  const rows = Array.isArray(selection.rows) ? selection.rows : [];
  const parts = rows.map(row => {
    const key = row && typeof row.key === 'string' ? row.key : '';
    const value = row && typeof row.value === 'string' ? row.value : '';
    return `${key}=${value}`;
  }).join('\u001f');
  return `${count}\u001e${parts}`;
}

/** Whether the automatic path currently shows the palette. */
export function quickPropertiesAutoVisible(state: QuickPropertiesAutoState): boolean {
  return autoEligibleForState(state)
    && state.selectionKey !== null
    && state.dismissedSelectionKey !== state.selectionKey;
}

/** Whether the palette is visible for any reason (manual or automatic). */
export function quickPropertiesVisible(state: QuickPropertiesAutoState): boolean {
  return state.manualOpen || quickPropertiesAutoVisible(state);
}

/**
 * Fold one host status into the state.
 *
 * A changed selection (or toggling QPMODE between on and off) clears the keyed
 * dismissal; an unchanged selection plus unchanged eligibility preserves it, so
 * a user close is never reopened by the next poll.
 */
export function withQuickPropertiesStatus(
  state: QuickPropertiesAutoState,
  qpMode: number | null,
  selectionKey: string | null,
  facts: QuickPropertiesSelectionFacts = {},
): QuickPropertiesAutoState {
  const customization = facts.customization ?? null;
  const selectionType = facts.selectionType ?? null;
  const selectionTypeMixed = facts.selectionTypeMixed ?? false;
  if (state.qpMode === qpMode
    && state.selectionKey === selectionKey
    && state.selectionType === selectionType
    && state.selectionTypeMixed === selectionTypeMixed
    && sameQuickPropertiesCustomization(state.customization, customization)) {
    return state;
  }
  const sameSelection = state.selectionKey === selectionKey;
  const previousEligible = autoEligibleForState(state);
  const nextEligible = quickPropertiesAutoEligible(
    qpMode, customization, selectionType, selectionTypeMixed,
  );
  const sameEligibility = previousEligible === nextEligible;
  const dismissedSelectionKey = sameSelection && sameEligibility
    ? state.dismissedSelectionKey
    : null;
  return {
    ...state,
    qpMode,
    selectionKey,
    selectionType,
    selectionTypeMixed,
    customization,
    dismissedSelectionKey,
  };
}

/** Explicit open (QUICKPROPERTIES): manual until the user closes it. */
export function manualOpenQuickProperties(
  state: QuickPropertiesAutoState,
): QuickPropertiesAutoState {
  return state.manualOpen ? state : { ...state, manualOpen: true };
}

/**
 * Explicit close: clears the manual flag and, when automatic display is
 * eligible for a non-empty selection, dismisses exactly that selection key.
 */
export function manualCloseQuickProperties(
  state: QuickPropertiesAutoState,
): QuickPropertiesAutoState {
  const eligible = autoEligibleForState(state) && state.selectionKey !== null;
  const dismissedSelectionKey = eligible
    ? state.selectionKey
    : state.dismissedSelectionKey;
  if (!state.manualOpen && state.dismissedSelectionKey === dismissedSelectionKey) return state;
  return { ...state, manualOpen: false, dismissedSelectionKey };
}
