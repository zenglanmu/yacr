// The mechanical Confirmation Corner's display gate and pattern model.
//
// Pure so the contract test can exercise every branch without a DOM. The
// corner is shown only in the mechanical profile, on the desktop layout (never
// the compact one), never in the read-only viewer, with a visible document.
// A live feature edit for exactly that document wins (`feature`, round 5); with
// no such edit, a host-reported active tool (`cad_status.tool` with a real
// string key) calls for the same pair wired to the shared `CONFIRM`/`CANCEL`
// selectors (`tool`). Nothing in progress means `none`. The edit passed in is
// already the store's `featureEditForDocument(documentLabel)` answer; the
// document check here keeps the gate honest even if a caller hands over a
// foreign edit.
import type { FeatureEdit } from './feature-edit-store.ts';

/** The structural slice of `cad_status.tool` this gate reads. */
export interface ConfirmationCornerTool {
  readonly key?: unknown;
  readonly points?: unknown;
}

/** Which Confirmation Corner the current state calls for. */
export type ConfirmationCornerPattern = 'none' | 'feature' | 'tool';

export interface ConfirmationCornerInput {
  /** The rendered application domain (`cad2d` | `bim` | `concept` | `mechanical`). */
  readonly domain: string;
  /** Whether the compact (≤1024 CSS px) layout is active. */
  readonly mobile: boolean;
  /** Whether the host is the read-only browser viewer. */
  readonly viewerMode: boolean;
  /** Whether a drawing is actually on screen. */
  readonly documentVisible: boolean;
  /** The open document's label, or `null` on the start page. */
  readonly documentLabel: string | null;
  /** The live edit for the open document, or `null`. */
  readonly edit: FeatureEdit | null;
  /** The host's active tool block (`cad_status.tool`), or `null`. */
  readonly tool?: ConfirmationCornerTool | null;
}

/** Whether the host reports a real active tool (a non-empty string key). */
function activeTool(tool: ConfirmationCornerTool | null | undefined): boolean {
  if (tool === null || tool === undefined || typeof tool !== 'object') return false;
  const key = tool.key;
  return typeof key === 'string' && key.trim() !== '';
}

/**
 * Choose the corner pattern: `feature` wins over `tool`; a missing or
 * unusable tool key never shows the corner.
 */
export function confirmationCornerPattern(input: ConfirmationCornerInput): ConfirmationCornerPattern {
  if (input.domain !== 'mechanical') return 'none';
  if (input.mobile || input.viewerMode) return 'none';
  if (!input.documentVisible) return 'none';
  const label = input.documentLabel;
  if (label == null) return 'none';
  const edit = input.edit;
  if (edit != null && edit.document === label) return 'feature';
  if (activeTool(input.tool)) return 'tool';
  return 'none';
}

/** Whether the Confirmation Corner renders for this state. */
export function confirmationCornerActive(input: ConfirmationCornerInput): boolean {
  return confirmationCornerPattern(input) !== 'none';
}
