// Local syntax predicates for the block-attribute command lines (ADR-0055 M3).
//
// These mirror `cad-ui-core`'s parser (`session::commands::attribute`) only far
// enough to decide whether a line *looks like* the documented form. The host is
// the semantic authority: it resolves the block/tag, refuses constants and
// locked positions, and owns every write. A line admitted here can still be
// refused by the router, and a malformed line never reaches it.

import { splitQuotedTokens } from './argument-extras-grammar.ts';

const DEFINITION_OPTIONS = new Set([
  'PROMPT', 'POSITION', 'HEIGHT', 'ROTATION', 'ORDER', 'WIDTH', 'WRAP', 'OBLIQUE',
  'STYLE', 'JUSTIFY', 'CONSTANT', 'INVISIBLE', 'VERIFY', 'PRESET', 'LOCK', 'LOCKPOSITION',
  'ANNOTATIVE', 'BACKWARDS', 'UPSIDE_DOWN', 'UPSIDEDOWN', 'MULTILINE', 'MULTI',
]);
const BOOLEAN_TOKENS = new Set(['ON', 'OFF', 'TRUE', 'FALSE', '1', '0', 'YES', 'NO']);
const ALIGN_H = new Set(['LEFT', 'L', 'CENTER', 'CENTRE', 'CENTERED', 'C', 'RIGHT', 'R']);
const ALIGN_V = new Set(['BASELINE', 'BASE', 'B', 'BOTTOM', 'MIDDLE', 'MID', 'M', 'TOP', 'T']);
const ENHANCED_OPTIONS = new Set([
  'POSITION', 'HEIGHT', 'ROTATION', 'WIDTH', 'OBLIQUE', 'WRAP', 'STYLE', 'JUSTIFY',
  'ANNOTATIVE', 'BACKWARDS', 'UPSIDE_DOWN', 'UPSIDEDOWN', 'LAYER', 'COLOR',
  'LINETYPE', 'LINEWEIGHT',
]);

function number(token: string | undefined): boolean {
  if (token === undefined || token.length === 0) return false;
  return Number.isFinite(Number(token));
}

/** `ATTDEF`/`-ATTDEF`/`ATTREDEF <block> <tag> <default> [options]`. */
export function isAttributeDefinitionArgument(text: string): boolean {
  const tokens = splitQuotedTokens(text);
  if (!tokens || tokens.length < 3) return false;
  if (!tokens[0].trim() || !tokens[1].trim()) return false;
  let index = 3;
  while (index < tokens.length) {
    const option = tokens[index].toUpperCase();
    index += 1;
    switch (option) {
      case 'PROMPT':
        if (index >= tokens.length) return false;
        index += 1;
        break;
      case 'POSITION':
        if (!number(tokens[index]) || !number(tokens[index + 1])) return false;
        index += 2;
        if (index < tokens.length && !DEFINITION_OPTIONS.has(tokens[index].toUpperCase())) {
          if (!number(tokens[index])) return false;
          index += 1;
        }
        break;
      case 'HEIGHT':
      case 'ROTATION':
      case 'ORDER':
      case 'WIDTH':
      case 'WRAP':
      case 'OBLIQUE':
        if (!number(tokens[index])) return false;
        index += 1;
        break;
      case 'STYLE':
        if (index >= tokens.length || !tokens[index].trim()) return false;
        index += 1;
        break;
      case 'JUSTIFY':
        if (!ALIGN_H.has((tokens[index] ?? '').toUpperCase())) return false;
        if (!ALIGN_V.has((tokens[index + 1] ?? '').toUpperCase())) return false;
        index += 2;
        break;
      case 'CONSTANT':
      case 'INVISIBLE':
      case 'VERIFY':
      case 'PRESET':
      case 'LOCK':
      case 'LOCKPOSITION':
      case 'ANNOTATIVE':
      case 'BACKWARDS':
      case 'UPSIDE_DOWN':
      case 'UPSIDEDOWN':
        break;
      case 'MULTILINE':
      case 'MULTI':
        // `MULTILINE ON|OFF` or the bare `MULTILINE` switch.
        if (index < tokens.length
          && BOOLEAN_TOKENS.has(tokens[index].toUpperCase())) {
          index += 1;
        }
        break;
      default:
        return false;
    }
  }
  return true;
}

/** `ATTEDIT`/`-ATTEDIT`/`ATTIPEDIT`/`GATTE <block> <tag> <value>`. */
export function isAttributeEditArgument(text: string): boolean {
  const tokens = splitQuotedTokens(text);
  return !!tokens && tokens.length === 3 && !!tokens[0].trim() && !!tokens[1].trim();
}

/**
 * `EATTEDIT <block> <tag>=<value> [options]` with the Text Options and
 * Properties options the host parser accepts.
 */
export function isEnhancedAttributeEditArgument(text: string): boolean {
  const tokens = splitQuotedTokens(text);
  if (!tokens || tokens.length < 2 || !tokens[0].trim()) return false;
  let assignments = 0;
  let index = 1;
  while (index < tokens.length) {
    const option = tokens[index].toUpperCase();
    if (option === 'POSITION') {
      if (!number(tokens[index + 1]) || !number(tokens[index + 2])) return false;
      index += 3;
      if (index < tokens.length
        && !tokens[index].includes('=')
        && !ENHANCED_OPTIONS.has(tokens[index].toUpperCase())) {
        if (!number(tokens[index])) return false;
        index += 1;
      }
      continue;
    }
    if (option === 'HEIGHT' || option === 'ROTATION') {
      if (!number(tokens[index + 1])) return false;
      index += 2;
      continue;
    }
    if (option === 'WIDTH') {
      if (!number(tokens[index + 1]) || Number(tokens[index + 1]) <= 0) return false;
      index += 2;
      continue;
    }
    if (option === 'OBLIQUE' || option === 'WRAP') {
      if (!number(tokens[index + 1])) return false;
      if (option === 'WRAP' && Number(tokens[index + 1]) < 0) return false;
      index += 2;
      continue;
    }
    if (option === 'STYLE') {
      if (index + 1 >= tokens.length || !tokens[index + 1].trim()) return false;
      index += 2;
      continue;
    }
    if (option === 'JUSTIFY') {
      if (!ALIGN_H.has((tokens[index + 1] ?? '').toUpperCase())) return false;
      if (!ALIGN_V.has((tokens[index + 2] ?? '').toUpperCase())) return false;
      index += 3;
      continue;
    }
    if (option === 'ANNOTATIVE' || option === 'BACKWARDS'
      || option === 'UPSIDE_DOWN' || option === 'UPSIDEDOWN') {
      const next = (tokens[index + 1] ?? '').toUpperCase();
      if (!BOOLEAN_TOKENS.has(next)) return false;
      index += 2;
      continue;
    }
    if (option === 'LAYER' || option === 'COLOR' || option === 'LINETYPE' || option === 'LINEWEIGHT') {
      if (index + 1 >= tokens.length || !tokens[index + 1].trim()) return false;
      index += 2;
      continue;
    }
    const token = tokens[index];
    if (!token.includes('=') || !token.split('=')[0].trim()) return false;
    assignments += 1;
    index += 1;
  }
  return assignments > 0;
}

/** `ATTSYNC <block>`. */
export function isAttributeSyncArgument(text: string): boolean {
  const tokens = splitQuotedTokens(text);
  return !!tokens && tokens.length === 1 && !!tokens[0].trim();
}

/** `BATTORDER <block> <tag>,<tag>,...`. */
export function isAttributeOrderArgument(text: string): boolean {
  const tokens = splitQuotedTokens(text);
  if (!tokens || tokens.length < 2 || !tokens[0].trim()) return false;
  return tokens.slice(1).every(token => token.split(',').every(tag => !!tag.trim()));
}

/** `ATTDISP NORMAL|ON|OFF`. */
export function isAttributeDisplayArgument(text: string): boolean {
  return ['NORMAL', 'N', 'ON', 'OFF'].includes(text.trim().toUpperCase());
}

// The mode tokens the host's `MODES` grammar really decodes (including the
// minor-74 multi-line flag). Every other token is outside the grammar.
const BATTMAN_MODE_TOKENS = new Set([
  'INVISIBLE', 'CONSTANT', 'VERIFY', 'PRESET', 'LOCK', 'LOCKPOSITION', 'ANNOTATIVE',
  'MULTILINE', 'MULTIPLE', 'MULTI',
]);

function isAttributeModesArgument(token: string): boolean {
  const parts = token.split(',').map(part => part.trim());
  if (parts.length === 0 || parts.some(part => part.length === 0)) return false;
  if (parts.length === 1 && parts[0].toUpperCase() === 'NONE') return true;
  return parts.every(part => BATTMAN_MODE_TOKENS.has(part.toUpperCase()));
}

/**
 * `BATTMAN EDIT <block> <tag> [TAG <new>] [PROMPT <text>] [DEFAULT <text>]
 * [MODES <list>]`, `BATTMAN REMOVE <block> <tag>`, `BATTMAN APPLY <block>`
 * or `BATTMAN SETTINGS APPLY ON|OFF`.
 *
 * The argument starts with the subcommand; only the edit/remove/apply forms
 * and the exact settings-switch form are in the grammar. Duplicate fields, an
 * empty tag and unmodelled options are refused before IPC, exactly like the
 * host parser refuses them.
 */
export function isBattmanArgument(text: string): boolean {
  const tokens = splitQuotedTokens(text);
  if (!tokens || tokens.length < 2) return false;
  const subcommand = tokens[0].toUpperCase();
  if (subcommand === 'REMOVE') {
    return tokens.length === 3 && !!tokens[1].trim() && !!tokens[2].trim();
  }
  if (subcommand === 'APPLY') {
    return tokens.length === 2 && !!tokens[1].trim();
  }
  if (subcommand === 'SETTINGS') {
    return tokens.length === 3
      && tokens[1].trim().toUpperCase() === 'APPLY'
      && ['ON', 'OFF'].includes(tokens[2].trim().toUpperCase());
  }
  if (subcommand !== 'EDIT') return false;
  if (tokens.length < 3 || !tokens[1].trim() || !tokens[2].trim()) return false;
  let index = 3;
  let fields = 0;
  let seenTag = false;
  let seenPrompt = false;
  let seenDefault = false;
  let seenModes = false;
  while (index < tokens.length) {
    const option = tokens[index].toUpperCase();
    index += 1;
    switch (option) {
      case 'TAG':
        if (seenTag) return false;
        if (index >= tokens.length || !tokens[index].trim()) return false;
        seenTag = true;
        index += 1;
        fields += 1;
        break;
      case 'PROMPT':
        if (seenPrompt || index >= tokens.length) return false;
        seenPrompt = true;
        index += 1;
        fields += 1;
        break;
      case 'DEFAULT':
        if (seenDefault || index >= tokens.length) return false;
        seenDefault = true;
        index += 1;
        fields += 1;
        break;
      case 'MODES': {
        if (seenModes) return false;
        const list = tokens[index];
        if (list === undefined || !isAttributeModesArgument(list)) return false;
        seenModes = true;
        index += 1;
        fields += 1;
        break;
      }
      default:
        return false;
    }
  }
  return fields > 0;
}

/**
 * `ATTOUT <path.csv>` / `ATTIN <path.csv>`: the whole remainder is one path.
 *
 * There is no second argument, so a path with spaces is legal and every byte
 * after the selector belongs to it. The host grammar
 * (`parse_attribute_file_argument`) takes the trimmed remainder, refuses an
 * empty path or one containing NUL, and requires the extension to be `.csv`
 * (case-insensitive). The same shape is checked here: the host still owns the
 * `attout.path`/`attin.path` refusal, the file access and the
 * `unsupported-runtime: attout`/`attin` capability answer, so nothing is
 * resolved or stat'ed locally.
 */
export function isAttributeFilePathArgument(text: string): boolean {
  const path = text.trim();
  return path.length > 0 && !path.includes('\0') && /\.csv$/i.test(path);
}

const ATTRIBUTE_EXTRACTION_FORMATS = new Set(['CDF', 'SDF', 'DXF']);

/** A path token: non-empty and free of C0/C1 control characters. */
function isCleanExtractPath(token: string | undefined): token is string {
  return token !== undefined && token.length > 0 && !/[\u0000-\u001f\u007f-\u009f]/.test(token);
}

/**
 * `ATTEXT` / `-EATTEXT` / `EATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]`.
 *
 * The output path is the first double-quote-aware token; options follow in
 * either order, each at most once: a case-insensitive format token
 * (`CDF`/`SDF`/`DXF`, default `CDF`) and `TEMPLATE <path>` (the keyword is
 * case-insensitive, the path keeps its spelling). This mirrors the host's
 * `parse_attribute_extraction_argument` only as a local admission aid: the
 * host still owns every semantic refusal (`attext.template_required`,
 * `attext.path`, the template grammar, the selection and every file failure).
 * `DXF` is a real bounded ASCII DXF extraction format (with or without a
 * template) and CDF/SDF/DXF all go through the same host lane; a template-less
 * `SDF` line is forwarded and answered there by name rather than hidden here.
 */
export function isAttributeExtractionArgument(text: string): boolean {
  const tokens = splitQuotedTokens(text);
  if (!tokens || tokens.length === 0) return false;
  if (!isCleanExtractPath(tokens[0])) return false;
  let formatSeen = false;
  let templateSeen = false;
  let index = 1;
  while (index < tokens.length) {
    const option = tokens[index].toUpperCase();
    if (ATTRIBUTE_EXTRACTION_FORMATS.has(option)) {
      if (formatSeen) return false;
      formatSeen = true;
      index += 1;
      continue;
    }
    if (option === 'TEMPLATE') {
      if (templateSeen) return false;
      templateSeen = true;
      index += 1;
      if (!isCleanExtractPath(tokens[index])) return false;
      index += 1;
      continue;
    }
    return false;
  }
  return true;
}

/** The typed-argument spec rows `argument-commands.ts` spreads into its table. */
export const ATTRIBUTE_ARGUMENT_COMMANDS = Object.freeze({
  ATTDEF: Object.freeze({ parse: isAttributeDefinitionArgument }),
  '-ATTDEF': Object.freeze({ parse: isAttributeDefinitionArgument }),
  ATTREDEF: Object.freeze({ parse: isAttributeDefinitionArgument }),
  ATTEDIT: Object.freeze({ parse: isAttributeEditArgument }),
  '-ATTEDIT': Object.freeze({ parse: isAttributeEditArgument }),
  ATTIPEDIT: Object.freeze({ parse: isAttributeEditArgument }),
  GATTE: Object.freeze({ parse: isAttributeEditArgument }),
  EATTEDIT: Object.freeze({ parse: isEnhancedAttributeEditArgument }),
  ATTSYNC: Object.freeze({ parse: isAttributeSyncArgument }),
  BATTORDER: Object.freeze({ parse: isAttributeOrderArgument }),
  ATTDISP: Object.freeze({ parse: isAttributeDisplayArgument }),
  // `BATTMAN EDIT|REMOVE ...`: the manager's typed definition writes. A bare
  // `BATTMAN` keeps the report/dialog path and is not intercepted here.
  BATTMAN: Object.freeze({ parse: isBattmanArgument }),
  // The file half of the family. The typed path is the only form; a bare
  // selector keeps the Wave-5 named refusal, so `requiresArgument` makes
  // admission answer the shared `command.unsupported` before IPC.
  ATTOUT: Object.freeze({ parse: isAttributeFilePathArgument, requiresArgument: true }),
  ATTIN: Object.freeze({ parse: isAttributeFilePathArgument, requiresArgument: true }),
  // Classic attribute extraction (`ATTEXT` / `-EATTEXT` / `EATTEXT`): typed
  // only, same bare-form rule as `ATTOUT`/`ATTIN`; `-ATTEXT` keeps its host
  // refusal and is deliberately absent here.
  ATTEXT: Object.freeze({ parse: isAttributeExtractionArgument, requiresArgument: true }),
  '-EATTEXT': Object.freeze({ parse: isAttributeExtractionArgument, requiresArgument: true }),
  EATTEXT: Object.freeze({ parse: isAttributeExtractionArgument, requiresArgument: true }),
});
