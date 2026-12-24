// The selection-breadcrumb trail: a pure projection of one real selection, the
// open document's label and the already-read mechanical tree.
//
// There is no second document state here and no invented hierarchy. Every crumb
// comes from one of three real sources:
//
//   * the document label (its basename is the root crumb);
//   * a `cad_mechanical_tree` row that really matches the selected entity id
//     (`row.id === id`, or the id is one of the row's `members`);
//   * the selection rows' own `id`/`type` pair (the leaf object).
//
// The tree is a flat projection, so the trail never invents a parent link it did
// not observe: the matched rows appear in the host's own order, and a selection
// with no matching row yields only `document -> type #id`. A type token the
// catalog cannot name stays raw. `selectId` is attached only when the source row
// carries an entity id that is a real `cad_select_entities` target; the root and
// synthetic-only crumbs stay plain text.
//
// Pure data: no React, DOM, global, storage or IPC.

import type { Translator } from '../../i18n.ts';
import { selectionCount } from '../../cad/selection-wire.ts';
import { quickPropertiesTypeLabelKey } from '../../properties/quick-properties-custom.ts';
import { mateKindKey } from '../assembly/mate-kind.ts';
import { bodyKindKey, featureOperationKey } from './tree.ts';
import type { MechanicalRow, MechanicalTreeAnswer } from './tree.ts';

/** The structurally readable part of a validated selection slice. */
export interface BreadcrumbSelectionSlice {
  readonly count?: unknown;
  readonly rows?: unknown;
}

/** The real identity of a single selected entity, read from the selection rows. */
export interface SelectionBreadcrumbIdentity {
  readonly id: number | null;
  readonly type: string | null;
}

/** One crumb of the trail. */
export interface SelectionBreadcrumbSegment {
  /** Stable key for the list renderer (deterministic for the same input). */
  readonly key: string;
  /** User-visible label resolved from real data (catalog or raw host token). */
  readonly label: string;
  /** The real entity id this crumb can select, when it is a selectable target. */
  readonly selectId?: number;
}

/** The ordered trail, root first and the selected object last. */
export interface SelectionBreadcrumbTrail {
  readonly segments: readonly SelectionBreadcrumbSegment[];
}

function recordOf(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null;
}

function selectionRowValue(rows: readonly unknown[], key: string): string | null {
  for (const raw of rows) {
    const row = recordOf(raw);
    if (row === null || row.key !== key) continue;
    if (typeof row.value === 'string' && row.value.length > 0) return row.value;
  }
  return null;
}

/**
 * Read the selected entity id and type out of the validated selection rows, or
 * `null` when this is not a single selection. A missing or non-numeric id stays
 * `null` instead of becoming an invented id.
 */
export function breadcrumbSelectionIdentity(
  selection: BreadcrumbSelectionSlice | null | undefined,
): SelectionBreadcrumbIdentity | null {
  if (selectionCount(selection) !== 1) return null;
  const rawRows = selection ? selection.rows : null;
  const rows: readonly unknown[] = Array.isArray(rawRows) ? rawRows : [];
  const idText = selectionRowValue(rows, 'id');
  let id: number | null = null;
  if (idText !== null && /^[0-9]+$/.test(idText)) {
    const parsed = Number(idText);
    if (Number.isSafeInteger(parsed) && parsed >= 0) id = parsed;
  }
  return { id, type: selectionRowValue(rows, 'type') };
}

/**
 * Real host `type` tokens for annotation and dimension objects. Selecting one
 * of these hides the selection breadcrumbs, matching the reference behavior.
 *
 * `AcDbAttributeDefinition` is deliberately not in this set: it is a block
 * definition member, not a placed annotation or dimension object. Tokens this
 * list does not know are not hidden either, so an unrecognised object keeps
 * the normal trail (including its no-tree fallback).
 */
export const ANNOTATION_DIMENSION_TYPES: readonly string[] = Object.freeze([
  'AcDbDimension',
  'AcDbText',
  'AcDbMText',
  'AcDbLeader',
  'AcDbMultiLeader',
  'AcDbTable',
  'AcDbHatch',
]);

/** Whether a real selection type token is an annotation or dimension object. */
export function isAnnotationDimensionType(type: string | null | undefined): boolean {
  return typeof type === 'string' && ANNOTATION_DIMENSION_TYPES.includes(type);
}

/**
 * Whether a single selection is an annotation or dimension object. An empty,
 * multi, missing-type or unknown-type selection is `false`; the overlay's
 * other gates decide those cases.
 */
export function isAnnotationDimensionSelection(
  selection: BreadcrumbSelectionSlice | null | undefined,
): boolean {
  const identity = breadcrumbSelectionIdentity(selection);
  return identity !== null && isAnnotationDimensionType(identity.type);
}

/**
 * The basename of a real document label (`a/b/file.dwg` and `C:\a\file.dwg`
 * both yield `file.dwg`). Blank input and separator-only labels yield `null`.
 */
export function documentBasename(label: string | null | undefined): string | null {
  if (typeof label !== 'string' || label.trim().length === 0) return null;
  const parts = label.split(/[\\/]+/).filter(part => part.length > 0);
  return parts.length > 0 ? parts[parts.length - 1] : null;
}

function selectionTypeLabel(type: string, t: Translator): string {
  const key = quickPropertiesTypeLabelKey(type);
  return key === null ? type : t(key);
}

function mechanicalRowLabel(row: MechanicalRow, t: Translator): string {
  switch (row.kind) {
    case 'feature': {
      const key = featureOperationKey(row.token);
      return key === null ? row.token : t(key);
    }
    case 'body': {
      const key = bodyKindKey(row.token);
      return key === null ? row.token : t(key);
    }
    case 'sketch':
      return row.token === 'sketch' ? t('mechanical.sketch.node') : row.token;
    case 'component':
      return row.token === 'component' ? t('assembly.tree.component') : row.token;
    case 'mate': {
      const key = mateKindKey(row.token);
      return key === null ? row.token : t(key);
    }
    case 'weldment':
      switch (row.token) {
        case 'structural_member': return t('mechanical.weldment.structural_member');
        case 'end_cap': return t('mechanical.weldment.end_cap');
        case 'gusset': return t('mechanical.weldment.gusset');
        case 'weld_bead': return t('mechanical.weldment.weld_bead');
        case 'end_trim': return t('mechanical.weldment.end_trim');
        case 'weld_symbol': return t('mechanical.weldment.weld_symbol');
        default: return row.token;
      }
    default:
      return row.token;
  }
}

/**
 * Whether a tree row's `id` is a real entity id the existing selection seam can
 * address. Mate and cut-list rows carry positional indices, not entity ids, so
 * they never become selectable crumbs.
 */
function rowSelectable(row: MechanicalRow): boolean {
  switch (row.kind) {
    case 'feature':
    case 'body':
    case 'component':
    case 'sketch':
    case 'weldment':
      return Number.isSafeInteger(row.id) && row.id >= 0;
    default:
      return false;
  }
}

function segmentOf(
  key: string,
  label: string,
  selectId: number | null,
): SelectionBreadcrumbSegment {
  const segment: { key: string; label: string; selectId?: number } = { key, label };
  if (selectId !== null) segment.selectId = selectId;
  return segment;
}

/**
 * Build the trail for one real selection.
 *
 * `null` for an empty or multi selection, a missing document label, or a
 * selection row set with neither an id nor a type. Otherwise the root is the
 * document basename, followed by the matched tree rows in the host's own order,
 * and the leaf is the selected object (`body row label #id`, else
 * `type label #id`, else the raw token when the catalog cannot name it).
 */
export function buildSelectionBreadcrumbs(
  selection: BreadcrumbSelectionSlice | null | undefined,
  documentLabel: string | null | undefined,
  tree: MechanicalTreeAnswer | null | undefined,
  t: Translator,
): SelectionBreadcrumbTrail | null {
  const identity = breadcrumbSelectionIdentity(selection);
  if (identity === null) return null;
  const root = documentBasename(documentLabel);
  if (root === null) return null;
  if (identity.id === null && identity.type === null) return null;

  const segments: SelectionBreadcrumbSegment[] = [segmentOf('document', root, null)];
  const selectedId = identity.id;
  if (selectedId !== null) {
    const rows: readonly MechanicalRow[] = tree && Array.isArray(tree.rows) ? tree.rows : [];
    const matched = rows.filter(row => (
      row.id === selectedId
        || (Array.isArray(row.members) && row.members.includes(selectedId))
    ));
    // A body row whose id is the selected entity names the leaf itself; the
    // other matched rows (for example the applied feature on that body) are the
    // real enclosing nodes. Nothing is inserted when no row matches.
    const leafBody = matched.find(row => row.kind === 'body' && row.id === selectedId) ?? null;
    const usedKeys = new Map<string, number>();
    const nextKey = (base: string): string => {
      const seen = usedKeys.get(base) ?? 0;
      usedKeys.set(base, seen + 1);
      return seen === 0 ? base : `${base}:${seen}`;
    };
    for (const row of matched) {
      if (row === leafBody) continue;
      segments.push(segmentOf(
        nextKey(`row:${row.kind}:${row.id}:${row.token}`),
        mechanicalRowLabel(row, t),
        rowSelectable(row) ? row.id : null,
      ));
    }
    if (leafBody !== null) {
      segments.push(segmentOf(
        nextKey(`selection:${selectedId}`),
        `${mechanicalRowLabel(leafBody, t)} #${leafBody.id}`,
        leafBody.id,
      ));
    } else {
      const typeLabel = identity.type === null ? null : selectionTypeLabel(identity.type, t);
      segments.push(segmentOf(
        nextKey(`selection:${selectedId}`),
        typeLabel === null ? `#${selectedId}` : `${typeLabel} #${selectedId}`,
        selectedId,
      ));
    }
  } else if (identity.type !== null) {
    segments.push(segmentOf(
      `type:${identity.type}`,
      selectionTypeLabel(identity.type, t),
      null,
    ));
  }
  return { segments };
}
