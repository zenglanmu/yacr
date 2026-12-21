// Sheet Set (DST) inspector model (pure data + helpers, no React/DOM).
//
// Bare `SHEETSET` is a chrome-local selector that opens the read-only Sheet Set
// inspector. The host's request-carrying read (`cad_sheet_set` /
// `kind: "sheetSet"`) reads one user-named `.dst` file on a native carrier,
// parses it with acadrust's `sheet_set` codec and returns the real stored
// metadata, subset/sheet tree, layout references and custom properties. This
// dialog shows what the file says and **never** writes the DST, opens a
// referenced drawing, creates a sheet set or publishes anything; the Rust side
// attaches `readOnly: true` and the frontend refuses any answer that does not
// carry it.
import type { Invoke } from '../host/invoke.ts';

/** The request-carrying host read for one `.dst` sheet set file. */
export const SHEET_SET_COMMAND = 'cad_sheet_set';

/** The command-line selector that opens the read-only inspector. */
export const SHEETSET_COMMAND = 'SHEETSET';

/** Stable refusal for an answer that is not a read-only sheet-set inspection. */
export const SHEET_SET_INVALID_ANSWER = 'sheetset.invalid_answer';

/** One stored custom property of a sheet-set component, with its real flags. */
export interface SheetSetCustomPropertyRow {
  readonly name: string;
  readonly value: string;
  readonly flags: number;
  /** Raw `flags & 1`: the sheet-set-level bit. */
  readonly sheetSetLevel: boolean;
  /** Raw `flags & 2`: the sheet-level default bit. */
  readonly sheetLevel: boolean;
}

/** One stored raw property row (`propname` + text), e.g. a publish option. */
export interface SheetSetPropertyRow {
  readonly name: string;
  readonly value: string;
}

/** A stored file/layout/view reference exactly as the file carries it. */
export interface SheetSetReferenceRow {
  readonly fileName: string | null;
  readonly relativeFileName: string | null;
  readonly name: string | null;
  readonly handle: string | null;
}

/** A stored plain file reference (`FileName`/`Relative_FileName`). */
export interface SheetSetFileReferenceRow {
  readonly fileName: string | null;
  readonly relativeFileName: string | null;
}

/** The sheet-set project fields stored on the set; absent fields are `null`. */
export interface SheetSetProjectRow {
  readonly name: string | null;
  readonly number: string | null;
  readonly phase: string | null;
  readonly milestone: string | null;
}

/** One sheet view stored under a sheet's `SheetViews` node. */
export interface SheetSetSheetViewRow {
  readonly number: string | null;
  readonly title: string | null;
  readonly numberAndTitle: string | null;
  readonly categoryId: string | null;
  readonly namedView: SheetSetReferenceRow | null;
}

/** One `AcSmSubset` node and its children, in file order. */
export interface SheetSetSubsetRow {
  readonly id: string | null;
  readonly name: string | null;
  readonly description: string | null;
  readonly promptForDwt: string | null;
  readonly defDwtLayout: SheetSetReferenceRow | null;
  readonly newSheetLocation: SheetSetFileReferenceRow | null;
  readonly customProperties: readonly SheetSetCustomPropertyRow[];
  readonly children: readonly SheetSetNodeRow[];
}

/** One `AcSmSheet` node: stored metadata, layout reference and custom props. */
export interface SheetSetSheetRow {
  readonly id: string | null;
  readonly number: string | null;
  readonly title: string | null;
  readonly description: string | null;
  readonly revisionNumber: string | null;
  readonly revisionDate: string | null;
  readonly issuePurpose: string | null;
  readonly category: string | null;
  readonly numberAndTitle: string | null;
  readonly layout: SheetSetReferenceRow | null;
  readonly customProperties: readonly SheetSetCustomPropertyRow[];
  readonly sheetViews: readonly SheetSetSheetViewRow[];
}

/** One node of the sheet-set tree, tagged `subset` or `sheet`. */
export type SheetSetNodeRow =
  | ({ readonly kind: 'subset' } & SheetSetSubsetRow)
  | ({ readonly kind: 'sheet' } & SheetSetSheetRow);

/** One normalised `cad_sheet_set` answer. */
export interface SheetSetAnswer {
  readonly readOnly: boolean;
  readonly path: string;
  readonly fileName: string;
  readonly name: string | null;
  readonly description: string | null;
  readonly fileRevision: number | null;
  readonly project: SheetSetProjectRow;
  readonly customProperties: readonly SheetSetCustomPropertyRow[];
  readonly publishOptions: readonly SheetSetPropertyRow[];
  readonly viewCategories: readonly string[];
  readonly nodes: readonly SheetSetNodeRow[];
  readonly warnings: readonly string[];
}

/**
 * Whether typed text is the bare `SHEETSET` selector.
 *
 * Only the single whole token matches: `SHEETSET x`, `OPENSHEETSET`,
 * `NEWSHEETSET`, `SHEETSETHIDE` and near names stay router lines. The typed
 * word works without an open drawing and never opens a drawing.
 */
export function isSheetSetDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === SHEETSET_COMMAND;
}

function recordOf(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : null;
}

function optionalString(value: unknown): string | null {
  return typeof value === 'string' ? value : null;
}

function optionalInteger(value: unknown): number | null {
  return typeof value === 'number' && Number.isInteger(value) ? value : null;
}

function parseCustomProperty(raw: unknown): SheetSetCustomPropertyRow | null {
  const item = recordOf(raw);
  if (item === null || typeof item.name !== 'string' || typeof item.value !== 'string') {
    return null;
  }
  const flags = optionalInteger(item.flags);
  if (flags === null) return null;
  return {
    name: item.name,
    value: item.value,
    flags,
    sheetSetLevel: item.sheetSetLevel === true,
    sheetLevel: item.sheetLevel === true,
  };
}

function parseCustomProperties(raw: unknown): SheetSetCustomPropertyRow[] | null {
  if (!Array.isArray(raw)) return null;
  return raw
    .map(parseCustomProperty)
    .filter((row): row is SheetSetCustomPropertyRow => row !== null);
}

function parseProperty(raw: unknown): SheetSetPropertyRow | null {
  const item = recordOf(raw);
  if (item === null || typeof item.name !== 'string' || typeof item.value !== 'string') {
    return null;
  }
  return { name: item.name, value: item.value };
}

function parseProperties(raw: unknown): SheetSetPropertyRow[] | null {
  if (!Array.isArray(raw)) return null;
  return raw.map(parseProperty).filter((row): row is SheetSetPropertyRow => row !== null);
}

function parseReference(raw: unknown): SheetSetReferenceRow | null {
  if (raw === null || raw === undefined) return null;
  const item = recordOf(raw);
  if (item === null) return null;
  return {
    fileName: optionalString(item.fileName),
    relativeFileName: optionalString(item.relativeFileName),
    name: optionalString(item.name),
    handle: optionalString(item.handle),
  };
}

function parseFileReference(raw: unknown): SheetSetFileReferenceRow | null {
  if (raw === null || raw === undefined) return null;
  const item = recordOf(raw);
  if (item === null) return null;
  return {
    fileName: optionalString(item.fileName),
    relativeFileName: optionalString(item.relativeFileName),
  };
}

function parseProject(raw: unknown): SheetSetProjectRow | null {
  const item = recordOf(raw);
  if (item === null) return null;
  return {
    name: optionalString(item.name),
    number: optionalString(item.number),
    phase: optionalString(item.phase),
    milestone: optionalString(item.milestone),
  };
}

function parseSheetView(raw: unknown): SheetSetSheetViewRow | null {
  const item = recordOf(raw);
  if (item === null) return null;
  return {
    number: optionalString(item.number),
    title: optionalString(item.title),
    numberAndTitle: optionalString(item.numberAndTitle),
    categoryId: optionalString(item.categoryId),
    namedView: parseReference(item.namedView),
  };
}

function parseSheetViews(raw: unknown): SheetSetSheetViewRow[] | null {
  if (!Array.isArray(raw)) return null;
  return raw.map(parseSheetView).filter((row): row is SheetSetSheetViewRow => row !== null);
}

function parseNodes(raw: unknown): SheetSetNodeRow[] | null {
  if (!Array.isArray(raw)) return null;
  const nodes: SheetSetNodeRow[] = [];
  for (const value of raw) {
    const node = parseNode(value);
    if (node === null) return null;
    nodes.push(node);
  }
  return nodes;
}

function parseNode(raw: unknown): SheetSetNodeRow | null {
  const item = recordOf(raw);
  if (item === null) return null;
  if (item.kind === 'subset') {
    const customProperties = parseCustomProperties(item.customProperties);
    const children = parseNodes(item.children);
    if (customProperties === null || children === null) return null;
    return {
      kind: 'subset',
      id: optionalString(item.id),
      name: optionalString(item.name),
      description: optionalString(item.description),
      promptForDwt: optionalString(item.promptForDwt),
      defDwtLayout: parseReference(item.defDwtLayout),
      newSheetLocation: parseFileReference(item.newSheetLocation),
      customProperties,
      children,
    };
  }
  if (item.kind === 'sheet') {
    const customProperties = parseCustomProperties(item.customProperties);
    const sheetViews = parseSheetViews(item.sheetViews);
    if (customProperties === null || sheetViews === null) return null;
    return {
      kind: 'sheet',
      id: optionalString(item.id),
      number: optionalString(item.number),
      title: optionalString(item.title),
      description: optionalString(item.description),
      revisionNumber: optionalString(item.revisionNumber),
      revisionDate: optionalString(item.revisionDate),
      issuePurpose: optionalString(item.issuePurpose),
      category: optionalString(item.category),
      numberAndTitle: optionalString(item.numberAndTitle),
      layout: parseReference(item.layout),
      customProperties,
      sheetViews,
    };
  }
  return null;
}

function parseStringList(raw: unknown): string[] | null {
  if (!Array.isArray(raw)) return null;
  return raw.filter((value): value is string => typeof value === 'string' && value.length > 0);
}

/**
 * Normalise one `cad_sheet_set` answer.
 *
 * Returns `null` when the mandatory envelope/shape is wrong: a non-`true`
 * `readOnly`, a missing path/file name, a missing project/nodes/array field or
 * a malformed tree node. A null answer is refused by the caller instead of
 * being presented as an empty sheet set. Malformed custom-property, publish
 * option and sheet-view rows are dropped rather than repaired, and absent
 * optional fields stay `null` (never a fabricated default).
 */
export function parseSheetSetAnswer(answer: unknown): SheetSetAnswer | null {
  const source = recordOf(answer);
  if (source === null) return null;
  if (source.readOnly !== true) return null;
  const path = source.path;
  const fileName = source.fileName;
  if (typeof path !== 'string' || typeof fileName !== 'string') return null;
  const project = parseProject(source.project);
  const customProperties = parseCustomProperties(source.customProperties);
  const publishOptions = parseProperties(source.publishOptions);
  const viewCategories = parseStringList(source.viewCategories);
  const nodes = parseNodes(source.nodes);
  const warnings = parseStringList(source.warnings);
  if (
    project === null
    || customProperties === null
    || publishOptions === null
    || viewCategories === null
    || nodes === null
    || warnings === null
  ) {
    return null;
  }
  return {
    readOnly: true,
    path,
    fileName,
    name: optionalString(source.name),
    description: optionalString(source.description),
    fileRevision: optionalInteger(source.fileRevision),
    project,
    customProperties,
    publishOptions,
    viewCategories,
    nodes,
    warnings,
  };
}

/**
 * Read one `.dst` file through `cad_sheet_set`.
 *
 * A host refusal is thrown with the host's verbatim reason. A success that
 * does not declare `readOnly: true` or is not shaped like this response is
 * refused too, so a malformed answer can never be shown as a sheet set.
 */
export async function readSheetSet(invoke: Invoke, path: string): Promise<SheetSetAnswer> {
  const answer = await invoke(SHEET_SET_COMMAND, { path });
  const parsed = parseSheetSetAnswer(answer);
  if (parsed === null || parsed.readOnly !== true) {
    throw new Error(
      `${SHEET_SET_INVALID_ANSWER}: the host did not return a read-only sheet set inspection`,
    );
  }
  return parsed;
}

/** The catalog key for the client-side empty-path check, or `null` when not empty. */
export function sheetSetPathErrorKey(path: string): string | null {
  return path.trim().length === 0 ? 'sheet_set.path_required' : null;
}

/** Recursive subset/sheet counts for the ready state's summary line. */
export interface SheetSetNodeCounts {
  readonly subsets: number;
  readonly sheets: number;
}

/** Count the subsets and sheets in a tree (recursively). */
export function countSheetSetNodes(nodes: readonly SheetSetNodeRow[]): SheetSetNodeCounts {
  let subsets = 0;
  let sheets = 0;
  const walk = (list: readonly SheetSetNodeRow[]): void => {
    for (const node of list) {
      if (node.kind === 'subset') {
        subsets += 1;
        walk(node.children);
      } else {
        sheets += 1;
      }
    }
  };
  walk(nodes);
  return { subsets, sheets };
}

/** The catalog keys for the scope badges a custom property's flags set. */
export function sheetSetPropertyScopeKeys(
  property: SheetSetCustomPropertyRow,
): readonly string[] {
  const keys: string[] = [];
  if (property.sheetSetLevel) keys.push('sheet_set.scope.sheet_set');
  if (property.sheetLevel) keys.push('sheet_set.scope.sheet');
  return keys;
}
