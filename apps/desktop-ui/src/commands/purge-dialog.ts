// Purge dialog model (pure data + helpers, no React/DOM).
//
// The host's PURGE command (`crates/cad-app/src/app_drawing/purge_named.rs`)
// clears eight unused named-object categories: Blocks, Dimension styles,
// Groups, Layers, Linetypes, Materials, Multileader styles and Text styles.
// Only an **empty** group is unused; a group that still holds members is
// refused (`group.in_use`). Bare `PURGE` is a chrome-local selector that opens
// this dialog; the typed
// `PURGE <KIND> [<name>...]` command line stays the host's
// (`ARGUMENT_COMMANDS.PURGE`: `LAYER|BLOCK|STYLE|LINETYPE|DIMSTYLE|MLEADERSTYLE|
// MATERIAL|GROUP`, optionally followed by quoted object names).
//
// The dialog reads the host's real candidates through the `cad_purge_candidates`
// host read: each row carries its exact stored name, whether the host can remove
// it now and the stable refusal code when it cannot. Checking items submits
// `PURGE <KIND> <name>...` lines (one per category with checked items), never a
// bare `PURGE`, so a submit can never reopen the dialog by accident. The seven
// other dialog types, Options and Purge Unnamed Objects are not modelled by this
// host and stay explicit disabled placeholders; the host remains the authority
// for what is unused and for every refusal.
import type { Invoke } from '../host/invoke.ts';

/** The two dialog views, in tab order. */
export type PurgeTabId = 'purgeable' | 'nonPurgeable';

/** One view tab. */
export interface PurgeTab {
  readonly id: PurgeTabId;
  readonly labelKey: string;
}

/** The tab order: Purgeable Items, then Find Non-Purgeable Items. */
export const PURGE_TABS: readonly PurgeTab[] = Object.freeze([
  Object.freeze({ id: 'purgeable', labelKey: 'purge.tab.purgeable' }),
  Object.freeze({ id: 'nonPurgeable', labelKey: 'purge.tab.non_purgeable' }),
]);

/**
 * The host's per-category PURGE argument for the eight modelled named-object
 * types.
 */
export type PurgeKind =
  | 'BLOCK'
  | 'DIMSTYLE'
  | 'GROUP'
  | 'LAYER'
  | 'LINETYPE'
  | 'MATERIAL'
  | 'MLEADERSTYLE'
  | 'STYLE';

/** The lower-case category spelling of the `cad_purge_candidates` wire rows. */
export type PurgeCandidateKind =
  | 'block'
  | 'dimstyle'
  | 'group'
  | 'layer'
  | 'linetype'
  | 'material'
  | 'mleaderstyle'
  | 'style';

/** One object-type row of the `Named Items Not Used` tree. */
export interface PurgeTypeRow {
  /** Stable row id (also the React key). */
  readonly key: string;
  /** Catalog key naming the row (scanned by the i18n checker). */
  readonly labelKey: string;
  /** The host PURGE argument this row submits, or `null` when unmodelled. */
  readonly kind: PurgeKind | null;
  /** The candidate-read category for a modelled row, or `null` when unmodelled. */
  readonly candidateKind: PurgeCandidateKind | null;
  readonly status: 'modeled' | 'unmodeled';
}

/**
 * The dialog tree order (fifteen types).
 *
 * Eight rows are modelled and checkable: Blocks (`PURGE BLOCK`), Dimension
 * styles (`PURGE DIMSTYLE`), Groups (`PURGE GROUP`, empty groups only), Layers
 * (`PURGE LAYER`), Linetypes (`PURGE LINETYPE`), Materials (`PURGE MATERIAL`),
 * Multileader styles (`PURGE MLEADERSTYLE`) and Text styles (`PURGE STYLE`).
 * The other seven keep the order as disabled placeholders: the host has no
 * purge path for them (named layer states and multiline styles are
 * session-owned header blocks with no validated delete/undo lane).
 */
export const PURGE_TYPE_ROWS: readonly PurgeTypeRow[] = Object.freeze([
  Object.freeze({ key: 'blocks', labelKey: 'purge.type.blocks', kind: 'BLOCK', candidateKind: 'block', status: 'modeled' }),
  Object.freeze({ key: 'detail_view_style', labelKey: 'purge.type.detail_view_style', kind: null, candidateKind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'dimension_styles', labelKey: 'purge.type.dimension_styles', kind: 'DIMSTYLE', candidateKind: 'dimstyle', status: 'modeled' }),
  Object.freeze({ key: 'groups', labelKey: 'purge.type.groups', kind: 'GROUP', candidateKind: 'group', status: 'modeled' }),
  Object.freeze({ key: 'layers', labelKey: 'purge.type.layers', kind: 'LAYER', candidateKind: 'layer', status: 'modeled' }),
  Object.freeze({ key: 'linetypes', labelKey: 'purge.type.linetypes', kind: 'LINETYPE', candidateKind: 'linetype', status: 'modeled' }),
  Object.freeze({ key: 'materials', labelKey: 'purge.type.materials', kind: 'MATERIAL', candidateKind: 'material', status: 'modeled' }),
  Object.freeze({ key: 'mline_styles', labelKey: 'purge.type.mline_styles', kind: null, candidateKind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'multileader_styles', labelKey: 'purge.type.multileader_styles', kind: 'MLEADERSTYLE', candidateKind: 'mleaderstyle', status: 'modeled' }),
  Object.freeze({ key: 'plot_styles', labelKey: 'purge.type.plot_styles', kind: null, candidateKind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'section_view_style', labelKey: 'purge.type.section_view_style', kind: null, candidateKind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'shapes', labelKey: 'purge.type.shapes', kind: null, candidateKind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'table_styles', labelKey: 'purge.type.table_styles', kind: null, candidateKind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'text_styles', labelKey: 'purge.type.text_styles', kind: 'STYLE', candidateKind: 'style', status: 'modeled' }),
  Object.freeze({ key: 'visual_styles', labelKey: 'purge.type.visual_styles', kind: null, candidateKind: null, status: 'unmodeled' }),
]);

/** The modelled rows only, in tree order. */
export const PURGE_MODELED_ROWS: readonly PurgeTypeRow[] = Object.freeze(
  PURGE_TYPE_ROWS.filter(row => row.kind !== null),
);

/** The eight modelled categories, in tree order. */
export const PURGE_MODELED_KINDS: readonly PurgeKind[] = Object.freeze(
  PURGE_MODELED_ROWS.map(row => row.kind as PurgeKind),
);

/** One disabled placeholder checkbox row (Options / Purge Unnamed Objects). */
export interface PurgePendingRow {
  readonly key: string;
  readonly labelKey: string;
}

/** The `Options` group, both unmodelled. */
export const PURGE_OPTIONS_ROWS: readonly PurgePendingRow[] = Object.freeze([
  Object.freeze({ key: 'confirm_each', labelKey: 'purge.options.confirm_each' }),
  Object.freeze({ key: 'nested', labelKey: 'purge.options.nested' }),
]);

/** The `Purge Unnamed Objects` group, all three unmodelled. */
export const PURGE_UNNAMED_ROWS: readonly PurgePendingRow[] = Object.freeze([
  Object.freeze({ key: 'zero_length', labelKey: 'purge.unnamed.zero_length' }),
  Object.freeze({ key: 'empty_text', labelKey: 'purge.unnamed.empty_text' }),
  Object.freeze({ key: 'orphaned', labelKey: 'purge.unnamed.orphaned' }),
]);

/**
 * Whether typed text is the bare `PURGE` dialog selector.
 *
 * Strict whole-token match (trim + upper-case): `PURGE LAYER` and
 * `PURGE LAYER "name"` stay the host's typed-argument command, and near names
 * (`PURGEAECDATA`, `-PURGE`) are not intercepted here.
 */
export function isPurgeDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'PURGE';
}

// ---------------------------------------------------------------------------
// The host candidate read (`cad_purge_candidates` / `kind: "purgeCandidates"`)
// ---------------------------------------------------------------------------

/** The request-carrying host read for the real purge candidates. */
export const PURGE_CANDIDATES_COMMAND = 'cad_purge_candidates';

/** One real named-object candidate reported by the host. */
export interface PurgeCandidate {
  readonly kind: PurgeCandidateKind;
  readonly name: string;
  readonly purgeable: boolean;
  readonly reason: string | null;
}

/** One normalised `cad_purge_candidates` answer. */
export interface PurgeCandidatesAnswer {
  readonly revision: number;
  readonly candidates: readonly PurgeCandidate[];
}

const CANDIDATE_KINDS: readonly PurgeCandidateKind[] = Object.freeze([
  'block', 'dimstyle', 'group', 'layer', 'linetype', 'material', 'mleaderstyle', 'style',
]);

function isCandidateKind(value: unknown): value is PurgeCandidateKind {
  return typeof value === 'string' && (CANDIDATE_KINDS as readonly string[]).includes(value);
}

/** The React/selection key of one candidate row. */
export function purgeCandidateKey(kind: PurgeCandidateKind, name: string): string {
  return `${kind}\u0000${name}`;
}

/** Normalise one `cad_purge_candidates` answer; malformed rows are dropped. */
export function parsePurgeCandidatesAnswer(answer: unknown): PurgeCandidatesAnswer {
  const source = answer as { revision?: unknown; candidates?: unknown } | null | undefined;
  const rawRevision = source?.revision;
  const revision = typeof rawRevision === 'number'
    && Number.isSafeInteger(rawRevision) && rawRevision >= 0
    ? rawRevision
    : 0;
  const candidates: PurgeCandidate[] = [];
  const seen = new Set<string>();
  const rawRows = Array.isArray(source?.candidates) ? source.candidates : [];
  for (const raw of rawRows) {
    const item = raw as {
      kind?: unknown;
      name?: unknown;
      purgeable?: unknown;
      reason?: unknown;
    } | null | undefined;
    if (item === null || item === undefined) continue;
    if (!isCandidateKind(item.kind)) continue;
    if (typeof item.name !== 'string' || item.name.length === 0) continue;
    const key = purgeCandidateKey(item.kind, item.name);
    if (seen.has(key)) continue;
    seen.add(key);
    const reason = typeof item.reason === 'string' && item.reason.trim().length > 0
      ? item.reason
      : null;
    candidates.push({
      kind: item.kind,
      name: item.name,
      purgeable: item.purgeable === true,
      reason,
    });
  }
  return { revision, candidates };
}

/** Read `cad_purge_candidates`; a refusal is thrown with the host's verbatim reason. */
export async function readPurgeCandidates(invoke: Invoke): Promise<PurgeCandidatesAnswer> {
  return parsePurgeCandidatesAnswer(await invoke(PURGE_CANDIDATES_COMMAND));
}

/** Every purgeable candidate, in the host's stable order. */
export function purgeableCandidates(
  candidates: readonly PurgeCandidate[],
): readonly PurgeCandidate[] {
  return candidates.filter(candidate => candidate.purgeable);
}

/** Every non-purgeable candidate (the `Find Non-Purgeable Items` view). */
export function nonPurgeableCandidates(
  candidates: readonly PurgeCandidate[],
): readonly PurgeCandidate[] {
  return candidates.filter(candidate => !candidate.purgeable);
}

/** The purgeable candidates of one modelled category. */
export function purgeKindCandidates(
  candidates: readonly PurgeCandidate[],
  kind: PurgeCandidateKind,
): readonly PurgeCandidate[] {
  return candidates.filter(candidate => candidate.kind === kind && candidate.purgeable);
}

/** The selection keys of every purgeable candidate (Check All). */
export function purgeSelectionKeys(candidates: readonly PurgeCandidate[]): string[] {
  return purgeableCandidates(candidates).map(candidate => purgeCandidateKey(candidate.kind, candidate.name));
}

/** The candidate kind for each modelled `PurgeKind` argument. */
export const PURGE_CANDIDATE_BY_KIND: Readonly<Record<PurgeKind, PurgeCandidateKind>> = Object.freeze({
  BLOCK: 'block',
  DIMSTYLE: 'dimstyle',
  GROUP: 'group',
  LAYER: 'layer',
  LINETYPE: 'linetype',
  MATERIAL: 'material',
  MLEADERSTYLE: 'mleaderstyle',
  STYLE: 'style',
});

/** The `PurgeKind` argument for each candidate kind. */
export const PURGE_KIND_BY_CANDIDATE: Readonly<Record<PurgeCandidateKind, PurgeKind>> = Object.freeze({
  block: 'BLOCK',
  dimstyle: 'DIMSTYLE',
  group: 'GROUP',
  layer: 'LAYER',
  linetype: 'LINETYPE',
  material: 'MATERIAL',
  mleaderstyle: 'MLEADERSTYLE',
  style: 'STYLE',
});

// ---------------------------------------------------------------------------
// Selection and command building
// ---------------------------------------------------------------------------

function checkedSet(
  checked: ReadonlySet<string> | readonly string[] | null | undefined,
): Set<string> {
  return new Set<string>(checked ?? []);
}

/** The checked purgeable candidates, in candidate order. */
export function purgeCheckedItems(
  candidates: readonly PurgeCandidate[],
  checked: ReadonlySet<string> | readonly string[] | null | undefined,
): readonly PurgeCandidate[] {
  const selected = checkedSet(checked);
  return purgeableCandidates(candidates)
    .filter(candidate => selected.has(purgeCandidateKey(candidate.kind, candidate.name)));
}

/** How many purgeable candidates are checked. */
export function purgeCheckedCount(
  candidates: readonly PurgeCandidate[],
  checked: ReadonlySet<string> | readonly string[] | null | undefined,
): number {
  return purgeCheckedItems(candidates, checked).length;
}

/**
 * One name token in the `PURGE <KIND> <name>...` grammar: the stored name,
 * double-quoted when it contains whitespace, `null` when it cannot be carried
 * by the command line (empty/whitespace-only, a control character or a double
 * quote).
 */
export function purgeNameToken(name: unknown): string | null {
  if (typeof name !== 'string') return null;
  if (name.trim().length === 0) return null;
  if (/[\u0000-\u001f\u007f]/.test(name)) return null;
  if (name.includes('"')) return null;
  return /\s/.test(name) ? `"${name}"` : name;
}

/**
 * The exact per-category command lines for the checked candidate items, in tree
 * order. One line per category with at least one checked item:
 * `PURGE LAYER "My Layer" DOORS`. Never the bare `PURGE`. `null` means a checked
 * name cannot be represented in the typed grammar (the dialog disables submit
 * instead of silently dropping it); empty selection yields `[]`.
 */
export function purgeCheckedCommands(
  candidates: readonly PurgeCandidate[],
  checked: ReadonlySet<string> | readonly string[] | null | undefined,
): string[] | null {
  const items = purgeCheckedItems(candidates, checked);
  const lines: string[] = [];
  for (const kind of PURGE_MODELED_KINDS) {
    const tokens: string[] = [];
    for (const item of items) {
      if (PURGE_KIND_BY_CANDIDATE[item.kind] !== kind) continue;
      const token = purgeNameToken(item.name);
      if (token === null) return null;
      tokens.push(token);
    }
    if (tokens.length > 0) lines.push(`PURGE ${kind} ${tokens.join(' ')}`);
  }
  return lines;
}

/**
 * The lines `Purge All` submits (tree order). Deliberately never the bare
 * `PURGE`: that is the chrome-local dialog selector and would reopen this
 * dialog instead of cleaning anything.
 */
export function purgeAllCommands(): string[] {
  return PURGE_MODELED_KINDS.map(kind => `PURGE ${kind}`);
}

/** The root `All items` checkbox state: none, some (indeterminate), or all. */
export function purgeRootCheckState(
  candidates: readonly PurgeCandidate[],
  checked: ReadonlySet<string> | readonly string[] | null | undefined,
): 'none' | 'partial' | 'all' {
  const rows = purgeableCandidates(candidates);
  if (rows.length === 0) return 'none';
  const selected = checkedSet(checked);
  const count = rows
    .filter(candidate => selected.has(purgeCandidateKey(candidate.kind, candidate.name))).length;
  if (count === 0) return 'none';
  return count === rows.length ? 'all' : 'partial';
}

/** One category row's checkbox state: none, some (indeterminate), or all. */
export function purgeKindCheckState(
  candidates: readonly PurgeCandidate[],
  kind: PurgeCandidateKind,
  checked: ReadonlySet<string> | readonly string[] | null | undefined,
): 'none' | 'partial' | 'all' {
  const rows = purgeKindCandidates(candidates, kind);
  if (rows.length === 0) return 'none';
  const selected = checkedSet(checked);
  const count = rows
    .filter(candidate => selected.has(purgeCandidateKey(candidate.kind, candidate.name))).length;
  if (count === 0) return 'none';
  return count === rows.length ? 'all' : 'partial';
}

/** Whether `Purge Checked Items` has representable work and a drawing to act on. */
export function purgeCheckedAllowed(
  candidates: readonly PurgeCandidate[],
  checked: ReadonlySet<string> | readonly string[] | null | undefined,
  documentOpen: boolean,
  busy: boolean,
): boolean {
  if (!documentOpen || busy) return false;
  const lines = purgeCheckedCommands(candidates, checked);
  return lines !== null && lines.length > 0;
}

/** Whether `Purge All` has a drawing to act on and is not already submitting. */
export function purgeAllAllowed(documentOpen: boolean, busy: boolean): boolean {
  return documentOpen && !busy;
}

/** Whether `Check All` has at least one purgeable candidate and is not busy. */
export function purgeCheckAllAllowed(
  candidates: readonly PurgeCandidate[],
  busy: boolean,
): boolean {
  return !busy && purgeableCandidates(candidates).length > 0;
}

/** Whether `Clear All` is usable (not while a submit is in flight). */
export function purgeClearAllAllowed(busy: boolean): boolean {
  return !busy;
}

// ---------------------------------------------------------------------------
// Refusal reasons (Find Non-Purgeable Items)
// ---------------------------------------------------------------------------

/** Stable refusal code → catalog key. */
export const PURGE_REASON_KEYS: Readonly<Record<string, string>> = Object.freeze({
  'layer.default_undeletable': 'purge.reason.layer_default_undeletable',
  'layer.in_use': 'purge.reason.layer_in_use',
  'block.in_use': 'purge.reason.block_in_use',
  'style.standard_undeletable': 'purge.reason.style_standard_undeletable',
  'style.current_undeletable': 'purge.reason.style_current_undeletable',
  'style.in_use': 'purge.reason.style_in_use',
  'linetype.continuous_undeletable': 'purge.reason.linetype_continuous_undeletable',
  'linetype.in_use': 'purge.reason.linetype_in_use',
  'dimstyle.standard_undeletable': 'purge.reason.dimstyle_standard_undeletable',
  'dimstyle.in_use': 'purge.reason.dimstyle_in_use',
  'dimstyle.current_undeletable': 'purge.reason.dimstyle_current_undeletable',
  'mleaderstyle.standard_undeletable': 'purge.reason.mleaderstyle_standard_undeletable',
  'mleaderstyle.in_use': 'purge.reason.mleaderstyle_in_use',
  'mleaderstyle.current_undeletable': 'purge.reason.mleaderstyle_current_undeletable',
  'material.in_use': 'purge.reason.material_in_use',
  'group.in_use': 'purge.reason.group_in_use',
});

/** The catalog key explaining one stable refusal code (unknown codes fall back). */
export function purgeReasonKey(reason: string | null | undefined): string {
  return (reason !== null && reason !== undefined && PURGE_REASON_KEYS[reason]) || 'purge.reason.unknown';
}

/** The distinct known reasons present in the non-purgeable rows, in candidate order. */
export function purgeReasonCodes(candidates: readonly PurgeCandidate[]): readonly string[] {
  const seen = new Set<string>();
  const reasons: string[] = [];
  for (const candidate of nonPurgeableCandidates(candidates)) {
    const code = candidate.reason ?? '';
    if (code.length > 0 && !seen.has(code)) {
      seen.add(code);
      reasons.push(code);
    }
  }
  return reasons;
}
