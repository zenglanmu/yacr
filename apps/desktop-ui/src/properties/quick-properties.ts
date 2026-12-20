// Quick Properties view model and placement (pure data, no React/DOM).
//
// AutoCAD's Quick Properties palette shows a compact subset of the selected
// object's properties instead of the full inspector. The subset is drawn from
// the same host-backed `propertiesView` rows (never a second property store),
// so editing a quick row uses the exact same commit path as the full palette.
import type { PropertiesView } from './properties-view.ts';
import type { QuickPropertiesCustomizationProjection } from './quick-properties-custom.ts';

/** The compact palette's default, minimum and maximum width in CSS px. */
export const QUICK_PROPERTIES_WIDTH = 268;
export const QUICK_PROPERTIES_MIN_WIDTH = 220;
export const QUICK_PROPERTIES_MAX_WIDTH = 360;

/** Maximum rows the compact palette shows before deferring to full Properties. */
export const QUICK_PROPERTY_LIMIT = 8;

/**
 * Default Quick Properties rows, in the palette's existing section order.
 * They cover AutoCAD's usual common/display fields plus the most useful
 * geometry and annotation fields for the selected object; everything else stays
 * one click away in the full Properties palette.
 */
export const QUICK_PROPERTY_KEYS: readonly string[] = Object.freeze([
  'layer', 'color', 'linetype', 'lineweight', 'transparency',
  'start', 'end', 'center', 'position', 'length', 'radius', 'height',
  'text', 'style', 'style_name', 'name', 'block', 'subtype', 'measurement',
  'closed', 'vertices', 'visible', 'file', 'pixels',
]);

/**
 * Filter a full inspector view down to the compact Quick Properties subset,
 * keeping at most `limit` rows (default `QUICK_PROPERTY_LIMIT`). The collapse
 * preference lowers the limit to the configured minimum rows.
 *
 * With a host customization projection (`customization`), a single known type
 * uses that type's configured key list, a mixed-type selection uses the shared
 * General list, and an unconfigured/unsupported type keeps the default
 * candidate-key subset. Without a projection (an older host) the legacy static
 * `QUICK_PROPERTY_KEYS` subset applies unchanged. An explicit custom subset
 * never falls back to unrelated rows; only the default/legacy path keeps the
 * historical first-rows fallback for an entity whose keys are all outside it.
 */
export function quickPropertiesView(
  view: PropertiesView,
  limit: number = QUICK_PROPERTY_LIMIT,
  customization: QuickPropertiesCustomizationProjection | null = null,
): PropertiesView {
  if (view.kind === 'empty') return view;
  const cap = Math.max(1, Math.min(QUICK_PROPERTY_LIMIT, Math.trunc(limit)));
  let wantedKeys: readonly string[] = QUICK_PROPERTY_KEYS;
  let explicit = false;
  if (customization !== null) {
    const typeRow = view.sections
      .flatMap(section => section.rows)
      .find(row => row.key === 'type');
    if (typeRow && (typeRow.mixed || typeof typeRow.value !== 'string')) {
      // Mixed-type selection: only the shared General properties.
      wantedKeys = customization.general;
      explicit = true;
    } else if (typeRow && typeof typeRow.value === 'string'
      && Object.prototype.hasOwnProperty.call(customization.types, typeRow.value)) {
      wantedKeys = customization.types[typeRow.value];
      explicit = true;
    } else {
      wantedKeys = customization.candidateKeys;
    }
  }
  const wanted = new Set(wantedKeys);
  const sections: PropertiesView['sections'][number][] = [];
  let remaining = cap;
  for (const section of view.sections) {
    if (remaining <= 0) break;
    const rows = section.rows.filter(row => wanted.has(row.key)).slice(0, remaining);
    if (rows.length === 0) continue;
    sections.push({ ...section, rows });
    remaining -= rows.length;
  }
  if (sections.length === 0 && !explicit) {
    // An entity whose keys are all outside the default subset still gets a
    // compact view of its first rows rather than a blank palette.
    let fallback = Math.min(6, cap);
    for (const section of view.sections) {
      if (fallback <= 0) break;
      const rows = section.rows.slice(0, fallback);
      if (rows.length === 0) continue;
      sections.push({ ...section, rows });
      fallback -= rows.length;
    }
  }
  return { ...view, sections };
}

/**
 * Whether the Quick Properties palette is currently folded to `minRows`.
 * `autoCollapse` off or an older host (`config === null`) never folds; the
 * pointer entering the palette expands it until it leaves.
 */
export function quickPropertiesFolded(
  config: { readonly autoCollapse: boolean } | null,
  hovered: boolean,
): boolean {
  return config !== null && config.autoCollapse && !hovered;
}

/**
 * The visible row limit for the compact view. Folded shows at most
 * `minRows` rows (capped at `QUICK_PROPERTY_LIMIT`); expanded shows the normal
 * compact limit.
 */
export function quickPropertiesRowLimit(
  config: { readonly autoCollapse: boolean; readonly minRows: number } | null,
  hovered: boolean,
): number {
  if (!quickPropertiesFolded(config, hovered) || config === null) return QUICK_PROPERTY_LIMIT;
  return Math.max(1, Math.min(QUICK_PROPERTY_LIMIT, config.minRows));
}

/** The compact palette width for a viewport width (desktop default 268 px). */
export function quickPropertiesWidth(layerWidth: number | undefined): number {
  const viewport = typeof layerWidth === 'number' && Number.isFinite(layerWidth) && layerWidth > 0
    ? Math.round(layerWidth)
    : 1280;
  return Math.min(
    QUICK_PROPERTIES_MAX_WIDTH,
    Math.max(QUICK_PROPERTIES_MIN_WIDTH, Math.min(QUICK_PROPERTIES_WIDTH, viewport)),
  );
}

/** The default viewport placement: a small float near the upper-right, clear of the ViewCube. */
export function quickPropertiesGeometry(layerWidth: number | undefined): {
  left: number;
  top: number;
  width: number;
} {
  const viewport = typeof layerWidth === 'number' && Number.isFinite(layerWidth) && layerWidth > 0
    ? Math.round(layerWidth)
    : 1280;
  const width = quickPropertiesWidth(viewport);
  return { left: Math.max(12, viewport - width - 420), top: 150, width };
}
