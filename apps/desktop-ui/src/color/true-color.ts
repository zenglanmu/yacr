// Pure helpers for the Select Color popover's **True Color** tab.
//
// No DOM, no React: the component is layout, this module is the arithmetic and
// the grammar hand-off, so every rule below is unit-testable under `node --test`.
//
// The one rule it keeps: **the tab never invents a write syntax.** The draft is
// built as a lowercase `#rrggbb`, and that exact spelling is handed to the
// caller's own `custom` grammar check. `onPick` only ever receives that check's
// answer (`trueColorPick`), which is the same value the surface's free-form entry
// would have produced — so a surface whose grammar refuses `#rrggbb` gets an empty
// string and the tab stays unavailable rather than bypassing its parser.

/** One RGB triple: integer channels `0..=255`. */
export interface RgbColor {
  readonly r: number;
  readonly g: number;
  readonly b: number;
}

/** One HSL triple: hue `0..=360`, saturation and luminance `0..=100`. */
export interface HslColor {
  readonly h: number;
  readonly s: number;
  readonly l: number;
}

/** The caller's free-form grammar check (`text -> wire value`, `''` = refused). */
export type ColorGrammar = (text: string) => string;

/** A user-editable RGB draft: the three text fields as typed. */
export interface RgbFields {
  readonly r: string;
  readonly g: string;
  readonly b: string;
}

/** A user-editable HSL draft: the three text fields as typed. */
export interface HslFields {
  readonly h: string;
  readonly s: string;
  readonly l: string;
}

/** A whole number `0..=255` from one field's text; `null` when it is not one. */
export function parseColorChannel(text: unknown): number | null {
  if (typeof text !== 'string') return null;
  const trimmed = text.trim();
  if (!/^\d{1,3}$/.test(trimmed)) return null;
  const value = Number(trimmed);
  return Number.isSafeInteger(value) && value >= 0 && value <= 255 ? value : null;
}

/** A whole hue `0..=360` from one field's text; `null` when it is not one. */
export function parseHue(text: unknown): number | null {
  if (typeof text !== 'string') return null;
  const trimmed = text.trim();
  if (!/^\d{1,3}$/.test(trimmed)) return null;
  const value = Number(trimmed);
  return Number.isSafeInteger(value) && value >= 0 && value <= 360 ? value : null;
}

/** A whole percentage `0..=100` from one field's text; `null` when it is not one. */
export function parsePercent(text: unknown): number | null {
  if (typeof text !== 'string') return null;
  const trimmed = text.trim();
  if (!/^\d{1,3}$/.test(trimmed)) return null;
  const value = Number(trimmed);
  return Number.isSafeInteger(value) && value >= 0 && value <= 100 ? value : null;
}

/** Read the three RGB fields; `null` unless every channel is a valid integer. */
export function parseRgbFields(fields: RgbFields): RgbColor | null {
  const r = parseColorChannel(fields.r);
  const g = parseColorChannel(fields.g);
  const b = parseColorChannel(fields.b);
  if (r === null || g === null || b === null) return null;
  return { r, g, b };
}

/** Read the three HSL fields; `null` unless every channel is a valid integer. */
export function parseHslFields(fields: HslFields): HslColor | null {
  const h = parseHue(fields.h);
  const s = parsePercent(fields.s);
  const l = parsePercent(fields.l);
  if (h === null || s === null || l === null) return null;
  return { h, s, l };
}

/**
 * The lowercase `#rrggbb` spelling of one RGB triple, or `null` when a channel is
 * not an integer in `0..=255`. Lowercase is the value the tab produces before
 * the caller's grammar normalises it.
 */
export function rgbToHex(r: unknown, g: unknown, b: unknown): string | null {
  const channels = [r, g, b];
  for (const channel of channels) {
    if (typeof channel !== 'number' || !Number.isInteger(channel) || channel < 0 || channel > 255) {
      return null;
    }
  }
  return `#${channels
    .map(channel => (channel as number).toString(16).padStart(2, '0'))
    .join('')}`;
}

/** Parse a `#rrggbb` (case-insensitive) into its RGB triple; `null` otherwise. */
export function hexToRgb(hex: unknown): RgbColor | null {
  if (typeof hex !== 'string') return null;
  const match = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex.trim());
  if (!match) return null;
  return {
    r: Number.parseInt(match[1], 16),
    g: Number.parseInt(match[2], 16),
    b: Number.parseInt(match[3], 16),
  };
}

/** The `r,g,b` readout the Index tab shows under the palette, or `''` when none. */
export function formatRgbCsv(rgb: RgbColor | null): string {
  if (!rgb) return '';
  return `${rgb.r},${rgb.g},${rgb.b}`;
}

/** Convert an RGB triple to integer HSL (hue `0..=359`, saturation/luminance `0..=100`). */
export function rgbToHsl(rgb: RgbColor): HslColor {
  const r = rgb.r / 255;
  const g = rgb.g / 255;
  const b = rgb.b / 255;
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const l = (max + min) / 2;
  const delta = max - min;
  if (delta === 0) return { h: 0, s: 0, l: Math.round(l * 100) };
  const s = delta / (1 - Math.abs(2 * l - 1));
  let h: number;
  if (max === r) h = ((g - b) / delta) % 6;
  else if (max === g) h = (b - r) / delta + 2;
  else h = (r - g) / delta + 4;
  h *= 60;
  if (h < 0) h += 360;
  return {
    h: Math.round(h) % 360,
    s: Math.round(s * 100),
    l: Math.round(l * 100),
  };
}

/** Convert an HSL triple to integer RGB (`hslToRgb` is the inverse of `rgbToHsl`). */
export function hslToRgb(hsl: HslColor): RgbColor {
  const h = ((Number.isFinite(hsl.h) ? hsl.h : 0) % 360 + 360) % 360;
  const s = Math.min(100, Math.max(0, hsl.s)) / 100;
  const l = Math.min(100, Math.max(0, hsl.l)) / 100;
  const c = (1 - Math.abs(2 * l - 1)) * s;
  const x = c * (1 - Math.abs((h / 60) % 2 - 1));
  const m = l - c / 2;
  let r = 0;
  let g = 0;
  let b = 0;
  if (h < 60) { r = c; g = x; }
  else if (h < 120) { r = x; g = c; }
  else if (h < 180) { g = c; b = x; }
  else if (h < 240) { g = x; b = c; }
  else if (h < 300) { r = x; b = c; }
  else { r = c; b = x; }
  const channel = (value: number) => Math.round((value + m) * 255);
  return { r: channel(r), g: channel(g), b: channel(b) };
}

/** Whether the caller's grammar accepts a lowercase `#rrggbb` true color. */
export function supportsTrueColor(custom: ColorGrammar | undefined): boolean {
  return trueColorPick(custom, '#000000') !== '';
}

/**
 * Hand one lowercase `#rrggbb` to the caller's grammar and return its answer.
 *
 * An absent grammar, a malformed (non-lowercase `#rrggbb`) draft, a thrown check
 * or a refusal (`''`) all return `''` — no value the surface would refuse is ever
 * passed to `onPick`.
 */
export function trueColorPick(custom: ColorGrammar | undefined, hex: string): string {
  if (typeof custom !== 'function' || !/^#[0-9a-f]{6}$/.test(hex)) return '';
  try {
    const next = custom(hex);
    return typeof next === 'string' ? next : '';
  } catch {
    return '';
  }
}
