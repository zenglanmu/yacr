// Shared React contexts. Regions read the translator and the shell actions
// from here instead of threading a dozen props through every level, so a new
// region only imports `useI18n()` / `useShell()`.
import { createContext, useContext } from 'react';
import type { Dispatch, RefCallback, SetStateAction } from 'react';
import type { CommandHistoryEntry } from './commands/command-history.ts';
import type { CadOpenProgress, CadPendingPrompt } from './cad/cad-status.ts';
import type { ToolTextAnswerResult } from './tools/text.ts';
import type { OrbitPhase, OrbitResult } from './cad/orbit.ts';
import type { Locale, Translator } from './i18n.ts';
import type { ChromeVisibility } from './chrome/visibility.ts';

/**
 * A host-derived block (`cad_status`, an import progress, a popup payload).
 *
 * `cad.mjs` owns the authoritative shapes and validates them; re-declaring forty
 * host fields here would be a second declaration site that drifts. The regions
 * therefore read these blocks structurally, and this alias is the one documented
 * boundary — it becomes `import type { CadStatus } from './cad/cad-status.ts'` once that module
 * exports its typed status.
 */
export type ShellRecord = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any -- cad.mjs owns the shape

/** The host `cad_status` block as the regions read it. */
export type ShellStatus = ShellRecord;

/**
 * The i18n context value `App` provides once per document.
 *
 * `t` is the bound translator over the shared catalogs; `setLocale` stages a
 * language choice (persisted by `App`), and `locales` is the shipped set.
 */
export interface I18nValue {
  readonly t: Translator;
  readonly locale: Locale;
  readonly setLocale: Dispatch<SetStateAction<Locale>>;
  readonly locales: readonly string[];
}

/**
 * The shell context value: what `App`'s `shell` object exposes to a region.
 *
 * The state members are the app's own UI state; the action members are the one
 * funnel each kind of affordance uses (`runCommand` for the CAD protocol,
 * `runAction` for chrome-only actions, `runStandardView`/`runOrbit` for the
 * payload-carrying view IPCs). Host-derived blocks stay
 * [`ShellStatus`]/[`ShellRecord`]: `cad.mjs` is their single declaration site.
 */
export interface ShellValue {
  /** The last `cad_status` answer, or `null` before the first one. */
  readonly status: ShellStatus | null;
  /** Whether a command is queued and not yet echoed by the host. */
  readonly pending: boolean;
  /** Whether a document import/render is in flight. */
  readonly loading: boolean;
  /** The host's import progress block, or `null`. */
  readonly importProgress: ShellRecord | null;
  /** The one open pipeline (import → vendor → representations), or `null`. */
  readonly openProgress: CadOpenProgress | null;
  /** Whether the CAD session can admit commands at all. */
  readonly cadReady: boolean;
  /** The open drawing's label, or `null` on the start page. */
  readonly documentLabel: string | null;
  /** Whether a drawing is open (the session fact). */
  readonly documentOpen: boolean;
  /** Whether a drawing is actually on screen (the layout fact). */
  readonly documentVisible: boolean;
  /**
   * Whether the compact (≤1024 CSS px) layout is active.
   *
   * The same value `App` derives from `useLayoutMode()`. Regions read it instead
   * of subscribing to the media query a second time; the compact stylesheet is
   * still the only place the breakpoint is written down.
   */
  readonly mobile: boolean;
  /** Whether this carrier renders the desktop palettes. */
  readonly palettesAvailable: boolean;
  /** Whether the host is the read-only browser viewer (no editing chrome). */
  readonly viewerMode: boolean;
  /** Whether the host reports a live dialog. */
  readonly popupOpen: boolean;
  /**
   * The pending plugin `Editor` prompt, or `null` when none is open.
   *
   * While it is non-null the command line is **answer data**: a submitted line
   * goes to `cad_set_tool_text`, Enter is `CONFIRM`, Escape is `CANCEL`, and no
   * command admission happens for the line (`commands/plugin-prompt.ts`). The
   * block is the validated `cad_status.pendingPrompt` — never a chrome guess.
   */
  readonly pluginPrompt: CadPendingPrompt | null;
  /** The error the banner shows, or `''`. */
  readonly displayedError: string;
  /** The same banner line (the status bar reads this name). */
  readonly errorText: string;
  /** The last command/probing error, or `''`. */
  readonly error: string;
  /** A polling failure, or `''`. */
  readonly pollError: string;
  /** The typed command history, command-only, oldest first (Up/Down recall). */
  readonly history: string[];
  /**
   * The whole history log, oldest first: admitted commands **and** the refusal
   * sentences a submit produced. The panels render this; `history` is its derived
   * command-only list, so a refusal can never reach the field.
   */
  readonly historyEntries: readonly CommandHistoryEntry[];
  /**
   * Write one refusal sentence into the log. It is the **only** surface a refusal
   * has (there is no message line under the field), so this is called once per
   * submit — with the already-built sentence, never with its inputs.
   */
  readonly recordHistoryError: (text: string) => void;
  /**
   * Put one ready-made sentence in the error banner.
   *
   * Chrome-local gestures that cannot be sent at all (a ViewCube drag in a 2D
   * view, a carrier that declares orbit unavailable) use this so the gesture is
   * **explicit** instead of a silent no-op. A request that *was* sent reports
   * through its own IPC refusal, not through this.
   */
  readonly reportError: (message: string) => void;
  /**
   * Hide the current banner sentence until it changes (or clears).
   *
   * This dismisses only the chrome's presentation; the host's `status.error`
   * remains authoritative and a different sentence shows again.
   */
  readonly dismissError: () => void;
  /** The command line's draft. */
  readonly command: string;
  readonly setCommand: Dispatch<SetStateAction<string>>;
  /** The last `cad_command` answer, or `null`. */
  readonly commandResult: ShellRecord | null;
  /** The host's alias table (`cad_command_aliases`), suggestion metadata only. */
  readonly commandAliases: readonly ShellRecord[];
  /** Submit typed command text through the one funnel. */
  readonly submitCommand: (text: string, options?: ShellRecord) => Promise<void>;
  /** Submit the active text-carrying tool's text. */
  readonly submitToolText: (text: string) => Promise<ToolTextAnswerResult>;
  /** Apply text to the current single selection. */
  readonly applySelectedText: (text: string) => Promise<ShellRecord>;
  /** Queue one property write for the current selection. */
  readonly applySelectedProperty: (key: string, value: string) => Promise<ShellRecord>;
  /** Open the raw-text dialog for the current single selection. */
  readonly openTextEditPopup: () => void;
  /** Open (or focus) the Options dialog. */
  readonly openOptionsPopup: () => void;
  readonly historyOpen: boolean;
  readonly setHistoryOpen: Dispatch<SetStateAction<boolean>>;
  /**
   * The F2 read-only command history text window. Independent of `historyOpen`
   * (the command line's expanded history panel and the mobile sheet): F2 opens
   * the text window, while the panel keeps its own toggle button.
   */
  readonly commandHistoryOpen: boolean;
  readonly setCommandHistoryOpen: Dispatch<SetStateAction<boolean>>;
  readonly clearHistory: () => void;
  /** The selected ribbon tab id. */
  readonly ribbonTab: string;
  readonly setRibbonTab: Dispatch<SetStateAction<string>>;
  readonly ribbonCollapsed: boolean;
  readonly setRibbonCollapsed: Dispatch<SetStateAction<boolean>>;
  readonly cleanScreen: boolean;
  readonly setCleanScreen: Dispatch<SetStateAction<boolean>>;
  /** The explicit ribbon / palette-layer / drawing-tab visibility flags. */
  readonly chromeVisibility: ChromeVisibility;
  /** Whether the title row's quick-access toolbar strip is painted (`TOOLBAR`). */
  readonly toolbarVisible: boolean;
  /** Whether the static File info palette is open. */
  readonly fileInfoOpen: boolean;
  readonly setFileInfoOpen: Dispatch<SetStateAction<boolean>>;
  readonly diagnosticsOpen: boolean;
  readonly setDiagnosticsOpen: Dispatch<SetStateAction<boolean>>;
  /** Whether the external-references panel is open (desktop window or compact sheet). */
  readonly referencesOpen: boolean;
  readonly setReferencesOpen: Dispatch<SetStateAction<boolean>>;
  readonly propertiesOpen: boolean;
  readonly setPropertiesOpen: Dispatch<SetStateAction<boolean>>;
  readonly layersOpen: boolean;
  readonly setLayersOpen: Dispatch<SetStateAction<boolean>>;
  readonly toggleLayers: () => void;
  /** Bumped by every `LAYER`: an open palette re-reads and takes the keyboard. */
  readonly layersFocus: number;
  /** Whether the read-only Font Manager is open (desktop window or compact sheet). */
  readonly fontsOpen: boolean;
  readonly setFontsOpen: Dispatch<SetStateAction<boolean>>;
  readonly commandLineOpen: boolean;
  readonly setCommandLineOpen: Dispatch<SetStateAction<boolean>>;
  /**
   * Write the persisted near-cursor prompt switch (`DYNPROMPT`). `'toggle'`
   * flips the host-reported value; a boolean sets it. The host owns the value,
   * so the next `cad_status` poll is what changes the painted prompt.
   */
  readonly setDynamicPrompt: (value: boolean | 'toggle') => void;
  /** The CAD surface node's ref callback (also used to restore focus). */
  readonly surfaceRef: RefCallback<HTMLElement>;
  /** Whether a router command may run right now. */
  readonly canCommand: (command: string) => boolean;
  /**
   * Step the real overlap stack exactly like `Shift+Space` (the same
   * `cycle_selection` input). `null` when the host does not project
   * `selectionCycling`; `false` when the session input lane could not accept
   * the event (the click surfaces then report the list/badge as read-only).
   */
  readonly cycleSelection: (() => boolean) | null;
  /** Run one payload-free router command (`cad_command`). */
  readonly runCommand: (command: string) => void;
  /** Run one payload-carrying standard view (`cad_standard_view`). */
  readonly runStandardView: (view: string) => void;
  readonly runSetView: (preset: string) => void;
  /**
   * Run one payload-carrying orbit (`cad_orbit { yaw, pitch, phase }`, radians).
   *
   * Admission only, exactly like a standard view: the host applies the rotation
   * on its own tick and reports the eventual verdict in `cad_status`. `phase`
   * brackets a ViewCube drag (`begin`/`update`/`end`); the terminal `end` frame
   * carries zero angles and only closes the navigation step. A refusal of the
   * request itself is reported through the error banner.
   */
  readonly runOrbit: (yaw: number, pitch: number, phase: OrbitPhase) => Promise<OrbitResult>;
  /** Ask the host to cancel an in-flight import. */
  readonly cancelImport: () => void;
  /** The active numeric parameter's bounded pending delta, or `null`. */
  readonly toolParameterPending: ShellRecord | null;
  /** One numeric parameter step (the pending delta absorbs it first). */
  readonly stepToolParameter: (key: string, target: number) => void;
  /** One flag parameter toggle. */
  readonly toggleToolParameter: (key: string, next: boolean) => void;
  /** Run one DOM-only shell action. */
  readonly runAction: (action: string) => void;
  /** Suspend/resume the CAD pointer lane (the chrome owns the keyboard). */
  readonly suspendPointer: (suspended: boolean) => void;
}

export const I18nContext = createContext<I18nValue | null>(null);
export const ShellContext = createContext<ShellValue | null>(null);

export function useI18n(): I18nValue {
  const value = useContext(I18nContext);
  if (!value) throw new Error('useI18n must be used inside <I18nContext.Provider>');
  return value;
}

export function useShell(): ShellValue {
  const value = useContext(ShellContext);
  if (!value) throw new Error('useShell must be used inside <ShellContext.Provider>');
  return value;
}
