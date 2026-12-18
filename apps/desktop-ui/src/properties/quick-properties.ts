// Quick Properties view model and placement (pure data, no React/DOM).
//
// AutoCAD's Quick Properties palette shows a compact subset of the selected
// object's properties instead of the full inspector. The subset is drawn from
// the same host-backed `propertiesView` rows (never a second property store),
// so editing a quick row uses the exact same commit path as the full palette.
import type { PropertiesView } from './properties-view.ts';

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

/** Filter a full inspector view down to the compact Quick Properties subset. */
export function quickPropertiesView(view: PropertiesView): PropertiesView {
  if (view.kind === 'empty') return view;
  const wanted = new Set(QUICK_PROPERTY_KEYS);
  const sections: PropertiesView['sections'][number][] = [];
  let remaining = QUICK_PROPERTY_LIMIT;
  for (const section of view.sections) {
    if (remaining <= 0) break;
    const rows = section.rows.filter(row => wanted.has(row.key)).slice(0, remaining);
    if (rows.length === 0) continue;
    sections.push({ ...section, rows });
    remaining -= rows.length;
  }
  if (sections.length === 0) {
    // An entity whose keys are all outside the default subset still gets a
    // compact view of its first rows rather than a blank palette.
    let fallback = Math.min(6, QUICK_PROPERTY_LIMIT);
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
