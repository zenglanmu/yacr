// WebView defaults the desktop shell must keep away from the CAD session.
//
// The native CAD surface is deliberately input-transparent (its input region is
// empty, see `apps/app-linux/src/gtk_bridge/native.rs`), so *every* pointer and
// wheel event lands in this DOM. That also exposes the webview's own defaults:
//
// - the native context menu, whose `Reload` remounts the WebView while the Rust
//   session and the native CAD surface keep running (a state divergence);
// - reload (`Ctrl+R`, `Ctrl+Shift+R`, `F5`), print (`Ctrl+P`) and page zoom
//   (`Ctrl+=`/`Ctrl++`/`Ctrl+-`/`Ctrl+0`, `Ctrl`+wheel) accelerators. Page zoom
//   in particular changes the DOM rect/scale the host composites the CAD
//   surface at, fighting the "drawing area must match the DOM rect" guard;
// - the WebKit DOM pinch gestures (`gesturestart`/`gesturechange`/`gestureend`).
//
// Scope of these guards: they are a **DOM** safety net, not the Linux pinch fix.
// A trackpad pinch reaches this DOM as `Ctrl`+wheel on Chromium/WebView2 and as a
// WebKit gesture on Safari/WKWebView, so both are cancelled here; WebKitGTK
// instead handles a trackpad pinch in the **UI process** (`GtkGestureZoom` in
// `WebKitWebViewBase`) where no DOM event exists and `preventDefault()` cannot
// reach it. That carrier is handled natively, once, by
// `apps/app-linux/src/gtk_bridge/pinch.rs`; the CSS `touch-action: none` on
// `.native-input` covers the touchscreen two-contact path.
//
// The command line keeps its native menu (copy/paste must keep working), so
// text-entry targets are exempt from the context-menu suppression. Everything
// else is blocked here, in one place, and a right-click inside the CAD partition
// is handed to the single shortcut-menu hook below — which builds the menu model
// the app renders as an in-DOM overlay.
import { buildContextMenu } from './commands/context-menu.ts';
import type { ContextMenuModel, ContextMenuSelection, ContextMenuState } from './commands/context-menu.ts';
import { clipboardHasContentOf, pendingPromptOf } from './cad/cad-status.ts';
import type { CadStatus } from './cad/cad-status.ts';
import { gripSessionOf } from './cad/grip-session.ts';
import { pointerPosition } from './cad/metrics.ts';
import type { LocalPoint } from './cad/metrics.ts';
import {
  IDLE_RIGHT_CLICK,
  beginRightClick,
  cancelRightClick,
  clearRightClickMenuSuppression,
  endRightClick,
  moveRightClick,
} from './cad/right-click-gesture.ts';
import type { RightClickState } from './cad/right-click-gesture.ts';

const TEXT_ENTRY_TAGS: ReadonlySet<string> = new Set(['INPUT', 'TEXTAREA']);

/** The browser command a key/wheel event would trigger (WebKit actions). */
export type BrowserCommand = 'reload' | 'print' | 'zoom-in' | 'zoom-out' | 'zoom-reset';

/** The key-event fields the accelerator table reads. */
export interface BrowserKeyEvent {
  readonly key?: string;
  readonly code?: string;
  readonly ctrlKey?: boolean;
}

/** The detail the one CAD shortcut-menu hook receives. */
export interface CadContextMenuDetail {
  /** CSS pixels relative to the CAD partition rect. */
  readonly point?: LocalPoint;
  readonly selection?: ContextMenuSelection | null;
  readonly tool?: object | null;
  readonly lastCommand?: string | null;
  /** The command line's command-only history, oldest first (Recent Input). */
  readonly history?: readonly string[];
  readonly canFit?: boolean;
  readonly hasDocument?: boolean;
  readonly cancelAvailable?: boolean;
  /** The host's application-clipboard fact when the carrier publishes it. */
  readonly clipboardHasContent?: boolean;
  /** `cad_status.gripSession`: present only while a grip is hot. */
  readonly gripSession?: unknown;
}

export interface BrowserDefaultsOptions {
  readonly cadSelector?: string;
  readonly context?: () => Omit<CadContextMenuDetail, 'point'>;
  readonly onContextMenu?: (detail: CadContextMenuDetail) => void;
  readonly onBlocked?: (command: string) => void;
}

/** The class of the input-transparent native CAD partition. */
export const CAD_PARTITION_SELECTOR = '.native-input';

/**
 * Whether a context-menu target is a text-entry surface that must keep the
 * webview's native menu (copy/paste, spellcheck, IME candidates).
 *
 * `input`/`textarea` match by tag name; a `contenteditable` host (or any child
 * of one) matches through `isContentEditable`/`closest`.
 */
export function isTextEntryTarget(target: unknown): boolean {
  if (!target || typeof target !== 'object') return false;
  const candidate = target as {
    tagName?: unknown;
    isContentEditable?: unknown;
    closest?: unknown;
  };
  const tag = typeof candidate.tagName === 'string' ? candidate.tagName.toUpperCase() : '';
  if (TEXT_ENTRY_TAGS.has(tag)) return true;
  if (candidate.isContentEditable === true) return true;
  return typeof candidate.closest === 'function'
    && Boolean((candidate.closest as (selector: string) => unknown)('[contenteditable]'));
}

/**
 * The browser command a key event would trigger, or `null` for every key the
 * app (or ordinary text editing) owns.
 *
 * Matching is on the *browser command*, never on focus: these are WebKit
 * actions, not text editing, so a focused text field does not exempt them.
 * Ordinary typing has no `ctrlKey`, and Enter/Escape/IME composition are not in
 * the table at all, so they are never swallowed here.
 */
export function browserCommandForKey(event: BrowserKeyEvent = {}): BrowserCommand | null {
  const key = typeof event.key === 'string' ? event.key : '';
  const code = typeof event.code === 'string' ? event.code : '';
  if (key === 'F5') return 'reload';
  if (!event.ctrlKey) return null;
  const lowered = key.toLowerCase();
  if (lowered === 'r') return 'reload';
  if (lowered === 'p') return 'print';
  if (key === '=' || key === '+' || code === 'Equal' || code === 'NumpadAdd') return 'zoom-in';
  if (key === '-' || key === '_' || code === 'Minus' || code === 'NumpadSubtract') return 'zoom-out';
  if (key === '0' || key === ')' || code === 'Digit0' || code === 'Numpad0') return 'zoom-reset';
  return null;
}

/** Whether a wheel event is WebKit's `Ctrl`+wheel page zoom. */
export function isBrowserZoomWheel(event: { readonly ctrlKey?: boolean } = {}): boolean {
  return event.ctrlKey === true;
}

/**
 * The single CAD shortcut-menu hook (right-click inside the CAD partition).
 *
 * It is the **pure adapter** between the DOM event and the menu model: it maps
 * the detail into [`buildContextMenu`] and returns the model, performing no DOM,
 * IPC or session work of its own. A caller that installs no `onContextMenu`
 * therefore gets the honest menu structure and nothing else.
 *
 * The app installs its own callback instead: same detail, same model, plus the
 * two things only the app knows — the partition rect (to convert `point` into
 * viewport CSS px for the fixed overlay) and the overlay's open/close state. The
 * press itself is never prevented from reaching the native input lane here.
 *
 * @param {{point: {x: number, y: number}, selection: object|null, tool: object|null,
 *          lastCommand?: string|null, history?: string[], canFit?: boolean,
 *          hasDocument?: boolean, cancelAvailable?: boolean,
 *          clipboardHasContent?: boolean, gripSession?: object|null}} detail
 *   `point` is CSS pixels relative to the CAD partition rect; `selection`, `tool`,
 *   `lastCommand`, `history`, `canFit`, `hasDocument`, `cancelAvailable` and
 *   `clipboardHasContent` are the state slices the UI already has (absent slices
 *   mean "not available", never "enabled by default").
 */
export function cadContextMenuRequest(detail: CadContextMenuDetail = {}): ContextMenuModel {
  return buildContextMenu({
    selection: detail.selection ?? null,
    tool: detail.tool ?? null,
    lastCommand: detail.lastCommand ?? null,
    history: detail.history ?? [],
    canFit: detail.canFit === true,
    hasDocument: detail.hasDocument === true,
    gripSession: detail.gripSession ?? null,
    cancelAvailable: detail.cancelAvailable === true,
    clipboardHasContent: typeof detail.clipboardHasContent === 'boolean'
      ? detail.clipboardHasContent
      : undefined,
  });
}

/** The live facts a CAD right-click turns into the overlay's state. */
export interface CadContextMenuFacts {
  /** The latest `cad_status`, or `null` before the first answer. */
  readonly status: CadStatus | null;
  /** The command line's own history (newest last); there is no second log. */
  readonly history: readonly string[];
  /** The CAD partition element, or `null` while it is not mounted. */
  readonly node: Element | null;
}

/**
 * The overlay state for one CAD right-click.
 *
 * This is the app's callback body, kept here so `App.tsx` stays inside the code
 * gate: the hook reports its point relative to the partition, and the overlay is
 * viewport-fixed, so the partition rect is what converts it. `repeat` reads the
 * command line's own newest history entry, and `canFit`/`hasDocument` are the
 * same host facts the command-line admission rule uses. A missing node keeps the
 * press at its own coordinates (the menu still opens) instead of dropping it.
 *
 * With no open drawing there is no shortcut menu at all: the start page has no
 * drawing-area actions, so the hook returns `null` rather than a menu whose
 * rows would all be refused.
 */
export function cadContextMenuState(
  detail: CadContextMenuDetail,
  { status, history, node }: CadContextMenuFacts,
): ContextMenuState | null {
  const hasDocument = status?.documentLabel != null;
  if (!hasDocument) return null;
  const bounds = node && typeof node.getBoundingClientRect === 'function'
    ? node.getBoundingClientRect()
    : null;
  const point = detail.point ?? { x: 0, y: 0 };
  // Escape cancels when a tool, an armed grip drag, a hot grip session or a
  // pending plugin prompt owns input; the Cancel row mirrors that gate.
  const cancelAvailable = Boolean(status?.tool?.key)
    || status?.gripDrag === true
    || gripSessionOf(status) !== null
    || pendingPromptOf(status) !== null;
  return {
    point: {
      x: (bounds?.left ?? 0) + point.x,
      y: (bounds?.top ?? 0) + point.y,
    },
    rect: bounds
      ? { x: bounds.left, y: bounds.top, width: bounds.width, height: bounds.height }
      : null,
    menu: cadContextMenuRequest({
      ...detail,
      lastCommand: history.at(-1) ?? null,
      history,
      canFit: status?.canFit === true,
      hasDocument,
      cancelAvailable,
      // The status's in-process clipboard fact is authoritative when the hook
      // did not already pass it (direct callers): an empty clipboard disables
      // the three paste rows, while an absent block stays "not published".
      clipboardHasContent: typeof detail.clipboardHasContent === 'boolean'
        ? detail.clipboardHasContent
        : clipboardHasContentOf(status),
      // A hot grip leads the menu (its mode cycle is the gesture in progress).
      // The block is the host's own projection and is absent while nothing is
      // hot, so an idle right-click keeps the documented menu exactly.
      gripSession: status?.gripSession ?? null,
    }),
  };
}

/**
 * Install the webview-default guards and return a disposer.
 *
 * `context` supplies the selection/tool slices carried by the CAD menu hook; it
 * is read lazily so a status poll never re-installs the listeners. `onBlocked`
 * is an optional observation seam (tests); production passes none, because a
 * blocked browser command is silent.
 */
export function bindBrowserDefaults(env: EventTarget, {
  cadSelector = CAD_PARTITION_SELECTOR,
  context = () => ({}),
  onContextMenu = cadContextMenuRequest,
  onBlocked = () => {},
}: BrowserDefaultsOptions = {}): { dispose(): void } {
  // One right-button state machine per binding. `rightClick` classifies the
  // press/release; `pendingMenu` holds the detail of a `contextmenu` that the
  // browser fired before the button was released, so a drag can still cancel
  // the menu (and a click opens it on release). `rightPointerId` keeps a
  // second pointer from being mistaken for the right press.
  let rightClick: RightClickState = IDLE_RIGHT_CLICK;
  let rightPointerId: number | null = null;
  let pendingMenu: CadContextMenuDetail | null = null;

  const cadTargetOf = (target: EventTarget | null): Element | null => {
    const element = target as Element | null;
    return element && typeof element.closest === 'function'
      ? element.closest(cadSelector)
      : null;
  };
  const sameRightPointer = (event: Event): boolean => {
    const pointer = event as PointerEvent;
    return rightPointerId === null
      || typeof pointer.pointerId !== 'number'
      || pointer.pointerId === rightPointerId;
  };

  const contextMenu = (event: Event): void => {
    const mouse = event as MouseEvent;
    // The native menu stays available in text fields (copy/paste in the
    // command line and the tool text step).
    if (isTextEntryTarget(mouse.target)) return;
    mouse.preventDefault();
    const cad = cadTargetOf(mouse.target);
    if (!cad) return;
    const detail: CadContextMenuDetail = {
      point: pointerPosition(cad, mouse),
      ...context(),
    };
    // A secondary drag owns the gesture: never open the menu for it. If the
    // event arrives while the button is still down, hold the detail until
    // release so a later drag can still discard it.
    if (rightClick.active) {
      if (rightClick.dragged) {
        pendingMenu = null;
        return;
      }
      pendingMenu = detail;
      return;
    }
    // A drag that already released is followed by one late `contextmenu` on
    // some browsers; swallow exactly that event.
    if (rightClick.suppressNextMenu) {
      rightClick = clearRightClickMenuSuppression(rightClick);
      return;
    }
    // The one call site for the CAD shortcut menu. The default hook builds the
    // model from this detail; the app replaces it with a callback that renders
    // the overlay. Either way the press keeps reaching the input lane untouched:
    // only the webview's own menu is suppressed above.
    onContextMenu(detail);
  };

  const pointerDown = (event: Event): void => {
    const pointer = event as PointerEvent;
    if (pointer.button !== 2 || rightClick.active) return;
    if (isTextEntryTarget(pointer.target)) return;
    if (!cadTargetOf(pointer.target)) return;
    // Only the right button inside the CAD partition starts the gesture; the
    // host still receives this press and every move unchanged.
    rightPointerId = typeof pointer.pointerId === 'number' ? pointer.pointerId : null;
    rightClick = beginRightClick(rightClick, Number(pointer.clientX), Number(pointer.clientY));
    pendingMenu = null;
  };
  const pointerMove = (event: Event): void => {
    if (!rightClick.active || !sameRightPointer(event)) return;
    const pointer = event as PointerEvent;
    rightClick = moveRightClick(rightClick, Number(pointer.clientX), Number(pointer.clientY));
  };
  const pointerUp = (event: Event): void => {
    const pointer = event as PointerEvent;
    if (!rightClick.active || !sameRightPointer(event)) return;
    if (typeof pointer.button === 'number' && pointer.button !== 2) return;
    const dragged = rightClick.dragged;
    rightClick = endRightClick(rightClick);
    rightPointerId = null;
    const detail = pendingMenu;
    pendingMenu = null;
    // Click: open on release when the browser reported `contextmenu` on press.
    // Drag: drop it; `endRightClick` already armed the late-event suppression.
    if (!dragged && detail !== null) onContextMenu(detail);
  };
  const pointerCancel = (event: Event): void => {
    if (!rightClick.active || !sameRightPointer(event)) return;
    rightClick = cancelRightClick(rightClick);
    rightPointerId = null;
    pendingMenu = null;
  };
  const blur = (): void => {
    rightClick = cancelRightClick(rightClick);
    rightPointerId = null;
    pendingMenu = null;
  };

  const keydown = (event: Event): void => {
    // A keyboard chord (including the context-menu key) is never the tail of a
    // drag; clear the one-shot suppression so it cannot swallow a real menu.
    rightClick = clearRightClickMenuSuppression(rightClick);
    const command = browserCommandForKey(event as KeyboardEvent);
    if (!command) return;
    event.preventDefault();
    onBlocked(command);
  };
  const wheel = (event: Event): void => {
    if (!isBrowserZoomWheel(event as WheelEvent)) return;
    event.preventDefault();
    onBlocked('zoom');
  };
  // WebKit's DOM pinch route (Safari/WKWebView): the page must never scale, even
  // though the CAD zoom itself is the host's job. On WebKitGTK these events do
  // not exist at all — that carrier's pinch is taken over natively.
  const gesture = (event: Event): void => {
    event.preventDefault();
    onBlocked('zoom');
  };
  env.addEventListener('contextmenu', contextMenu);
  env.addEventListener('pointerdown', pointerDown);
  env.addEventListener('pointermove', pointerMove);
  env.addEventListener('pointerup', pointerUp);
  env.addEventListener('pointercancel', pointerCancel);
  env.addEventListener('blur', blur);
  env.addEventListener('keydown', keydown);
  env.addEventListener('wheel', wheel, { passive: false });
  env.addEventListener('gesturestart', gesture, { passive: false });
  env.addEventListener('gesturechange', gesture, { passive: false });
  env.addEventListener('gestureend', gesture);
  return {
    dispose(): void {
      env.removeEventListener('contextmenu', contextMenu);
      env.removeEventListener('pointerdown', pointerDown);
      env.removeEventListener('pointermove', pointerMove);
      env.removeEventListener('pointerup', pointerUp);
      env.removeEventListener('pointercancel', pointerCancel);
      env.removeEventListener('blur', blur);
      env.removeEventListener('keydown', keydown);
      env.removeEventListener('wheel', wheel);
      env.removeEventListener('gesturestart', gesture);
      env.removeEventListener('gesturechange', gesture);
      env.removeEventListener('gestureend', gesture);
    },
  };
}
