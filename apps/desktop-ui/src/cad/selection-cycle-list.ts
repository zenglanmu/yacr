// Pure label formatting for the selection-cycling list box.
//
// A row's fields are the host's real candidate data (`kind`/`layer`/optional
// `handle`/`instance`/`subElement`); this module only joins them with the
// localized framing words from the catalog. It never invents a name, a row or
// an index, and the same function feeds both the visible row text and its
// accessible name.
import type { CadSelectionCycleCandidate } from './cad-status-types.ts';
import type { Translator } from '../i18n.ts';

/** Build the localized one-line label of one real candidate row. */
export function selectionCycleCandidateLabel(
  row: CadSelectionCycleCandidate,
  t: Translator,
): string {
  const parts: string[] = [
    row.kind,
    t('status.selection_cycling.candidate_layer', { layer: row.layer }),
  ];
  if (row.handle !== undefined) {
    parts.push(t('status.selection_cycling.candidate_handle', { handle: row.handle }));
  }
  if (row.instance !== undefined) {
    parts.push(t('status.selection_cycling.candidate_instance', { instance: row.instance }));
  }
  if (row.subElement !== undefined) {
    parts.push(t('status.selection_cycling.candidate_sub_element', { sub_element: row.subElement }));
  }
  return parts.join(' \u00b7 ');
}
