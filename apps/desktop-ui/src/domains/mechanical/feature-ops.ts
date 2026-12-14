// The mechanical feature-history write lines used by the Feature Ops panel and
// its tests.
//
// Both commands act on the design tree's evaluation order: `FEATUREDELETE
// <order>` removes one entry and `FEATUREREORDER <order> <new_order>` moves one
// entry to a new position. This module only builds the typed line and refuses
// what the grammar cannot carry: a non-negative integer order, and a reorder to
// a **different** order. Whether a document is open and whether that order
// exists stay host decisions (`feature.*` refusals), so nothing is clamped here.

/** A non-negative integer order, normalised from a number or digit string. */
function order(value: string | number): number | null {
  if (typeof value === 'number') {
    return Number.isSafeInteger(value) && value >= 0 ? value : null;
  }
  const trimmed = value.trim();
  if (!/^[0-9]+$/.test(trimmed)) return null;
  const number = Number(trimmed);
  return Number.isSafeInteger(number) && number >= 0 ? number : null;
}

/** `FEATUREDELETE <order>`: one non-negative feature order. */
export function featureDeleteCommand(orderValue: string | number): string | null {
  const value = order(orderValue);
  if (value === null) return null;
  return `FEATUREDELETE ${value}`;
}

/**
 * `FEATUREREORDER <order> <new_order>`: move one feature to a different order.
 * Equal orders are not a reorder, so they are refused before IPC.
 */
export function featureReorderCommand(
  orderValue: string | number,
  newOrderValue: string | number,
): string | null {
  const from = order(orderValue);
  const to = order(newOrderValue);
  if (from === null || to === null || from === to) return null;
  return `FEATUREREORDER ${from} ${to}`;
}
