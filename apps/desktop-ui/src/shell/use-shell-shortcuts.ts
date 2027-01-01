// The shell's one keydown handler, split out of `App.tsx` so that file stays
// under the code-file ceiling: Ctrl+0 clean screen, Ctrl+1 properties palette,
// Ctrl+9 command line, F2 history, Esc, the document accelerators
// (`commands/accelerators.ts`) and the drafting function keys, plus the tool's
// own Enter/Escape and the panel-closing Escape.
//
// Nothing here decides admission: the accelerators resolve through the one pure
// table and run the same `submitCommand` every other affordance runs, gated by
// `canCommand` — a refused chord is neither dispatched nor prevented.
import { useEffect } from 'react';
import type { Dispatch, SetStateAction } from 'react';
import type { ChromeSurfaceState } from '../chrome/surfaces.ts';
import { acceleratorDispatch } from '../commands/accelerators.ts';
import { toolCommandForKey } from '../commands/commands.ts';
import { draftingAcceleratorCommand } from '../cad/cad.ts';
import { isErrorReportVisible } from '../errors/error-report.ts';
import { isTextEntryTarget } from '../defaults.ts';
import { createShortcutRunner } from '../layout/shell-shortcuts.ts';
import { shortcutAction } from '../layout/layout-surfaces.ts';
import type { LayoutMode } from '../layout/layout-mode.ts';

export interface ShellShortcutsContext {
  /** True while the host reports a live dialog: it owns every key. */
  readonly popupOpen: boolean;
  /** The resolved width-based layout (Ctrl+0 has no clean screen on mobile). */
  readonly layout: LayoutMode;
  /** The active tool's terminal text step (its Enter/Escape are the tool's). */
  readonly textStep: boolean;
  readonly toolActive: boolean;
  /** An armed grip drag owns Enter/Escape as `CANCEL` even though it is no tool. */
  readonly gripDragActive: boolean;
  /**
   * A **hot grip** (`cad_status.gripSession`): a clicked handle whose session is
   * open. It owns `Space`/`Enter` (the host's mode cycle, sent as the same
   * `CONFIRM`) and `Escape` (the first one ends the session).
   */
  readonly gripSessionActive: boolean;
  /** A pending plugin prompt owns Enter/Escape like a tool does. */
  readonly pluginPromptPending: boolean;
  /** The same admission the ribbon and command line use. */
  readonly canCommand: (id: string) => boolean;
  /**
   * The `SETVAR AUTOSNAP <mask>` line the F10 key means for the **current**
   * status, or `null` when the host does not report the polar token block.
   *
   * F10 is the one drafting accelerator whose command carries the live `AUTOSNAP`
   * mask (the other keys are payload-free toggles), so it cannot live in the
   * static [`draftingAcceleratorCommand`] table; the caller supplies the closure
   * that reads `cad_status`.
   */
  readonly polarCommand: () => string | null;
  /**
   * The `SETVAR SELECTIONCYCLING <next>` line Ctrl+W means for the **current**
   * status, or `null` when the host does not report the selection-cycling block.
   *
   * Like `polarCommand`, the write carries a value computed from the host's own
   * reported state (the documented `1 -> -1 -> 1`, `0 -> 1` toggle), so the key
   * and the status-bar chip cannot disagree. `Ctrl+W` is claimed before the
   * webview-default guard because WebKit treats it as "close the window".
   */
  readonly selectionCyclingCommand: () => string | null;
  /**
   * Shift+Space's overlapping-candidate step, or `null` when the host does not
   * project the selection-cycling block (the read-only Web viewer does not, and
   * its session would refuse the unknown wire kind).
   */
  readonly cycleSelection: (() => void) | null;
  /** The one command funnel (`App`'s `submitCommand`). */
  readonly submitCommand: (text: string) => Promise<void> | void;
  /** The embed question owns Escape while it is open. */
  readonly saveGatePending: () => boolean;
  /** The open chrome-local surfaces (a modal owns every key, a float only Escape). */
  readonly chromeSurfaces: ChromeSurfaceState;
  /** Whether the properties surface (window or compact sheet) is open. */
  readonly propertiesOpen: boolean;
  /**
   * Open the properties surface through the one provider-aware path.
   *
   * Ctrl+1 must ask the plugin property providers first (ADR 0030 D4), exactly
   * like the ribbon button and the `PROPERTIES` command; toggling the boolean
   * directly would show the default palette and hide a TCH panel.
   */
  readonly openProperties: () => void;
  readonly setCleanScreen: Dispatch<SetStateAction<boolean>>;
  readonly setPropertiesOpen: Dispatch<SetStateAction<boolean>>;
  readonly setCommandLineOpen: Dispatch<SetStateAction<boolean>>;
  readonly setHistoryOpen: Dispatch<SetStateAction<boolean>>;
  /** The F2 read-only command history text window. */
  readonly setCommandHistoryOpen: Dispatch<SetStateAction<boolean>>;
  readonly setFileInfoOpen: Dispatch<SetStateAction<boolean>>;
  readonly setDiagnosticsOpen: Dispatch<SetStateAction<boolean>>;
  readonly setReferencesOpen: Dispatch<SetStateAction<boolean>>;
  readonly setFontsOpen: Dispatch<SetStateAction<boolean>>;
}

export function useShellShortcuts({
  popupOpen,
  layout,
  textStep,
  toolActive,
  gripDragActive,
  gripSessionActive,
  pluginPromptPending,
  canCommand,
  polarCommand,
  selectionCyclingCommand,
  cycleSelection,
  submitCommand,
  saveGatePending,
  chromeSurfaces,
  propertiesOpen,
  openProperties,
  setCleanScreen,
  setPropertiesOpen,
  setCommandLineOpen,
  setHistoryOpen,
  setCommandHistoryOpen,
  setFileInfoOpen,
  setDiagnosticsOpen,
  setReferencesOpen,
  setFontsOpen,
}: ShellShortcutsContext) {
  // Global shortcuts: Ctrl+0 clean screen, Ctrl+1 properties palette, Ctrl+9
  // command line, F2 history, Esc, plus the document accelerators from
  // `commands/accelerators.ts` (Ctrl+A/C/X/V/Z/Y/Home/O/N/S/Shift+S/P).
  // While a CAD tool is active (and the keyboard is not in a field) Enter/Escape
  // are the tool's confirm/cancel instead.
  useEffect(() => {
    const isTyping = (target: unknown): target is HTMLElement => target instanceof HTMLElement
      && ['INPUT', 'SELECT', 'TEXTAREA'].includes(target.tagName);
    // One dispatch for the four chrome shortcuts: `layout-surfaces.ts` decides
    // what each one means in the running layout, so this handler can never flip
    // a flag whose surface is not rendered. `false` means "the shell takes no
    // action" — it does not promise the platform acts either: WebKit's Ctrl+0
    // zoom reset is separately suppressed in every layout (`defaults.ts`), so
    // the compact layout's Ctrl+0 is deliberately inert rather than half-handled.
    const runShortcut = createShortcutRunner(layout, textStep, {
      setCleanScreen, setPropertiesOpen, setCommandLineOpen, setCommandHistoryOpen,
    });
    const onKeyDown = (event: KeyboardEvent) => {
      // A popup owns its own Escape, and the global error dialog is portalled
      // from its own root (it survives an App crash), so it is not part of
      // `popupOpen`; both gate the shell's shortcuts the same way.
      if (popupOpen || isErrorReportVisible()) return;
      // A modal chrome dialog owns every key; a floating panel owns only Escape.
      if (chromeSurfaces.quickCalc || chromeSurfaces.workspaceSettings !== null) return;
      if (event.key === 'Escape'
        && (chromeSurfaces.quickView !== null || chromeSurfaces.workspaceSelector
          || chromeSurfaces.toolPalettes || chromeSurfaces.performanceAnalyzer
          || chromeSurfaces.designCenter)) return;
      if (saveGatePending()) return; // the embed question owns Escape while it is open
      // Ctrl+0 is both the app's clean-screen toggle and WebKit's zoom reset.
      // Handle it before the `defaultPrevented` check: the webview-default guard
      // also prevents the browser action, and listener order must not decide
      // whether clean screen works. The compact layout has no clean screen, so
      // the shell does not claim clean-screen there; the browser zoom reset is
      // suppressed separately in every layout (`defaults.ts`) because page zoom
      // desyncs the host composite rect.
      if (event.ctrlKey && !event.metaKey && !event.altKey && event.key === '0') {
        if (runShortcut('cleanScreen')) event.preventDefault();
        return;
      }
      // Ctrl+W is AutoCAD's SELECTIONCYCLING on/off shortcut. It sits with
      // Ctrl+0, before the `defaultPrevented`/modifier guard: the webview treats
      // Ctrl+W as "close the window", so listener order must not decide whether
      // the app claims it. The write itself is the ordinary `SETVAR` command
      // computed from the reported value; a host that does not report the block
      // declines and leaves the key to the platform.
      if (event.ctrlKey && !event.shiftKey && !event.metaKey && !event.altKey
        && (event.key === 'w' || event.key === 'W')) {
        const command = selectionCyclingCommand();
        if (command !== null) { event.preventDefault(); void submitCommand(command); return; }
      }
      // The document accelerators resolve through the one pure table, and they
      // run the same command every other affordance runs (`submitCommand`) only
      // when `canCommand` admits it — the same admission the ribbon, the QAT and
      // the command line use, including the host's own `canOpen`/`canNew`/
      // `canSave`/`canPlot` booleans. `acceleratorDispatch` is that gate, so a
      // refused chord is neither dispatched nor prevented: the webview keeps its
      // key and the explicit path (ribbon/command line) stays the authority.
      //
      // They sit before the `defaultPrevented` check for the same reason Ctrl+0
      // does: `bindBrowserDefaults` below claims Ctrl+P for the webview's print
      // action and is installed *after* this effect, so listener order between
      // the two must not decide whether PLOT works. That guard only ever
      // prevents the six WebKit commands (reload/print/zoom), and no other
      // listener here prevents a Ctrl chord on a non-text target, so this
      // exception does not widen what the app intercepts.
      //
      // `typing` is the union of the two text-entry predicates the app already
      // has: `isTyping` (input/select/textarea) and the shared
      // `isTextEntryTarget` (which adds `contentEditable`). Native editing — the
      // webview's copy/paste/undo/select-all and every IME — keeps working in the
      // command line, the property fields, the text dialogs and the layer panels.
      const accelerator = acceleratorDispatch(event, {
        typing: isTyping(event.target) || isTextEntryTarget(event.target),
        popupOpen,
        toolActive,
        textStep,
        gripDragActive,
      }, canCommand);
      if (accelerator) { event.preventDefault(); void submitCommand(accelerator); return; }
      if (event.defaultPrevented || event.metaKey || event.altKey) return;
      // An active tool owns Enter/Escape: Enter confirms, Escape cancels, and
      // that Escape does not also close a panel. An armed grip drag is not a
      // tool, but it owns the pointer too, so Escape reaches the host as `CANCEL`
      // there as well (Enter stays tool-only). With neither, the branches below
      // are exactly as before.
      const toolCommand = toolCommandForKey(event.key, {
        toolActive,
        gripDragActive,
        gripSessionActive,
        promptPending: pluginPromptPending,
        typing: isTyping(event.target),
        composing: event.isComposing,
        repeat: event.repeat,
        ctrlKey: event.ctrlKey,
        metaKey: event.metaKey,
        altKey: event.altKey,
      });
      if (toolCommand) {
        event.preventDefault();
        void submitCommand(toolCommand);
        return;
      }
      if (event.ctrlKey && event.key === '9') { if (runShortcut('commandLine')) event.preventDefault(); return; }
      // Ctrl+1 is AutoCAD's properties-palette toggle. It sits with Ctrl+9,
      // after the `defaultPrevented`/modifier guard, so a webview default that
      // already claimed the chord wins and no plain key is hijacked.
      if (event.ctrlKey && event.key === '1') {
        if (shortcutAction(layout, 'properties') === 'toggle-properties') {
          if (propertiesOpen) setPropertiesOpen(false);
          else openProperties();
          event.preventDefault();
        }
        return;
      }
      // F2 opens/closes the read-only command history text window. It stays
      // here, after the accelerator/tool branches and the `defaultPrevented`
      // guard, so a focused outliner row or scene tab whose own F2 handler
      // stops propagation keeps its rename key; the command line's input keeps
      // its native keys and is not intercepted while the window is closed.
      if (event.key === 'F2') { if (runShortcut('history')) event.preventDefault(); return; }
      // The drafting function keys (F3 object snap, F7 grid, F8 ortho) flip
      // session switches through the same command funnel every other affordance
      // uses; the mapping table lives in `cad.ts` so the status-bar chips and
      // these accelerators can never disagree. `preventDefault` keeps the webview
      // from consuming the key itself. Like F2 these are global accelerators that
      // a focused text field does not swallow, and they never collide with a
      // tool's Enter/Escape (handled above only for those two keys).
      const draftingCommand = draftingAcceleratorCommand(event.key);
      if (draftingCommand) { event.preventDefault(); void submitCommand(draftingCommand); return; }
      // F10 flips polar tracking through the same funnel; the command carries the
      // host-reported `AUTOSNAP` mask, so it is resolved from the live status
      // instead of a static table.
      if (event.key === 'F10') {
        const polar = polarCommand();
        if (polar !== null) { event.preventDefault(); void submitCommand(polar); return; }
      }
      // Shift+Space cycles the overlapping candidate stack (AutoCAD documents
      // exactly this key: "You can choose between overlapping objects by pressing
      // Shift+Space"). It is a live session step, not a command: the host resolves
      // the stack at its own cursor and selects a real candidate. A text entry
      // keeps its own space bar, and a tool/grip owns the pointer too.
      if (cycleSelection !== null && event.key === ' ' && event.shiftKey
        && !event.ctrlKey && !event.metaKey && !event.altKey
        && !toolActive && !gripDragActive && !gripSessionActive && !isTyping(event.target)) {
        event.preventDefault();
        cycleSelection();
        return;
      }
      if (event.key === 'Escape') {
        setHistoryOpen(false);
        setCommandHistoryOpen(false);
        if (isTyping(event.target)) event.target.blur();
        else {
          setFileInfoOpen(false); setDiagnosticsOpen(false);
          setReferencesOpen(false);
          setFontsOpen(false);
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [popupOpen, submitCommand, toolActive, gripDragActive, gripSessionActive, pluginPromptPending, textStep, canCommand, polarCommand, selectionCyclingCommand, cycleSelection, layout, chromeSurfaces, propertiesOpen, openProperties]);

  // `C` / `B` while a grip is hot are the session's Copy / Base point options.
  // The command line's type-ahead listener runs on the window bubble phase and
  // would otherwise also focus the line and append the letter; this capture
  // listener claims only those two keys through the same pure key table and
  // stops the event before any type-ahead can claim it. Text entry, modifiers,
  // IME composition, repeat, popups and an active tool still win.
  useEffect(() => {
    if (!gripSessionActive) return;
    const onGripOptionKey = (event: KeyboardEvent) => {
      if (event.defaultPrevented || popupOpen || isErrorReportVisible()) return;
      if (chromeSurfaces.quickCalc || chromeSurfaces.workspaceSettings !== null) return;
      if (saveGatePending()) return;
      const target = event.target;
      const typing = target instanceof HTMLElement
        && (['INPUT', 'SELECT', 'TEXTAREA'].includes(target.tagName)
          || target.isContentEditable || isTextEntryTarget(target));
      const command = toolCommandForKey(event.key, {
        toolActive,
        gripDragActive,
        gripSessionActive,
        promptPending: pluginPromptPending,
        typing,
        composing: event.isComposing,
        repeat: event.repeat,
        ctrlKey: event.ctrlKey,
        metaKey: event.metaKey,
        altKey: event.altKey,
      });
      if (command !== 'GRIPCOPY' && command !== 'GRIPBASE') return;
      event.preventDefault();
      event.stopImmediatePropagation();
      void submitCommand(command);
    };
    window.addEventListener('keydown', onGripOptionKey, true);
    return () => window.removeEventListener('keydown', onGripOptionKey, true);
  }, [gripSessionActive, toolActive, gripDragActive, popupOpen, pluginPromptPending, submitCommand, saveGatePending, chromeSurfaces]);
}
