// The left-column palette preset of the shared floating-window container.
//
// The window itself (measurement, drag, width grip, stacking, per-window store)
// is `components/FloatingWindow.tsx`; this wrapper only supplies the palette
// numbers: the left-edge cascade, the responsive default width, the width-only
// resize bounds and the workspace preset plumbing.
//
// The palette's own `.palette__head` remains the title bar, so no second header
// is added. Pressing header chrome starts a drag; pressing a control inside it
// (close/create, a form field) is left to the control.
import React from 'react';
import { useI18n } from '../context.ts';
import { FloatingWindow, applyFloatingWidthPreset, clearFloatingWidthPreset } from './FloatingWindow.tsx';
import {
  PALETTE_MAX_WIDTH,
  PALETTE_MIN_WIDTH,
  PALETTE_Z_BASE,
  defaultPaletteGeometry,
  defaultPaletteWidth,
  paletteDefaultWidth,
} from '../layout/palette-window.ts';

export interface PaletteWindowProps {
  /** Stable identity for the geometry store; survives close/reopen. */
  readonly windowKey: string;
  /** Cascade slot for the first placement (0 = top-left, 1 = +24px, …). */
  readonly initialIndex?: number;
  /**
   * Optional opening width for a palette that needs more room than the
   * responsive inspector default (the layers table). It is still clamped by the
   * shared resize limits and by the drawing layer's own width; omit it to keep
   * the responsive default the other palettes use.
   */
  readonly defaultWidth?: number;
  readonly children: React.ReactNode;
}

/**
 * Apply a workspace preset's panel width to every palette window.
 *
 * The width is stored as the default for windows created later too, which is
 * what makes a preset survive its own palettes being closed and reopened.
 */
export function applyPaletteWidthPreset(width: number): void {
  applyFloatingWidthPreset('palette', width);
}

/** Clear the preset width (tests; a fresh document starts responsive again). */
export function clearPaletteWidthPreset(): void {
  clearFloatingWidthPreset('palette');
}

export function PaletteWindow({ windowKey, initialIndex = 0, defaultWidth, children }: PaletteWindowProps) {
  const { t } = useI18n();
  const index = Number.isFinite(initialIndex) ? Math.max(0, Math.floor(initialIndex)) : 0;
  return (
    <FloatingWindow
      windowKey={windowKey}
      frameClassName="palette-window"
      container="layer"
      dragHandle=".palette__head"
      axes="width"
      minWidth={PALETTE_MIN_WIDTH}
      maxWidth={PALETTE_MAX_WIDTH}
      initialZ={PALETTE_Z_BASE - index}
      stackGroup="palette"
      presetGroup="palette"
      defaultGeometry={layer => ({
        ...defaultPaletteGeometry(index),
        width: defaultWidth === undefined
          ? defaultPaletteWidth(layer.width || undefined)
          : paletteDefaultWidth(layer.width || undefined, defaultWidth),
      })}
      resizeLabel={t('palette.resize_width')}
    >
      {children}
    </FloatingWindow>
  );
}
