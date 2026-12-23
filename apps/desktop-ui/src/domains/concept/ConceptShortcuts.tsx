// The one call site for the concept profile's plain-key shortcuts.
//
// It is a listener component rather than a branch in `App.tsx` because the
// drafting accelerators and the domain accelerators have different ownership
// rules, and the shell already owns the Ctrl chords. This component only runs
// while the rendered domain is `concept`; a resolved name still passes the
// shared `canCommand` gate and rides `submitCommand`, so nothing here is a
// second admission path.
//
// Space is the Select state: with a tool active it sends the same `CANCEL`
// Escape sends; with no tool it is already the idle pointer, so the press is
// consumed without a wire request.
import { useEffect, useRef, useSyncExternalStore } from 'react';
import { useShell } from '../../context.ts';
import { isTextEntryTarget } from '../../defaults.ts';
import { focusInfoCenterSearch } from '../../components/InfoCenter.tsx';
import { currentDomain } from '../store.ts';
import { conceptShortcut } from './shortcuts.ts';
import { openConceptHelpDialog } from './help-dialog.ts';
import { instructorHelpCommand } from './instructor-panel.ts';
import { shortcutOverridesSnapshot, subscribeConceptShortcuts } from './shortcut-overrides.ts';

function typingTarget(target: EventTarget | null): boolean {
  if (target instanceof HTMLElement) {
    if (['INPUT', 'SELECT', 'TEXTAREA'].includes(target.tagName)) return true;
    if (target.isContentEditable) return true;
  }
  return isTextEntryTarget(target);
}

export function ConceptShortcuts() {
  const shell = useShell();
  const active = currentDomain(shell.status) === 'concept';
  // Subscribe so a binding edit in Preferences refreshes this component; the
  // handler itself always resolves against the live store snapshot below, so
  // no stale render closure can keep an old key map alive.
  useSyncExternalStore(
    subscribeConceptShortcuts,
    shortcutOverridesSnapshot,
    shortcutOverridesSnapshot,
  );
  // The poll replaces `status` (and therefore `canCommand`) on every tick. A ref
  // keeps the listener installed once per domain while the handler still reads
  // the latest snapshot; re-registering a window listener every 250 ms would be
  // pure churn.
  const latest = useRef(shell);
  latest.current = shell;

  useEffect(() => {
    if (!active) return undefined;
    const contextFor = (event: KeyboardEvent) => {
      const { status } = latest.current;
      const tool = status?.tool ?? null;
      const modalOpen = typeof document !== 'undefined'
        && document.querySelector('[aria-modal="true"]') !== null;
      return {
        typing: typingTarget(event.target),
        popupOpen: Boolean(status?.popup) || modalOpen,
        toolActive: Boolean(tool),
        // A tool's terminal text step owns the keyboard: typing a name there is
        // never a tool switch.
        textStep: tool?.awaiting_text === true,
        gripDragActive: status?.gripDrag === true,
      };
    };
    const openHelpForActiveTool = () => {
      // Only a live tool key that maps to a real catalog command deep-links;
      // every other active tool opens the plain Help Center list.
      const tool = latest.current.status?.tool ?? null;
      const command = instructorHelpCommand(tool);
      if (command === null) openConceptHelpDialog();
      else openConceptHelpDialog(command);
    };
    const onKeyDownCapture = (event: KeyboardEvent) => {
      if (event.defaultPrevented) return;
      if (event.key !== 'F1' && event.shiftKey !== true) return;
      const result = conceptShortcut(event, contextFor(event));
      if (result.kind === 'help') {
        // F1 is a function key: the browser and the shared shell would claim
        // its default, so open the local Help Center before either sees it.
        event.preventDefault();
        event.stopPropagation();
        openHelpForActiveTool();
        return;
      }
      if (result.kind !== 'search') return;
      // The shell's command-line type-ahead listens on the bubble phase and
      // would otherwise steal a printable Shift chord; claim the search press
      // before the target sees it.
      event.preventDefault();
      event.stopPropagation();
      focusInfoCenterSearch();
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented) return;
      const { status, submitCommand, canCommand } = latest.current;
      const tool = status?.tool ?? null;
      const result = conceptShortcut(event, contextFor(event));
      if (result.kind === 'none') return;
      if (result.kind === 'select') {
        event.preventDefault();
        if (tool) void submitCommand('CANCEL');
        return;
      }
      if (result.kind === 'search') {
        // Shift+S is chrome-local: focus/select the title-bar search box and
        // never enter the command funnel. A missing or hidden box is a no-op.
        event.preventDefault();
        focusInfoCenterSearch();
        return;
      }
      if (result.kind === 'help') {
        // Fallback for an F1 the capture pass did not claim: open the same
        // local Help Center and never treat F1 as a command.
        event.preventDefault();
        openHelpForActiveTool();
        return;
      }
      // The shared admission is the authority: a command this build/carrier does
      // not admit is left to the explicit disabled button, never half-dispatched.
      if (!canCommand(result.command)) return;
      event.preventDefault();
      void submitCommand(result.command);
    };
    window.addEventListener('keydown', onKeyDownCapture, true);
    window.addEventListener('keydown', onKeyDown);
    return () => {
      window.removeEventListener('keydown', onKeyDownCapture, true);
      window.removeEventListener('keydown', onKeyDown);
    };
  }, [active]);

  return null;
}
