// The selection context toolbar's Quick Mates control.
//
// A launcher for the existing assembly mate commands and the existing mates
// tray action: the rows come from `selection-quick-mates.ts`, and picking one
// calls the shared shell (`runCommand` for `MATE COINCIDENT` /
// `MATE CONCENTRIC` / `MATE PARALLEL` / `MATE SYMMETRIC` / `MATE TANGENT`,
// `runAction` for the
// mates panel). After a quick mate is dispatched, the official follow-up
// preference can show the two real
// `MATEFLIP` / `MATE LOCKROTATION` buttons from `selection-quick-mate-options.ts`
// beside the launcher while the same selection is still active. There is no
// second command, IPC channel, storage key or host result read-back here.
//
// The control honors the `Show quick mates` persisted preference from the
// shared context toolbar store: while it is false the component renders no
// button or menu and no menu can remain open. Hooks still run in a stable order
// before the early return. Hiding only this control leaves the rest of the
// selection toolbar untouched.
//
// The menu uses the shared context-menu surface classes and placement helper.
// Each row (and each follow-up button) asks the shared shell for its real
// admission (`canCommand` for the commands, the action's own availability for
// the panel action), and a disabled row never dispatches.
import { useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { placeContextMenu } from '../../commands/context-menu.ts';
import {
  QUICK_MATES_LABEL_KEY,
  SELECTION_QUICK_MATES_ENTRIES,
  quickMateEntryEnabled,
} from './selection-quick-mates.ts';
import {
  nextQuickMateFollowUp,
  quickMateFollowUps,
  quickMateKindOfCommand,
  quickMateSelectionIdentity,
} from './selection-quick-mate-options.ts';
import type { QuickMateFollowUpState } from './selection-quick-mate-options.ts';
import type { BreadcrumbSelectionSlice } from './selection-breadcrumb.ts';
import {
  contextToolbarSnapshot,
  subscribeContextToolbar,
} from './context-toolbar-store.ts';
import './mechanical-selection-quick-mates.css';

interface MenuAnchor {
  readonly x: number;
  readonly y: number;
}

interface PlacedMenu {
  readonly left: number;
  readonly top: number;
}

function selectShowFlipAlignmentLockRotation(): boolean {
  return contextToolbarSnapshot().showFlipAlignmentLockRotation;
}

export function SelectionQuickMates() {
  const { t } = useI18n();
  const shell = useShell();
  const { showQuickMates } = useSyncExternalStore(
    subscribeContextToolbar,
    contextToolbarSnapshot,
    contextToolbarSnapshot,
  );
  const showFlipAlignmentLockRotation = useSyncExternalStore(
    subscribeContextToolbar,
    selectShowFlipAlignmentLockRotation,
    selectShowFlipAlignmentLockRotation,
  );
  const selection = (shell.status?.selection ?? null) as BreadcrumbSelectionSlice | null;
  const selectionIdentity = quickMateSelectionIdentity(selection);
  const [anchor, setAnchor] = useState<MenuAnchor | null>(null);
  const [placed, setPlaced] = useState<PlacedMenu | null>(null);
  const [lastQuickMate, setLastQuickMate] = useState<QuickMateFollowUpState | null>(null);
  const rootRef = useRef<HTMLSpanElement | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);

  // Hiding the preference closes any open menu; it never leaves a stale popup.
  useEffect(() => {
    if (!showQuickMates) {
      setAnchor(null);
      setPlaced(null);
      setLastQuickMate(null);
    }
  }, [showQuickMates]);

  // Turning the follow-up preference off clears any recorded quick mate so
  // toggling it back on never resurrects stale buttons.
  useEffect(() => {
    if (!showFlipAlignmentLockRotation) setLastQuickMate(null);
  }, [showFlipAlignmentLockRotation]);

  // A changed or empty selection clears the follow-up state. The render gate
  // below re-validates against the live identity before painting as well.
  useEffect(() => {
    setLastQuickMate(previous => nextQuickMateFollowUp(previous, selectionIdentity, null));
  }, [selectionIdentity]);

  useLayoutEffect(() => {
    if (anchor === null) {
      setPlaced(null);
      return;
    }
    if (typeof window === 'undefined') return;
    const node = menuRef.current;
    if (!node) return;
    const rect = node.getBoundingClientRect();
    setPlaced(placeContextMenu({
      anchor,
      size: { width: rect.width, height: rect.height },
      viewport: { width: window.innerWidth, height: window.innerHeight },
    }));
  }, [anchor, showQuickMates, t]);

  useEffect(() => {
    if (anchor === null) return undefined;
    if (typeof document === 'undefined' || typeof window === 'undefined') return undefined;
    const dismissOutside = (event: PointerEvent) => {
      const target = event.target;
      const root = rootRef.current;
      const menu = menuRef.current;
      if (target instanceof Node
        && ((root !== null && root.contains(target)) || (menu !== null && menu.contains(target)))) {
        return;
      }
      setAnchor(null);
      setPlaced(null);
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      setAnchor(null);
      setPlaced(null);
    };
    document.addEventListener('pointerdown', dismissOutside, true);
    window.addEventListener('keydown', onKeyDown, true);
    return () => {
      document.removeEventListener('pointerdown', dismissOutside, true);
      window.removeEventListener('keydown', onKeyDown, true);
    };
  }, [anchor]);

  const closeMenu = () => {
    setAnchor(null);
    setPlaced(null);
  };

  const label = t(QUICK_MATES_LABEL_KEY);
  const followUp = showFlipAlignmentLockRotation
    ? nextQuickMateFollowUp(lastQuickMate, selectionIdentity, null)
    : null;

  // Every hook above runs before this bailout, so toggling the preference never
  // changes the hook order. While hidden this renders no button or menu.
  if (!showQuickMates) return null;

  return (
    <span ref={rootRef} className="sw-breadcrumbs__quick-mates">
      <button
        type="button"
        className="sw-breadcrumbs__tool"
        data-selection-quick-mates=""
        title={label}
        aria-label={label}
        aria-haspopup="menu"
        aria-expanded={anchor !== null}
        onClick={event => {
          if (anchor !== null) {
            closeMenu();
            return;
          }
          const rect = event.currentTarget.getBoundingClientRect();
          setPlaced(null);
          setAnchor({ x: rect.left, y: rect.bottom });
        }}
      >
        <Icon name="align" size={16} />
      </button>
      {followUp !== null
        ? quickMateFollowUps(followUp.kind).map(entry => {
            const entryLabel = t(entry.labelKey);
            const enabled = quickMateEntryEnabled(entry, shell);
            return (
              <button
                key={entry.id}
                type="button"
                className="sw-breadcrumbs__tool"
                data-quick-mate-follow-up={entry.id}
                title={entryLabel}
                aria-label={entryLabel}
                aria-disabled={enabled ? undefined : 'true'}
                onClick={() => {
                  if (!enabled || entry.command === undefined) return;
                  shell.runCommand(entry.command);
                }}
              >
                <Icon name={entry.icon} size={16} />
              </button>
            );
          })
        : null}
      {anchor !== null && typeof document !== 'undefined' ? createPortal(
        <div
          ref={menuRef}
          className={`context-menu${placed === null ? ' is-unplaced' : ''}`}
          role="menu"
          aria-label={label}
          style={{ left: `${placed?.left ?? 0}px`, top: `${placed?.top ?? 0}px` }}
          data-selection-quick-mates-menu=""
          data-context-menu-child=""
        >
          {SELECTION_QUICK_MATES_ENTRIES.map(entry => {
            const rowLabel = t(entry.labelKey);
            const enabled = quickMateEntryEnabled(entry, shell);
            return (
              <button
                key={entry.id}
                type="button"
                role="menuitem"
                aria-disabled={enabled ? undefined : 'true'}
                className="context-menu__item"
                data-quick-mate={entry.id}
                title={rowLabel}
                onClick={() => {
                  if (!enabled) return;
                  closeMenu();
                  if (entry.command !== undefined) shell.runCommand(entry.command);
                  else if (entry.action !== undefined) shell.runAction(entry.action);
                  if (entry.command !== undefined && showFlipAlignmentLockRotation) {
                    const kind = quickMateKindOfCommand(entry.command);
                    if (kind !== null) {
                      setLastQuickMate(previous => nextQuickMateFollowUp(previous, selectionIdentity, kind));
                    }
                  }
                }}
              >
                <span className="context-menu__label">{rowLabel}</span>
              </button>
            );
          })}
        </div>,
        document.body,
      ) : null}
    </span>
  );
}
