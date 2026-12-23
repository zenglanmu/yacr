// Pure reader for the Model Info > Rendering page.
//
// Every row is a real read-only display fact the host reports in `cad_status`
// (`visualStyle`, `bodyEdges`, `bodyEdgeColor` and `guideStyle`), plus the
// anti-aliasing token (`msaaMode`). A field the host omits or reports with an
// unusable shape stays unavailable; the page never substitutes a default.
import { guideStyleHex, isStyleToken, styleLabelKey } from './styles.ts';

/** The host fields the Rendering page reads. */
export interface ModelInfoRenderingSource {
  readonly documentLabel?: string | null;
  readonly loading?: boolean;
  readonly visualStyle?: unknown;
  readonly bodyEdges?: unknown;
  readonly bodyEdgeColor?: unknown;
  readonly guideStyle?: unknown;
  readonly msaaMode?: unknown;
}

export type ModelInfoRenderingState = 'loading' | 'no-document' | 'ready';
export type ModelInfoMsaaMode = 'off' | '2x' | '4x';

export interface ModelInfoAntiAliasedState {
  readonly available: boolean;
  /** The real host token when available. */
  readonly mode?: ModelInfoMsaaMode;
  /** Catalog key for the real token (`options.msaaMode.*`). */
  readonly valueKey?: string;
  /** Whether anti-aliasing is on (`mode !== 'off'`). */
  readonly checked?: boolean;
}

export interface ModelInfoRenderingRow {
  readonly id: string;
  readonly labelKey: string;
  readonly available: boolean;
  /** Literal real text (a raw style token or a `#rrggbb` colour). */
  readonly value?: string;
  /** Catalog key for a localized token (a style, on/off or dashed/solid). */
  readonly valueKey?: string;
  /** `#rrggbb` for a real colour value; the page renders it as a swatch. */
  readonly swatch?: string;
}

export interface ModelInfoRenderingView {
  readonly state: ModelInfoRenderingState;
  readonly rows: readonly ModelInfoRenderingRow[];
  readonly antiAliased: ModelInfoAntiAliasedState;
}

const ROW_IDS = ['visual_style', 'edges', 'edge_color', 'guide_color', 'guide_dash'] as const;
type RenderingRowId = (typeof ROW_IDS)[number];

function rowIdLabelKey(id: RenderingRowId): string {
  return `concept.model_info.rendering.${id}`;
}

function unavailableRow(id: RenderingRowId): ModelInfoRenderingRow {
  return { id, labelKey: rowIdLabelKey(id), available: false };
}

const UNAVAILABLE_ROWS: readonly ModelInfoRenderingRow[] = Object.freeze(
  ROW_IDS.map(unavailableRow),
);
const UNAVAILABLE_ANTI_ALIASED: ModelInfoAntiAliasedState = Object.freeze({ available: false });

function nonEmpty(value: unknown): string | null {
  return typeof value === 'string' && value.trim().length > 0 ? value : null;
}

function channelTriplet(value: unknown): readonly [number, number, number] | null {
  if (!Array.isArray(value) || value.length !== 3) return null;
  const channels: number[] = [];
  for (const part of value) {
    if (typeof part !== 'number' || !Number.isInteger(part) || part < 0 || part > 255) {
      return null;
    }
    channels.push(part);
  }
  return [channels[0], channels[1], channels[2]] as const;
}

function guideField(guideStyle: unknown, key: 'color' | 'dashed'): unknown {
  if (guideStyle === null || typeof guideStyle !== 'object' || Array.isArray(guideStyle)) {
    return undefined;
  }
  return (guideStyle as Record<string, unknown>)[key];
}

function visualStyleRow(value: unknown): ModelInfoRenderingRow {
  const raw = nonEmpty(value);
  if (raw === null) return unavailableRow('visual_style');
  if (isStyleToken(raw)) {
    return {
      id: 'visual_style',
      labelKey: rowIdLabelKey('visual_style'),
      available: true,
      valueKey: styleLabelKey(raw),
    };
  }
  return {
    id: 'visual_style',
    labelKey: rowIdLabelKey('visual_style'),
    available: true,
    value: raw,
  };
}

function edgesRow(value: unknown): ModelInfoRenderingRow {
  if (typeof value !== 'boolean') return unavailableRow('edges');
  return {
    id: 'edges',
    labelKey: rowIdLabelKey('edges'),
    available: true,
    valueKey: value
      ? 'concept.model_info.rendering.on'
      : 'concept.model_info.rendering.off',
  };
}

function colorRow(
  id: 'edge_color' | 'guide_color',
  value: unknown,
): ModelInfoRenderingRow {
  const rgb = channelTriplet(value);
  if (rgb === null) return unavailableRow(id);
  const hex = guideStyleHex(rgb);
  return { id, labelKey: rowIdLabelKey(id), available: true, value: hex, swatch: hex };
}

function guideDashRow(guideStyle: unknown): ModelInfoRenderingRow {
  const dashed = guideField(guideStyle, 'dashed');
  if (typeof dashed !== 'boolean') return unavailableRow('guide_dash');
  return {
    id: 'guide_dash',
    labelKey: rowIdLabelKey('guide_dash'),
    available: true,
    valueKey: dashed
      ? 'concept.model_info.rendering.dashed'
      : 'concept.model_info.rendering.solid',
  };
}

function msaaModeToken(value: unknown): ModelInfoMsaaMode | null {
  return value === 'off' || value === '2x' || value === '4x' ? value : null;
}

function antiAliasedState(value: unknown): ModelInfoAntiAliasedState {
  const mode = msaaModeToken(value);
  if (mode === null) return UNAVAILABLE_ANTI_ALIASED;
  return {
    available: true,
    mode,
    valueKey: `options.msaaMode.${mode}`,
    checked: mode !== 'off',
  };
}

/**
 * Resolve the Rendering view from the real status.
 *
 * A loading document reports `loading`; a missing document label reports
 * `no-document`; both strip every row to unavailable so stale fields never
 * leak. Otherwise each row maps its own real field and stays unavailable when
 * the host did not report a usable value.
 */
export function modelInfoRendering(
  source: ModelInfoRenderingSource | null | undefined,
): ModelInfoRenderingView {
  if (source?.loading === true) {
    return {
      state: 'loading',
      rows: UNAVAILABLE_ROWS,
      antiAliased: UNAVAILABLE_ANTI_ALIASED,
    };
  }
  if (!nonEmpty(source?.documentLabel)) {
    return {
      state: 'no-document',
      rows: UNAVAILABLE_ROWS,
      antiAliased: UNAVAILABLE_ANTI_ALIASED,
    };
  }
  return {
    state: 'ready',
    rows: [
      visualStyleRow(source?.visualStyle),
      edgesRow(source?.bodyEdges),
      colorRow('edge_color', source?.bodyEdgeColor),
      colorRow('guide_color', guideField(source?.guideStyle, 'color')),
      guideDashRow(source?.guideStyle),
    ],
    antiAliased: antiAliasedState(source?.msaaMode),
  };
}
