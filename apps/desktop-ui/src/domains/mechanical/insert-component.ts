// The mechanical Assembly "Insert Component" surface helpers.
//
// `INSERTCOMPONENT [<name>] <x> <y> [Z <z>] [ROTATE <deg>] [SCALE <factor>]`
// is already parsed by the host
// (`crates/cad-ui-core/src/session/assembly_arguments.rs`): the optional
// trailing `Z`/`ROTATE`/`SCALE` pairs carry the elevation, the in-plane
// rotation and the uniform scale, and the optional block name is every
// remaining token except the last two finite decimals. The panel lists the
// document's named block definitions (`cad_status.blocks`) and dispatches the
// typed line on the one `cad_command` funnel.
//
// This module only filters/sorts the block list, builds the typed line and names
// the local validation problem. Whether a document is open, whether the block
// resolves and how the transaction commits stay host decisions.
import type { CadBlockStatus } from '../../cad/cad-status-drawing.ts';

/** One named block definition the panel can address by name. */
export interface InsertComponentChoice {
  readonly name: string;
  readonly memberCount: number;
  readonly basePoint: CadBlockStatus['basePoint'];
}

/** The local advisory keys the panel shows before any IPC. */
export type InsertComponentProblem =
  | 'assembly.insert.invalid.select'
  | 'assembly.insert.invalid.coords'
  | 'assembly.insert.invalid.z'
  | 'assembly.insert.invalid.rotation'
  | 'assembly.insert.invalid.scale';

// C0 controls (including NUL, tab and newline), DEL and C1 controls. A command
// line cannot carry them: the host splits the argument on whitespace, so a
// control character would change the block name the last two tokens leave.
const CONTROL = /[\u0000-\u001f\u007f-\u009f]/;

// The emitted coordinate token must stay inside the shared typed decimal
// admission (`argument-assembly-grammar.ts`): plain decimal, no exponent.
const PLAIN_DECIMAL = /^-?[0-9]+(\.[0-9]+)?$/;

function coordinate(value: string | number): string | null {
  if (typeof value === 'string' && value.trim() === '') return null;
  const number = typeof value === 'number' ? value : Number(value);
  if (!Number.isFinite(number)) return null;
  const text = String(number);
  return PLAIN_DECIMAL.test(text) ? text : null;
}

// `undefined` is an unusable optional value, `null` is the default (blank or
// zero, omitted from the emitted line), otherwise the canonical decimal token.
function optionValue(value: string | number): string | null | undefined {
  if (typeof value === 'string' && value.trim() === '') return null;
  const text = coordinate(value);
  if (text === null) return undefined;
  return Number(text) === 0 ? null : text;
}

// `undefined` is an unusable or non-positive scale, `null` is the default
// (blank or 1, omitted from the emitted line), otherwise the canonical decimal
// token. The positivity rule matches the host's `insertcomponent.scale`.
function scaleValue(value: string | number): string | null | undefined {
  if (typeof value === 'string' && value.trim() === '') return null;
  const text = coordinate(value);
  if (text === null) return undefined;
  const number = Number(text);
  if (number <= 0) return undefined;
  return number === 1 ? null : text;
}

/**
 * Build `INSERTCOMPONENT <name> <x> <y> [Z <z>] [ROTATE <deg>] [SCALE <factor>]`,
 * or `null` when the name is empty or carries a control character, a
 * coordinate / option value is not a finite plain decimal, or the scale is not
 * positive.
 *
 * The name keeps internal spaces verbatim (the host rebuilds it from every
 * token before the last two numbers and the trailing option pairs);
 * leading/trailing whitespace is trimmed. Blank or zero `Z`/`ROTATE` inputs are
 * omitted and a blank or unit `SCALE` input is omitted, so the default
 * placement keeps the legacy three-token line.
 */
export function insertComponentCommand(
  name: string | null | undefined,
  xText: string | number,
  yText: string | number,
  zText: string | number = '',
  rotationText: string | number = '',
  scaleText: string | number = '',
): string | null {
  const trimmed = typeof name === 'string' ? name.trim() : '';
  if (trimmed === '' || CONTROL.test(trimmed)) return null;
  const x = coordinate(xText);
  const y = coordinate(yText);
  if (x === null || y === null) return null;
  const z = optionValue(zText);
  const rotation = optionValue(rotationText);
  const scale = scaleValue(scaleText);
  if (z === undefined || rotation === undefined || scale === undefined) return null;
  let line = `INSERTCOMPONENT ${trimmed} ${x} ${y}`;
  if (z !== null) line += ` Z ${z}`;
  if (rotation !== null) line += ` ROTATE ${rotation}`;
  if (scale !== null) line += ` SCALE ${scale}`;
  return line;
}

/**
 * The document's named block definitions, deduplicated by trimmed name and
 * sorted by name (case-insensitive, with the exact name as the tie-break).
 *
 * An unnamed block cannot be addressed by the typed `INSERTCOMPONENT` line, so
 * it is not offered; the panel renders its empty state instead of inventing a
 * row. The first definition wins when two rows share one trimmed name.
 */
export function insertComponentBlocks(
  blocks: readonly CadBlockStatus[],
): readonly InsertComponentChoice[] {
  const byName = new Map<string, InsertComponentChoice>();
  for (const block of blocks) {
    const name = typeof block.name === 'string' ? block.name.trim() : '';
    if (name === '' || CONTROL.test(name) || byName.has(name)) continue;
    byName.set(name, {
      name,
      memberCount: block.memberCount,
      basePoint: block.basePoint,
    });
  }
  return [...byName.values()].sort((left, right) => {
    const a = left.name.toLowerCase();
    const b = right.name.toLowerCase();
    if (a < b) return -1;
    if (a > b) return 1;
    return left.name < right.name ? -1 : left.name > right.name ? 1 : 0;
  });
}

/**
 * The local advisory key for one draft: no selected block / unusable block name
 * first, then unusable X/Y coordinates, then an unusable optional Z or
 * rotation or scale. `null` means the command line can be sent.
 */
export function insertComponentValidationKey(
  name: string | null | undefined,
  xText: string | number,
  yText: string | number,
  zText: string | number = '',
  rotationText: string | number = '',
  scaleText: string | number = '',
): InsertComponentProblem | null {
  const trimmed = typeof name === 'string' ? name.trim() : '';
  if (trimmed === '' || CONTROL.test(trimmed)) return 'assembly.insert.invalid.select';
  if (insertComponentCommand(trimmed, xText, yText) === null) return 'assembly.insert.invalid.coords';
  if (optionValue(zText) === undefined) return 'assembly.insert.invalid.z';
  if (optionValue(rotationText) === undefined) return 'assembly.insert.invalid.rotation';
  if (scaleValue(scaleText) === undefined) return 'assembly.insert.invalid.scale';
  return null;
}
