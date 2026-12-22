// Pure helpers for the real XREF Attach action (References and classic panels).
//
// The host contract is
// `-XREF ATTACH "<name>" "<path>" [ATTACH|OVERLAY] [SCALE s | SCALE sx sy sz]`
// [ROTATE deg] [INSERT x y [z]]`: the Rust command layer trims the quoted name
// and path, validates the parameters (finite positive per-axis scale, finite
// rotation and finite insertion point), refuses duplicate reference/block names
// and reads, parses and merges the referenced drawing through the host's
// external-reference policy. `SCALE s` fills all three axes with `s` (the
// original uniform spelling); `SCALE sx sy sz` applies independent factors.
// `INSERT x y` keeps `Z = 0` and `INSERT x y z` places the reference on a Z
// coordinate. Only after every refusal point passed does one transaction / one
// undo step create the xref row, its namespaced blocks and layers and the
// placement INSERT. The chrome only:
//
//   * decides whether the action is offered at all (an open drawing, no busy
//     command); the host judges names, paths and semantics;
//   * validates the typed fields before sending: the name and path must be
//     non-empty and quotable (a double quote or control character cannot be
//     sent as one unambiguous quoted token), and the scales, rotation and
//     insertion triple must be finite numbers in the shape Rust's `f64` parser
//     accepts. Range checks (positive scale, rotation bounds) stay the host's;
//   * links Y/Z to X while the Uniform Scale box is checked so the dialog
//     shows what the one-value `SCALE s` form means;
//   * prefills the reference name from the typed path stem until the user edits
//     the name, keeping letter case and inner spaces;
//   * builds the exact quoted command line (canonical host shape, explicit
//     non-default options, keywords upper-case, name/path case and spaces kept);
//   * watches the next host status/command answer: success needs this command's
//     accepted answer, a fresh host snapshot, and a NEW row with the expected
//     name and status `loaded`. A host refusal is shown verbatim and the dialog
//     keeps the inputs; no row is invented locally.
import { referenceRows } from './references.ts';
import type { CadCommandResult } from '../cad/cad-command.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import { quoteXrefName, xrefActionTransition } from './xref-action.ts';
import type {
  XrefActionBaseline, XrefActionFailure, XrefActionTransition,
} from './xref-action.ts';

export { findReferenceRow, quoteXrefName } from './xref-action.ts';

/** Defaults the attach dialog shows when it opens. */
export const ATTACH_DEFAULT_SCALE_X = '1';
export const ATTACH_DEFAULT_SCALE_Y = '1';
export const ATTACH_DEFAULT_SCALE_Z = '1';
export const ATTACH_DEFAULT_ROTATION = '0';
export const ATTACH_DEFAULT_INSERT_X = '0';
export const ATTACH_DEFAULT_INSERT_Y = '0';
export const ATTACH_DEFAULT_INSERT_Z = '0';
/** The Uniform Scale box starts unchecked, like the official dialog. */
export const ATTACH_DEFAULT_UNIFORM_SCALE = false;
/** The default path type when neither the dialog nor the host names one. */
export const ATTACH_DEFAULT_PATH_TYPE: XrefPathType = 'relative';
/** The three path-type tokens the host command accepts, in dialog order. */
export const XREF_PATH_TYPES: readonly XrefPathType[] = Object.freeze(['full', 'relative', 'none']);
/** How a reference's saved path is interpreted. */
export type XrefPathType = 'full' | 'relative' | 'none';

/** Parse one closed path-type token; anything else is `null`, never coerced. */
export function parseXrefPathType(value: unknown): XrefPathType | null {
  return value === 'full' || value === 'relative' || value === 'none' ? value : null;
}

/**
 * The host's persisted `REFPATHTYPE` default from `cad_status.uiConfig`
 * (`full`/`relative`/`none`). An older host omits it and the documented
 * `relative` default applies; an unknown token is never guessed.
 */
export function statusRefPathType(
  status: Partial<CadStatus> | null | undefined,
): XrefPathType {
  return parseXrefPathType(status?.uiConfig?.refPathType) ?? ATTACH_DEFAULT_PATH_TYPE;
}

/** The derived Found in / Saved path text for the typed path and path type. */
export interface AttachPathInfo {
  /** The containing directory lexically derived from the typed path, or null. */
  readonly foundIn: string | null;
  /** The path spelling the host stores for this path type, or null (`No path`). */
  readonly savedPath: string | null;
}

/**
 * Derive the Found in / Saved path details from the typed path and the chosen
 * path type. This is a lexical display only: it never resolves or touches the
 * file system. `No path` stores no resolved path and no folder (both null);
 * `Full path` and `Relative path` show the typed spelling as the saved path
 * and its containing directory as the folder when one is typed.
 */
export function attachPathInfo(input: {
  readonly path: string;
  readonly pathType: XrefPathType;
}): AttachPathInfo {
  const path = input.path.trim();
  if (path.length === 0 || input.pathType === 'none') {
    return { foundIn: null, savedPath: null };
  }
  const slash = Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\'));
  const directory = slash < 0
    ? ''
    : slash === 0
      ? path.slice(0, 1)
      : path.slice(0, slash);
  return {
    foundIn: directory.length > 0 ? directory : null,
    savedPath: path,
  };
}

/** The typed attach dialog fields. */
export interface XrefAttachInput {
  readonly name: string;
  readonly path: string;
  readonly pathType: XrefPathType;
  readonly overlay: boolean;
  readonly scaleX: string;
  readonly scaleY: string;
  readonly scaleZ: string;
  readonly uniformScale: boolean;
  readonly rotation: string;
  readonly insertX: string;
  readonly insertY: string;
  readonly insertZ: string;
}

/** The scale fields that take part in the Uniform Scale link. */
export interface AttachScaleFields {
  readonly scaleX: string;
  readonly scaleY: string;
  readonly scaleZ: string;
  readonly uniformScale: boolean;
}

/**
 * Toggle Uniform Scale. Checking copies X into Y and Z; unchecking keeps the
 * current Y/Z so they can be edited independently.
 */
export function applyAttachUniformScale(
  current: AttachScaleFields,
  uniform: boolean,
): AttachScaleFields {
  if (!uniform) return { ...current, uniformScale: false };
  return { ...current, uniformScale: true, scaleY: current.scaleX, scaleZ: current.scaleX };
}

/**
 * Edit one scale field. While Uniform Scale is checked, editing X copies the
 * new value into Y and Z and edits to Y/Z are ignored (the dialog disables
 * those inputs). Unchecked, each axis is independent.
 */
export function applyAttachScaleValue(
  current: AttachScaleFields,
  axis: 'x' | 'y' | 'z',
  value: string,
): AttachScaleFields {
  if (axis === 'x') {
    return current.uniformScale
      ? { ...current, scaleX: value, scaleY: value, scaleZ: value }
      : { ...current, scaleX: value };
  }
  if (current.uniformScale) return current;
  return axis === 'y' ? { ...current, scaleY: value } : { ...current, scaleZ: value };
}

/** Why Attach is unavailable at all (catalog keys). */
export type AttachRefusalKey =
  | 'references.attach.refusal.no_document'
  | 'references.attach.refusal.busy';

/** Why one typed attach field is refused locally (catalog keys). */
export type AttachInputRefusalKey =
  | 'references.attach.refusal.name_required'
  | 'references.attach.refusal.name_control'
  | 'references.attach.refusal.name_unquotable'
  | 'references.attach.refusal.path_required'
  | 'references.attach.refusal.path_control'
  | 'references.attach.refusal.path_unquotable'
  | 'references.attach.refusal.scale_x_invalid'
  | 'references.attach.refusal.scale_y_invalid'
  | 'references.attach.refusal.scale_z_invalid'
  | 'references.attach.refusal.rotation_invalid'
  | 'references.attach.refusal.insert_x_invalid'
  | 'references.attach.refusal.insert_y_invalid'
  | 'references.attach.refusal.insert_z_invalid'
  | 'references.attach.refusal.invalid_input';

/** Per-field local refusals (`null` when the field can be sent). */
export interface AttachInputRefusals {
  readonly name: AttachInputRefusalKey | null;
  readonly path: AttachInputRefusalKey | null;
  readonly scaleX: AttachInputRefusalKey | null;
  readonly scaleY: AttachInputRefusalKey | null;
  readonly scaleZ: AttachInputRefusalKey | null;
  readonly rotation: AttachInputRefusalKey | null;
  readonly insertX: AttachInputRefusalKey | null;
  readonly insertY: AttachInputRefusalKey | null;
  readonly insertZ: AttachInputRefusalKey | null;
}

/** Whether the host command line can safely carry this reference name. */
export function attachNameRefusalKey(rawName: string): AttachInputRefusalKey | null {
  const name = rawName.trim();
  if (name.length === 0) return 'references.attach.refusal.name_required';
  if (/[\u0000-\u001f\u007f-\u009f]/.test(name)) return 'references.attach.refusal.name_control';
  if (name.includes('"')) return 'references.attach.refusal.name_unquotable';
  return null;
}

/** Whether the host command line can safely carry this path. */
export function attachPathRefusalKey(rawPath: string): AttachInputRefusalKey | null {
  const path = rawPath.trim();
  if (path.length === 0) return 'references.attach.refusal.path_required';
  if (/[\u0000-\u001f\u007f-\u009f]/.test(path)) return 'references.attach.refusal.path_control';
  if (path.includes('"')) return 'references.attach.refusal.path_unquotable';
  return null;
}

/**
 * Whether `text` is one finite number in the shape Rust's `f64` parser accepts:
 * an optional sign, digits with an optional fraction (a bare `.5` and a trailing
 * `5.` included), and an optional exponent. `inf`/`nan` and the hexadecimal and
 * whitespace forms JS `Number()` would also allow are not this shape. Range
 * (positive scale, rotation bounds) stays the host's own refusal.
 */
export function isAttachFiniteNumber(text: string): boolean {
  const trimmed = text.trim();
  if (!/^[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?$/.test(trimmed)) return false;
  return Number.isFinite(Number(trimmed));
}

function numberRefusalKey(
  raw: string,
  key: AttachInputRefusalKey,
): AttachInputRefusalKey | null {
  return isAttachFiniteNumber(raw) ? null : key;
}

/** The local refusals for every attach field, keyed by field. */
export function attachInputRefusals(input: XrefAttachInput): AttachInputRefusals {
  return {
    name: attachNameRefusalKey(input.name),
    path: attachPathRefusalKey(input.path),
    scaleX: numberRefusalKey(input.scaleX, 'references.attach.refusal.scale_x_invalid'),
    scaleY: numberRefusalKey(input.scaleY, 'references.attach.refusal.scale_y_invalid'),
    scaleZ: numberRefusalKey(input.scaleZ, 'references.attach.refusal.scale_z_invalid'),
    rotation: numberRefusalKey(input.rotation, 'references.attach.refusal.rotation_invalid'),
    insertX: numberRefusalKey(input.insertX, 'references.attach.refusal.insert_x_invalid'),
    insertY: numberRefusalKey(input.insertY, 'references.attach.refusal.insert_y_invalid'),
    insertZ: numberRefusalKey(input.insertZ, 'references.attach.refusal.insert_z_invalid'),
  };
}

/** The first local refusal in field order, or `null` when every field can be sent. */
export function firstAttachInputRefusal(input: XrefAttachInput): AttachInputRefusalKey | null {
  const refusals = attachInputRefusals(input);
  return refusals.name ?? refusals.path ?? refusals.scaleX ?? refusals.scaleY
    ?? refusals.scaleZ ?? refusals.rotation ?? refusals.insertX ?? refusals.insertY
    ?? refusals.insertZ;
}

/**
 * The default reference name derived from the typed path stem.
 *
 * The last path segment (either `/` or `\` separated) loses its final extension;
 * case and inner spaces are kept. An empty path or a segment with no stem
 * yields an empty name, never an invented one.
 */
export function pathStemDefault(rawPath: string): string {
  const trimmed = rawPath.trim();
  if (trimmed.length === 0) return '';
  const normalized = trimmed.replace(/\\/g, '/');
  const segment = normalized.slice(normalized.lastIndexOf('/') + 1);
  const dot = segment.lastIndexOf('.');
  const stem = dot > 0 ? segment.slice(0, dot) : segment;
  return stem.trim();
}

/** The trimmed name and path that the host will store, or `null` when refused. */
export function normalizeAttachName(rawName: string): string | null {
  return attachNameRefusalKey(rawName) === null ? rawName.trim() : null;
}

export function normalizeAttachPath(rawPath: string): string | null {
  return attachPathRefusalKey(rawPath) === null ? rawPath.trim() : null;
}

/**
 * `-XREF ATTACH "<name>" "<path>" ...`, or `null` when any field is refused.
 *
 * The name and path are always quoted and keep their letter case and inner
 * spaces (outer whitespace is trimmed like the host token parser). The command
 * uses the host's canonical option order and omits values equal to the host
 * defaults: `OVERLAY` only for an overlay (attachment is the host default),
 * `SCALE` only when the scales differ from 1 (`SCALE s` when all three axes are
 * equal, `SCALE sx sy sz` when they differ), `ROTATE` only when it differs
 * from 0, and `INSERT x y` / `INSERT x y z` only when a coordinate differs
 * from 0. Typed numeric spellings are forwarded unchanged.
 */
export function attachXrefCommand(input: XrefAttachInput): string | null {
  if (firstAttachInputRefusal(input) !== null) return null;
  const name = normalizeAttachName(input.name);
  const path = normalizeAttachPath(input.path);
  if (name === null || path === null) return null;
  const quotedName = quoteXrefName(name);
  if (quotedName === null) return null;
  const parts = [`-XREF ATTACH ${quotedName} "${path}"`];
  if (input.overlay) parts.push('OVERLAY');
  const scaleTexts = [input.scaleX, input.scaleY, input.scaleZ].map(value => value.trim());
  const [scaleX, scaleY, scaleZ] = scaleTexts.map(value => Number(value));
  if (scaleX === scaleY && scaleY === scaleZ) {
    if (scaleX !== 1) parts.push(`SCALE ${scaleTexts[0]}`);
  } else {
    parts.push(`SCALE ${scaleTexts[0]} ${scaleTexts[1]} ${scaleTexts[2]}`);
  }
  const rotation = input.rotation.trim();
  if (Number(rotation) !== 0) parts.push(`ROTATE ${rotation}`);
  const insertX = input.insertX.trim();
  const insertY = input.insertY.trim();
  const insertZ = input.insertZ.trim();
  if (Number(insertX) !== 0 || Number(insertY) !== 0 || Number(insertZ) !== 0) {
    parts.push(Number(insertZ) !== 0
      ? `INSERT ${insertX} ${insertY} ${insertZ}`
      : `INSERT ${insertX} ${insertY}`);
  }
  parts.push(`PATHTYPE ${PATH_TYPE_TOKENS[input.pathType]}`);
  return parts.join(' ');
}

const PATH_TYPE_TOKENS: Readonly<Record<XrefPathType, string>> = Object.freeze({
  full: 'FULL',
  relative: 'RELATIVE',
  none: 'NONE',
});

/**
 * Whether the action is offered at all: an open drawing and no busy command.
 *
 * The dialog validates fields and the host judges names, paths, duplicate
 * names, scale range and every semantic refusal in its own words.
 */
export function xrefAttachRefusalKey(options: {
  readonly documentOpen: boolean;
  readonly busy?: boolean;
}): AttachRefusalKey | null {
  if (!options.documentOpen) return 'references.attach.refusal.no_document';
  if (options.busy === true) return 'references.attach.refusal.busy';
  return null;
}

/** A refusal the dialog can render: host words verbatim, or a catalog key. */
export type AttachFailure = XrefActionFailure;

/**
 * What the host showed when the submit started, plus the names that already
 * existed so success can require a genuinely NEW row.
 */
export interface AttachBaseline extends XrefActionBaseline {
  readonly existingNames: readonly string[];
}

/** What the next host update means for one in-flight attach. */
export type AttachTransition = XrefActionTransition;

function hasName(names: readonly string[], name: string): boolean {
  const lowered = name.toLowerCase();
  return names.some(existing => existing.toLowerCase() === lowered);
}

/**
 * Decide the next state from one fresh host snapshot/command answer.
 *
 * Success needs this command's accepted answer, a fresh host snapshot, and a
 * new host row with the expected trimmed name and status `loaded`. Requiring
 * the accepted answer and a fresh snapshot keeps pre-submit rows (including an
 * existing row with the same name, which the host would refuse) from matching
 * against themselves. A host-side refusal is reported with the host's own
 * words; while neither success nor refusal is visible the caller keeps waiting
 * instead of guessing.
 */
export function xrefAttachTransition(input: {
  readonly targetName: string;
  readonly baseline: AttachBaseline;
  readonly status: Partial<CadStatus> | null | undefined;
  readonly commandResult: CadCommandResult | null;
}): AttachTransition {
  return xrefActionTransition({
    targetName: input.targetName,
    baseline: input.baseline,
    status: input.status,
    commandResult: input.commandResult,
    requireFreshStatus: true,
    requireAccepted: true,
    succeeded: rows => !hasName(input.baseline.existingNames, input.targetName)
      && rows.some(row => row.name === input.targetName
        && (row.status === 'loaded'
          || (row.status === 'unloaded' && row.reasonCode === 'xref.path_type_none'))),
  });
}

/** The baseline names from a host status (all rows, nested included). */
export function attachExistingNames(status: Partial<CadStatus> | null | undefined): readonly string[] {
  return referenceRows(status).map(row => row.name);
}
