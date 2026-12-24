// The mechanical Confirmation Corner's display gate.
//
// Pure so the contract test can exercise every branch without a DOM. The
// corner is shown only in the mechanical profile, on the desktop layout (never
// the compact one), never in the read-only viewer, with a visible document and
// a live feature edit for exactly that document. The edit passed in is already
// the store's `featureEditForDocument(documentLabel)` answer; the document check
// here keeps the gate honest even if a caller hands over a foreign edit.
import type { FeatureEdit } from './feature-edit-store.ts';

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
}

/** Whether the Confirmation Corner renders for this state. */
export function confirmationCornerActive(input: ConfirmationCornerInput): boolean {
  if (input.domain !== 'mechanical') return false;
  if (input.mobile || input.viewerMode) return false;
  if (!input.documentVisible) return false;
  const label = input.documentLabel;
  const edit = input.edit;
  return label !== null && edit !== null && edit.document === label;
}
