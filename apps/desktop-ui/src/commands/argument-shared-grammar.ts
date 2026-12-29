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
import { ARRAY_CAP, HATCH_PATTERNS, OVERKILL_IGNORE, U32_MAX, USIZE_MAX, firstToken, isAcadinfoArgument, isAlignspaceArgument, isArrayArgument, isAttachmentCode, isBaseArgument, isCameraArgument, isCenterlineArgument, isCentermarkArgument, isChamferArgument, isCvportArgument, isElevArgument, isExplodeArgument, isFilletArgument, isFiniteFloat, isFsmodeArgument, isHatchArgument, isJoinArgument, isLayfrzArgument, isLimitsArgument, isMinsertArgument, isMirrorArgument, isMleaderArgument, isMstretchArgument, isOffsetArgument, isOverkillArgument, isPositiveU32Count, isShapeArgument, isVplayerArgument, isVpsyncArgument, isWipeoutArgument, isYesNo, parseDigits, parsePlainDecimals, parseUnsigned } from "./u32-max.ts";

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
