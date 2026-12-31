// Split out of `argument-shared-grammar.ts` (piece 2) to keep both files within the 500-line gate.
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
    style: false, dogleg: false, doglegAngle: false, attachment: false, textAngle: false,
    pathType: false, content: false,
  };
  while (true) {
    const wordPart = firstToken(rest);
    if (!wordPart) return false;
    const word = wordPart.token.toUpperCase();
    if (!['TEXTANGLE', 'ANGLE', 'STYLE', 'DOGLEG', 'DOGLEGANGLE', 'CONTENT', 'PATHTYPE', 'ATTACH', 'PATH'].includes(word)) break;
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
    } else if (word === 'PATHTYPE') {
      if (seen.pathType) return false;
      seen.pathType = true;
      const path = valuePart.token.toUpperCase();
      if (path !== 'LINE' && path !== 'SPLINE') return false;
      rest = valuePart.rest;
    } else if (word === 'PATH') {
      // `PATH <count> <x1> <y1> … <xcount> <ycount>` mirrors the host's
      // multi-vertex creation form: a plain non-negative integer count bounded
      // by the creation budget (2..=64), then exactly `2*count` signed decimals;
      // the rest is the annotation text (free form). `PATH` ends the option
      // prefix, exactly like the coordinate run of the legacy form.
      if (!/^[0-9]+$/.test(valuePart.token)) return false;
      const count = Number(valuePart.token);
      if (count < 2 || count > 64) return false;
      rest = valuePart.rest;
      for (let index = 0; index < count; index += 1) {
        const x = firstToken(rest);
        if (!x || !isSignedDecimal(x.token)) return false;
        const y = firstToken(x.rest);
        if (!y || !isSignedDecimal(y.token)) return false;
        rest = y.rest;
      }
      return true;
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
export { ARRAY_CAP, HATCH_PATTERNS, OVERKILL_IGNORE, U32_MAX, USIZE_MAX, firstToken, isAcadinfoArgument, isAlignspaceArgument, isArrayArgument, isAttachmentCode, isBaseArgument, isCameraArgument, isCenterlineArgument, isCentermarkArgument, isChamferArgument, isCvportArgument, isElevArgument, isExplodeArgument, isFilletArgument, isFiniteFloat, isFsmodeArgument, isHatchArgument, isJoinArgument, isLayfrzArgument, isLimitsArgument, isMinsertArgument, isMirrorArgument, isMleaderArgument, isMstretchArgument, isOffsetArgument, isOverkillArgument, isPositiveU32Count, isShapeArgument, isVplayerArgument, isVpsyncArgument, isWipeoutArgument, isYesNo, parseDigits, parsePlainDecimals, parseUnsigned };
