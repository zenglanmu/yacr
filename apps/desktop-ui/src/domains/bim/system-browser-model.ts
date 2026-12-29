// The BIM System Browser's pure grouping model.
//
// The panel is a view over the host's `cad_bim_query` rows: no geometry is
// derived and no system assignment is invented. The MEP categories the host
// authors map to three disciplines (mechanical, plumbing, electrical); each
// category keeps its existing `bim.item.*` label key. Category matching is
// case-insensitive (the host's own category filter folds ASCII case), so a
// row whose category is spelled `Duct` still lands in the mechanical duct
// bucket. Rows outside those categories are not part of this browser.
import type { BimRow } from '../../bim/bim-query.ts';
import { bimRowKey } from '../../bim/bim-query.ts';

export type SystemDisciplineId = 'mechanical' | 'plumbing' | 'electrical';

export interface SystemCategorySpec {
  readonly category: string;
  readonly labelKey: string;
}

export interface SystemDisciplineSpec {
  readonly id: SystemDisciplineId;
  readonly labelKey: string;
  readonly categories: readonly SystemCategorySpec[];
}

/** The fixed discipline/category order mirrors the host's `SYSTEMBROWSER` report. */
export const SYSTEM_DISCIPLINES: readonly SystemDisciplineSpec[] = Object.freeze([
  Object.freeze({
    id: 'mechanical',
    labelKey: 'bim.panel.mechanical',
    categories: Object.freeze([
      Object.freeze({ category: 'duct', labelKey: 'bim.item.duct' }),
      Object.freeze({ category: 'duct_fitting', labelKey: 'bim.item.duct_fitting' }),
      Object.freeze({ category: 'mechanical_equipment', labelKey: 'bim.item.mechanical_equipment' }),
      Object.freeze({ category: 'hvac_zone', labelKey: 'bim.item.hvac_zone' }),
    ]),
  }),
  Object.freeze({
    id: 'plumbing',
    labelKey: 'bim.system_browser.plumbing',
    categories: Object.freeze([
      Object.freeze({ category: 'pipe', labelKey: 'bim.item.pipe' }),
      Object.freeze({ category: 'pipe_fitting', labelKey: 'bim.item.pipe_fitting' }),
      Object.freeze({ category: 'plumbing_fixture', labelKey: 'bim.item.plumbing_fixture' }),
    ]),
  }),
  Object.freeze({
    id: 'electrical',
    labelKey: 'bim.panel.electrical',
    categories: Object.freeze([
      Object.freeze({ category: 'cable_tray', labelKey: 'bim.item.cable_tray' }),
      Object.freeze({ category: 'conduit', labelKey: 'bim.item.conduit' }),
      Object.freeze({ category: 'electrical_equipment', labelKey: 'bim.item.electrical_equipment' }),
      Object.freeze({ category: 'lighting_fixture', labelKey: 'bim.item.lighting_fixture' }),
    ]),
  }),
]);

/** Every host category token this browser asks for, in the fixed order. */
export const SYSTEM_BROWSER_CATEGORIES: readonly string[] = Object.freeze(
  SYSTEM_DISCIPLINES.flatMap(discipline => discipline.categories.map(entry => entry.category)),
);

interface CategoryHit {
  readonly discipline: SystemDisciplineId;
  readonly category: string;
}

const CATEGORY_INDEX: ReadonlyMap<string, CategoryHit> = new Map(
  SYSTEM_DISCIPLINES.flatMap(discipline =>
    discipline.categories.map(entry => [
      entry.category.toLowerCase(),
      Object.freeze({ discipline: discipline.id, category: entry.category }),
    ] as const),
  ),
);

function categoryHit(category: string | null | undefined): CategoryHit | null {
  const key = category?.trim().toLowerCase() ?? '';
  return key.length > 0 ? CATEGORY_INDEX.get(key) ?? null : null;
}

/** The discipline one category token belongs to, or `null` for non-MEP rows. */
export function systemDisciplineOf(category: string | null | undefined): SystemDisciplineId | null {
  return categoryHit(category)?.discipline ?? null;
}

export interface SystemBrowserRow {
  readonly key: string;
  readonly name: string | null;
  readonly entityIds: readonly number[];
}

export interface SystemBrowserCategoryGroup {
  readonly category: string;
  readonly labelKey: string;
  readonly count: number;
  readonly rows: readonly SystemBrowserRow[];
}

export interface SystemBrowserDisciplineGroup {
  readonly id: SystemDisciplineId;
  readonly labelKey: string;
  readonly count: number;
  readonly categories: readonly SystemBrowserCategoryGroup[];
}

function rowName(row: BimRow): string | null {
  const name = row.name?.trim() ?? '';
  return name.length > 0 ? name : null;
}

/**
 * Group the loaded rows into the three disciplines and their fixed category
 * order. Duplicate logical rows (same `bimRowKey`) are shown once; categories
 * with no row are omitted and disciplines without rows keep an empty category
 * list so the caller can skip them by count.
 */
export function systemBrowserGroups(rows: readonly BimRow[]): readonly SystemBrowserDisciplineGroup[] {
  const buckets = new Map<string, SystemBrowserRow[]>();
  const seen = new Set<string>();
  rows.forEach(row => {
    const hit = categoryHit(row.category);
    if (!hit) return;
    const key = bimRowKey(row);
    if (seen.has(key)) return;
    seen.add(key);
    const entry: SystemBrowserRow = Object.freeze({
      key,
      name: rowName(row),
      entityIds: Object.freeze([...row.entityIds]),
    });
    const bucket = buckets.get(hit.category);
    if (bucket) bucket.push(entry);
    else buckets.set(hit.category, [entry]);
  });
  return Object.freeze(
    SYSTEM_DISCIPLINES.map(discipline => {
      const categories: SystemBrowserCategoryGroup[] = [];
      let count = 0;
      for (const spec of discipline.categories) {
        const categoryRows = buckets.get(spec.category);
        if (!categoryRows || categoryRows.length === 0) continue;
        count += categoryRows.length;
        categories.push(Object.freeze({
          category: spec.category,
          labelKey: spec.labelKey,
          count: categoryRows.length,
          rows: Object.freeze(categoryRows),
        }));
      }
      return Object.freeze({
        id: discipline.id,
        labelKey: discipline.labelKey,
        count,
        categories: Object.freeze(categories),
      });
    }),
  );
}
