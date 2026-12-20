// Pure row/answer normalisation and presentation helpers for the layers palette.
import { WAITING_CODE } from './layers-wire.ts';
import type { LayerColor, LayerRow, LayersAnswer } from './layers-wire.ts';

/** A plain JSON object, or `null` for anything else (arrays included). */
export function recordOf(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null;
}

/**
 * The typed word that opens the floating palette window.
 *
 * It is a chrome-local selector, like `PROPERTIES`: the command line intercepts
 * it **before** the router, so no `cad_command` is ever sent for it. The router
 * knows the layer *operations* (`TOGGLELAYER`, `SETLAYERS`, `RESTORELAYERS`,
 * `SETACTIVELAYER`) but not a payload-free `LAYER`, which is why the chrome
 * answers the word itself.
 */
export function isLayersCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'LAYER';
}

/** The answer for "the host could not be asked at all". */
export const EMPTY_LAYERS_ANSWER: LayersAnswer = Object.freeze({ layers: [], active: null, overridden: 0 });

/**
 * Normalise one `cad_layers` answer.
 *
 * The host is the authority: nothing is added, inferred or re-ordered. A row is
 * kept only when it has a non-empty string name (a row without a name can neither
 * be shown nor addressed) and a repeated name is dropped after its first
 * occurrence, because two rows with one name are one layer. Missing booleans read
 * as `false` and missing strings as `''` — the contract always sends them, so this
 * only matters for a host that answered something unexpected, and claiming an eye
 * state or a colour it did not send would be worse than showing the plain row.
 */
export function parseLayersAnswer(answer: unknown): LayersAnswer {
  const source = recordOf(answer);
  const rows: unknown[] = Array.isArray(source?.layers) ? source.layers : [];
  const seen = new Set<string>();
  const layers: LayerRow[] = [];
  for (const row of rows) {
    const fields = recordOf(row);
    if (!fields) continue;
    const name = typeof fields.name === 'string' ? fields.name : '';
    if (!name || seen.has(name)) continue;
    seen.add(name);
    layers.push({
      name,
      visible: fields.visible === true,
      databaseVisible: fields.databaseVisible === true,
      overridden: fields.overridden === true,
      current: fields.current === true,
      used: fields.used === true,
      color: parseLayerColor(fields.color),
      linetype: textOf(fields.linetype),
      lineweight: textOf(fields.lineweight),
      transparency: textOf(fields.transparency),
      locked: fields.locked === true,
      frozen: fields.frozen === true,
      off: fields.off === true,
      plottable: fields.plottable === true,
      // Additive row facts for the predefined origin/override filters. A host
      // that predates them omits the field, which reads as `false` rather than
      // being inferred from the layer name or the other flags.
      xrefDependent: fields.xrefDependent === true,
      viewportOverridden: fields.viewportOverridden === true,
    });
  }
  const active = typeof source?.active === 'string' && source.active ? source.active : null;
  // The counter is the host's number when it sent a usable one; otherwise it is
  // counted from the rows of the same answer (never estimated).
  const reported = source?.overridden;
  const overridden = typeof reported === 'number' && Number.isSafeInteger(reported) && reported >= 0
    ? reported
    : overrideCount(layers);
  return { layers, active, overridden };
}

/** A non-empty string field, or `''` (never a fabricated value). */
function textOf(value: unknown): string {
  return typeof value === 'string' ? value : '';
}

/** The `#rrggbb` shape a colour must have to be paintable as CSS. */
export const RGB_PATTERN = /^#[0-9a-fA-F]{6}$/;

/**
 * Normalise one row's `color`.
 *
 * `aci` is kept only when it is a safe integer index (`1..=255`); `rgb` only when
 * it is a real `#rrggbb`. Anything else answers `{aci: null, rgb: ''}` — the row
 * has no colour it can honestly paint, and an empty `rgb` makes a consumer fall
 * back to [`layerTone`] instead of a fabricated swatch.
 */
export function parseLayerColor(value: unknown): LayerColor {
  const fields = recordOf(value);
  const aci = fields?.aci;
  const rgb = fields?.rgb;
  return {
    aci: typeof aci === 'number' && Number.isSafeInteger(aci) && aci >= 1 && aci <= 255 ? aci : null,
    rgb: typeof rgb === 'string' && RGB_PATTERN.test(rgb) ? rgb.toLowerCase() : '',
  };
}

/**
 * The rows whose **effective** visibility is on (database flag plus a temporary
 * override). The palette deliberately lists hidden layers too — a hidden layer has
 * to stay reachable to be turned back on — so this is a projection for callers
 * that need the eye state, never the palette's row source.
 */
export function visibleLayers(layers: LayerRow[] | null | undefined): LayerRow[] {
  return (Array.isArray(layers) ? layers : []).filter(layer => layer?.visible === true);
}

/** Characters that switch a trimmed layer search from substring to wildcard. */
const LAYER_WILDCARD_TRIGGER = /[*?#@.~[\]`]/;

function escapeRegexLiteral(char: string): string {
  return /[\\^$.*+?()[\]{}|]/.test(char) ? `\\${char}` : char;
}

function escapeClassLiteral(char: string): string {
  return /[\\\]^\-]/.test(char) ? `\\${char}` : char;
}

/**
 * Compile one AutoCAD wildcard pattern to an anchored regex source.
 * Returns `null` when the pattern cannot be compiled (a lone `~`, for
 * example), so the caller keeps the plain substring rule.
 *
 * Official AutoCAD 2024 wildcard syntax (Layer Properties Manager, Search for
 * Layer): `#` digit, `@` letter, `.` non-alphanumeric, `*` any run, `?` one
 * character, leading `~` negates the pattern, `[...]` character set with
 * `[~...]` negation and `[A-G]` ranges, and backquote reads the next character
 * literally. Everything else is a literal character.
 */
function compileLayerWildcard(query: string): string | null {
  const chars = Array.from(query);
  let index = 0;
  let negate = false;
  if (chars[0] === '~') {
    negate = true;
    index = 1;
  }
  if (index >= chars.length) return null;
  let source = '';
  while (index < chars.length) {
    const char = chars[index];
    if (char === '`') {
      if (index + 1 < chars.length) {
        source += escapeRegexLiteral(chars[index + 1]);
        index += 2;
      } else {
        source += '`';
        index += 1;
      }
      continue;
    }
    if (char === '[') {
      let cursor = index + 1;
      const tokens: Array<{ ch: string; literal: boolean }> = [];
      let closed = false;
      while (cursor < chars.length) {
        if (chars[cursor] === '`' && cursor + 1 < chars.length) {
          tokens.push({ ch: chars[cursor + 1], literal: true });
          cursor += 2;
          continue;
        }
        if (chars[cursor] === ']') {
          closed = true;
          cursor += 1;
          break;
        }
        tokens.push({ ch: chars[cursor], literal: false });
        cursor += 1;
      }
      if (closed && tokens.length > 0) {
        let innerNegate = false;
        let tokenIndex = 0;
        if (!tokens[0].literal && tokens[0].ch === '~') {
          innerNegate = true;
          tokenIndex = 1;
        }
        let body = '';
        while (tokenIndex < tokens.length) {
          const token = tokens[tokenIndex];
          const dash = tokens[tokenIndex + 1];
          const endToken = tokens[tokenIndex + 2];
          const isRange = tokenIndex + 2 < tokens.length
            && dash !== undefined && !dash.literal && dash.ch === '-'
            && endToken !== undefined && !endToken.literal
            && !token.literal && token.ch !== '-' && endToken.ch !== '-';
          if (isRange) {
            body += `${escapeClassLiteral(token.ch)}-${escapeClassLiteral(endToken.ch)}`;
            tokenIndex += 3;
          } else {
            body += escapeClassLiteral(token.ch);
            tokenIndex += 1;
          }
        }
        if (body.length > 0) {
          source += `[${innerNegate ? '^' : ''}${body}]`;
          index = cursor;
          continue;
        }
      }
      source += '\\[';
      index += 1;
      continue;
    }
    if (char === '*') source += '.*';
    else if (char === '?') source += '.';
    else if (char === '#') source += '[0-9]';
    else if (char === '@') source += '[A-Za-z]';
    else if (char === '.') source += '[^A-Za-z0-9]';
    else source += escapeRegexLiteral(char);
    index += 1;
  }
  if (negate) return `^(?!(?:${source})$)[\\s\\S]*$`;
  return `^${source}$`;
}

/**
 * Compile a layer-name filter with AutoCAD wildcard syntax when the trimmed
 * needle contains a wildcard character; `null` keeps the plain
 * case-insensitive substring rule. Every other regex metacharacter is literal,
 * so names such as `A+B` stay searchable.
 */
export function layerNamePattern(needle: unknown): RegExp | null {
  const query = String(needle ?? '').trim();
  if (!query || !LAYER_WILDCARD_TRIGGER.test(query)) return null;
  const source = compileLayerWildcard(query);
  if (source === null) return null;
  return new RegExp(source, 'i');
}

/**
 * Case-insensitive layer-name filter. A plain needle is a substring match; a
 * needle containing an AutoCAD wildcard is a whole-name pattern (`h*`,
 * `*wall*`, `?all`, `#`, `@`, `.`, `~*wall*`, `[A-G]*`). A trimmed empty needle
 * returns the very same array (no copy, no re-render churn); an empty list is
 * never turned into a placeholder row.
 */
export function filterLayers(layers: LayerRow[] | null | undefined, needle: unknown): LayerRow[] {
  const rows = Array.isArray(layers) ? layers : [];
  const query = String(needle ?? '').trim();
  if (!query) return rows;
  const pattern = layerNamePattern(query);
  if (pattern !== null) {
    return rows.filter(layer => pattern.test(String(layer?.name ?? '')));
  }
  const lower = query.toLowerCase();
  return rows.filter(layer => String(layer?.name ?? '').toLowerCase().includes(lower));
}

/** How many layers carry a temporary visibility override. */
export function overrideCount(layers: LayerRow[] | null | undefined): number {
  return (Array.isArray(layers) ? layers : []).filter(layer => layer?.overridden === true).length;
}

/**
 * FNV-1a over the layer name: the stable input of [`layerTone`].
 *
 * A hash, not a semantic: the same name always answers the same number, and a
 * different name almost always answers a different one.
 */
export function layerNameHash(name: unknown): number {
  const text = String(name ?? '');
  let hash = 0x811c9dc5;
  for (let index = 0; index < text.length; index += 1) {
    hash ^= text.charCodeAt(index);
    hash = Math.imul(hash, 0x01000193) >>> 0;
  }
  return hash >>> 0;
}

/** The identity dot's saturation/lightness: muted on purpose (see `layerTone`). */
const TONE_SATURATION = 0.24;
const TONE_LIGHTNESS = 0.62;

/** One layer's identity dot: a hue plus the `#rrggbb` it renders as. */
export interface LayerTone {
  readonly hue: number;
  readonly color: string;
}

function hslToHex(hue: number, saturation: number, lightness: number): string {
  const channel = (offset: number): string => {
    const k = (offset + hue / 30) % 12;
    const amplitude = saturation * Math.min(lightness, 1 - lightness);
    const value = lightness - amplitude * Math.max(-1, Math.min(k - 3, Math.min(9 - k, 1)));
    return Math.round(value * 255).toString(16).padStart(2, '0');
  };
  return `#${channel(0)}${channel(8)}${channel(4)}`;
}

/**
 * A stable per-layer swatch, derived from the layer **name**.
 *
 * This is **not** the drawing's layer colour. The real stored colour *is* on the
 * wire now (`LayerRow.color`, `#rrggbb` plus the ACI identity), so a surface that
 * wants the real colour paints `row.color.rgb` — this function is the palette's
 * current identity dot, kept until the layer palette switches to the stored
 * colour. What it is instead is a marker: the same muted hue for the same name on
 * every open, so a row stays recognisable even when the host reported no usable
 * colour (`color.rgb === ''`). Deliberately low saturation and mid lightness: it
 * reads as a marker next to the name, not as a colour sample a user could mistake
 * for their own layer colour.
 *
 * Accepts a layer object or a bare name. Returns `{ hue, color }` where `color` is
 * a `#rrggbb` string (computed here rather than as a CSS `hsl()` so the value does
 * not depend on the webview's colour-syntax support).
 */
export function layerTone(layer: string | { readonly name?: unknown } | null | undefined): LayerTone {
  const name = typeof layer === 'string' ? layer : layer?.name;
  const hash = layerNameHash(name);
  const hue = hash % 360;
  return { hue, color: hslToHex(hue, TONE_SATURATION, TONE_LIGHTNESS) };
}

/**
 * Step a list cursor with wraparound, for `ArrowUp`/`ArrowDown`/`Home`/`End`.
 *
 * `current` outside `0..count-1` means "no row is focused": a positive step then
 * lands on the first row and a negative one on the last, which is exactly what
 * `Home` (`nextFocusIndex(-1, 1, n)`) and `End` (`nextFocusIndex(-1, -1, n)`)
 * need. An empty list has no position, so it answers `-1`.
 */
export function nextFocusIndex(current: unknown, delta: unknown, count: unknown): number {
  const size = typeof count === 'number' && Number.isSafeInteger(count) && count > 0 ? count : 0;
  if (!size) return -1;
  const step = typeof delta === 'number' && Number.isSafeInteger(delta) ? delta : 0;
  const at = typeof current === 'number' && Number.isSafeInteger(current) ? current : -1;
  if (at < 0 || at >= size) return step < 0 ? size - 1 : 0;
  return ((at + step) % size + size) % size;
}

/** The raw text of an IPC failure, never empty. */
export function reasonText(error: unknown): string {
  const text = error instanceof Error ? error.message : String(error ?? '');
  return text || 'unknown';
}

/**
 * The machine code at the front of a host error string.
 *
 * The host answers `layer.unknown: WALLS`, `cad_waiting` or
 * `unsupported_on_surface_mode`, so the code is everything up to the first `: `
 * separator (or the whole trimmed text when there is none). Kept separate from
 * the sentence so one refusal code can be recognised without parsing prose.
 */
export function errorCode(text: unknown): string {
  const raw = String(text ?? '').trim();
  if (!raw) return '';
  const separator = raw.indexOf(':');
  return (separator === -1 ? raw : raw.slice(0, separator)).trim();
}

/** Whether a failure reason is the host's "no session yet" answer. */
export function isWaitingError(reason: unknown): boolean {
  return errorCode(reason) === WAITING_CODE;
}

/**
 * Whether a mutation ack admitted the request.
 *
 * The contract words the ack as `{ accepted: true }` — **queued**, never applied —
 * and a refusal throws instead of answering. The older shape also allowed an
 * `admitted` flag, so both spellings are honoured; only an ack that explicitly
 * says `false` is read as a refusal, and an ack with neither flag is not treated
 * as a stronger promise than "the host took it".
 */
export function ackAdmitted(ack: unknown): boolean {
  const fields = recordOf(ack);
  if (!fields) return true;
  return fields.admitted !== false && fields.accepted !== false;
}
