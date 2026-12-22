// Pure helpers for the XREF Attach dialog's source linework preview.
//
// The host sends the source drawing's real model-space linework as normalized
// `0..1` points plus the real world-space bounds. X runs left→right and Y runs
// **bottom→top** (CAD Y up); SVG Y runs top→bottom, so every point is flipped
// here when the viewBox path data is built. A preview is never a thumbnail:
// the dialog renders these paths as inline SVG or shows a neutral no-preview
// state.
import type {
  XrefAttachInfoState, XrefAttachPreview, XrefAttachPreviewPath,
} from './xref-attach-info.ts';
import { attachInfoForInput } from './xref-attach-info.ts';
import type { XrefPathType } from './xref-attach.ts';

/** Longest viewBox side in user units (aspect-preserving). */
export const XREF_PREVIEW_VIEWBOX_SIZE = 1000;

/** The i18n key for the SVG's accessible name. */
export const XREF_PREVIEW_ARIA_KEY = 'references.attach.preview_aria';

/** The i18n key for the loading state. */
export const XREF_PREVIEW_LOADING_KEY = 'references.attach.preview_loading';

/** The i18n key for the neutral no-preview state. */
export const XREF_PREVIEW_EMPTY_KEY = 'references.attach.preview_no_preview';

/** The i18n key for the truncated-preview note. */
export const XREF_PREVIEW_TRUNCATED_KEY = 'references.attach.preview_truncated';

export interface PreviewViewBox {
  readonly width: number;
  readonly height: number;
  readonly viewBox: string;
}

export interface PreviewSvgPath {
  readonly d: string;
  readonly closed: boolean;
  readonly pointCount: number;
}

export interface PreviewSvgModel {
  readonly viewBox: string;
  readonly width: number;
  readonly height: number;
  readonly paths: readonly PreviewSvgPath[];
  readonly entityCount: number;
  readonly segmentCount: number;
  readonly truncated: boolean;
}

function round(value: number): number {
  const rounded = Math.round(value * 1000) / 1000;
  return rounded === 0 ? 0 : rounded;
}

function formatCoordinate(value: number): string {
  return String(round(value));
}

/**
 * The aspect-preserving viewBox for one preview.
 *
 * The bounds' real span ratio decides which side is 1000 and which is scaled;
 * a degenerate (zero-span) axis uses a square and centers the linework.
 */
export function previewViewBox(
  preview: XrefAttachPreview,
  size: number = XREF_PREVIEW_VIEWBOX_SIZE,
): PreviewViewBox {
  const [minX, minY, maxX, maxY] = preview.bounds;
  const spanX = maxX - minX;
  const spanY = maxY - minY;
  let width = size;
  let height = size;
  if (spanX > 0 && spanY > 0) {
    if (spanX >= spanY) {
      height = Math.max(1, round(size * (spanY / spanX)));
    } else {
      width = Math.max(1, round(size * (spanX / spanY)));
    }
  }
  return Object.freeze({
    width,
    height,
    viewBox: `0 0 ${formatCoordinate(width)} ${formatCoordinate(height)}`,
  });
}

/**
 * Map one normalized wire point to viewBox user units.
 *
 * X is used directly; Y is flipped because the wire convention is CAD Y up
 * while SVG Y runs downward. A zero-span axis (all points share one bound)
 * centers on that axis.
 */
export function previewPointToViewBox(
  point: readonly [number, number],
  preview: XrefAttachPreview,
  viewBox: { readonly width: number; readonly height: number },
): [number, number] {
  const [minX, minY, maxX, maxY] = preview.bounds;
  const spanX = maxX - minX;
  const spanY = maxY - minY;
  const x = spanX > 0 ? point[0] * viewBox.width : viewBox.width / 2;
  const y = spanY > 0 ? (1 - point[1]) * viewBox.height : viewBox.height / 2;
  return [round(x), round(y)];
}

/** Build the SVG path `d` for one normalized preview path. */
export function previewPathData(
  path: XrefAttachPreviewPath,
  preview: XrefAttachPreview,
  viewBox: { readonly width: number; readonly height: number },
): string {
  const [first, ...rest] = path.points;
  if (first === undefined) return '';
  const start = previewPointToViewBox(first, preview, viewBox);
  const commands: string[] = [`M ${formatCoordinate(start[0])} ${formatCoordinate(start[1])}`];
  for (const point of rest) {
    const mapped = previewPointToViewBox(point, preview, viewBox);
    commands.push(`L ${formatCoordinate(mapped[0])} ${formatCoordinate(mapped[1])}`);
  }
  if (path.closed) commands.push('Z');
  return commands.join(' ');
}

/** Build the inline-SVG model for one validated preview. */
export function buildPreviewSvgModel(
  preview: XrefAttachPreview,
  size: number = XREF_PREVIEW_VIEWBOX_SIZE,
): PreviewSvgModel {
  const box = previewViewBox(preview, size);
  const paths = preview.paths.map((path): PreviewSvgPath => Object.freeze({
    d: previewPathData(path, preview, box),
    closed: path.closed,
    pointCount: path.points.length,
  }));
  return Object.freeze({
    viewBox: box.viewBox,
    width: box.width,
    height: box.height,
    paths: Object.freeze(paths),
    entityCount: preview.entityCount,
    segmentCount: preview.segmentCount,
    truncated: preview.truncated,
  });
}

/** What the Preview area should render for the current dialog input. */
export type AttachPreviewDisplay =
  | {
      readonly kind: 'loading';
      readonly messageKey: typeof XREF_PREVIEW_LOADING_KEY;
    }
  | {
      readonly kind: 'empty';
      readonly messageKey: typeof XREF_PREVIEW_EMPTY_KEY;
    }
  | {
      readonly kind: 'preview';
      readonly model: PreviewSvgModel;
      readonly truncated: boolean;
      readonly truncatedKey: typeof XREF_PREVIEW_TRUNCATED_KEY | null;
      readonly ariaLabelKey: typeof XREF_PREVIEW_ARIA_KEY;
    };

/**
 * The Preview display for the current host-read state and input.
 *
 * Only a real answer for this exact path/path type with a real preview renders
 * linework. Loading shows the loading sentence; an old host (no `preview`
 * field), a failed read, a `No path` source or a source with no drawable
 * geometry shows the neutral no-preview sentence. A stale answer never leaks.
 */
export function attachPreviewDisplay(
  state: XrefAttachInfoState,
  input: { readonly path: string; readonly pathType: XrefPathType },
): AttachPreviewDisplay {
  if (state.phase === 'loading') {
    return Object.freeze({ kind: 'loading', messageKey: XREF_PREVIEW_LOADING_KEY });
  }
  const answer = attachInfoForInput(state, input);
  if (answer === null || answer.preview === null) {
    return Object.freeze({ kind: 'empty', messageKey: XREF_PREVIEW_EMPTY_KEY });
  }
  const model = buildPreviewSvgModel(answer.preview);
  return Object.freeze({
    kind: 'preview',
    model,
    truncated: model.truncated,
    truncatedKey: model.truncated ? XREF_PREVIEW_TRUNCATED_KEY : null,
    ariaLabelKey: XREF_PREVIEW_ARIA_KEY,
  });
}
