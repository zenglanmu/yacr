// Three small shell effects, split out of `App.tsx` so that file stays under the
// code-file ceiling. Each is the whole story of one cross-cutting reaction:
//
//   * `useLocaleSync` — document language/title plus the persisted choice, and
//     the defensive stored-value subscription (a reload or a second document);
//   * `useCommandMessageLog` — a refused attempt's sentence is written to the one
//     history log exactly once, by the same builder the command line uses;
//   * `useStatusReactions` — the numeric stepper's pending delta reconciled
//     against each poll, and the host dialog mirrored as the pointer lane's
//     second suspension reason (N5).
import { useEffect, useMemo } from 'react';
import type { Dispatch, RefObject, SetStateAction } from 'react';
import {
  LOCALE_STORAGE_KEY,
  localeTag,
  storedLocale,
  storeLocale,
} from '../i18n.ts';
import type { Locale, Translator } from '../i18n.ts';
import { commandMessageFor } from '../commands/command-message.ts';
import type { CommandMessage } from '../commands/command-message.ts';
import type { CadCommandResult } from '../cad/cad-command.ts';
import type { CommandHistoryState } from '../commands/use-command-history.ts';
import { reconcileToolParameterPending } from '../tools/tool-parameters.ts';
import type { ToolParameterPending } from '../tools/tool-parameters.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import type { SuspendGate } from '../cad/input.ts';
import type { PopupPayload } from '../popup/popup.ts';

/** The document language, the persisted choice and the stored-value fallback. */
export function useLocaleSync(
  locale: Locale,
  t: Translator,
  setLocale: Dispatch<SetStateAction<Locale>>,
): void {
  useEffect(() => {
    document.documentElement.lang = localeTag(locale);
    document.title = t('app.title');
    // Behaviour change: the chosen language is persisted (same origin as a
    // popup window) and now survives a restart. A blocked storage is a no-op.
    storeLocale(locale);
  }, [locale, t]);
  // Live language propagation. The Options dialog is rendered in this same tree
  // (an in-DOM overlay), so its `setLocale` is this provider's setter and the
  // change is immediate. The stored-value subscription is kept as a defensive
  // same-origin fallback (a reload, or a second document in a test harness):
  // only a supported stored value is adopted — an absent entry never overrides
  // the host-resolved locale.
  useEffect(() => {
    const readStored = () => {
      const next = storedLocale();
      if (next) setLocale(current => (next === current ? current : next));
    };
    const onStorage = (event: StorageEvent) => {
      if (event.key === LOCALE_STORAGE_KEY || event.key === null) readStored();
    };
    window.addEventListener('storage', onStorage);
    window.addEventListener('focus', readStored);
    return () => {
      window.removeEventListener('storage', onStorage);
      window.removeEventListener('focus', readStored);
    };
  }, [setLocale]);
}

/**
 * A refused attempt's sentence, built once by `commands/command-message.ts`.
 *
 * The history log is its **only** reader: the line under the command field that
 * used to repeat it is gone, so the record is not a duplicate of anything. It is
 * written once per result — a re-render recomputes the memo but not the
 * sentence, and `appendError` drops an adjacent repeat, so one submit is one row.
 */
export function useCommandMessageLog(
  commandResult: CadCommandResult | null,
  t: Translator,
  commandHistory: CommandHistoryState,
): CommandMessage | null {
  const commandMessage = useMemo<CommandMessage | null>(
    () => commandMessageFor(commandResult, t),
    [commandResult, t],
  );
  const recordHistoryError = commandHistory.recordError;
  useEffect(() => {
    if (commandMessage) recordHistoryError(commandMessage.text);
  }, [commandMessage, recordHistoryError]);
  return commandMessage;
}

export interface StatusReactionsInput {
  readonly status: CadStatus | null;
  /** True while the host reports a live dialog. */
  readonly popupOpen: boolean;
  readonly suspendGate: RefObject<SuspendGate | null>;
  readonly setToolParameterPending: Dispatch<SetStateAction<ToolParameterPending | null>>;
  readonly setPopupPayload: Dispatch<SetStateAction<PopupPayload | null>>;
}

/** Every poll's small reactions: the stepper's delta and the lane's dialog reason. */
export function useStatusReactions({
  status,
  popupOpen,
  suspendGate,
  setToolParameterPending,
  setPopupPayload,
}: StatusReactionsInput): void {
  // Reconcile the numeric stepper's pending delta against every fresh status: it
  // resets the moment the host has caught up (the value changed), the tool
  // switches/cancels, the parameter leaves the active tool's map, or the value
  // becomes absent/`null`/invalid. An unchanged poll returns the same reference,
  // so `setState` bails out without a re-render.
  useEffect(() => {
    setToolParameterPending(prev => reconcileToolParameterPending(prev, status));
  }, [setToolParameterPending, status]);

  // Mirror an open host dialog as the lane's second suspension reason (N5). The
  // gate dedupes, so an unchanged poll re-applies nothing; closing the dialog
  // clears only this reason (text focus, if held, keeps the lane suspended).
  useEffect(() => {
    suspendGate.current!.set('popupOpen', popupOpen);
  }, [popupOpen, suspendGate]);

  // A closed popup drops its payload: the next open must seed from its own ack,
  // never from stale content.
  useEffect(() => {
    if (!popupOpen) setPopupPayload(null);
  }, [popupOpen, setPopupPayload]);
}
