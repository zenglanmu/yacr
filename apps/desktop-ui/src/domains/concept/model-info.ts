// Pure data helpers for the Model Info window.
//
// The category list is the fixed left-hand sidebar (eleven categories in the
// desktop order). The statistics, file and units helpers map only the fields the
// host really reports in `cad_status`; a field the host does not report is
// omitted or marked unavailable instead of being filled with a guessed value.
import type { CadUnits } from '../../cad/units-format.ts';

export type ConceptModelInfoCategoryId =
  | 'animation'
  | 'classifications'
  | 'components'
  | 'credits'
  | 'dimensions'
  | 'file'
  | 'geo-location'
  | 'rendering'
  | 'statistics'
  | 'text'
  | 'units';

export interface ConceptModelInfoCategory {
  readonly id: ConceptModelInfoCategoryId;
  readonly labelKey: string;
}

const CATEGORY_ORDER: readonly ConceptModelInfoCategoryId[] = Object.freeze([
  'animation',
  'classifications',
  'components',
  'credits',
  'dimensions',
  'file',
  'geo-location',
  'rendering',
  'statistics',
  'text',
  'units',
]);

const CATEGORY_LABELS: Readonly<Record<ConceptModelInfoCategoryId, string>> = Object.freeze({
  animation: 'concept.model_info.category.animation',
  classifications: 'concept.model_info.category.classifications',
  components: 'concept.model_info.category.components',
  credits: 'concept.model_info.category.credits',
  dimensions: 'concept.model_info.category.dimensions',
  file: 'concept.model_info.category.file',
  'geo-location': 'concept.model_info.category.geo_location',
  rendering: 'concept.model_info.category.rendering',
  statistics: 'concept.model_info.category.statistics',
  text: 'concept.model_info.category.text',
  units: 'concept.model_info.category.units',
});

/** The sidebar categories in display order. */
export const CONCEPT_MODEL_INFO_CATEGORIES: readonly ConceptModelInfoCategory[] = Object.freeze(
  CATEGORY_ORDER.map(id => Object.freeze({ id, labelKey: CATEGORY_LABELS[id] })),
);

/** The category the window shows before any deep link or selection. */
export const DEFAULT_CONCEPT_MODEL_INFO_CATEGORY: ConceptModelInfoCategoryId = 'animation';

const CATEGORY_ID_SET: ReadonlySet<string> = new Set<string>(CATEGORY_ORDER);

/**
 * Resolve one sidebar category token, or `null` when the token is unknown.
 *
 * The eleven ids in {@link CONCEPT_MODEL_INFO_CATEGORIES} are the canonical
 * tokens. `geo_location` (the label-key spelling used by the catalog) is
 * accepted as the alias of `geo-location`; case and surrounding whitespace are
 * ignored so a caller cannot open the window with a near miss.
 */
export function resolveConceptModelInfoCategory(value: unknown): ConceptModelInfoCategoryId | null {
  if (typeof value !== 'string') return null;
  const token = value.trim().toLowerCase();
  if (token === 'geo_location') return 'geo-location';
  return CATEGORY_ID_SET.has(token) ? (token as ConceptModelInfoCategoryId) : null;
}

/** A real list field the statistics page can count. */
export interface ModelInfoStatisticsSource {
  readonly entityCount?: number | null;
  readonly groups?: readonly unknown[];
  readonly blocks?: readonly unknown[];
  readonly images?: readonly unknown[];
  readonly layouts?: readonly unknown[];
  readonly views?: readonly unknown[];
  readonly textStyles?: readonly unknown[];
  readonly dimStyles?: readonly unknown[];
}

export interface ModelInfoStatRow {
  readonly id: string;
  readonly labelKey: string;
  readonly count: number;
}

const STAT_ARRAY_ROWS: readonly {
  readonly id: string;
  readonly labelKey: string;
  readonly field: keyof ModelInfoStatisticsSource;
}[] = Object.freeze([
  { id: 'groups', labelKey: 'concept.model_info.stat.groups', field: 'groups' },
  { id: 'component_definitions', labelKey: 'concept.model_info.stat.component_definitions', field: 'blocks' },
  { id: 'images', labelKey: 'concept.model_info.stat.images', field: 'images' },
  { id: 'layouts', labelKey: 'concept.model_info.stat.layouts', field: 'layouts' },
  { id: 'named_views', labelKey: 'concept.model_info.stat.named_views', field: 'views' },
  { id: 'text_styles', labelKey: 'concept.model_info.stat.text_styles', field: 'textStyles' },
  { id: 'dimension_styles', labelKey: 'concept.model_info.stat.dimension_styles', field: 'dimStyles' },
]);

/**
 * The statistics rows backed by real host counts.
 *
 * `entityCount` is shown when the host reports a number (zero included); each
 * list row is shown only when the host actually sent that list, so an omitted
 * block is never turned into a zero.
 */
export function modelInfoStatistics(
  status: ModelInfoStatisticsSource | null | undefined,
): readonly ModelInfoStatRow[] {
  if (!status) return [];
  const rows: ModelInfoStatRow[] = [];
  if (typeof status.entityCount === 'number' && Number.isFinite(status.entityCount)) {
    rows.push({ id: 'entities', labelKey: 'concept.model_info.stat.entities', count: status.entityCount });
  }
  for (const row of STAT_ARRAY_ROWS) {
    const value = status[row.field];
    if (Array.isArray(value)) {
      rows.push({ id: row.id, labelKey: row.labelKey, count: value.length });
    }
  }
  return rows;
}

/** One read-only label/value field used by the File and Units pages. */
export interface ModelInfoValueRow {
  readonly id: string;
  readonly labelKey: string;
  readonly available: boolean;
  /** Literal real text (a file name or literal setting). */
  readonly value?: string;
  /** Catalog key for a localized token (a unit or format name). */
  readonly valueKey?: string;
}

export interface ModelInfoFileSource {
  readonly documentLabel?: string | null;
  readonly documentProperties?: {
    readonly title?: string | null;
    readonly author?: string | null;
    readonly subject?: string | null;
    readonly keywords?: string | null;
    readonly comments?: string | null;
    readonly custom?: readonly { readonly name: string; readonly value: string }[] | null;
  } | null;
}

type ModelInfoFilePropertyField = 'title' | 'author' | 'subject' | 'keywords' | 'comments';

const FILE_PROPERTY_ROWS: readonly {
  readonly id: ModelInfoFilePropertyField;
  readonly labelKey: string;
}[] = Object.freeze([
  { id: 'title', labelKey: 'concept.model_info.file.title' },
  { id: 'author', labelKey: 'concept.model_info.file.author' },
  { id: 'subject', labelKey: 'concept.model_info.file.subject' },
  { id: 'keywords', labelKey: 'concept.model_info.file.keywords' },
  { id: 'comments', labelKey: 'concept.model_info.file.comments' },
]);

function nonEmpty(value: string | null | undefined): string | null {
  return typeof value === 'string' && value.trim().length > 0 ? value : null;
}

/**
 * The File page's real text: the open document label followed by any stored
 * summary properties. With no open document there are no rows at all.
 */
export function modelInfoFile(
  status: ModelInfoFileSource | null | undefined,
): { readonly hasDocument: boolean; readonly rows: readonly ModelInfoValueRow[] } {
  const label = nonEmpty(status?.documentLabel);
  if (label === null) return { hasDocument: false, rows: [] };
  const rows: ModelInfoValueRow[] = [
    { id: 'name', labelKey: 'concept.model_info.file.name', available: true, value: label },
  ];
  const props = status?.documentProperties;
  if (props) {
    for (const row of FILE_PROPERTY_ROWS) {
      const text = nonEmpty(props[row.id]);
      if (text !== null) {
        rows.push({ id: row.id, labelKey: row.labelKey, available: true, value: text });
      }
    }
  }
  return { hasDocument: true, rows };
}

export interface ModelInfoUnitsSource {
  readonly units?: CadUnits | null;
}

/** The union of the model-info readers' input shapes. */
export interface ModelInfoStatusSource
  extends ModelInfoStatisticsSource, ModelInfoFileSource, ModelInfoUnitsSource {}

function tokenKey(prefix: string, token: string): string {
  return `concept.model_info.token.${prefix}.${token}`;
}

/**
 * The units block's real read-only rows. Missing `status.units` leaves every
 * row unavailable; a present block maps each stored token to its catalog key.
 */
export function modelInfoUnits(
  status: ModelInfoUnitsSource | null | undefined,
): {
  readonly available: boolean;
  readonly formatRows: readonly ModelInfoValueRow[];
  readonly angleRows: readonly ModelInfoValueRow[];
} {
  const units = status?.units ?? null;
  if (units === null) {
    return {
      available: false,
      formatRows: Object.freeze([
        Object.freeze({ id: 'length_unit', labelKey: 'concept.model_info.units.length_unit', available: false }),
        Object.freeze({ id: 'length_format', labelKey: 'concept.model_info.units.length_format', available: false }),
        Object.freeze({ id: 'precision', labelKey: 'concept.model_info.units.precision', available: false }),
      ]),
      angleRows: Object.freeze([
        Object.freeze({ id: 'angle_format', labelKey: 'concept.model_info.units.angle_format', available: false }),
        Object.freeze({ id: 'angle_precision', labelKey: 'concept.model_info.units.angle_precision', available: false }),
        Object.freeze({ id: 'angle_base', labelKey: 'concept.model_info.units.angle_base', available: false }),
        Object.freeze({ id: 'angle_direction', labelKey: 'concept.model_info.units.angle_direction', available: false }),
      ]),
    };
  }
  const lengthUnit = nonEmpty(units.lengthUnit);
  return {
    available: true,
    formatRows: [
      lengthUnit === null
        ? { id: 'length_unit', labelKey: 'concept.model_info.units.length_unit', available: false }
        : {
          id: 'length_unit',
          labelKey: 'concept.model_info.units.length_unit',
          available: true,
          valueKey: tokenKey('length_unit', lengthUnit),
        },
      {
        id: 'length_format',
        labelKey: 'concept.model_info.units.length_format',
        available: true,
        valueKey: tokenKey('length_format', units.lengthFormat),
      },
      {
        id: 'precision',
        labelKey: 'concept.model_info.units.precision',
        available: true,
        value: String(units.lengthPrecision),
      },
    ],
    angleRows: [
      {
        id: 'angle_format',
        labelKey: 'concept.model_info.units.angle_format',
        available: true,
        valueKey: tokenKey('angle_format', units.angleFormat),
      },
      {
        id: 'angle_precision',
        labelKey: 'concept.model_info.units.angle_precision',
        available: true,
        value: String(units.anglePrecision),
      },
      {
        id: 'angle_base',
        labelKey: 'concept.model_info.units.angle_base',
        available: true,
        value: String(units.angleBaseDegrees),
      },
      {
        id: 'angle_direction',
        labelKey: 'concept.model_info.units.angle_direction',
        available: true,
        valueKey: units.angleClockwise
          ? 'concept.model_info.units.clockwise'
          : 'concept.model_info.units.counterclockwise',
      },
    ],
  };
}
