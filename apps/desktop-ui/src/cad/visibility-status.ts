// Split out of `dynamic-input.ts` (piece 2) to keep both files within the 500-line gate.
import type { CadStatus } from './cad-status-shape.ts';
import type { CadDynDelta, CadDynFieldKind, CadDynLock } from './cad-status-shape.ts';
import type { DynField, DynFieldKind, DynFieldState } from './dyn-field.ts';
import { formatAngle, formatLength } from './units-format.ts';
import type { UnitsFormat } from './units-format.ts';


export interface DynamicInputVisibility {
  /** Whether the near-cursor prompt text is shown (`DYNPROMPT` while mode 1/2/3). */
  readonly prompt: boolean;
  /** Whether pointer input is on (`DYNMODE` bit 1): the live coordinate/tooltip. */
  readonly coordinates: boolean;
  /** Whether dimensional input is on (`DYNMODE` bit 2): distance/angle fields. */
  readonly dimensional: boolean;
}

const DEFAULT_DYN_MODE = 3;

/**
 * The status's real `DYNMODE`, resolved to the closed 0..=3 set.
 *
 * A negative value is the official "off, remembered" form: dynamic input is not
 * shown, so it resolves to `0` (off), not to the default-on mode. Other
 * out-of-range values fall back to the documented default `3`.
 */
export function statusDynMode(status: Pick<CadStatus, 'dynMode'> | null | undefined): number {
  const mode = status?.dynMode;
  if (typeof mode !== 'number' || !Number.isInteger(mode)) return DEFAULT_DYN_MODE;
  if (mode < 0) return 0;
  return mode <= 3 ? mode : DEFAULT_DYN_MODE;
}

/** Whether the persisted `DYNPROMPT` switch is on (default on). */
export function statusDynamicPrompt(
  status: Pick<CadStatus, 'dynamicPrompt'> | null | undefined,
): boolean {
  return status?.dynamicPrompt !== false;
}

/** Resolve the halves from the host status. */
export function dynamicInputVisibility(
  status: Pick<CadStatus, 'dynMode' | 'dynamicPrompt'> | null | undefined,
): DynamicInputVisibility {
  const mode = statusDynMode(status);
  return {
    prompt: statusDynamicPrompt(status) && mode !== 0,
    coordinates: (mode & 1) !== 0,
    dimensional: (mode & 2) !== 0,
  };
}

/** The documented `DYNPIVIS` value: `0` typing-only, `1` automatic at a point prompt, `2` always. */
export function statusDynPiVis(
  status: Pick<CadStatus, 'dynPiVis'> | null | undefined,
): 0 | 1 | 2 {
  const value = status?.dynPiVis;
  return value === 0 || value === 2 ? value : 1;
}

/** The documented `DYNPICOORDS` value: `0` relative, `1` absolute. */
export function statusDynPiCoords(
  status: Pick<CadStatus, 'dynPiCoords'> | null | undefined,
): 0 | 1 {
  return status?.dynPiCoords === 1 ? 1 : 0;
}

/** The documented `DYNPIFORMAT` value: `0` polar, `1` Cartesian. */
export function statusDynPiFormat(
  status: Pick<CadStatus, 'dynPiFormat'> | null | undefined,
): 0 | 1 {
  return status?.dynPiFormat === 1 ? 1 : 0;
}

/**
 * How pointer input is formatted for a second or next point.
 *
 * `DYNPICOORDS=1` selects absolute coordinates (which take precedence over the
 * polar/Cartesian choice: this build has no absolute-polar entry lane, so an
 * absolute readout is Cartesian). With relative coordinates, `DYNPIFORMAT=0`
 * (the documented default) shows the host's distance/angle delta and `1` keeps
 * the per-axis Cartesian pair. The setting applies only to a second or next
 * point; the first point is always the host's absolute readout.
 */
export type DynPointerFormat = 'relative-polar' | 'relative-cartesian' | 'absolute';

/** Resolve the pointer-input format from the status's `DYNPICOORDS`/`DYNPIFORMAT`. */
export function dynPointerFormat(
  status: Pick<CadStatus, 'dynPiCoords' | 'dynPiFormat'> | null | undefined,
): DynPointerFormat {
  if (statusDynPiCoords(status) === 1) return 'absolute';
  return statusDynPiFormat(status) === 1 ? 'relative-cartesian' : 'relative-polar';
}

/** Inputs for `DYNPIVIS` visibility: whether a tool prompt is active and the user is typing. */
export interface DynPointerInputContext {
  /** Whether the host reports an active tool capture (a prompt is live). */
  readonly activeTool: boolean;
  /** Whether the user has started typing at the prompt (command-line draft or field text). */
  readonly typing: boolean;
}

/**
 * Whether pointer input is displayed right now (`DYNPIVIS`, plus the pointer half
 * of `DYNMODE`).
 *
 * * `2` always: even with no active prompt;
 * * `1` (default): automatically while a tool prompt is active;
 * * `0`: only while typing at an active point prompt.
 */
export function dynPointerInputVisible(
  status: Pick<CadStatus, 'dynMode' | 'dynPiVis'> | null | undefined,
  context: DynPointerInputContext,
): boolean {
  if (!dynPointerInputEnabled(status)) return false;
  const visibility = statusDynPiVis(status);
  if (visibility === 2) return true;
  if (visibility === 0) return context.activeTool && context.typing;
  return context.activeTool;
}

/** Whether the pointer-input half (`DYNMODE` bit `1`) is on. */
export function dynPointerInputEnabled(
  status: Pick<CadStatus, 'dynMode'> | null | undefined,
): boolean {
  return (statusDynMode(status) & 1) !== 0;
}

/** Whether the dimensional-input half (`DYNMODE` bit `2`) is on. */
export function dynDimensionalInputEnabled(
  status: Pick<CadStatus, 'dynMode'> | null | undefined,
): boolean {
  return (statusDynMode(status) & 2) !== 0;
}

/**
 * Whether the host-projected value fields belong to an input half that is on.
 *
 * Dimensional fields (`distance`/`angle`) belong to dimensional input (bit 2);
 * the pointer-input pair (`x`/`y`) belongs to pointer input (bit 1). A mode-`3`
 * status has both on, so the host's context choice (dimensional when available,
 * pointer otherwise) is shown unchanged.
 */
export function dynInputFieldsEnabled(
  status: Pick<CadStatus, 'dynMode'> | null | undefined,
  fields: readonly CadDynFieldKind[],
): boolean {
  const mode = statusDynMode(status);
  if (mode === 0) return false;
  const dimensional = fields.some(kind => kind === 'distance' || kind === 'angle');
  return dimensional ? (mode & 2) !== 0 : (mode & 1) !== 0;
}

/**
 * The field machine's view of the host's dynamic-input projection, or `null`.
 *
 * `null` means "no field entry is pending": the host omitted the block (no
 * drawing capture, or a host that predates it). Every field is the host's own
 * answer — the chrome neither derives a field set nor a base point.
 */
export interface DynFieldProjection {
  /** The fields the pending step accepts, in the host's cycle order. */
  readonly fields: readonly CadDynFieldKind[];
  /** Whether the pending step takes an entity pick only. */
  readonly pickOnly: boolean;
  /** Whether a relative base point is reported (a direct distance is possible). */
  readonly hasBase: boolean;
}

/** Read the host's projection, or `null` when it reported none. */
export function dynFieldProjection(
  status: Pick<CadStatus, 'dynamicInput'> | null | undefined,
): DynFieldProjection | null {
  const block = status?.dynamicInput;
  if (block == null) return null;
  return {
    fields: Array.isArray(block.fields) ? block.fields : [],
    pickOnly: block.pickOnly === true,
    hasBase: block.base != null,
  };
}

/**
 * The stable signature of one pending field entry.
 *
 * The field machine is restarted when this changes (a new step, a different field
 * set, or a switch to/from a pick step) and kept while it holds, so a lock or a
 * half-typed value survives a status poll that only moved the cursor.
 */
export function dynFieldSignature(projection: DynFieldProjection | null): string {
  if (projection === null) return '';
  return `${projection.fields.join(',')}|${projection.pickOnly ? 'pick' : 'value'}`;
}

/** One field the **host** reports as locked (`cad_status.dynamicInput.locked`). */
export interface DynFieldHostLock {
  readonly field: DynFieldKind;
  readonly value: number;
}

/**
 * The host's confirmed dynamic-input locks, or `[]` when it reported none.
 *
 * This is the only source of the padlock: an older host omits `locked`, and a
 * lock the host refused (or has not applied yet) simply is not in the returned
 * list. The reader tolerates a raw/unvalidated payload (strict validation is the
 * status parser's job) but never invents an entry from the local field machine.
 */
export function dynFieldHostLocks(
  status: Pick<CadStatus, 'dynamicInput'> | null | undefined,
): readonly DynFieldHostLock[] {
  const block = status?.dynamicInput;
  if (block == null || !Array.isArray(block.locked)) return [];
  const locks: DynFieldHostLock[] = [];
  const seen = new Set<DynFieldKind>();
  for (const entry of block.locked as readonly CadDynLock[]) {
    if (entry == null || typeof entry !== 'object') continue;
    const field = entry.field;
    if (field !== 'x' && field !== 'y' && field !== 'distance' && field !== 'angle') continue;
    if (typeof entry.value !== 'number' || !Number.isFinite(entry.value)) continue;
    if (seen.has(field)) continue;
    seen.add(field);
    locks.push(Object.freeze({ field, value: entry.value }));
  }
  return locks;
}

// ---------------------------------------------------------------------------
// The overlay's read-only field rows
// ---------------------------------------------------------------------------
//
// The near-cursor overlay draws the host's field set as **display-only** boxes.
// It never creates a DOM input element: `.native-input` is contractually childless
// (it owns the pointer, the IME and paste), and key ownership stays with
// `dynFieldOwnsKey` in the command line. So one row is a label plus a value the
// chrome already has — and every value must come from a real source:
//
//   * `draft`/`lock` — the field machine's own local entry (the command line's
//     mirror), once that entry is published to the shared store below;
//   * `host-cursor` — the host's own formatted planar readout for an **absolute**
//     point entry (`base` absent), split per ordinate; the chrome derives no
//     coordinate of its own. `hasBase` is the same switch the typed grammar uses
//     (`toolInputFor`: a bare pair is absolute before the first point and
//     relative after it), so the boxes and the accepted entry always agree;
//   * `host-delta` — the host's live offset from the base (`delta`), which is the
//     only per-field number a relative step projects;
//   * `none` — no value for this row. That is the honest answer for the axes of a
//     **relative** point entry: the host reports the from-base offset as distance
//     and angle only, and the chrome must not re-derive the pair (the delta is
//     measured on the snapped input cursor, not on `cursorWorld`, so a local
//     subtraction would disagree with the host).

/** The catalog key of one field row's label. */
const DYN_FIELD_LABEL_KEYS: Readonly<Record<DynFieldKind, string>> = Object.freeze({
  x: 'overlay.dyn_field_x',
  y: 'overlay.dyn_field_y',
  distance: 'overlay.dyn_field_distance',
  // The polar partner of a distance entry: the host's live offset direction.
  angle: 'overlay.dyn_field_angle',
});

/** The catalog key naming one field row. */
export function dynFieldLabelKey(kind: DynFieldKind): string {
  return DYN_FIELD_LABEL_KEYS[kind];
}

/** Where one row's value really came from. */
export type DynFieldRowSource =
  | 'draft'
  | 'lock'
  | 'host-cursor'
  | 'host-delta'
  | 'host-lock'
  | 'none';

/** One display-only field box of the near-cursor overlay. */
export interface DynFieldRow {
  /** The field this row names (`angle` only when the polar/dimensional form has one). */
  readonly kind: DynFieldKind;
  /** The i18n key of the row's label. */
  readonly labelKey: string;
  /** The value text, or `''` when the host projects no number for this field. */
  readonly value: string;
  /** Whether the field machine's focus is on this row. */
  readonly focused: boolean;
  /** Whether the **host** reports this row's field locked (the padlock icon). */
  readonly locked: boolean;
  /** Whether the row paints the entry-error state. */
  readonly invalid: boolean;
  /** The real source of `value` (never a chrome-computed number). */
  readonly source: DynFieldRowSource;
  /**
   * Whether this row's axis is a from-base offset the host projects only as
   * distance and angle (so an empty `value` is the honest readout).
   */
  readonly relative: boolean;
}

/** The inputs one overlay row set is resolved from (all values real). */
export interface DynFieldRowInput {
  /** The host's field projection, or `null` when it reported none. */
  readonly projection: DynFieldProjection | null;
  /** The local machine entry for this very step, or `null` (see the store). */
  readonly entry: DynFieldState | null;
  /** The host's live offset from its base point, or `null`. */
  readonly delta: CadDynDelta | null;
  /** The document's stored `UNITS` format (the readout's own formatter). */
  readonly units: UnitsFormat;
  /** The host's already-formatted planar readout (`x, y[, z]`, or a placeholder). */
  readonly ordinateText: string;
  /**
   * The host's confirmed locks (`dynFieldHostLocks(status)`). The padlock is
   * painted only for a field listed here; omitted/empty means "no host lock
   * reported" (an older host or a lock not yet applied), never a local guess.
   */
  readonly hostLocked?: readonly DynFieldHostLock[];
  /**
   * The second/next-point format (`DYNPICOORDS`/`DYNPIFORMAT`). Omitted keeps
   * the historical relative-Cartesian readout; the overlay passes
   * `dynPointerFormat(status)`.
   */
  readonly format?: DynPointerFormat;
}

const NO_ROWS: readonly DynFieldRow[] = Object.freeze([]);
const NO_HOST_LOCKS: readonly DynFieldHostLock[] = Object.freeze([]);

/** The em dash the coordinate formatter uses for "no reliable coordinate". */
const PLACEHOLDER_GLYPH = '\u2014';

/**
 * The host's formatted planar readout split into its two ordinates, or `null`.
 *
 * `formatWorldCursor` is the only producer of this text and it joins the
 * ordinates with `', '`, so the split is exact — and no stored `UNITS` format
 * (`architectural`, `fractional`, `engineering`, `scientific`) emits that pair
 * inside a single ordinate. The placeholder (`—, —`) and any unknown shape
 * return `null` instead of a guessed number.
 */
export function dynOrdinateText(text: string): { readonly x: string; readonly y: string } | null {
  const trimmed = text.trim();
  if (trimmed === '' || trimmed.includes(PLACEHOLDER_GLYPH)) return null;
  const parts = trimmed.split(', ');
  if (parts.length < 2 || parts.length > 3) return null;
  const [x, y] = parts;
  if (x === '' || y === '') return null;
  return Object.freeze({ x, y });
}

/** Whether one machine entry still belongs to the projected field set. */
function entryMatchesProjection(
  fields: readonly CadDynFieldKind[],
  entry: DynFieldState,
): boolean {
  const kinds = entry.fields.map(field => field.kind);
  if (kinds.length === fields.length && kinds.every((kind, at) => kind === fields[at])) return true;
  // `<` turns a Cartesian pair into the polar form (`distance`, `angle`).
  return fields.length === 2
    && fields[0] === 'x'
    && fields[1] === 'y'
    && kinds.length === 2
    && kinds[0] === 'distance'
    && kinds[1] === 'angle';
}

/** One row read from the machine's local entry (draft text or committed lock). */
function entryRow(
  field: DynField,
  at: number,
  entry: DynFieldState,
  units: UnitsFormat,
  hostLocked: readonly DynFieldHostLock[],
): DynFieldRow {
  const committed = field.locked;
  // A locked field shows what `Tab` committed; the draft text it was typed from
  // is kept by the machine and wins while it is still there.
  const committedText = committed === null ? '' : formatLength(committed, units) ?? '';
  return Object.freeze({
    kind: field.kind,
    labelKey: dynFieldLabelKey(field.kind),
    value: field.text !== '' ? field.text : committedText,
    focused: at === entry.focus,
    locked: hostLocked.some(lock => lock.field === field.kind),
    invalid: field.invalid,
    source: committed === null ? 'draft' : 'lock',
    relative: entry.polar && field.kind === 'angle',
  });
}

/** The rows of one local entry, in the machine's own order. */
function entryRows(
  entry: DynFieldState,
  units: UnitsFormat,
  hostLocked: readonly DynFieldHostLock[],
): readonly DynFieldRow[] {
  return entry.fields.map((field, at) => entryRow(field, at, entry, units, hostLocked));
}

/** One row read from the host's own projection (no local entry yet). */
function hostRow(
  kind: CadDynFieldKind,
  input: DynFieldRowInput,
  ordinates: { readonly x: string; readonly y: string } | null,
  absolute: boolean,
): DynFieldRow {
  const base: Pick<DynFieldRow, 'kind' | 'labelKey' | 'focused' | 'locked' | 'invalid'> = {
    kind,
    labelKey: dynFieldLabelKey(kind),
    focused: false,
    locked: false,
    invalid: false,
  };
  const hostLock = input.hostLocked?.find(lock => lock.field === kind);
  if (hostLock !== undefined) {
    const value = kind === 'angle'
      ? formatAngle(hostLock.value, input.units) ?? ''
      : formatLength(hostLock.value, input.units) ?? '';
    const relative = kind === 'angle'
      || ((kind === 'x' || kind === 'y') && input.projection?.hasBase === true && !absolute);
    return Object.freeze({
      ...base,
      locked: true,
      value,
      source: 'host-lock',
      relative,
    });
  }
  if (kind === 'distance') {
    const delta = input.delta;
    return Object.freeze({
      ...base,
      value: delta === null ? '' : formatLength(delta.distance, input.units) ?? '',
      source: delta === null ? 'none' : 'host-delta',
      relative: delta !== null,
    });
  }
  if (kind === 'angle') {
    const delta = input.delta;
    return Object.freeze({
      ...base,
      value: delta === null ? '' : formatAngle(delta.angleDegrees, input.units) ?? '',
      source: delta === null ? 'none' : 'host-delta',
      relative: delta !== null,
    });
  }
  const hasBase = input.projection?.hasBase === true;
  if (hasBase && !absolute) {
    // A relative pair: the host reports distance/angle, never the per-axis pair.
    return Object.freeze({ ...base, value: '', source: 'none', relative: true });
  }
  if (ordinates === null) {
    return Object.freeze({ ...base, value: '', source: 'none', relative: false });
  }
  return Object.freeze({
    ...base,
    value: kind === 'x' ? ordinates.x : ordinates.y,
    source: 'host-cursor',
    relative: false,
  });
}
export { DEFAULT_DYN_MODE, DYN_FIELD_LABEL_KEYS, NO_HOST_LOCKS, NO_ROWS, PLACEHOLDER_GLYPH, entryMatchesProjection, entryRow, entryRows, hostRow };
