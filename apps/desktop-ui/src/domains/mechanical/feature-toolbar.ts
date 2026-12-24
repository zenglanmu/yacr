// Pure helpers for the FeatureManager selected-row context toolbar.
//
// The toolbar is a second presentation of the feature row's shortcut menu, so
// its items come from `buildFeatureMenu` and nothing else: same five actions,
// same order, same icons, same keys and same enabled/command rules. This module
// adds only the facts the floating presentation needs — which selected row
// qualifies (a feature row) and where a compact horizontal toolbar fits beside
// that row.
//
// No React, DOM, IPC or storage here.
import type { ContextMenuItem } from '../../commands/context-menu.ts';
import type { MechanicalRow } from './tree.ts';
import { featureOperationKey } from './tree.ts';
import { buildFeatureMenu } from './feature-menu.ts';
import { mechanicalRowKey } from './tree-selection.ts';

/** A row's viewport rectangle, in CSS px. */
export interface ToolbarRect {
  readonly left: number;
  readonly top: number;
  readonly right: number;
  readonly bottom: number;
}

/** The toolbar's measured size, in CSS px. */
export interface ToolbarSize {
  readonly width: number;
  readonly height: number;
}

/** The window's inner size, in CSS px. */
export interface ToolbarViewport {
  readonly width: number;
  readonly height: number;
}

/** The fixed-position point the toolbar is placed at. */
export interface ToolbarPoint {
  readonly left: number;
  readonly top: number;
}

/**
 * The viewport point (CSS px) at which the toolbar asks the tree to open the
 * row's shared feature menu. It is measured from the More button itself, so
 * the menu opens beside that button wherever the row placed the toolbar.
 */
export interface FeatureToolbarMenuAnchor {
  readonly x: number;
  readonly y: number;
}

/** Distance between the row and the toolbar, and from the window edge. */
export const FEATURE_TOOLBAR_GAP = 4;
export const FEATURE_TOOLBAR_MARGIN = 4;

/**
 * The toolbar's items, flattened from the feature menu's one section.
 *
 * Reusing the menu model means the toolbar cannot drift from the right-click
 * menu: it never invents an action, an icon or an enabled state.
 */
export function featureToolbarItems(row: MechanicalRow): ContextMenuItem[] {
  return buildFeatureMenu(row).sections.flatMap(section => section.items);
}

/**
 * The catalog key naming the selected feature row's operation, or `null` when
 * the row's token has no established name.
 *
 * The toolbar shows the row's name beside its actions so the floating strip
 * says which feature it acts on. The name reuses `featureOperationKey`, so it
 * can never invent a label for a token the tree does not already map; `null`
 * tells the view to fall back to the raw `row.token` instead of guessing.
 */
export function featureToolbarLabelKey(row: MechanicalRow): string | null {
  return featureOperationKey(row.token);
}

/**
 * The selected feature row for a selected tree key, or `null`.
 *
 * Only a `feature` row qualifies; the body/component/etc. rows that can share
 * the same target id never show the feature toolbar. The caller passes the
 * filtered rows, so a feature hidden by the filter is also absent here.
 */
export function featureRowForSelection(
  rows: readonly MechanicalRow[],
  selectedKey: string | null,
): MechanicalRow | null {
  if (selectedKey === null || selectedKey === '') return null;
  for (const row of rows) {
    if (row.kind !== 'feature') continue;
    if (mechanicalRowKey(row) !== selectedKey) continue;
    return row;
  }
  return null;
}

/** Whether the anchor is at least partly inside the viewport. */
export function featureToolbarVisible(
  anchor: ToolbarRect,
  viewport: ToolbarViewport,
): boolean {
  for (const value of [anchor.left, anchor.top, anchor.right, anchor.bottom, viewport.width, viewport.height]) {
    if (!Number.isFinite(value)) return false;
  }
  if (anchor.right <= anchor.left || anchor.bottom <= anchor.top) return false;
  return anchor.right > 0
    && anchor.bottom > 0
    && anchor.left < viewport.width
    && anchor.top < viewport.height;
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), max);
}

/**
 * Place the compact toolbar inside the viewport beside the selected row.
 *
 * Preference order: to the row's right (over the drawing area, so the next
 * tree row is not covered), then directly below it, then above it. The last
 * fallback keeps the toolbar clamped inside the window even when no side has
 * room, so it is never painted off-screen. The toolbar floats instead of
 * changing any row geometry.
 */
export function placeFeatureToolbar(
  anchor: ToolbarRect,
  size: ToolbarSize,
  viewport: ToolbarViewport,
): ToolbarPoint {
  const width = Math.max(0, size.width);
  const height = Math.max(0, size.height);
  const maxLeft = Math.max(FEATURE_TOOLBAR_MARGIN, viewport.width - width - FEATURE_TOOLBAR_MARGIN);
  const maxTop = Math.max(FEATURE_TOOLBAR_MARGIN, viewport.height - height - FEATURE_TOOLBAR_MARGIN);
  const left = (value: number) => clamp(value, FEATURE_TOOLBAR_MARGIN, maxLeft);
  const top = (value: number) => clamp(value, FEATURE_TOOLBAR_MARGIN, maxTop);

  if (anchor.right + FEATURE_TOOLBAR_GAP + width <= viewport.width - FEATURE_TOOLBAR_MARGIN) {
    return { left: anchor.right + FEATURE_TOOLBAR_GAP, top: top(anchor.top) };
  }
  if (anchor.bottom + FEATURE_TOOLBAR_GAP + height <= viewport.height - FEATURE_TOOLBAR_MARGIN) {
    return { left: left(anchor.left), top: anchor.bottom + FEATURE_TOOLBAR_GAP };
  }
  if (anchor.top - FEATURE_TOOLBAR_GAP - height >= FEATURE_TOOLBAR_MARGIN) {
    return { left: left(anchor.left), top: anchor.top - FEATURE_TOOLBAR_GAP - height };
  }
  return { left: left(anchor.left), top: top(anchor.bottom + FEATURE_TOOLBAR_GAP) };
}
