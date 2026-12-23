// The Outliner row model: one host row, one normalised answer and the row key.
//
// The host owns the tree (`cad_outliner`): a flat pre-order list of groups,
// block references, model-space entities and block members, each carrying
// `depth` and exactly the entity ids a click should select. This module keeps
// that vocabulary verbatim so the wire reader, the command builders and the
// panel helpers share one type without importing UI code.

/** One Outliner row. */
export interface OutlinerRow {
  /** `"group"`, `"insert"`, `"entity"` or `"member"`. */
  readonly kind: string;
  /** Entity id, or the group sequence for a group row. */
  readonly id: number;
  /** Display label. */
  readonly label: string;
  /** Containing group name for a group member row, else `null`. */
  readonly parentGroup: string | null;
  /** Nesting depth (top level is `0`). */
  readonly depth: number;
  /** Whether the row is temporarily hidden in this session. */
  readonly hidden: boolean;
  /** Whether the row has children. */
  readonly hasChildren: boolean;
  /** Whether a click can select this row. */
  readonly selectable: boolean;
  /** The entity ids one click sends. */
  readonly selectIds: readonly number[];
}

/** One normalised answer. */
export interface OutlinerAnswer {
  readonly revision: number;
  readonly rows: readonly OutlinerRow[];
  /** The host's own total (may exceed `rows.length`). */
  readonly total: number;
  readonly truncated: boolean;
}

/** The stable key for one row (its kind and id are unique in one tree). */
export function outlinerRowKey(row: Pick<OutlinerRow, 'kind' | 'id'>): string {
  return `${row.kind}:${row.id}`;
}
