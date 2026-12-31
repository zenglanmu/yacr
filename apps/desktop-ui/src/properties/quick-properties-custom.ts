// Local Quick Properties customization model (pure data, no React/DOM).
//
// The host owns the persisted `quickPropertiesCustomization` root preference
// and projects it in `cad_settings.quickPropertiesCustomization` and
// `cad_status.uiConfig.quickPropertiesCustomization`. The projection carries
// the effective `general`/`types` lists **and** the closed vocabularies
// (`supportedTypes`, `candidateKeys`, `generalKeys`), so this module never keeps
// a second drift-prone word list of its own.
//
// This is a local Quick Properties configuration, not a CUIx editor: no CUI
// file is read or written. An older host omits the projection entirely; every
// reader returns `null` and keeps the previous static-subset behavior.

/** The persisted/live configuration shape (what the host stores). */
export interface QuickPropertiesCustomizationConfig {
  readonly general: readonly string[];
  readonly types: Readonly<Record<string, readonly string[]>>;
}

/** The full host-owned projection consumed by the dialog and runtime filter. */
export interface QuickPropertiesCustomizationProjection
  extends QuickPropertiesCustomizationConfig {
  readonly supportedTypes: readonly string[];
  readonly candidateKeys: readonly string[];
  readonly generalKeys: readonly string[];
  readonly rejected: boolean;
}

/** One editable type row in the dialog's local draft. */
export interface QuickPropertiesCustomizationDraftType {
  readonly type: string;
  readonly enabled: boolean;
  readonly keys: readonly string[];
}

/** The dialog's local draft: every supported type is represented. */
export interface QuickPropertiesCustomizationDraft {
  readonly general: readonly string[];
  readonly types: readonly QuickPropertiesCustomizationDraftType[];
}

const PROJECTION_KEYS: readonly string[] = Object.freeze([
  'general', 'types', 'supportedTypes', 'candidateKeys', 'generalKeys', 'rejected',
]);

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function uniqueStrings(value: unknown): string[] | null {
  if (!Array.isArray(value)) return null;
  const seen = new Set<string>();
  const list: string[] = [];
  for (const item of value) {
    if (typeof item !== 'string' || item.length === 0 || seen.has(item)) return null;
    seen.add(item);
    list.push(item);
  }
  return list;
}

/**
 * Strictly parse a host-owned customization projection.
 *
 * A missing, malformed or internally inconsistent projection returns `null`:
 * an older host (field absent) and an invalid payload are both "no
 * customization available", never a guessed empty configuration.
 */
export function parseQuickPropertiesCustomization(
  raw: unknown,
): QuickPropertiesCustomizationProjection | null {
  if (!isRecord(raw)) return null;
  const keys = Object.keys(raw);
  if (keys.length !== PROJECTION_KEYS.length
    || keys.some(key => !PROJECTION_KEYS.includes(key))) return null;
  const supportedTypes = uniqueStrings(raw.supportedTypes);
  const candidateKeys = uniqueStrings(raw.candidateKeys);
  const generalKeys = uniqueStrings(raw.generalKeys);
  if (supportedTypes === null || candidateKeys === null || generalKeys === null) return null;
  if (generalKeys.some(key => !candidateKeys.includes(key))) return null;
  const rejected = raw.rejected;
  if (typeof rejected !== 'boolean') return null;
  const general = uniqueStrings(raw.general);
  if (general === null || general.some(key => !generalKeys.includes(key))) return null;
  const rawTypes = raw.types;
  if (!isRecord(rawTypes)) return null;
  const types: Record<string, readonly string[]> = {};
  for (const [type, value] of Object.entries(rawTypes)) {
    if (!supportedTypes.includes(type)) return null;
    const typeKeys = uniqueStrings(value);
    if (typeKeys === null || typeKeys.some(key => !candidateKeys.includes(key))) return null;
    types[type] = Object.freeze(typeKeys);
  }
  return {
    general: Object.freeze(general),
    types: Object.freeze(types),
    supportedTypes: Object.freeze(supportedTypes),
    candidateKeys: Object.freeze(candidateKeys),
    generalKeys: Object.freeze(generalKeys),
    rejected,
  };
}

/** The customization projection from a `cad_settings` snapshot, or `null`. */
export function quickPropertiesCustomizationFromSettings(
  settings: Readonly<Record<string, unknown>> | null | undefined,
): QuickPropertiesCustomizationProjection | null {
  if (!settings || typeof settings !== 'object') return null;
  return parseQuickPropertiesCustomization(settings.quickPropertiesCustomization);
}

/** Whether two parsed projections carry the same values. */
export function sameQuickPropertiesCustomization(
  a: QuickPropertiesCustomizationProjection | null,
  b: QuickPropertiesCustomizationProjection | null,
): boolean {
  if (a === b) return true;
  if (a === null || b === null) return false;
  return JSON.stringify(a) === JSON.stringify(b);
}

/** Order a key list by the host's candidate/general order. */
function ordered(keys: readonly string[], order: readonly string[]): string[] {
  const wanted = new Set(keys);
  return order.filter(key => wanted.has(key));
}

/** The documented default draft: every supported type with every candidate key. */
export function defaultQuickPropertiesCustomizationDraft(
  projection: QuickPropertiesCustomizationProjection,
): QuickPropertiesCustomizationDraft {
  return {
    general: [...projection.generalKeys],
    types: projection.supportedTypes.map(type => ({
      type,
      enabled: true,
      keys: [...projection.candidateKeys],
    })),
  };
}

/** Build the dialog draft from the host's current effective configuration. */
export function quickPropertiesCustomizationDraft(
  projection: QuickPropertiesCustomizationProjection,
): QuickPropertiesCustomizationDraft {
  return {
    general: ordered(projection.general, projection.generalKeys),
    types: projection.supportedTypes.map(type => {
      const configured = Object.prototype.hasOwnProperty.call(projection.types, type);
      return {
        type,
        enabled: configured,
        keys: configured
          ? ordered(projection.types[type], projection.candidateKeys)
          : [...projection.candidateKeys],
      };
    }),
  };
}

/** The persisted config shape for one draft (only enabled types are stored). */
export function quickPropertiesCustomizationConfig(
  projection: QuickPropertiesCustomizationProjection,
  draft: QuickPropertiesCustomizationDraft,
): QuickPropertiesCustomizationConfig {
  const types: Record<string, string[]> = {};
  for (const entry of draft.types) {
    if (!entry.enabled) continue;
    types[entry.type] = ordered(entry.keys, projection.candidateKeys);
  }
  return { general: ordered(draft.general, projection.generalKeys), types };
}

/** The JSON string written through `cad_set_setting quickPropertiesCustomization`. */
export function quickPropertiesCustomizationPayload(
  projection: QuickPropertiesCustomizationProjection,
  draft: QuickPropertiesCustomizationDraft,
): string {
  return JSON.stringify(quickPropertiesCustomizationConfig(projection, draft));
}

/** Whether two configuration values carry the same keys (order-independent). */
export function sameQuickPropertiesCustomizationConfig(
  left: QuickPropertiesCustomizationConfig,
  right: QuickPropertiesCustomizationConfig,
): boolean {
  // The host may echo a persisted list in a different order than the
  // candidate/general order this dialog writes. Membership is what the
  // configuration means (the palette always re-orders rows by the full view),
  // so compare sorted copies instead of the raw array positions.
  const sameList = (a: readonly string[], b: readonly string[]) => {
    if (a.length !== b.length) return false;
    const sortedA = [...a].sort();
    const sortedB = [...b].sort();
    return sortedA.every((key, index) => key === sortedB[index]);
  };
  if (!sameList(left.general, right.general)) return false;
  const leftTypes = Object.keys(left.types).sort();
  const rightTypes = Object.keys(right.types).sort();
  if (!sameList(leftTypes, rightTypes)) return false;
  return leftTypes.every(type => sameList(left.types[type], right.types[type]));
}

/** Enable or disable one object type (its property selection is retained). */
export function toggleQuickPropertiesType(
  projection: QuickPropertiesCustomizationProjection,
  draft: QuickPropertiesCustomizationDraft,
  type: string,
  enabled: boolean,
): QuickPropertiesCustomizationDraft {
  if (!projection.supportedTypes.includes(type)) return draft;
  return {
    ...draft,
    types: draft.types.map(entry => (
      entry.type === type ? { ...entry, enabled } : entry
    )),
  };
}

/** Check or uncheck one property key for one object type. */
export function toggleQuickPropertiesTypeKey(
  projection: QuickPropertiesCustomizationProjection,
  draft: QuickPropertiesCustomizationDraft,
  type: string,
  key: string,
  checked: boolean,
): QuickPropertiesCustomizationDraft {
  if (!projection.candidateKeys.includes(key)) return draft;
  return {
    ...draft,
    types: draft.types.map(entry => {
      if (entry.type !== type) return entry;
      const next = checked
        ? [...entry.keys, key]
        : entry.keys.filter(candidate => candidate !== key);
      return { ...entry, keys: ordered(next, projection.candidateKeys) };
    }),
  };
}

/** Check or uncheck one General property shared by all types. */
export function toggleQuickPropertiesGeneral(
  projection: QuickPropertiesCustomizationProjection,
  draft: QuickPropertiesCustomizationDraft,
  key: string,
  checked: boolean,
): QuickPropertiesCustomizationDraft {
  if (!projection.generalKeys.includes(key)) return draft;
  const next = checked
    ? [...draft.general, key]
    : draft.general.filter(candidate => candidate !== key);
  return { ...draft, general: ordered(next, projection.generalKeys) };
}

/**
 * Reset Overrides: make every type's General-key membership match the shared
 * General list, while keeping each type's non-General keys untouched.
 */
export function resetQuickPropertiesGeneralOverrides(
  projection: QuickPropertiesCustomizationProjection,
  draft: QuickPropertiesCustomizationDraft,
): QuickPropertiesCustomizationDraft {
  const general = new Set(draft.general);
  const generalKeys = new Set(projection.generalKeys);
  return {
    ...draft,
    types: draft.types.map(entry => {
      const nonGeneral = entry.keys.filter(key => !generalKeys.has(key));
      const shared = projection.generalKeys.filter(key => general.has(key));
      return {
        ...entry,
        keys: ordered([...nonGeneral, ...shared], projection.candidateKeys),
      };
    }),
  };
}

/** Restore Default: back to every supported type and every candidate key. */
export function restoreDefaultQuickPropertiesDraft(
  projection: QuickPropertiesCustomizationProjection,
): QuickPropertiesCustomizationDraft {
  return defaultQuickPropertiesCustomizationDraft(projection);
}

/**
 * Whether an object type is eligible for `QPMODE=2` automatic display: it must
 * be supported, enabled in the customization and keep at least one key.
 */
export function quickPropertiesTypeEnabled(
  projection: QuickPropertiesCustomizationProjection,
  type: string | null,
  mixed: boolean,
): boolean {
  if (type === null || mixed) return false;
  if (!projection.supportedTypes.includes(type)) return false;
  if (!Object.prototype.hasOwnProperty.call(projection.types, type)) return false;
  return projection.types[type].length > 0;
}

/**
 * The type label catalog key for one supported `type_key`.
 *
 * Unknown types deliberately fall back to `null` and render their raw key;
 * this map exists only to localize the host's closed supported set.
 */
export function quickPropertiesTypeLabelKey(type: string): string | null {
  switch (type) {
    case 'AcDbLine': return 'quick_properties.type.line';
    case 'AcDbPolyline': return 'quick_properties.type.polyline';
    case 'AcDbCircle': return 'quick_properties.type.circle';
    case 'AcDbArc': return 'quick_properties.type.arc';
    case 'AcDbEllipse': return 'quick_properties.type.ellipse';
    case 'AcDbSpline': return 'quick_properties.type.spline';
    case 'AcDbPoint': return 'quick_properties.type.point';
    case 'AcDbText': return 'quick_properties.type.text';
    case 'AcDbMText': return 'quick_properties.type.mtext';
    case 'AcDbHatch': return 'quick_properties.type.hatch';
    case 'AcDbDimension': return 'quick_properties.type.dimension';
    case 'AcDbMultiLeader': return 'quick_properties.type.multileader';
    case 'AcDbLeader': return 'quick_properties.type.leader';
    case 'AcDbTable': return 'quick_properties.type.table';
    case 'AcDbBlockReference': return 'quick_properties.type.block_reference';
    case 'AcDbAttributeDefinition': return 'quick_properties.type.attribute_definition';
    case 'AcDbRasterImage': return 'quick_properties.type.image';
    case 'AcDbWipeout': return 'quick_properties.type.wipeout';
    case 'AcDbShape': return 'quick_properties.type.shape';
    case 'AcDbSubDMesh': return 'quick_properties.type.mesh';
    case 'AcDb3dSolid': return 'quick_properties.type.solid3d';
    case 'AcDbRegion': return 'quick_properties.type.region';
    case 'AcDbSurface': return 'quick_properties.type.surface';
    case 'AcDbBody': return 'quick_properties.type.body';
    case 'AcDbPointCloud': return 'quick_properties.type.point_cloud';
    case 'AcDbFace': return 'quick_properties.type.face';
    case 'AcDbViewport': return 'quick_properties.type.viewport';
    case 'AcDbCompound': return 'quick_properties.type.compound';
    default: return null;
  }
}
