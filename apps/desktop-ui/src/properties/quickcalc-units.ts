// QuickCalc Units Conversion: real, exact-factor conversion tables.
//
// Every supported unit stores its factor relative to one category base unit:
// length → metre, area → square metre, volume → cubic metre, angle → degree.
// `convertUnit` multiplies by the source factor and divides by the target
// factor, so reciprocal pairs round-trip to floating-point accuracy and the
// exact definitions (1 in = 0.0254 m, 1 ft = 0.3048 m, 1 yd = 0.9144 m) hold.
// Categories/units not in these tables are not offered at all.
import { formatCalcNumber } from '../chrome/quick-calc.ts';

export type UnitCategoryId = 'length' | 'area' | 'volume' | 'angle';

export interface UnitDefinition {
  readonly id: string;
  /** Short unit symbol shown in the selectors (no translated prose). */
  readonly label: string;
  /** Size of one unit in the category's base unit. */
  readonly factor: number;
}

export interface UnitCategory {
  readonly id: UnitCategoryId;
  readonly labelKey: string;
  readonly units: readonly UnitDefinition[];
}

const INCH = 0.0254;
const FOOT = 0.3048;
const YARD = 0.9144;
const MILE = 1609.344;

/** The four real conversion categories; base unit is first in each list. */
export const UNIT_CATEGORIES: readonly UnitCategory[] = Object.freeze([
  Object.freeze({
    id: 'length',
    labelKey: 'quickcalc.units.category.length',
    units: Object.freeze([
      Object.freeze({ id: 'm', label: 'm', factor: 1 }),
      Object.freeze({ id: 'mm', label: 'mm', factor: 0.001 }),
      Object.freeze({ id: 'cm', label: 'cm', factor: 0.01 }),
      Object.freeze({ id: 'km', label: 'km', factor: 1000 }),
      Object.freeze({ id: 'in', label: 'in', factor: INCH }),
      Object.freeze({ id: 'ft', label: 'ft', factor: FOOT }),
      Object.freeze({ id: 'yd', label: 'yd', factor: YARD }),
      Object.freeze({ id: 'mi', label: 'mi', factor: MILE }),
    ]),
  }),
  Object.freeze({
    id: 'area',
    labelKey: 'quickcalc.units.category.area',
    units: Object.freeze([
      Object.freeze({ id: 'm2', label: 'm²', factor: 1 }),
      Object.freeze({ id: 'mm2', label: 'mm²', factor: 1e-6 }),
      Object.freeze({ id: 'cm2', label: 'cm²', factor: 1e-4 }),
      Object.freeze({ id: 'km2', label: 'km²', factor: 1e6 }),
      Object.freeze({ id: 'in2', label: 'in²', factor: INCH * INCH }),
      Object.freeze({ id: 'ft2', label: 'ft²', factor: FOOT * FOOT }),
      Object.freeze({ id: 'yd2', label: 'yd²', factor: YARD * YARD }),
      Object.freeze({ id: 'ha', label: 'ha', factor: 10000 }),
      Object.freeze({ id: 'acre', label: 'acre', factor: 4046.8564224 }),
    ]),
  }),
  Object.freeze({
    id: 'volume',
    labelKey: 'quickcalc.units.category.volume',
    units: Object.freeze([
      Object.freeze({ id: 'm3', label: 'm³', factor: 1 }),
      Object.freeze({ id: 'mm3', label: 'mm³', factor: 1e-9 }),
      Object.freeze({ id: 'cm3', label: 'cm³', factor: 1e-6 }),
      Object.freeze({ id: 'l', label: 'L', factor: 0.001 }),
      Object.freeze({ id: 'ml', label: 'mL', factor: 1e-6 }),
      Object.freeze({ id: 'in3', label: 'in³', factor: INCH * INCH * INCH }),
      Object.freeze({ id: 'ft3', label: 'ft³', factor: FOOT * FOOT * FOOT }),
      Object.freeze({ id: 'yd3', label: 'yd³', factor: YARD * YARD * YARD }),
    ]),
  }),
  Object.freeze({
    id: 'angle',
    labelKey: 'quickcalc.units.category.angle',
    units: Object.freeze([
      Object.freeze({ id: 'deg', label: 'deg', factor: 1 }),
      Object.freeze({ id: 'rad', label: 'rad', factor: 180 / Math.PI }),
      Object.freeze({ id: 'grad', label: 'grad', factor: 0.9 }),
      Object.freeze({ id: 'arcmin', label: 'arcmin', factor: 1 / 60 }),
      Object.freeze({ id: 'arcsec', label: 'arcsec', factor: 1 / 3600 }),
    ]),
  }),
]);

/** Units in one category, or an empty list for an unknown category. */
export function unitsForCategory(categoryId: UnitCategoryId): readonly UnitDefinition[] {
  const category = UNIT_CATEGORIES.find(item => item.id === categoryId);
  return category ? category.units : [];
}

/** The default (base) unit id for a category, or `null`. */
export function defaultUnitForCategory(categoryId: UnitCategoryId): string | null {
  return unitsForCategory(categoryId)[0]?.id ?? null;
}

/** Parse a plain decimal/scientific number from the value field. */
export function parseUnitInput(text: string): number | null {
  const trimmed = String(text ?? '').trim();
  if (!/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(trimmed)) return null;
  const value = Number(trimmed);
  return Number.isFinite(value) ? value : null;
}

/** Convert `value` between two units of the same category; `null` if unsupported. */
export function convertUnit(
  categoryId: UnitCategoryId,
  fromId: string,
  toId: string,
  value: number,
): number | null {
  if (typeof value !== 'number' || !Number.isFinite(value)) return null;
  const category = UNIT_CATEGORIES.find(item => item.id === categoryId);
  if (!category) return null;
  const from = category.units.find(unit => unit.id === fromId);
  const to = category.units.find(unit => unit.id === toId);
  if (!from || !to) return null;
  const converted = (value * from.factor) / to.factor;
  return Number.isFinite(converted) ? converted : null;
}

/** Format a converted value with the calculator's 12-significant-digit rule. */
export function formatUnitValue(value: number): string {
  return Number.isFinite(value) ? formatCalcNumber(value) : '';
}

/** Parse-and-convert helper returning the formatted text, or `null` on bad input. */
export function convertUnitText(
  categoryId: UnitCategoryId,
  fromId: string,
  toId: string,
  input: string,
): string | null {
  const parsed = parseUnitInput(input);
  if (parsed === null) return null;
  const converted = convertUnit(categoryId, fromId, toId, parsed);
  return converted === null ? null : formatUnitValue(converted);
}
