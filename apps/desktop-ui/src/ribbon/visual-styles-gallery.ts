// The Visual Styles gallery model: AutoCAD's View > Visualize style picker over
// this build's real `VSCURRENT` tokens.
//
// The host implements three body display styles (`WIREFRAME`, `SHADED` and
// `XRAY`, see cad-app's `VisualStyleToken`) and refuses every other AutoCAD
// style by name. The gallery therefore presents those three as live cards and
// the remaining reference styles as explicitly disabled pending cards with the
// missing-style sentence; no card invents a token or a rendering effect. Pure
// data + helpers so the contract is unit-testable without a window.
import type { IconName } from '../icons.tsx';

/** The three body display tokens the host stores (`cad_status.visualStyle`). */
export type VisualStyleToken = 'WIREFRAME' | 'SHADED' | 'XRAY';

/** The preview drawing a card shows (CSS classes select fill vs stroke). */
export type VisualStylePreview = 'wireframe' | 'shaded' | 'conceptual' | 'hidden' | 'realistic' | 'sketchy' | 'xray';

interface VisualStyleCardBase {
  readonly id: string;
  readonly labelKey: string;
  readonly preview: VisualStylePreview;
}

/** A style this build can select: the exact `VSCURRENT` line and its token. */
export interface LiveVisualStyleCard extends VisualStyleCardBase {
  readonly kind: 'live';
  readonly command: string;
  readonly token: VisualStyleToken;
  readonly icon: IconName;
}

/** A reference style the host refuses; disabled with its pending sentence. */
export interface PendingVisualStyleCard extends VisualStyleCardBase {
  readonly kind: 'pending';
  readonly command: null;
  readonly token: null;
  readonly pendingKey: string;
  readonly icon: IconName;
}

export type VisualStyleCard = LiveVisualStyleCard | PendingVisualStyleCard;

/** The exact command line for one admitted token. */
export function visualStyleCommand(token: VisualStyleToken): string {
  return `VSCURRENT ${token}`;
}

const PENDING_KEY = 'view.gallery.visual_styles.pending';

/**
 * The gallery cards in reference reading order. Only the three live tokens are
 * enabled; the other AutoCAD styles are present but carry `pendingKey` and no
 * command, so they render disabled with the missing-capability sentence.
 */
export const VISUAL_STYLE_CARDS: readonly VisualStyleCard[] = Object.freeze<VisualStyleCard[]>([
  Object.freeze({
    kind: 'live',
    id: 'wireframe',
    labelKey: 'view.gallery.visual_styles.wireframe',
    preview: 'wireframe',
    command: visualStyleCommand('WIREFRAME'),
    token: 'WIREFRAME',
    icon: 'view',
  }),
  Object.freeze({
    kind: 'pending',
    id: 'conceptual',
    labelKey: 'view.gallery.visual_styles.conceptual',
    preview: 'conceptual',
    command: null,
    token: null,
    pendingKey: PENDING_KEY,
    icon: 'view',
  }),
  Object.freeze({
    kind: 'pending',
    id: 'hidden',
    labelKey: 'view.gallery.visual_styles.hidden',
    preview: 'hidden',
    command: null,
    token: null,
    pendingKey: PENDING_KEY,
    icon: 'view',
  }),
  Object.freeze({
    kind: 'pending',
    id: 'realistic',
    labelKey: 'view.gallery.visual_styles.realistic',
    preview: 'realistic',
    command: null,
    token: null,
    pendingKey: PENDING_KEY,
    icon: 'view',
  }),
  Object.freeze({
    kind: 'live',
    id: 'shaded',
    labelKey: 'view.gallery.visual_styles.shaded',
    preview: 'shaded',
    command: visualStyleCommand('SHADED'),
    token: 'SHADED',
    icon: 'view',
  }),
  Object.freeze({
    kind: 'pending',
    id: 'sketchy',
    labelKey: 'view.gallery.visual_styles.sketchy',
    preview: 'sketchy',
    command: null,
    token: null,
    pendingKey: PENDING_KEY,
    icon: 'view',
  }),
  Object.freeze({
    kind: 'live',
    id: 'xray',
    labelKey: 'view.gallery.visual_styles.xray',
    preview: 'xray',
    command: visualStyleCommand('XRAY'),
    token: 'XRAY',
    icon: 'view',
  }),
]);

/** The admitted token for a host `visualStyle` value, or `null` when unknown. */
export function visualStyleToken(value: unknown): VisualStyleToken | null {
  if (typeof value !== 'string') return null;
  // Accept the host's documented spellings (the snapshot reports the canonical
  // names, while an older host may forward an accepted alias): never guess.
  switch (value.trim().toUpperCase()) {
    case 'WIREFRAME':
    case '2DWIREFRAME':
    case '2D':
      return 'WIREFRAME';
    case 'SHADED':
    case 'SHADEDWITHEDGES':
      return 'SHADED';
    case 'XRAY':
    case 'X-RAY':
      return 'XRAY';
    default:
      return null;
  }
}

/** The raw non-empty host spelling, or `null` when absent/blank. */
export function visualStyleRaw(value: unknown): string | null {
  return typeof value === 'string' && value.trim().length > 0 ? value.trim() : null;
}

/** The live card for one host `visualStyle` value, or `null` for an unknown one. */
export function activeVisualStyleCard(value: unknown): LiveVisualStyleCard | null {
  const token = visualStyleToken(value);
  if (token === null) return null;
  const card = VISUAL_STYLE_CARDS.find(entry => entry.kind === 'live' && entry.token === token);
  return card && card.kind === 'live' ? card : null;
}
