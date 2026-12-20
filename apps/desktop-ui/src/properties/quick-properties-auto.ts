// Quick Properties automatic display state machine (pure, no React/DOM).
//
// QPMODE controls whether the Quick Properties palette appears on selection:
// 0 and negative values are off (negative retained), 1 is on for all objects
// and 2 is "only objects with CUI-supported properties". This build has no CUI
// object-type list, so 2 is stored verbatim but does NOT auto-show (treating it
// as all objects would be the wrong semantics); it stays pending. The palette
// is opened automatically only when QPMODE is 1 and the real selection is
// non-empty; clearing the selection hides the automatic palette again. This
// build also does not model PICKFIRST, so automatic display is gated only by
// QPMODE 1 and the selection.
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
}

/** Structural slice of `cad_status.selection` the key derivation reads. */
export interface QuickPropertiesSelectionLike {
  readonly count?: unknown;
  readonly rows?: readonly { readonly key?: unknown; readonly value?: unknown }[];
}

export function initialQuickPropertiesAutoState(): QuickPropertiesAutoState {
  return {
    qpMode: null,
    selectionKey: null,
    manualOpen: false,
    dismissedSelectionKey: null,
  };
}

/** Whether a reported QPMODE turns automatic display on (only `1`). */
export function quickPropertiesAutoEligible(qpMode: number | null): boolean {
  return qpMode === 1;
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
  return quickPropertiesAutoEligible(state.qpMode)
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
): QuickPropertiesAutoState {
  if (state.qpMode === qpMode && state.selectionKey === selectionKey) return state;
  const sameSelection = state.selectionKey === selectionKey;
  const sameEligibility = quickPropertiesAutoEligible(state.qpMode)
    === quickPropertiesAutoEligible(qpMode);
  const dismissedSelectionKey = sameSelection && sameEligibility
    ? state.dismissedSelectionKey
    : null;
  return { ...state, qpMode, selectionKey, dismissedSelectionKey };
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
  const eligible = quickPropertiesAutoEligible(state.qpMode) && state.selectionKey !== null;
  const dismissedSelectionKey = eligible
    ? state.selectionKey
    : state.dismissedSelectionKey;
  if (!state.manualOpen && state.dismissedSelectionKey === dismissedSelectionKey) return state;
  return { ...state, manualOpen: false, dismissedSelectionKey };
}
