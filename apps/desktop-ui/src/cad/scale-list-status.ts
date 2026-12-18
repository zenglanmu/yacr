// Edit Drawing Scales status line (pure data, no React/DOM).
//
// The official dialog shows a status line under the scale list describing the
// selected row as `1 paper unit = N drawing units`. The values come straight
// from the stored ACAD_SCALELIST row (`paperUnits` / `drawingUnits`) and only
// choose the singular/plural sentence key; no host field is invented.
import type { CadScaleStatus } from './cad-status.ts';
import { formatScaleNumber } from './scale-list.ts';

export type ScaleStatusLineKey =
  | 'scale_list.status_line_single'
  | 'scale_list.status_line_plural';

export interface ScaleStatusLine {
  readonly key: ScaleStatusLineKey;
  readonly paper: string;
  readonly drawing: string;
}

/**
 * Derive the status-line sentence key and its two numbers from a stored scale
 * row. Singular is selected only when the paper component formats as exactly
 * `1`; every other paper value uses the plural sentence.
 */
export function scaleStatusLine(
  row: Pick<CadScaleStatus, 'paperUnits' | 'drawingUnits'>,
): ScaleStatusLine {
  const paper = formatScaleNumber(row.paperUnits);
  const drawing = formatScaleNumber(row.drawingUnits);
  return {
    key: paper === '1' ? 'scale_list.status_line_single' : 'scale_list.status_line_plural',
    paper,
    drawing,
  };
}
