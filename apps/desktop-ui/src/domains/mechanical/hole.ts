// The mechanical simple vertical Hole command line.
//
// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
// CSINK <diameter> <angle>] [THREAD <nominal>]` is the already-typed host
// command: it cuts one
// vertical cylinder from the selected body's top display bound along world -Z,
// preceded by an optional wider, shallower counterbore cylinder or a tapered
// countersink cone. The `POINT` form (`HOLE POINT <diameter> <depth|THROUGH>
// [...]`) takes the centre from the one selected sketch point and always
// carries `HOLE POINT` instead of an explicit `(x, y)`. The `FACE` form
// (`HOLE FACE <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]`) takes the
// centre (the planar face centroid) and cut direction (the inward face normal)
// from one selected planar face and accepts the same optional CBORE/CSINK pair
// as the point form. This module only builds that line and refuses what the
// host grammar cannot carry: a finite centre when one is used, a positive
// diameter, either a positive blind depth or the THROUGH word, positive finite
// counterbore values when one is requested, and a positive finite countersink
// diameter with an angle strictly between 0 and 180 degrees.
// An optional `thread` appends ` THREAD <nominal>` after the CBORE/CSINK pair
// (or as the only option) and requires a finite positive nominal larger than
// the main hole diameter; an empty/absent value leaves the old line untouched.
// When `thread` names an ISO metric coarse or fine standard (`M3`..`M36x3`),
// a unified inch UNC/UNF standard (`#4-40`..`1-1/4-12`), a BSPP parallel
// pipe standard (`G1/8`..`G2`), a BSPT taper pipe standard (`R1/8`..`R2`) or
// an NPT taper pipe standard (`NPT1/8`..`NPT2`),
// the builder writes the canonical name
// (`M` uppercase and `x` lowercase for metric; the number sign, slash and
// hyphen kept for inch; `G`/`R`/`NPT` uppercase and the slash and hyphen kept
// for pipe; the G, R and NPT tables stay separate) and locally requires the
// main hole diameter to be that standard's tap-drill
// diameter; the host repeats the check and owns the `hole.thread_standard`
// refusal. A custom metric thread
// `M<major>x<pitch>` or a custom metric trapezoidal thread `Tr<major>x<pitch>`
// (prefix and `x`/`X` case-insensitive, both numbers finite positive plain
// decimals, pitch smaller than the major diameter, both at most 1e6) is
// canonicalised the same way and requires the main hole diameter to equal
// `major - pitch` within `1e-6`. `THREAD` only appends a cosmetic construction
// circle on the host.
// Whether a document is open, whether a body (and for the point form, a sketch
// point; for the face form, one planar face) is selected, whether the centre
// is inside the body and the cross-value counterbore/countersink rules (wider
// than the main hole, shallower than a blind hole) stay host decisions. CBORE
// and CSINK are mutually exclusive. This is the simple hole feature, not a
// full Hole Wizard.

function finite(value: string | number): number | null {
  if (typeof value === 'string' && value.trim() === '') return null;
  const number = typeof value === 'number' ? value : Number(value);
  return Number.isFinite(number) ? number : null;
}

/** Parse one plain decimal (`[+-]digits[.digits]`) as the Rust grammar does. */
function parseDecimal(text: string): number | null {
  if (!/^[+-]?[0-9]+(\.[0-9]+)?$/.test(text)) return null;
  const number = Number(text);
  return Number.isFinite(number) ? number : null;
}

/** Format a positive finite number the way Rust's f64 Display does, without an exponent. */
function canonicalNumber(value: number): string {
  const text = String(value);
  if (!/[eE]/.test(text)) return text;
  const [mantissa, exponentText] = text.toLowerCase().split('e');
  const exponent = Number(exponentText);
  const [whole, fraction = ''] = mantissa.split('.');
  const digits = whole + fraction;
  const point = whole.length + exponent;
  if (point <= 0) return `0.${'0'.repeat(-point)}${digits}`;
  if (point >= digits.length) return `${digits}${'0'.repeat(point - digits.length)}`;
  return `${digits.slice(0, point)}.${digits.slice(point)}`;
}

/** One ISO metric coarse/fine, unified inch UNC/UNF, BSPP, BSPT or NPT pipe thread standard. */
export interface ThreadStandard {
  /** Canonical designation (`M6`, `M8x1`, `1/4-20`, `1/4-28`). */
  readonly name: string;
  /** Nominal (major) diameter in millimetres; the cosmetic circle diameter. */
  readonly nominal: number;
  /** Tap-drill hole diameter in millimetres required for this standard. */
  readonly tapDrill: number;
}

/** The element type name kept for the metric table's existing importers. */
export type MetricThread = ThreadStandard;

/**
 * Mirror of the Rust host table in `crates/cad-app/src/app_hole/thread.rs`
 * (`METRIC_THREADS`): the single source of truth for host validation. The
 * panel uses the same names and tap-drill diameters so its `<select>` can fill
 * the hole diameter; keep the two lists in sync.
 */
export const METRIC_THREADS: readonly MetricThread[] = [
  { name: 'M3', nominal: 3, tapDrill: 2.5 },
  { name: 'M3x0.35', nominal: 3, tapDrill: 2.7 },
  { name: 'M4', nominal: 4, tapDrill: 3.3 },
  { name: 'M4x0.5', nominal: 4, tapDrill: 3.5 },
  { name: 'M5', nominal: 5, tapDrill: 4.2 },
  { name: 'M5x0.5', nominal: 5, tapDrill: 4.5 },
  { name: 'M6', nominal: 6, tapDrill: 5 },
  { name: 'M6x0.75', nominal: 6, tapDrill: 5.2 },
  { name: 'M8', nominal: 8, tapDrill: 6.8 },
  { name: 'M8x1', nominal: 8, tapDrill: 7 },
  { name: 'M10', nominal: 10, tapDrill: 8.5 },
  { name: 'M10x1.25', nominal: 10, tapDrill: 8.8 },
  { name: 'M12', nominal: 12, tapDrill: 10.2 },
  { name: 'M12x1.25', nominal: 12, tapDrill: 10.8 },
  { name: 'M14x1.5', nominal: 14, tapDrill: 12.5 },
  { name: 'M16', nominal: 16, tapDrill: 14 },
  { name: 'M16x1.5', nominal: 16, tapDrill: 14.5 },
  { name: 'M18x1.5', nominal: 18, tapDrill: 16.5 },
  { name: 'M20', nominal: 20, tapDrill: 17.5 },
  { name: 'M20x1.5', nominal: 20, tapDrill: 18.5 },
  { name: 'M24', nominal: 24, tapDrill: 21 },
  { name: 'M24x2', nominal: 24, tapDrill: 22 },
  { name: 'M30', nominal: 30, tapDrill: 26.5 },
  { name: 'M30x2', nominal: 30, tapDrill: 28 },
  { name: 'M36', nominal: 36, tapDrill: 32 },
  { name: 'M36x3', nominal: 36, tapDrill: 33 },
];

/**
 * Mirror of the Rust host table in `crates/cad-app/src/app_hole/thread.rs`
 * (`INCH_THREADS`): the 23 unified inch UNC/UNF designations (including the
 * numbered `#4`..`#10` sizes), with the nominal
 * (major) diameter in millimetres, the pitch `25.4 / TPI` and the standard
 * inch tap drill converted to millimetres. Keep the list in sync.
 */
export const INCH_THREADS: readonly MetricThread[] = [
  { name: '#4-40', nominal: 2.8448, tapDrill: 2.2606 },
  { name: '#6-32', nominal: 3.5052, tapDrill: 2.7051 },
  { name: '#8-32', nominal: 4.1656, tapDrill: 3.4544 },
  { name: '#10-24', nominal: 4.826, tapDrill: 3.7973 },
  { name: '#10-32', nominal: 4.826, tapDrill: 4.0386 },
  { name: '1/4-20', nominal: 6.35, tapDrill: 5.1054 },
  { name: '1/4-28', nominal: 6.35, tapDrill: 5.4102 },
  { name: '5/16-18', nominal: 7.9375, tapDrill: 6.5278 },
  { name: '5/16-24', nominal: 7.9375, tapDrill: 6.9088 },
  { name: '3/8-16', nominal: 9.525, tapDrill: 7.9375 },
  { name: '3/8-24', nominal: 9.525, tapDrill: 8.4328 },
  { name: '7/16-14', nominal: 11.1125, tapDrill: 9.921875 },
  { name: '1/2-13', nominal: 12.7, tapDrill: 10.715625 },
  { name: '1/2-20', nominal: 12.7, tapDrill: 11.509375 },
  { name: '5/8-11', nominal: 15.875, tapDrill: 13.49375 },
  { name: '3/4-10', nominal: 19.05, tapDrill: 16.66875 },
  { name: '3/4-16', nominal: 19.05, tapDrill: 17.859375 },
  { name: '7/8-9', nominal: 22.225, tapDrill: 19.446875 },
  { name: '7/8-14', nominal: 22.225, tapDrill: 20.6375 },
  { name: '1-8', nominal: 25.4, tapDrill: 22.225 },
  { name: '1-12', nominal: 25.4, tapDrill: 23.415625 },
  { name: '1-1/4-7', nominal: 31.75, tapDrill: 28.178125 },
  { name: '1-1/4-12', nominal: 31.75, tapDrill: 29.765625 },
];

/**
 * Mirror of the Rust host table in `crates/cad-app/src/app_hole/thread.rs`
 * (`PIPE_THREADS`): the 9 BSPP (ISO 228) parallel pipe thread designations
 * `G1/8`..`G2`, with the nominal (major outside) diameter and the standard
 * tap-drill diameter in millimetres. The canonical `G` is uppercase; only the
 * canonical hyphenated fraction spelling is accepted. Keep the list in sync.
 */
export const PIPE_THREADS: readonly MetricThread[] = [
  { name: 'G1/8', nominal: 9.728, tapDrill: 8.8 },
  { name: 'G1/4', nominal: 13.157, tapDrill: 11.8 },
  { name: 'G3/8', nominal: 16.662, tapDrill: 15.25 },
  { name: 'G1/2', nominal: 20.955, tapDrill: 19 },
  { name: 'G3/4', nominal: 26.441, tapDrill: 24.5 },
  { name: 'G1', nominal: 33.249, tapDrill: 30.75 },
  { name: 'G1-1/4', nominal: 41.91, tapDrill: 39 },
  { name: 'G1-1/2', nominal: 47.803, tapDrill: 44 },
  { name: 'G2', nominal: 59.614, tapDrill: 56 },
];

/**
 * Mirror of the Rust host table in `crates/cad-app/src/app_hole/thread.rs`
 * (`BSPT_THREADS`): the 9 BSPT (ISO 7-1 / BS 21) taper pipe thread
 * designations `R1/8`..`R2`, with the nominal (major outside) diameter and the
 * standard tap-drill diameter in millimetres. The canonical `R` is uppercase;
 * only the canonical slash/hyphen spelling is accepted. The BSPT `R` table
 * stays separate from the BSPP `G` table because the tap drills differ
 * (`G1/2` 19 vs `R1/2` 18.5). Keep the list in sync.
 */
export const BSPT_THREADS: readonly MetricThread[] = [
  { name: 'R1/8', nominal: 9.728, tapDrill: 8.6 },
  { name: 'R1/4', nominal: 13.157, tapDrill: 11.5 },
  { name: 'R3/8', nominal: 16.662, tapDrill: 15 },
  { name: 'R1/2', nominal: 20.955, tapDrill: 18.5 },
  { name: 'R3/4', nominal: 26.441, tapDrill: 24 },
  { name: 'R1', nominal: 33.249, tapDrill: 30.25 },
  { name: 'R1-1/4', nominal: 41.91, tapDrill: 39 },
  { name: 'R1-1/2', nominal: 47.803, tapDrill: 45 },
  { name: 'R2', nominal: 59.614, tapDrill: 56.5 },
];

/**
 * Mirror of the Rust host table in `crates/cad-app/src/app_hole/thread.rs`
 * (`NPT_THREADS`): the 9 NPT (ASME B1.20.1) taper pipe thread designations
 * `NPT1/8`..`NPT2`, with the nominal (major outside) diameter and the standard
 * tap-drill diameter in millimetres. The canonical `NPT` is uppercase; only
 * the canonical slash/hyphen spelling is accepted. The NPT table stays
 * separate from the BSPP `G` and BSPT `R` tables because the nominal sizes and
 * tap drills differ (`NPT1/2` 18.259 vs `G1/2` 19 vs `R1/2` 18.5). Keep the
 * list in sync.
 */
export const NPT_THREADS: readonly MetricThread[] = [
  { name: 'NPT1/8', nominal: 10.287, tapDrill: 8.334 },
  { name: 'NPT1/4', nominal: 13.716, tapDrill: 11.113 },
  { name: 'NPT3/8', nominal: 17.145, tapDrill: 14.684 },
  { name: 'NPT1/2', nominal: 21.336, tapDrill: 18.259 },
  { name: 'NPT3/4', nominal: 26.67, tapDrill: 23.416 },
  { name: 'NPT1', nominal: 33.401, tapDrill: 29.369 },
  { name: 'NPT1-1/4', nominal: 42.164, tapDrill: 38.1 },
  { name: 'NPT1-1/2', nominal: 48.26, tapDrill: 44.45 },
  { name: 'NPT2', nominal: 60.325, tapDrill: 56.356 },
];

/** One labelled group of standard thread designations in the hole panel selector. */
export interface ThreadGroup {
  /** i18n key naming the group (`hole.thread_group.metric`, ...). */
  readonly labelKey: string;
  /** The standards in this group, in table order (shared with `THREAD_STANDARDS`). */
  readonly standards: readonly MetricThread[];
}

/**
 * The 76 standard thread designations split into the five selector groups in
 * table order: 26 metric, 23 unified inch, 9 BSPP `G`, 9 BSPT `R` and 9 NPT
 * pipe. Each group reuses the exported table array; the hole panel renders one
 * `<optgroup>` per group while `THREAD_STANDARDS` stays the flat 76-row list.
 */
export const THREAD_GROUPS: readonly ThreadGroup[] = [
  { labelKey: 'hole.thread_group.metric', standards: METRIC_THREADS },
  { labelKey: 'hole.thread_group.inch', standards: INCH_THREADS },
  { labelKey: 'hole.thread_group.bspp', standards: PIPE_THREADS },
  { labelKey: 'hole.thread_group.bspt', standards: BSPT_THREADS },
  { labelKey: 'hole.thread_group.npt', standards: NPT_THREADS },
];

/**
 * All 76 standard thread designations in table order (26 metric, then 23
 * inch, then 9 BSPP `G`, 9 BSPT `R` and 9 NPT pipe); the flat merge of
 * `THREAD_GROUPS`, kept as an explicit concatenation for existing importers.
 */
export const THREAD_STANDARDS: readonly MetricThread[] = [
  ...METRIC_THREADS,
  ...INCH_THREADS,
  ...PIPE_THREADS,
  ...BSPT_THREADS,
  ...NPT_THREADS,
];

/** Resolve one standard metric coarse or fine thread designation case-insensitively. */
export function metricThread(value: string): MetricThread | null {
  const upper = value.trim().toUpperCase();
  return METRIC_THREADS.find(thread => thread.name.toUpperCase() === upper) ?? null;
}

/** Resolve one unified inch UNC/UNF designation case-insensitively. */
export function inchThread(value: string): MetricThread | null {
  const upper = value.trim().toUpperCase();
  return INCH_THREADS.find(thread => thread.name.toUpperCase() === upper) ?? null;
}

/** Resolve one BSPP parallel pipe designation (`G` case-insensitively). */
export function pipeThread(value: string): MetricThread | null {
  const upper = value.trim().toUpperCase();
  return PIPE_THREADS.find(thread => thread.name.toUpperCase() === upper) ?? null;
}

/** Resolve one BSPT taper pipe designation (`R` case-insensitively). */
export function bsptThread(value: string): MetricThread | null {
  const upper = value.trim().toUpperCase();
  return BSPT_THREADS.find(thread => thread.name.toUpperCase() === upper) ?? null;
}

/** Resolve one NPT taper pipe designation (`NPT` case-insensitively). */
export function nptThread(value: string): MetricThread | null {
  const upper = value.trim().toUpperCase();
  return NPT_THREADS.find(thread => thread.name.toUpperCase() === upper) ?? null;
}

/**
 * Resolve any of the 76 standard designations (metric, inch, BSPP, BSPT or NPT
 * pipe) case-insensitively, falling back to a custom metric thread
 * `M<major>x<pitch>` or a custom metric trapezoidal thread `Tr<major>x<pitch>`
 * when no table row matches. The table is checked first, so a listed standard
 * keeps its own tap drill.
 */
export function threadStandard(value: string): MetricThread | null {
  const upper = value.trim().toUpperCase();
  return THREAD_STANDARDS.find(thread => thread.name.toUpperCase() === upper)
    ?? customMetricThread(value)
    ?? customTrapezoidalThread(value);
}

/**
 * Resolve a custom metric thread `M<major>x<pitch>` (`M`/`m` and `x`/`X`
 * case-insensitive): both numbers must be finite positive plain decimals,
 * pitch smaller than the major diameter and both at most 1e6. The canonical
 * name is `M<major>x<pitch>` and the tap drill is `major - pitch`.
 */
export function customMetricThread(value: string): MetricThread | null {
  const text = value.trim();
  if (text.length < 2 || (text[0] !== 'M' && text[0] !== 'm')) return null;
  const parts = text.slice(1).split(/[xX]/);
  if (parts.length !== 2) return null;
  const major = parseDecimal(parts[0]);
  const pitch = parseDecimal(parts[1]);
  if (major === null || pitch === null) return null;
  if (!(major > 0 && pitch > 0 && pitch < major)) return null;
  if (major > 1e6 || pitch > 1e6) return null;
  const name = `M${canonicalNumber(major)}x${canonicalNumber(pitch)}`;
  return { name, nominal: major, tapDrill: major - pitch };
}

/**
 * Resolve a custom metric trapezoidal thread `Tr<major>x<pitch>` (`Tr`/`TR`
 * and `x`/`X` case-insensitive): both numbers must be finite positive plain
 * decimals, pitch smaller than the major diameter and both at most 1e6. The
 * canonical name is `Tr<major>x<pitch>` and the tap drill is `major - pitch`.
 */
export function customTrapezoidalThread(value: string): MetricThread | null {
  const text = value.trim();
  if (text.length < 3 || text.slice(0, 2).toUpperCase() !== 'TR') return null;
  const parts = text.slice(2).split(/[xX]/);
  if (parts.length !== 2) return null;
  const major = parseDecimal(parts[0]);
  const pitch = parseDecimal(parts[1]);
  if (major === null || pitch === null) return null;
  if (!(major > 0 && pitch > 0 && pitch < major)) return null;
  if (major > 1e6 || pitch > 1e6) return null;
  const name = `Tr${canonicalNumber(major)}x${canonicalNumber(pitch)}`;
  return { name, nominal: major, tapDrill: major - pitch };
}

/**
 * Build the typed `HOLE <x> <y> <diameter> <depth|THROUGH>` line, or `null`
 * when the centre is not finite, the diameter is not finite/positive, or a
 * blind depth is missing/not finite/not positive. With
 * `useSelectedPoint = true` the line is `HOLE POINT <diameter>
 * <depth|THROUGH>`: `x` and `y` are ignored (not even parsed), so invalid
 * centre fields cannot block a point-mode command. With `useSelectedFace = true`
 * (and `useSelectedPoint = false`) the line is `HOLE FACE <diameter>
 * <depth|THROUGH> [CBORE ... | CSINK ...]`: `x` and `y` are ignored, and a
 * `counterbore`/`countersink` is validated and appended exactly like the
 * point form. The point form wins if both flags are true; the panel keeps them
 * mutually exclusive. A non-null `counterbore` appends ` CBORE <diameter>
 * <depth>` after the base line and requires both
 * values to be finite and positive; a non-null `countersink` appends
 * ` CSINK <diameter> <angle>` and requires a finite positive diameter and an
 * angle strictly inside `(0, 180)` degrees. Giving both appends nothing and
 * returns `null`. An optional `thread` (empty/whitespace, `null` or `undefined`
 * means no thread) appends ` THREAD <nominal>` after any CBORE/CSINK suffix and
 * requires a finite positive nominal larger than the main hole diameter. A
 * standard thread name (metric, unified inch, BSPP, BSPT or NPT pipe) is
 * written as the canonical designation (`THREAD M6`, `THREAD 1/4-20`,
 * `THREAD G1/2`, `THREAD R1/2`, `THREAD NPT1/2`) and
 * requires the main diameter to equal that standard's tap-drill diameter
 * (within `1e-6`); otherwise it returns `null`. A custom metric designation
 * `M<major>x<pitch>` or custom metric trapezoidal designation
 * `Tr<major>x<pitch>` is written canonically (`THREAD M7x1`, `THREAD Tr10x2`)
 * and requires the main diameter to equal `major - pitch` within `1e-6`.
 */
export function holeCommand(
  x: string | number,
  y: string | number,
  diameter: string | number,
  depth: string | number,
  through: boolean,
  counterbore?: { diameter: string | number; depth: string | number } | null,
  countersink?: { diameter: string | number; angle: string | number } | null,
  useSelectedPoint = false,
  useSelectedFace = false,
  thread?: string | number | null,
): string | null {
  const d = finite(diameter);
  if (d === null || d <= 0) return null;
  let prefix: string;
  const faceForm = useSelectedFace && !useSelectedPoint;
  if (useSelectedPoint) {
    prefix = 'HOLE POINT';
  } else if (faceForm) {
    prefix = 'HOLE FACE';
  } else {
    const cx = finite(x);
    const cy = finite(y);
    if (cx === null || cy === null) return null;
    prefix = `HOLE ${cx} ${cy}`;
  }
  let line: string;
  if (through) {
    line = `${prefix} ${d} THROUGH`;
  } else {
    const z = finite(depth);
    if (z === null || z <= 0) return null;
    line = `${prefix} ${d} ${z}`;
  }
  if (
    counterbore !== undefined && counterbore !== null
    && countersink !== undefined && countersink !== null
  ) return null;
  let suffix = '';
  if (counterbore !== undefined && counterbore !== null) {
    const cboreDiameter = finite(counterbore.diameter);
    const cboreDepth = finite(counterbore.depth);
    if (cboreDiameter === null || cboreDiameter <= 0) return null;
    if (cboreDepth === null || cboreDepth <= 0) return null;
    suffix = ` CBORE ${cboreDiameter} ${cboreDepth}`;
  } else if (countersink !== undefined && countersink !== null) {
    const sinkDiameter = finite(countersink.diameter);
    const sinkAngle = finite(countersink.angle);
    if (sinkDiameter === null || sinkDiameter <= 0) return null;
    if (sinkAngle === null || sinkAngle <= 0 || sinkAngle >= 180) return null;
    suffix = ` CSINK ${sinkDiameter} ${sinkAngle}`;
  }
  if (thread !== undefined && thread !== null && String(thread).trim() !== '') {
    const text = String(thread).trim();
    const standard = threadStandard(text);
    if (standard !== null) {
      if (Math.abs(d - standard.tapDrill) > 1e-6) return null;
      suffix += ` THREAD ${standard.name}`;
    } else {
      const nominal = finite(text);
      if (nominal === null || nominal <= 0 || nominal <= d) return null;
      suffix += ` THREAD ${nominal}`;
    }
  }
  return `${line}${suffix}`;
}
