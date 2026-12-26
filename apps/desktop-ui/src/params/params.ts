// The Parameters Manager's wire contract, its pure normalisation and the typed
// `-PARAMETERS` command builders (ADR-0043 D9).
//
// The host owns the parameter table. The panel is a **view plus a command
// writer**: it reads `cad_param_list` (the `paramList` host read) and sends one
// `-PARAMETERS …` line per edit through `cad_command`, so every write is the one
// merged parametric transaction (one revision, one undo step) and every refusal
// is the host's own `param.*` reason.
//
// # What this build does and does not manage
//
// `PARAMETERS` is AutoCAD's Parameters Manager, which in AutoCAD also lists
// **dimensional/geometric constraint parameters** produced by a constraint
// solver. This build implements no such solver, so those rows do not exist and
// the panel says so in one explicit line; what it manages is the document's
// user-parameter table (create / value or expression / rename / delete) and the
// named configuration table (activate / create / rename / delete).
//
// The configuration-table writes are document data, not history: the host marks
// them **not undoable** (`configurations.not_undoable`), unlike the parameter
// value/expression writes, which ride the one parametric transaction.
//
// # Wire shape (frozen, `cad_param_list`)
//
// ```jsonc
// { "active": "Small" | null,
//   "configurations": [{ "name": "Small", "parent": null, "description": "",
//                        "active": true, "overrides": 2, "suppressed": 1 }],
//   "rows": [{ "seq": 1, "name": "r", "kind": "length", "unit": "mm",
//              "value": 5.0, "base": 20.0, "status": "overridden",
//              "configs": [{ "name": "Small", "value": 6.0,
//                            "status": "overridden" }] }],
//   "total": 1 }
// ```
//
// Nothing is fabricated: a row without a usable sequence or name is dropped (it
// cannot be shown or addressed), a non-finite value renders as `—`, and an
// unknown kind/status token is shown raw instead of being mapped to a claim.
// Each row's `base` is the base parameter table's evaluated value, independent
// of the active configuration; `value` stays the active effective value. Each
// row's optional `configs` carries one effective cell per named configuration
// (same order as `configurations`); an older host that omits the field
// normalises to `[]`, and the Design Table shows a placeholder instead of
// inventing a value.

/** The wire read: the document-level parameter list. */
export const PARAM_LIST_COMMAND = 'cad_param_list';
/** The one command funnel every write rides. */
export const PARAM_COMMAND = 'cad_command';
/** The chrome-local panel word. */
export const PARAMETERS_COMMAND = 'PARAMETERS';
/** The chrome-local idempotent close word. */
export const PARAMETERS_CLOSE_COMMAND = 'PARAMETERSCLOSE';
/** The typed command-line spelling the panel's writes use. */
export const DASH_PARAMETERS_COMMAND = '-PARAMETERS';

/** The three parameter kinds this build stores. */
export const PARAM_KINDS = Object.freeze(['length', 'number', 'angle'] as const);

/** One parameter kind token. */
export type ParamKindToken = typeof PARAM_KINDS[number];

/** One parameter's effective cell under one named configuration. */
export interface ParamConfigCell {
  /** The exact stored configuration name this cell belongs to. */
  readonly name: string;
  /** The effective value under that configuration. */
  readonly value: number;
  /** `inherited` | `overridden` | `suppressed`, or the host's raw token. */
  readonly status: string;
}

/** One normalised row of the host's answer. */
export interface ParamRow {
  /** The base table sequence (identity across renames); always `>= 1`. */
  readonly seq: number;
  /** The exact stored name. */
  readonly name: string;
  /** `length` | `number` | `angle`, or the host's raw token when unknown. */
  readonly kind: string;
  /** The canonical/declared unit token (`mm`, `rad`), or `null`. */
  readonly unit: string | null;
  /** The effective value, or `null` when the host sent no finite number. */
  readonly value: number | null;
  /** The base table's value, independent of the active configuration. */
  readonly base: number;
  /** `inherited` | `overridden` | `suppressed`, or the host's raw token. */
  readonly status: string;
  /** One cell per named configuration; `[]` when an older host omits `configs`. */
  readonly configs: readonly ParamConfigCell[];
}

/** One normalised named configuration. */
export interface ParamConfigRow {
  /** The exact stored name. */
  readonly name: string;
  /** The parent configuration this overlay extends, or `null`. */
  readonly parent: string | null;
  /** The configuration's free-form description; `''` when none was saved. */
  readonly description: string;
  /** Whether this configuration is the one currently applied. */
  readonly active: boolean;
  /** How many slots this row's own overlay replaces. */
  readonly overrides: number;
  /** How many slots this row's own overlay suppresses. */
  readonly suppressed: number;
}

/** One normalised `cad_param_list` answer. */
export interface ParamListAnswer {
  /** The active configuration, or `null` when the base table is in force. */
  readonly active: string | null;
  /** Every named configuration, in the host's name order. */
  readonly configurations: readonly ParamConfigRow[];
  readonly rows: readonly ParamRow[];
  /** The host's own total. */
  readonly total: number;
}

/**
 * The `-PARAMETERS CONFIG` line that activates one configuration (`null` is the
 * base table). A name with whitespace is quoted; a name carrying a quote is sent
 * verbatim because the grammar has no escape form.
 */
export function configActivationCommand(name: string | null): string {
  if (name === null) return `${DASH_PARAMETERS_COMMAND} CONFIG`;
  const token = /\s/.test(name) && !name.includes('"') ? `"${name}"` : name;
  return `${DASH_PARAMETERS_COMMAND} CONFIG ${token}`;
}

/**
 * One `-PARAMETERS CONFIGNEW <name> [PARENT <parent>]` line, or `null` when
 * unbuildable.
 *
 * Both names are trimmed; an empty name (or a name carrying a quote) yields
 * `null`, and an empty/whitespace parent means "no parent" rather than an
 * empty token.
 */
export function createConfigCommand(name: string, parent: string | null): string | null {
  const target = paramTargetToken(name.trim());
  if (target === null) return null;
  const parentName = parent === null ? '' : parent.trim();
  if (parentName === '') return `${DASH_PARAMETERS_COMMAND} CONFIGNEW ${target}`;
  const parentToken = paramTargetToken(parentName);
  return parentToken === null
    ? null
    : `${DASH_PARAMETERS_COMMAND} CONFIGNEW ${target} PARENT ${parentToken}`;
}

/**
 * One `-PARAMETERS CONFIGPARENT <config> <parent|NONE>` line, or `null`.
 *
 * The host grammar reads a bare `NONE` (case-insensitive) as "clear the
 * parent" and a double-quoted `"NONE"` as the literal configuration name
 * `NONE`; a parent named `NONE` is therefore always quoted here and never
 * clears the link. `parent === null` emits the bare clear form.
 *
 * Both operands follow the configuration token rule (trimmed; empty, a double
 * quote or a control character refuses the line). A quoted name with spaces is
 * passed unchanged to `paramTargetToken`; the parent name is quoted only for
 * whitespace or the literal `NONE` spelling.
 */
export function configParentCommand(name: string, parent: string | null): string | null {
  const target = paramTargetToken(name.trim());
  if (target === null || CONTROL_CHARACTER.test(name)) return null;
  if (parent === null) {
    return `${DASH_PARAMETERS_COMMAND} CONFIGPARENT ${target} NONE`;
  }
  const parentName = parent.trim();
  if (parentName === '' || CONTROL_CHARACTER.test(parent)) return null;
  const parentToken = parentName.toUpperCase() === 'NONE'
    ? `"${parentName}"`
    : paramTargetToken(parentName);
  return parentToken === null
    ? null
    : `${DASH_PARAMETERS_COMMAND} CONFIGPARENT ${target} ${parentToken}`;
}

/** One `-PARAMETERS CONFIGRENAME <name> <new-name>` line, or `null`. */
export function renameConfigCommand(name: string, next: string): string | null {
  const target = paramTargetToken(name.trim());
  const renamed = paramTargetToken(next.trim());
  return target === null || renamed === null
    ? null
    : `${DASH_PARAMETERS_COMMAND} CONFIGRENAME ${target} ${renamed}`;
}

/** One `-PARAMETERS CONFIGDELETE <name>` line, or `null`. */
export function deleteConfigCommand(name: string): string | null {
  const target = paramTargetToken(name.trim());
  return target === null ? null : `${DASH_PARAMETERS_COMMAND} CONFIGDELETE ${target}`;
}

/** ASCII/C1 control characters, including newline and tab. */
const CONTROL_CHARACTER = /[\u0000-\u001f\u007f-\u009f]/;

/**
 * One `-PARAMETERS CONFIGDESC <name> [<description...>]` line, or `null`.
 *
 * The name follows the configuration builders' quoting rule (trimmed; a quote
 * or newline refuses the line). The description is trimmed; an empty text means
 * "clear" and emits the name-only form. A control character in the name or the
 * description refuses the line (the typed grammar has no escape for it). The
 * description is the raw tail, so double quotes inside it are literal text.
 */
export function configDescriptionCommand(name: string, description: string): string | null {
  if (CONTROL_CHARACTER.test(name) || CONTROL_CHARACTER.test(description)) return null;
  const target = paramTargetToken(name.trim());
  if (target === null) return null;
  const text = description.trim();
  return text === ''
    ? `${DASH_PARAMETERS_COMMAND} CONFIGDESC ${target}`
    : `${DASH_PARAMETERS_COMMAND} CONFIGDESC ${target} ${text}`;
}

/**
 * One `-PARAMETERS CONFIGSET <config> <target> <expr>` line, or `null`.
 *
 * The configuration name follows the other configuration builders' rule
 * (trimmed; an empty name, a quote or a control character refuses the line),
 * the target follows `paramTargetToken` exactly (a stored name or a positive
 * sequence; never trimmed, so an exact stored name is addressed), and the
 * expression is trimmed and must be non-empty with no control character (the
 * typed grammar has no escape for one).
 */
export function configSetCommand(config: string, target: string, expr: string): string | null {
  const name = config.trim();
  const expression = expr.trim();
  if (target.trim() === '') return null;
  if (
    CONTROL_CHARACTER.test(name)
    || CONTROL_CHARACTER.test(target)
    || CONTROL_CHARACTER.test(expression)
  ) {
    return null;
  }
  const configToken = paramTargetToken(name);
  const targetToken = paramTargetToken(target);
  if (configToken === null || targetToken === null || expression === '') return null;
  return `${DASH_PARAMETERS_COMMAND} CONFIGSET ${configToken} ${targetToken} ${expression}`;
}

/**
 * One `-PARAMETERS <verb> <config> <target>` line, or `null`.
 *
 * Same name/target rules as `configSetCommand`: the configuration name is
 * trimmed and the target follows `paramTargetToken` exactly.
 */
function configTargetCommand(verb: string, config: string, target: string): string | null {
  const name = config.trim();
  if (target.trim() === '' || CONTROL_CHARACTER.test(name) || CONTROL_CHARACTER.test(target)) {
    return null;
  }
  const configToken = paramTargetToken(name);
  const targetToken = paramTargetToken(target);
  if (configToken === null || targetToken === null) return null;
  return `${DASH_PARAMETERS_COMMAND} ${verb} ${configToken} ${targetToken}`;
}

/**
 * One `-PARAMETERS CONFIGUNSET <config> <target>` line, or `null`.
 *
 * Same name/target rules as `configSetCommand`.
 */
export function configUnsetCommand(config: string, target: string): string | null {
  return configTargetCommand('CONFIGUNSET', config, target);
}

/**
 * One `-PARAMETERS CONFIGSUPPRESS <config> <target>` line, or `null`.
 *
 * Same name/target rules as `configSetCommand`; the target is the parameter
 * row whose value this configuration suppresses.
 */
export function configSuppressCommand(config: string, target: string): string | null {
  return configTargetCommand('CONFIGSUPPRESS', config, target);
}

/**
 * One `-PARAMETERS CONFIGUNSUPPRESS <config> <target>` line, or `null`.
 *
 * Same name/target rules as `configSetCommand`.
 */
export function configUnsuppressCommand(config: string, target: string): string | null {
  return configTargetCommand('CONFIGUNSUPPRESS', config, target);
}

/** Whether typed text is the bare `PARAMETERS` selector (`parameters` included). */
export function isParametersCommand(text: unknown): boolean {
  return normalize(text) === PARAMETERS_COMMAND;
}

/** Whether typed text is the bare `PARAMETERSCLOSE` selector. */
export function isParametersCloseCommand(text: unknown): boolean {
  return normalize(text) === PARAMETERS_CLOSE_COMMAND;
}

function countOf(value: unknown): number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 ? value : 0;
}

function normalize(text: unknown): string {
  return String(text ?? '').trim().toUpperCase();
}

/** A plain JSON object, or `null` for anything else (arrays included). */
function recordOf(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null;
}

/**
 * Normalise one row's optional `configs` array.
 *
 * A missing or non-array field is `[]`. A cell needs a non-empty name and a
 * finite numeric value; anything else is dropped (it can neither be shown nor
 * addressed), and a repeated name is kept only once. The status token is kept
 * verbatim; a missing, non-string or empty status becomes `unknown` so an
 * unfamiliar token is never mapped to a claim.
 */
function parseConfigCells(raw: unknown): readonly ParamConfigCell[] {
  if (!Array.isArray(raw)) return [];
  const cells: ParamConfigCell[] = [];
  const seen = new Set<string>();
  for (const entry of raw) {
    const fields = recordOf(entry);
    if (!fields) continue;
    const name = typeof fields.name === 'string' ? fields.name : '';
    if (name === '' || seen.has(name)) continue;
    if (typeof fields.value !== 'number' || !Number.isFinite(fields.value)) continue;
    seen.add(name);
    cells.push({
      name,
      value: fields.value,
      status: typeof fields.status === 'string' && fields.status !== '' ? fields.status : 'unknown',
    });
  }
  return cells;
}

/**
 * Normalise one `cad_param_list` answer.
 *
 * The host is the authority: nothing is added, inferred, re-ordered or case-
 * folded. A row is kept only with a positive integer sequence and a non-empty
 * name (anything else can neither be shown nor addressed), and a repeated
 * sequence is dropped after its first occurrence — one sequence is one row.
 */
export function parseParamListAnswer(answer: unknown): ParamListAnswer {
  const source = recordOf(answer);
  const rawRows: unknown[] = Array.isArray(source?.rows) ? source.rows : [];
  const rows: ParamRow[] = [];
  const seen = new Set<number>();
  for (const raw of rawRows) {
    const fields = recordOf(raw);
    if (!fields) continue;
    const seq = typeof fields.seq === 'number' && Number.isSafeInteger(fields.seq) && fields.seq >= 1
      ? fields.seq
      : null;
    const name = typeof fields.name === 'string' ? fields.name : '';
    if (seq === null || name === '' || seen.has(seq)) continue;
    seen.add(seq);
    const value = typeof fields.value === 'number' && Number.isFinite(fields.value)
      ? fields.value
      : null;
    // Older host answers predate `base`; 0 is the same fallback the host uses
    // when a base row has no evaluable value. No component consumes it yet.
    const base = typeof fields.base === 'number' && Number.isFinite(fields.base)
      ? fields.base
      : 0;
    rows.push({
      seq,
      name,
      kind: typeof fields.kind === 'string' && fields.kind !== '' ? fields.kind : 'unknown',
      unit: typeof fields.unit === 'string' && fields.unit !== '' ? fields.unit : null,
      value,
      base,
      status: typeof fields.status === 'string' && fields.status !== '' ? fields.status : 'unknown',
      configs: parseConfigCells(fields.configs),
    });
  }
  const rawConfigs: unknown[] = Array.isArray(source?.configurations) ? source.configurations : [];
  const configurations: ParamConfigRow[] = [];
  const seenConfigs = new Set<string>();
  for (const raw of rawConfigs) {
    const fields = recordOf(raw);
    if (!fields) continue;
    const name = typeof fields.name === 'string' ? fields.name : '';
    if (name === '' || seenConfigs.has(name)) continue;
    seenConfigs.add(name);
    configurations.push({
      name,
      parent: typeof fields.parent === 'string' && fields.parent !== '' ? fields.parent : null,
      description: typeof fields.description === 'string' ? fields.description : '',
      active: fields.active === true,
      overrides: countOf(fields.overrides),
      suppressed: countOf(fields.suppressed),
    });
  }
  const active = typeof source?.active === 'string' && source.active !== '' ? source.active : null;
  const reported = source?.total;
  const total = typeof reported === 'number' && Number.isSafeInteger(reported) && reported >= 0
    ? reported
    : rows.length;
  return { active, configurations, rows, total };
}

/** The catalog key naming one kind, or `null` for a token this build cannot name. */
export function paramKindKey(kind: string): string | null {
  return kind === 'length' ? 'parameters.kind.length'
    : kind === 'number' ? 'parameters.kind.number'
      : kind === 'angle' ? 'parameters.kind.angle'
        : null;
}

/** The catalog key naming one configuration status, or `null`. */
export function paramStatusKey(status: string): string | null {
  return status === 'inherited' ? 'parameters.status.inherited'
    : status === 'overridden' ? 'parameters.status.overridden'
      : status === 'suppressed' ? 'parameters.status.suppressed'
        : null;
}

/**
 * A parameter number without invented precision.
 *
 * The wire value is an `f64`; this trims the binary representation's trailing
 * zeros (so `6.0` reads `6`) and never rounds a significant digit away.
 */
export function formatParamNumber(value: number): string {
  if (!Number.isFinite(value)) return '\u2014';
  const text = String(value);
  return text.includes('e') || text.includes('E') ? text : text.replace(/\.0+$/, '');
}

/** The row's value with its unit (`6 mm`, `0.5 rad`), or `—` when unusable. */
export function formatParamValue(row: ParamRow): string {
  if (row.value === null) return '\u2014';
  const number = formatParamNumber(row.value);
  return row.unit === null ? number : `${number} ${row.unit}`;
}

/**
 * One name as a `-PARAMETERS` token: bare when it has no whitespace, quoted
 * otherwise.
 *
 * `null` means the stored name carries a double quote, which the typed grammar
 * has no escape for — the panel refuses to build a command rather than sending a
 * spelling that addresses a different (or no) row.
 */
export function paramTargetToken(name: string): string | null {
  if (name === '' || name.includes('"') || /[\r\n]/.test(name)) return null;
  return /\s/.test(name) ? `"${name}"` : name;
}

/** One `-PARAMETERS NEW <name> <kind> <expr>` line, or `null` when unbuildable. */
export function createParamCommand(name: string, kind: string, expr: string): string | null {
  const target = paramTargetToken(name);
  const expression = expr.trim();
  if (target === null || expression === '' || !isKindToken(kind)) return null;
  return `${DASH_PARAMETERS_COMMAND} NEW ${target} ${kind} ${expression}`;
}

/** One `-PARAMETERS SET <name> <expr>` line, or `null`. */
export function setParamValueCommand(name: string, expr: string): string | null {
  const target = paramTargetToken(name);
  const expression = expr.trim();
  return target === null || expression === '' ? null : `${DASH_PARAMETERS_COMMAND} SET ${target} ${expression}`;
}

/** One `-PARAMETERS RENAME <old> <new>` line, or `null`. */
export function renameParamCommand(name: string, next: string): string | null {
  const target = paramTargetToken(name);
  const renamed = paramTargetToken(next);
  return target === null || renamed === null ? null : `${DASH_PARAMETERS_COMMAND} RENAME ${target} ${renamed}`;
}

/** One `-PARAMETERS DELETE <name>` line, or `null`. */
export function deleteParamCommand(name: string): string | null {
  const target = paramTargetToken(name);
  return target === null ? null : `${DASH_PARAMETERS_COMMAND} DELETE ${target}`;
}

/** Whether a token is one of the three kinds this build stores. */
export function isKindToken(kind: unknown): kind is ParamKindToken {
  return typeof kind === 'string' && (PARAM_KINDS as readonly string[]).includes(kind);
}
