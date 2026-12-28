// The shared-base typed-argument grammars round 214 added to the frontend
// `ARGUMENT_COMMANDS` table. The r210 audit compared the Rust
// `ARGUMENT_SELECTORS` list with the React table and left 44 shared selectors
// without a row; this module mirrors their Rust **session parsers** token for
// token (the host stays the authority for every semantic refusal):
//
// * `commands/draw2.rs` (`ARRAY` / `-ARRAY` / `ARRAYCLASSIC`);
// * `hatch_arguments.rs` (`HATCH` / `-HATCH`);
// * `commands/acadinfo_file.rs` (`ACADINFO`);
// * `commands/layout/layout_selector.rs` + `layout/parse_vpsync_argument.rs`
//   (`ALIGNSPACE` / `VPSYNC`);
// * `commands/filters.rs` (`AUDIT`);
// * `commands/header.rs` (`BASE` / `LIMITS`);
// * `commands/camera_grammar.rs` (`CAMERA`);
// * `annot_arguments.rs` (`CENTERMARK` / `CENTERLINE`);
// * `commands/modify/join_selector.rs` (`JOIN` / `OFFSET` / `MIRROR` /
//   `EXPLODE` / `CHAMFER` / `FILLET`);
// * `commands/extras/pan_selector.rs` + `extras/parse_fsmode_argument.rs`
//   (`CVPORT` / `ELEV` / `FSMODE` / `MSTRETCH`);
// * `dim_arguments.rs` (`DIMSPACE` / `QDIM`);
// * `commands/dist_grammar.rs` (`DIST`);
// * `commands/flip_grammar.rs` (`FLIP`);
// * `commands/arguments/invalid_pdmode_argument_reason.rs` (`JULIAN`, whose
//   calendar grammar lives in `cad-app`'s `parse_julian_date`);
// * `commands/layfrz.rs` (`LAYFRZ`);
// * `commands/walk_grammar.rs` (`WALK` / `LOOKAROUND`);
// * `commands/shape_block.rs` (`SHAPE` / `MINSERT`);
// * `commands/mleader.rs` (`MLEADER`);
// * `commands/payload_options.rs` (`OVERKILL` / `WIPEOUT` / `TEXTMASK` /
//   `TXT2MTXT`);
// * `commands/protractor_grammar.rs` (`PROTRACTOR`);
// * `session/refedit_arguments.rs` (`REFSET` / `REFCLOSE`);
// * `commands/text3d_grammar.rs` (`TEXT3D`);
// * `commands/paper_arguments.rs` (`VPLAYER`);
//
// Each predicate returns true only for the Rust parser's `Ok`/`Some` set (the
// shape plus the numeric/domain checks the parser itself performs); every
// malformed line keeps the chrome's shared `command.unsupported` answer. The
// module imports only the shared token helpers, so the dependency stays
// one-way: `argument-commands-core.ts` imports from here, never the reverse.

import {
  isPositiveDecimal, isSignedDecimal, tokens,
} from './argument-clip-grammar.ts';
import type { ArgumentSpec } from './argument-spec.ts';

const U32_MAX = 4294967295n;
const USIZE_MAX = 18446744073709551615n;
const ARRAY_CAP = 100_000;
const HATCH_PATTERNS: ReadonlySet<string> = new Set(['ANSI31', 'ANSI32', 'ANSI37']);

/**
 * Rust `f64::from_str` limited to finite values: an optional sign, a plain
 * decimal (leading/trailing dot allowed) and an optional exponent. The
 * `inf`/`NaN` spellings are not finite and are rejected here too.
 */
function isFiniteFloat(text: string): boolean {
  if (!/^[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?$/.test(text)) return false;
  return Number.isFinite(Number(text));
}

/** One unsigned integer token with an optional leading `+`, bounded by `max`. */
function parseUnsigned(text: string, max: bigint): bigint | null {
  if (!/^\+?[0-9]+$/.test(text)) return null;
  try {
    const value = BigInt(text.startsWith('+') ? text.slice(1) : text);
    return value <= max ? value : null;
  } catch {
    return null;
  }
}

/** One all-digit unsigned integer token (no sign), bounded by `max`. */
function parseDigits(text: string, max: bigint): bigint | null {
  if (!/^[0-9]+$/.test(text)) return null;
  try {
    const value = BigInt(text);
    return value <= max ? value : null;
  } catch {
    return null;
  }
}

/** Rust `u32` count (`parse::<u32>()` filtered to `> 0`): digits only. */
function isPositiveU32Count(text: string): boolean {
  const value = parseDigits(text, U32_MAX);
  return value !== null && value > 0n;
}

function isYesNo(token: string): boolean {
  return ['YES', 'Y', '1', 'ON', 'NO', 'N', '0', 'OFF'].includes(token.toUpperCase());
}

/** First token and the remainder (Rust `split_first_token`). */
function firstToken(text: string): { readonly token: string; readonly rest: string } | null {
  const trimmed = text.trimStart();
  if (trimmed.length === 0) return null;
  const end = trimmed.search(/\s/);
  if (end < 0) return { token: trimmed, rest: '' };
  return { token: trimmed.slice(0, end), rest: trimmed.slice(end) };
}

/** `ARRAY RECT <rows> <cols> <row_spacing> <col_spacing>` / `ARRAY POLAR …`. */
function isArrayArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length !== 5) return false;
  const word = parts[0].toUpperCase();
  if (word === 'RECT') {
    if (!isPositiveU32Count(parts[1]) || !isPositiveU32Count(parts[2])) return false;
    if (!isSignedDecimal(parts[3]) || Number(parts[3]) === 0) return false;
    if (!isSignedDecimal(parts[4]) || Number(parts[4]) === 0) return false;
    const produced = Number(parts[1]) * Number(parts[2]) - 1;
    return produced <= ARRAY_CAP;
  }
  if (word === 'POLAR') {
    if (!isPositiveU32Count(parts[1])) return false;
    if (!isSignedDecimal(parts[2])) return false;
    const angle = Number(parts[2]);
    if (angle === 0 || Math.abs(angle) > 360) return false;
    if (!isSignedDecimal(parts[3]) || !isSignedDecimal(parts[4])) return false;
    return Number(parts[1]) - 1 <= ARRAY_CAP;
  }
  return false;
}

/** `HATCH PATTERN <built-in>` / `HATCH PATTERNFILE <path.pat> [<name>]`. */
function isHatchArgument(argument: string): boolean {
  const trimmed = argument.trim();
  const separated = trimmed.search(/[ \t]/);
  const word = separated < 0 ? trimmed : trimmed.slice(0, separated);
  const rest = separated < 0 ? '' : trimmed.slice(separated).trim();
  const keyword = word.toUpperCase();
  if (keyword === 'PATTERN') {
    if (rest.length === 0 || /[ \t]/.test(rest)) return false;
    return HATCH_PATTERNS.has(rest.toUpperCase());
  }
  if (keyword === 'PATTERNFILE') {
    const parts = rest.split(/\s+/).filter(part => part.length > 0);
    if (parts.length < 1 || parts.length > 2) return false;
    return parts.length === 1 || !/[\\/]/.test(parts[1]);
  }
  return false;
}

/** `ACADINFO <file.json>`: a path whose basename extension is `.json`. */
function isAcadinfoArgument(argument: string): boolean {
  const path = argument.trim();
  if (path.length === 0 || path.includes('\u0000')) return false;
  const stripped = path.replace(/[\\/]+$/, '');
  const base = stripped.slice(Math.max(stripped.lastIndexOf('/'), stripped.lastIndexOf('\\')) + 1);
  if (base.length === 0) return false;
  const dot = base.lastIndexOf('.');
  if (dot <= 0) return false;
  return base.slice(dot + 1).toLowerCase() === 'json';
}

/** Split a header-vector line into finite plain decimals (whitespace or commas). */
function parsePlainDecimals(argument: string): readonly number[] | null {
  const text = argument.trim();
  if (text.length === 0) return null;
  const values: number[] = [];
  for (const token of text.split(/\s+/)) {
    for (const component of token.split(',')) {
      if (!isSignedDecimal(component)) return null;
      values.push(Number(component));
    }
  }
  return values;
}

function isBaseArgument(argument: string): boolean {
  const values = parsePlainDecimals(argument);
  return values !== null && (values.length === 2 || values.length === 3);
}

function isLimitsArgument(argument: string): boolean {
  const values = parsePlainDecimals(argument);
  return values !== null && values.length === 4;
}

function isCameraArgument(argument: string): boolean {
  return ['TWO-POINT', 'TWO-POINT-PERSPECTIVE', '2POINT', 'WALK']
    .includes(argument.trim().toUpperCase());
}

function isCentermarkArgument(argument: string): boolean {
  let parts = tokens(argument);
  if (parts.length > 0 && parts[0].toUpperCase() === 'SLOT') {
    if (parts.length < 2) return false;
    const mode = parts[1].toUpperCase();
    if (mode !== 'CENTER' && mode !== 'ENDS') return false;
    parts = parts.slice(2);
    if (parts.length === 0) return true;
  }
  if (parts.length === 2 && parts[0].toUpperCase() === 'ARM') parts = parts.slice(1);
  if (parts.length !== 1) return false;
  const token = parts[0];
  const body = token.endsWith('x') || token.endsWith('X') ? token.slice(0, -1) : token;
  if (!isSignedDecimal(body)) return false;
  return Number(body) > 0;
}

function isCenterlineArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0 || parts.length % 2 !== 0) return false;
  let extension = false;
  let gap = false;
  for (let index = 0; index < parts.length; index += 2) {
    const keyword = parts[index].toUpperCase();
    if (!isSignedDecimal(parts[index + 1]) || Number(parts[index + 1]) < 0) return false;
    if (keyword === 'EXTENSION') {
      if (extension) return false;
      extension = true;
    } else if (keyword === 'GAP') {
      if (gap) return false;
      gap = true;
    } else {
      return false;
    }
  }
  return true;
}

function isChamferArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  const keyword = parts[0].toUpperCase();
  const arity = parts.length - 1;
  const decimal = (index: number) => isSignedDecimal(parts[index]);
  if (keyword === 'D' || keyword === 'DISTANCE') {
    if (arity === 1) return decimal(1);
    if (arity === 2) return decimal(1) && decimal(2);
    return false;
  }
  if (keyword === 'A' || keyword === 'ANGLE') return arity === 2 && decimal(1) && decimal(2);
  if (keyword === 'T' || keyword === 'TRIM') return arity === 0;
  if (keyword === 'N' || keyword === 'NOTRIM') return arity === 0;
  if (keyword === 'P' || keyword === 'POLYLINE') return arity === 0;
  if (keyword === 'M' || keyword === 'METHOD') {
    return arity === 1 && ['DISTANCE', 'D', 'ANGLE', 'A'].includes(parts[1].toUpperCase());
  }
  return false;
}

function isFilletArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  const keyword = parts[0].toUpperCase();
  const arity = parts.length - 1;
  if (keyword === 'R' || keyword === 'RADIUS') return arity === 1 && isSignedDecimal(parts[1]);
  if (keyword === 'T' || keyword === 'TRIM') return arity === 0;
  if (keyword === 'N' || keyword === 'NOTRIM') return arity === 0;
  if (keyword === 'P' || keyword === 'POLYLINE') return arity === 0;
  return false;
}

function isJoinArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  let close = false;
  let multiple = false;
  for (const part of parts) {
    const word = part.toUpperCase();
    if (word === 'CLOSE' || word === 'C') {
      if (close) return false;
      close = true;
    } else if (word === 'MULTIPLE' || word === 'M') {
      if (multiple) return false;
      multiple = true;
    } else {
      return false;
    }
  }
  return true;
}

function isOffsetArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 1) {
    const word = parts[0].toUpperCase();
    if (['T', 'THROUGH', 'E', 'ERASE', 'M', 'MULTIPLE', 'U', 'UNDO'].includes(word)) return true;
    return isPositiveDecimal(parts[0]);
  }
  if (parts.length === 2) {
    const word = parts[0].toUpperCase();
    if (word === 'L' || word === 'LAYER') {
      return ['CURRENT', 'C', 'SOURCE', 'S'].includes(parts[1].toUpperCase());
    }
    if (word === 'D' || word === 'DISTANCE') return isPositiveDecimal(parts[1]);
  }
  return false;
}

function isMirrorArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length !== 2) return false;
  const word = parts[0].toUpperCase();
  if (['TEXT', 'MIRRTEXT', 'MIRRORTEXT'].includes(word)) return parts[1] === '0' || parts[1] === '1';
  if (word === 'ERASE') return isYesNo(parts[1]);
  return false;
}

function isExplodeArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length !== 2) return false;
  if (!['MODE', 'EXPLMODE', 'EXPMODE'].includes(parts[0].toUpperCase())) return false;
  return ['0', 'OFF', '1', 'ON'].includes(parts[1].toUpperCase());
}

function isCvportArgument(argument: string): boolean {
  const token = argument.trim();
  if (token.length === 0 || token.split(/\s+/).length !== 1) return false;
  const value = parseUnsigned(token, U32_MAX);
  return value !== null && value > 0n;
}

function isElevArgument(argument: string): boolean {
  const parts = tokens(argument);
  return parts.length === 1 && isSignedDecimal(parts[0]);
}

function isFsmodeArgument(argument: string): boolean {
  const parts = tokens(argument);
  return parts.length === 1 && ['ON', '1', 'OFF', '0'].includes(parts[0].toUpperCase());
}

function isMstretchArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length < 8 || parts.length % 4 !== 0) return false;
  return parts.every(isSignedDecimal);
}

function isAlignspaceArgument(argument: string): boolean {
  const parts = tokens(argument);
  return parts.length === 8 && parts.every(isFiniteFloat);
}

function isVpsyncArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length !== 1) return false;
  return parseDigits(parts[0], U32_MAX) !== null;
}

function isLayfrzArgument(argument: string): boolean {
  const text = argument.trim();
  const separated = text.search(/[ \t]/);
  const keyword = separated < 0 ? text : text.slice(0, separated);
  const rest = separated < 0 ? '' : text.slice(separated).trim();
  if (!['VP', 'VIEWPORTS'].includes(keyword.toUpperCase())) return false;
  if (rest.length === 0) return true;
  const inner = rest.startsWith('[')
    ? (rest.endsWith(']') ? rest.slice(1, -1) : null)
    : rest;
  if (inner === null) return false;
  for (const part of inner.split(',')) {
    const token = part.trim();
    if (token.length === 0 || parseDigits(token, USIZE_MAX) === null) return false;
  }
  return true;
}

function isVplayerArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (trimmed === '?') return true;
  const parts = trimmed.split(/\s+/).filter(part => part.length > 0);
  const operation = (parts[0] ?? '').toUpperCase();
  if (['FREEZE', 'F', 'THAW', 'T', 'RESET'].includes(operation)) {
    if (parts.length < 2) return false;
    const last = parts[parts.length - 1];
    if (last.startsWith('[') || last.endsWith(']')) {
      if (!last.startsWith('[') || !last.endsWith(']')) return false;
      if (parseUnsigned(last.slice(1, -1).trim(), USIZE_MAX) === null) return false;
      if (parts.length === 2) return false;
    }
    return true;
  }
  if (operation === 'REMOVEOVERRIDES') {
    if (parts.length === 1) return true;
    if (parts.length !== 2) return false;
    const target = parts[1].trim();
    if (target.toUpperCase() === 'ALL') return true;
    if (target.startsWith('[') && target.endsWith(']')) {
      return parseUnsigned(target.slice(1, -1).trim(), USIZE_MAX) !== null;
    }
    return parseUnsigned(target, USIZE_MAX) !== null;
  }
  return false;
}

function isMinsertArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length !== 7) return false;
  if (!isPositiveU32Count(parts[1]) || !isPositiveU32Count(parts[2])) return false;
  return parts.slice(3).every(isSignedDecimal);
}

function isShapeArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length < 3 || parts.length > 5) return false;
  if (/^[0-9]+$/.test(parts[0])) {
    const code = parseDigits(parts[0], U32_MAX);
    if (code === null || code === 0n) return false;
  }
  if (!isSignedDecimal(parts[1]) || !isSignedDecimal(parts[2])) return false;
  if (parts.length >= 4 && !isPositiveDecimal(parts[3])) return false;
  if (parts.length === 5 && !isSignedDecimal(parts[4])) return false;
  return true;
}

function isAttachmentCode(token: string): boolean {
  if (!/^[0-9]+$/.test(token)) return false;
  return Number(token) <= 32767;
}

function isMleaderArgument(argument: string): boolean {
  let rest = argument.trimStart();
  const seen = {
    style: false, dogleg: false, doglegAngle: false, attachment: false, textAngle: false, content: false,
  };
  while (true) {
    const wordPart = firstToken(rest);
    if (!wordPart) return false;
    const word = wordPart.token.toUpperCase();
    if (!['TEXTANGLE', 'ANGLE', 'STYLE', 'DOGLEG', 'DOGLEGANGLE', 'CONTENT', 'ATTACH'].includes(word)) break;
    const valuePart = firstToken(wordPart.rest);
    if (!valuePart) return false;
    if (word === 'TEXTANGLE' || word === 'ANGLE') {
      if (seen.textAngle) return false;
      seen.textAngle = true;
      if (!['PARALLEL', 'HORIZONTAL', 'OPTIMIZED'].includes(valuePart.token.toUpperCase())) return false;
      rest = valuePart.rest;
    } else if (word === 'STYLE') {
      if (seen.style) return false;
      seen.style = true;
      rest = valuePart.rest;
    } else if (word === 'DOGLEG') {
      if (seen.dogleg) return false;
      seen.dogleg = true;
      if (!isPositiveDecimal(valuePart.token)) return false;
      rest = valuePart.rest;
    } else if (word === 'DOGLEGANGLE') {
      if (seen.doglegAngle) return false;
      seen.doglegAngle = true;
      if (!isSignedDecimal(valuePart.token)) return false;
      rest = valuePart.rest;
    } else if (word === 'CONTENT') {
      if (seen.content) return false;
      seen.content = true;
      const kind = valuePart.token.toUpperCase();
      if (kind === 'MTEXT' || kind === 'TOLERANCE') {
        rest = valuePart.rest;
      } else if (kind === 'BLOCK') {
        const namePart = firstToken(valuePart.rest);
        if (!namePart) return false;
        rest = namePart.rest;
      } else {
        return false;
      }
    } else {
      if (seen.attachment) return false;
      seen.attachment = true;
      if (!isAttachmentCode(valuePart.token)) return false;
      const leftPart = firstToken(valuePart.rest);
      if (!leftPart || !isAttachmentCode(leftPart.token)) return false;
      rest = leftPart.rest;
    }
  }
  for (let index = 0; index < 4; index += 1) {
    const coordinate = firstToken(rest);
    if (!coordinate || !isSignedDecimal(coordinate.token)) return false;
    rest = coordinate.rest;
  }
  return true;
}

const OVERKILL_IGNORE = ['COLOR', 'LAYER', 'LINETYPE', 'LTSCALE', 'LINEWEIGHT', 'TRANSPARENCY'];

function isOverkillArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  let index = 0;
  while (index < parts.length) {
    const word = parts[index].toUpperCase();
    if (word === 'TOLERANCE') {
      const value = parts[index + 1];
      if (value === undefined || !isSignedDecimal(value) || Number(value) < 0) return false;
      index += 2;
    } else if (word === 'IGNORE') {
      index += 1;
      let matched = false;
      while (index < parts.length) {
        const token = parts[index].toUpperCase();
        if (['THICKNESS', 'PLOTSTYLE', 'MATERIAL'].includes(token)) return false;
        if (!OVERKILL_IGNORE.includes(token)) break;
        matched = true;
        index += 1;
      }
      if (!matched) return false;
    } else if ([
      'OPTIMIZE', 'NOOPTIMIZE', 'BREAK', 'NOBREAK',
      'COLLINEAR', 'NOCOLLINEAR', 'ENDTOEND', 'NOENDTOEND',
    ].includes(word)) {
      index += 1;
    } else {
      return false;
    }
  }
  return true;
}

function isWipeoutArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  const word = parts[0].toUpperCase();
  if (word === 'FRAMES' || word === 'FRAME') {
    if (parts.length !== 2) return false;
    return ['ON', 'OFF', 'DISPLAY'].includes(parts[1].toUpperCase());
  }
  if (word === 'POLYLINE') {
    if (parts.length === 1) return true;
    return parts.length === 3 && parts[1].toUpperCase() === 'ERASE' && isYesNo(parts[2]);
  }
  return false;
}

function isTextmaskArgument(argument: string): boolean {
  const text = argument.trim();
  const separated = text.search(/[ \t]/);
  const keyword = (separated < 0 ? text : text.slice(0, separated)).toUpperCase();
  const rest = separated < 0 ? '' : text.slice(separated).trim();
  if (keyword === 'OFFSET') {
    return rest.length > 0 && isSignedDecimal(rest) && Number(rest) >= 0;
  }
  if (keyword === 'MASK') return ['WIPEOUT', '3DFACE', 'SOLID'].includes(rest.toUpperCase());
  return false;
}

function isTxt2mtextArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  const word = parts[0].toUpperCase();
  if (word === 'COMBINE' || word === 'SEPARATE' || word === 'WRAP') return parts.length === 1;
  if (word === 'ORDER') {
    return parts.length === 2 && ['TOPDOWN', 'SELECT'].includes(parts[1].toUpperCase());
  }
  if (word === 'UNIFORM') return parts.length === 2 && isSignedDecimal(parts[1]);
  return false;
}

function isQdimKeyword(token: string): boolean {
  return ['DATUM', 'SETTINGS', 'INCREMENT', 'EDIT'].includes(token.toUpperCase());
}

function isQdimArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  const mode = parts[0].toUpperCase();
  if (!['CONTINUOUS', 'C', 'STAGGERED', 'S', 'BASELINE', 'B',
    'ORDINATE', 'O', 'RADIUS', 'R', 'DIAMETER', 'D'].includes(mode)) return false;
  let index = 1;
  while (index < parts.length) {
    const word = parts[index].toUpperCase();
    if (word === 'DATUM') {
      if (index + 2 >= parts.length
        || !isSignedDecimal(parts[index + 1]) || !isSignedDecimal(parts[index + 2])) return false;
      index += 3;
    } else if (word === 'SETTINGS') {
      const value = (parts[index + 1] ?? '').toUpperCase();
      if (value !== 'ENDPOINTS' && value !== 'INTERSECTIONS') return false;
      index += 2;
    } else if (word === 'INCREMENT') {
      const value = parts[index + 1];
      if (value === undefined || !isSignedDecimal(value) || Number(value) <= 0) return false;
      index += 2;
    } else if (word === 'EDIT') {
      index += 1;
      const start = index;
      while (index < parts.length && !isQdimKeyword(parts[index])) {
        if (parseUnsigned(parts[index], USIZE_MAX) === null) return false;
        index += 1;
      }
      if (index === start) return false;
    } else {
      return false;
    }
  }
  return true;
}

function isDimspaceArgument(argument: string): boolean {
  const text = argument.trim();
  if (text.startsWith('+') || text.startsWith('-')) return false;
  return isSignedDecimal(text) && Number(text) >= 0;
}

function isWalkArgument(argument: string): boolean {
  return isFiniteFloat(argument.trim());
}

function isLookaroundArgument(argument: string): boolean {
  const parts = tokens(argument);
  return parts.length === 2 && parts.every(isFiniteFloat);
}

function isText3dArgument(argument: string): boolean {
  let rest = argument.trimStart();
  for (let index = 0; index < 5; index += 1) {
    const numberPart = firstToken(rest);
    if (!numberPart || !isFiniteFloat(numberPart.token)) return false;
    rest = numberPart.rest;
  }
  const fontPart = firstToken(rest);
  if (!fontPart) return false;
  return fontPart.rest.trim().length > 0;
}

function isJulianArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (trimmed.length === 0) return false;
  let dateText: string;
  let timeText: string | null;
  const tIndex = trimmed.indexOf('T');
  if (tIndex >= 0) {
    dateText = trimmed.slice(0, tIndex).trim();
    timeText = trimmed.slice(tIndex + 1).trim();
  } else {
    const separated = trimmed.search(/\s/);
    if (separated >= 0) {
      dateText = trimmed.slice(0, separated).trim();
      const rest = trimmed.slice(separated).trim();
      timeText = rest.length > 0 ? rest : null;
    } else {
      dateText = trimmed;
      timeText = null;
    }
  }
  let yearText: string;
  let monthText: string;
  let dayText: string;
  const dash = dateText.indexOf('-');
  const slash = dateText.indexOf('/');
  if (dash >= 0) {
    const rest = dateText.slice(dash + 1);
    const second = rest.indexOf('-');
    if (second < 0) return false;
    yearText = dateText.slice(0, dash);
    monthText = rest.slice(0, second);
    dayText = rest.slice(second + 1);
  } else if (slash >= 0) {
    const rest = dateText.slice(slash + 1);
    const second = rest.indexOf('/');
    if (second < 0) return false;
    yearText = dateText.slice(0, slash);
    monthText = rest.slice(0, second);
    dayText = rest.slice(second + 1);
  } else if (/^[0-9]{8}$/.test(dateText)) {
    yearText = dateText.slice(0, 4);
    monthText = dateText.slice(4, 6);
    dayText = dateText.slice(6);
  } else {
    return false;
  }
  const bounded = (text: string, width: number): number | null => {
    if (text.length !== width || !/^[0-9]+$/.test(text)) return null;
    return Number(text);
  };
  const year = bounded(yearText, 4);
  const month = bounded(monthText, 2);
  const day = bounded(dayText, 2);
  if (year === null || month === null || day === null) return false;
  let hour = 0;
  let minute = 0;
  let second = 0;
  if (timeText !== null) {
    const pieces = timeText.split(':');
    if (pieces.length < 2 || pieces.length > 3) return false;
    const parsedHour = bounded(pieces[0], 2);
    const parsedMinute = bounded(pieces[1], 2);
    const parsedSecond = pieces.length === 3 ? bounded(pieces[2], 2) : 0;
    if (parsedHour === null || parsedMinute === null || parsedSecond === null) return false;
    hour = parsedHour;
    minute = parsedMinute;
    second = parsedSecond;
  }
  if (year < 1 || year > 9999 || month < 1 || month > 12) return false;
  if (hour > 23 || minute > 59 || second > 59) return false;
  const leap = year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);
  const days = [31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month - 1];
  return day >= 1 && day <= days;
}

function isRefsetArgument(argument: string): boolean {
  const text = argument.trim().toUpperCase();
  return text === 'ADD' || text === 'REMOVE';
}

function isRefcloseArgument(argument: string): boolean {
  const text = argument.trim().toUpperCase();
  return text === 'SAVE' || text === 'DISCARD';
}

function isAuditArgument(argument: string): boolean {
  return ['YES', 'Y', 'NO', 'N', 'LOG'].includes(argument.trim().toUpperCase());
}

function isDistArgument(argument: string): boolean {
  return argument.trim().toUpperCase() === 'GUIDE';
}

function isProtractorArgument(argument: string): boolean {
  return argument.trim().toUpperCase() === 'GUIDE';
}

function isFlipArgument(argument: string): boolean {
  return ['X', 'RED', 'Y', 'GREEN', 'Z', 'BLUE'].includes(argument.trim().toUpperCase());
}

/** The 44 shared selectors; inserted after `VPOINT` by the core table spread. */
export const SHARED_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
  '-ARRAY': Object.freeze({ parse: isArrayArgument }),
  ARRAY: Object.freeze({ parse: isArrayArgument }),
  ARRAYCLASSIC: Object.freeze({ parse: isArrayArgument }),
  '-HATCH': Object.freeze({ parse: isHatchArgument }),
  HATCH: Object.freeze({ parse: isHatchArgument }),
  ACADINFO: Object.freeze({ parse: isAcadinfoArgument }),
  ALIGNSPACE: Object.freeze({ parse: isAlignspaceArgument }),
  AUDIT: Object.freeze({ parse: isAuditArgument }),
  BASE: Object.freeze({ parse: isBaseArgument }),
  LIMITS: Object.freeze({ parse: isLimitsArgument }),
  CAMERA: Object.freeze({ parse: isCameraArgument }),
  CENTERMARK: Object.freeze({ parse: isCentermarkArgument }),
  CENTERLINE: Object.freeze({ parse: isCenterlineArgument }),
  CHAMFER: Object.freeze({ parse: isChamferArgument }),
  FILLET: Object.freeze({ parse: isFilletArgument }),
  JOIN: Object.freeze({ parse: isJoinArgument }),
  OFFSET: Object.freeze({ parse: isOffsetArgument }),
  MIRROR: Object.freeze({ parse: isMirrorArgument }),
  EXPLODE: Object.freeze({ parse: isExplodeArgument }),
  CVPORT: Object.freeze({ parse: isCvportArgument }),
  ELEV: Object.freeze({ parse: isElevArgument }),
  FSMODE: Object.freeze({ parse: isFsmodeArgument }),
  MSTRETCH: Object.freeze({ parse: isMstretchArgument }),
  VPSYNC: Object.freeze({ parse: isVpsyncArgument }),
  LAYFRZ: Object.freeze({ parse: isLayfrzArgument }),
  VPLAYER: Object.freeze({ parse: isVplayerArgument }),
  DIMSPACE: Object.freeze({ parse: isDimspaceArgument }),
  QDIM: Object.freeze({ parse: isQdimArgument }),
  DIST: Object.freeze({ parse: isDistArgument }),
  PROTRACTOR: Object.freeze({ parse: isProtractorArgument }),
  FLIP: Object.freeze({ parse: isFlipArgument }),
  JULIAN: Object.freeze({ parse: isJulianArgument }),
  MINSERT: Object.freeze({ parse: isMinsertArgument }),
  SHAPE: Object.freeze({ parse: isShapeArgument }),
  MLEADER: Object.freeze({ parse: isMleaderArgument }),
  OVERKILL: Object.freeze({ parse: isOverkillArgument }),
  WIPEOUT: Object.freeze({ parse: isWipeoutArgument }),
  TEXTMASK: Object.freeze({ parse: isTextmaskArgument }),
  TXT2MTXT: Object.freeze({ parse: isTxt2mtextArgument }),
  WALK: Object.freeze({ parse: isWalkArgument }),
  LOOKAROUND: Object.freeze({ parse: isLookaroundArgument }),
  TEXT3D: Object.freeze({ parse: isText3dArgument }),
  REFSET: Object.freeze({ parse: isRefsetArgument }),
  REFCLOSE: Object.freeze({ parse: isRefcloseArgument }),
});
