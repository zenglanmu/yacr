// The CAD shortcut menu's own wiring, split out of `App.tsx` so that file stays
// under the code-file ceiling: the latest status/history refs the guards read,
// the webview-default suppression, and the one right-click menu model.
//
// The guards are installed once: a ref, not a dependency, so polling never
// re-installs them, and the menu's "repeat" item reads the same history the
// command line keeps — there is no second command log.
import { useEffect, useRef } from 'react';
import type { RefObject } from 'react';
import { bindBrowserDefaults, cadContextMenuState } from '../defaults.ts';
import type { ContextMenuState } from '../commands/context-menu.ts';
import { clipboardHasContentOf } from '../cad/cad-status.ts';
import type { CadStatus } from '../cad/cad-status.ts';

export interface ContextMenuWiringInput {
  readonly status: CadStatus | null;
  /** The command line's own command-only history, oldest first (its one log). */
  readonly commands: readonly string[];
  /** The CAD partition element, for the viewport-anchored menu. */
  readonly surfaceNodeRef: RefObject<HTMLDivElement | null>;
  readonly setContextMenu: (state: ContextMenuState | null) => void;
}

export function useContextMenuWiring({ status, commands, surfaceNodeRef, setContextMenu }: ContextMenuWiringInput) {
  // Latest host status and command-line history for the CAD shortcut-menu hook,
  // so the webview-default guards are installed once and never re-bound by a
  // status poll or a new history entry.
  const statusRef = useRef<CadStatus | null>(null);
  const historyRef = useRef<readonly string[]>([]);

  // Feed the CAD shortcut-menu hook the state slices the chrome already has. It
  // is a ref, not a dependency, so polling never re-installs the guards below.
  useEffect(() => { statusRef.current = status; }, [status]);
  useEffect(() => { historyRef.current = commands; }, [commands]);

  // Keep WebKitGTK's own commands out of the session. The native CAD surface is
  // input-transparent, so right-clicks and accelerators reach this DOM; the
  // webview menu's Reload would remount the UI while Rust and the native surface
  // keep running, and page zoom would desync the rect the host composites at.
  // Declared after the shortcut handler above (both listen on `window` in the
  // bubble phase). Ctrl+0 is the only overlap, and the shortcut handler owns it
  // before its `defaultPrevented` check, so clean screen keeps working whichever
  // listener runs first while the browser zoom reset is still suppressed. The
  // guard suppresses every browser command even in a focused text field; the
  // native menu stays in text fields, and a CAD right-click opens the shortcut
  // menu — the press itself is still forwarded to the host exactly as before.
  useEffect(() => {
    const guard = bindBrowserDefaults(window, {
      context: () => {
        const current = statusRef.current;
        return {
          selection: current?.selection ?? null,
          tool: current?.tool ?? null,
          // The host's in-process clipboard fact (`cad_status.clipboard`): an
          // empty clipboard disables the three paste rows with the catalog's
          // `draw.error.clipboard_empty` sentence; an older host that omits the
          // block leaves paste to the host's own accept/refuse answer.
          clipboardHasContent: clipboardHasContentOf(current),
        };
      },
      // The hook reports the point relative to the partition; the overlay is
      // viewport-fixed, so the partition rect is what converts it, and `repeat`
      // reads the command line's own newest history entry. The conversion itself
      // lives in `defaults.ts` beside the menu model it wraps.
      onContextMenu: detail => {
        setContextMenu(cadContextMenuState(detail, {
          status: statusRef.current, history: historyRef.current, node: surfaceNodeRef.current,
        }));
      },
    });
    return () => guard.dispose();
  }, []);
}
