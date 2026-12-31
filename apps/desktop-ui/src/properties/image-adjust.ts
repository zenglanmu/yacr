// Image Adjust dialog model (pure data, no React/DOM).
//
// The bare IMAGEADJUST selector opens the Image Adjust palette for the one
// selected raster image. This build keeps that surface chrome-local: the dialog reads
// the selected image's stored `adjust` block from `cad_status.images[]` and
// writes its draft through the existing `IMAGEADJUST <brightness> <contrast>
// <fade> [MONO|COLOR>` / `IMAGEADJUST RESET` command grammar. The host stays
// the authority for selection, range and write semantics.
import type { CadImageAdjustStatus, CadImageStatus, CadStatus } from '../cad/cad-status.ts';

export type ImageAdjustField = 'brightness' | 'contrast' | 'fade';

/** The three sliders of the Image Adjust palette, in form order. */
export const IMAGE_ADJUST_FIELDS: readonly ImageAdjustField[] = Object.freeze([
  'brightness', 'contrast', 'fade',
]);

export interface ImageAdjustValues {
  readonly brightness: number;
  readonly contrast: number;
  readonly fade: number;
  readonly monochrome: boolean;
}

/** The neutral transfer: what a fresh image carries and `RESET` restores. */
export const IMAGE_ADJUST_DEFAULTS: ImageAdjustValues = Object.freeze({
  brightness: 50,
  contrast: 50,
  fade: 0,
  monochrome: false,
});

export interface ImageAdjustTarget {
  readonly id: string;
  readonly file: string | null;
  readonly pixels: readonly [number, number];
  readonly values: ImageAdjustValues;
}

/** Whether typed text is the bare `IMAGEADJUST` dialog selector. */
export function isImageAdjustDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'IMAGEADJUST';
}

function percent(value: unknown, fallback: number): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) return fallback;
  return Math.min(100, Math.max(0, Math.round(value)));
}

/** Normalize one stored or draft transfer; missing/old-host values stay neutral. */
export function imageAdjustValues(adjust?: CadImageAdjustStatus | null): ImageAdjustValues {
  return {
    brightness: percent(adjust?.brightness, IMAGE_ADJUST_DEFAULTS.brightness),
    contrast: percent(adjust?.contrast, IMAGE_ADJUST_DEFAULTS.contrast),
    fade: percent(adjust?.fade, IMAGE_ADJUST_DEFAULTS.fade),
    monochrome: adjust?.monochrome === true,
  };
}

/** Whether `values` is exactly the neutral transfer (`IMAGEADJUST RESET`). */
export function imageAdjustNeutral(values: ImageAdjustValues): boolean {
  const normalized = imageAdjustValues(values);
  return normalized.brightness === IMAGE_ADJUST_DEFAULTS.brightness
    && normalized.contrast === IMAGE_ADJUST_DEFAULTS.contrast
    && normalized.fade === IMAGE_ADJUST_DEFAULTS.fade
    && normalized.monochrome === IMAGE_ADJUST_DEFAULTS.monochrome;
}

/** The single selected raster image named by the status selection, or null. */
export function imageAdjustTarget(
  status: Partial<CadStatus> | null | undefined,
): ImageAdjustTarget | null {
  const selection = status?.selection;
  if (!selection || selection.empty === true || selection.count !== 1) return null;
  const typeRow = selection.rows.find(row => row.key === 'type');
  if (!typeRow || typeRow.mixed === true || typeof typeRow.value !== 'string') return null;
  if (typeRow.value.trim().toLowerCase() !== 'acdbrasterimage') return null;
  const idRow = selection.rows.find(row => row.key === 'id');
  if (!idRow || idRow.mixed === true || typeof idRow.value !== 'string') return null;
  const id = idRow.value.trim();
  if (id.length === 0) return null;
  const image: CadImageStatus | undefined = (status?.images ?? []).find(row => row.id === id);
  if (!image) return null;
  return {
    id: image.id,
    file: image.file,
    pixels: image.pixels,
    values: imageAdjustValues(image.adjust),
  };
}

export function imageAdjustFieldKey(field: ImageAdjustField): string {
  return `image_adjust.field.${field}`;
}

/**
 * The one command that turns `current` into `next`, or `null` when nothing
 * changed. A neutral draft uses the explicit `RESET` spelling; every other
 * draft writes all four values so the target mode is never guessed.
 */
export function imageAdjustCommand(
  current: ImageAdjustValues,
  next: ImageAdjustValues,
): string | null {
  const from = imageAdjustValues(current);
  const to = imageAdjustValues(next);
  if (from.brightness === to.brightness
    && from.contrast === to.contrast
    && from.fade === to.fade
    && from.monochrome === to.monochrome) {
    return null;
  }
  if (imageAdjustNeutral(to)) return 'IMAGEADJUST RESET';
  return `IMAGEADJUST ${to.brightness} ${to.contrast} ${to.fade} ${to.monochrome ? 'MONO' : 'COLOR'}`;
}
