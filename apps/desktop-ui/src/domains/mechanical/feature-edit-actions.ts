// The shared feature-edit actions used by both the PropertyManager and the
// graphics-area Confirmation Corner.
//
// There is exactly one submit path: build the existing typed `FEATUREEDIT` line
// with `featureEditCommand` and send it through the ordinary `cad_command`
// funnel. Only an admitted command clears the live edit; a refusal (or a
// malformed line) keeps the edit and stores the real error verbatim so the user
// can correct it. Cancel is local and sends nothing.
//
// A late answer is settled only while the same edit (document, order, value and
// busy) is still live; a document switch or a newer edit makes the old answer
// stale. This module adds no command name, no storage and no IPC beyond the one
// existing `cad_command` call.
import type { Translator } from '../../i18n.ts';
import { invoke } from '../../host/invoke.ts';
import {
  cancelFeatureEdit,
  clearFeatureEdit,
  failFeatureEdit,
  featureEditSnapshot,
  featureEditStillSubmitting,
  setFeatureEditBusy,
  setFeatureEditError,
} from './feature-edit-store.ts';
import { featureEditCommand } from './tree.ts';

export { cancelFeatureEdit };

/**
 * Submit the currently live feature edit.
 *
 * A missing edit or an already in-flight submit is a no-op. An unusable
 * order/distance is refused locally with the existing invalid-input sentence.
 * The submit is marked busy before the host call and is cleared only when the
 * host answers `accepted === true` and the same edit is still live.
 */
export async function submitFeatureEdit(t: Translator): Promise<void> {
  const target = featureEditSnapshot().edit;
  if (target === null || target.busy) return;
  const command = featureEditCommand(target.order, target.value);
  if (command === null) {
    failFeatureEdit(t('mechanical.tree.edit_invalid'));
    return;
  }
  setFeatureEditError('');
  setFeatureEditBusy(true);
  try {
    const answer = await invoke('cad_command', { command });
    if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
      throw new Error(command);
    }
    if (featureEditStillSubmitting(target)) clearFeatureEdit();
  } catch (reason: unknown) {
    const message = reason instanceof Error ? reason.message : String(reason);
    if (featureEditStillSubmitting(target)) failFeatureEdit(message);
  }
}
