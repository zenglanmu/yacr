// The Tool Palettes float (`TOOLPALETTES`, `TPNAVIGATE Blocks`).
//
// This build has exactly one tab, Blocks. It lists the same authoritative
// `cad_status.blocks` definitions the classic insert panel lists — through the
// shared `BlockList` — and choosing Insert arms the same point-then-name `INSERT`
// flow.
//
// On top of that list the panel carries the display settings the reference
// palette window has, all of them real:
//
//   * `View Options` (header button and the palette menu) opens
//     `ToolPalettesViewOptionsDialog`; its `View style` and `Image size` genuinely
//     redraw this body. `Icon only` / `Icon with text` render a tile grid at the
//     chosen glyph size, `List view` mounts the shared `BlockList` rows. The
//     choice is the host-backed `toolPalettesView` user preference: opening the
//     dialog re-reads `cad_settings`, `OK` writes through `cad_set_setting` and
//     confirms by read-back (a refusal keeps the dialog open with the host error),
//     and an older host without the field keeps the choice session-only.
//     Nothing is written to browser storage or the drawing.
//   * The tile grid's Insert button is a second door onto the same `onInsert`
//     callback the list rows use, gated by the same three reasons.
//   * `Tool Properties...` and `Flyout Options...` open the read-only shells; they
//     report what this build stores and name what it does not.
//
// Nothing about tool content is invented: there is no palette library, no tool
// import and no second tab. `TPNAVIGATE` names a tab;
// only Blocks opens this panel and every other name is refused on the chrome's
// error line by `commands/local-selectors.ts` (it never becomes a command).
//
// The panel is non-modal: no backdrop and no focus trap. It takes the keyboard
// on open (its tab / first block row), closes on Escape and restores the
// previous focus, exactly like the other chrome floats. The dialogs it opens are
// modal and consume their own Escape in the capture phase, so cancelling a dialog
// never costs the palette.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../icons.tsx';
import { invoke } from '../host/invoke.ts';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { blockRows } from '../classic/classic-rows.ts';
import { useSurfacePanelFocus } from './surface-focus.ts';
import { BlockList } from './BlockList.tsx';
import { ToolPalettesViewOptionsDialog } from './ToolPalettesViewOptionsDialog.tsx';
import type { ToolPalettesViewOptionsCommit } from './ToolPalettesViewOptionsDialog.tsx';
import { ToolPalettesToolPropertiesDialog } from './ToolPalettesToolPropertiesDialog.tsx';
import { ToolPalettesFlyoutOptionsDialog } from './ToolPalettesFlyoutOptionsDialog.tsx';
import {
  TOOL_PALETTES_MENU,
  formatToolPoint,
  selectedBlockRow,
  setToolPalettesView,
  subscribeToolPalettesView,
  toolAdmission,
  toolPalettesEmptyStateKey,
  toolPalettesIconPx,
  toolPalettesIsList,
  toolPalettesShowsText,
  toolPalettesTileMinWidthPx,
  toolPalettesViewSnapshot,
} from '../tools/tool-palettes.ts';
import type { ToolPalettesMenuItem, ToolPalettesViewState } from '../tools/tool-palettes.ts';
import {
  TOOL_PALETTES_READ_ATTEMPTS,
  TOOL_PALETTES_READ_RETRY_MS,
  applyToolPalettesViewPreference,
  readToolPalettesViewPreference,
} from '../tools/tool-palettes-prefs.ts';
import './tool-palettes.css';

interface ToolPalettesPanelProps {
  /** Bumped by every `TOOLPALETTES`/`TPNAVIGATE Blocks`, so a repeat open re-focuses. */
  readonly focusRevision: number;
  readonly onClose: () => void;
  /** Arm INSERT with this block name once the point phase completes. */
  readonly onInsert: (name: string) => void;
}

/** Which of the panel's dialogs is open (`null`: none). */
type OpenDialog = 'viewOptions' | 'toolProperties' | 'flyoutOptions';

export function ToolPalettesPanel({ focusRevision, onClose, onInsert }: ToolPalettesPanelProps) {
  const { t } = useI18n();
  const shell = useShell();
  const { panelRef } = useSurfacePanelFocus(onClose);
  // The panel's identity is its tab, so the keyboard lands there on every open
  // request — including the second `TOOLPALETTES` while the float is already up
  // (the shared focus hook focused on mount only).
  const tabRef = useRef<HTMLButtonElement | null>(null);
  const viewOptionsButtonRef = useRef<HTMLButtonElement | null>(null);
  const menuButtonRef = useRef<HTMLButtonElement | null>(null);
  const menuRef = useRef<HTMLUListElement | null>(null);
  const listHostRef = useRef<HTMLDivElement | null>(null);
  const [selectedName, setSelectedName] = useState<string | null>(null);
  const [menuOpen, setMenuOpen] = useState(false);
  const [dialog, setDialog] = useState<OpenDialog | null>(null);
  // Whether the host reports and persists `toolPalettesView` (false on an older
  // host: the view choice then stays in the session and the OK tooltip says so).
  const [hostPersists, setHostPersists] = useState(false);
  const mountedRef = useRef(true);
  // The host's latest `cad_status.error`, read only when a write was accepted
  // but never read back: a durable refusal is reported there (the queue
  // acknowledgement cannot carry it, and the host rolls the value back).
  const statusErrorRef = useRef<string | null>(null);
  const view = useSyncExternalStore(
    subscribeToolPalettesView,
    toolPalettesViewSnapshot,
    toolPalettesViewSnapshot,
  );
  useEffect(() => {
    tabRef.current?.focus({ preventScroll: true });
  }, [focusRevision]);
  useEffect(() => {
    mountedRef.current = true;
    return () => { mountedRef.current = false; };
  }, []);
  useEffect(() => {
    const error = shell.status?.error;
    statusErrorRef.current = typeof error === 'string' && error.length > 0 ? error : null;
  }, [shell.status?.error]);

  // Seed the live mirror from the host at startup (the palette can mount before
  // the first owner tick mirrors `cad_settings`, so the read has a short retry).
  useEffect(() => {
    let cancelled = false;
    void (async () => {
      const read = await readToolPalettesViewPreference(invoke, {
        attempts: TOOL_PALETTES_READ_ATTEMPTS,
        delayMs: TOOL_PALETTES_READ_RETRY_MS,
      });
      if (cancelled) return;
      if (read.kind === 'available') {
        setHostPersists(true);
        setToolPalettesView(read.view);
      } else {
        setHostPersists(false);
      }
    })();
    return () => { cancelled = true; };
  }, []);
  // The menu takes the keyboard on open and gives it back to its button when it
  // closes; a press anywhere else dismisses it (the palette itself stays up).
  useEffect(() => {
    if (!menuOpen) return;
    const first = menuRef.current?.querySelector<HTMLButtonElement>(
      'button[role="menuitem"]:not([disabled])',
    );
    first?.focus({ preventScroll: true });
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target as Node | null;
      if (target === null) return;
      if (menuRef.current?.contains(target) === true) return;
      if (menuButtonRef.current?.contains(target) === true) return;
      setMenuOpen(false);
    };
    window.addEventListener('pointerdown', onPointerDown, true);
    return () => window.removeEventListener('pointerdown', onPointerDown, true);
  }, [menuOpen]);

  const rows = blockRows(shell.status);
  const loading = Boolean(shell.status?.loading);
  // `loading` has its own admission reason (`busy`): folding it into
  // `documentOpen` would hide an in-flight load behind "open a drawing" and
  // make the busy sentence unreachable.
  const documentOpen = Boolean(shell.status?.documentLabel);
  const toolActive = Boolean(shell.status?.tool?.key);
  const isList = toolPalettesIsList(view);
  const iconPx = toolPalettesIconPx(view);
  const showsText = toolPalettesShowsText(view);
  const tileMin = toolPalettesTileMinWidthPx(view);
  const selectedRow = selectedBlockRow(rows, selectedName);
  const admission = selectedRow === null
    ? { enabled: false, reasonKey: null }
    : toolAdmission({
      documentOpen,
      loading,
      toolActive,
      insertable: selectedRow.insertable,
    });
  const rootStyle = { '--tp-icon-size': `${iconPx}px`, '--tp-tile-min': `${tileMin}px` } as React.CSSProperties;

  function insertRow(row: { readonly name: string | null; readonly insertable: boolean } | null): void {
    if (row === null || row.name === null || !row.insertable) return;
    onInsert(row.name);
  }

  /**
   * `List view` renders the shared `BlockList`, which reports its own focus and
   * Insert but not a "selected tool". The pressed row's position in the same
   * authoritative `rows` array is enough to name it for Tool Properties — the
   * array order is the order the list renders, so no second source is invented.
   */
  function selectListRow(event: React.PointerEvent<HTMLDivElement>): void {
    const host = listHostRef.current;
    const target = event.target as HTMLElement | null;
    const item = target === null ? null : target.closest('li');
    if (host === null || item === null || !host.contains(item)) return;
    const siblings = Array.from(item.parentElement?.children ?? []);
    const index = siblings.indexOf(item);
    const name = index >= 0 ? rows[index]?.name ?? null : null;
    if (name !== null) setSelectedName(name);
  }

  /**
   * Open View Options: read the host value first so the draft always starts
   * from what the host actually holds (a waiting read retries briefly; an
   * absent field marks the dialog session-only). The dialog opens after the
   * read settles, never on a stale local guess.
   */
  async function openViewOptions(): Promise<void> {
    const read = await readToolPalettesViewPreference(invoke, {
      attempts: TOOL_PALETTES_READ_ATTEMPTS,
      delayMs: TOOL_PALETTES_READ_RETRY_MS,
    });
    if (!mountedRef.current) return;
    if (read.kind === 'available') {
      setHostPersists(true);
      setToolPalettesView(read.view);
    } else {
      setHostPersists(false);
    }
    setDialog('viewOptions');
  }

  /**
   * `OK`: write the draft to the host-backed preference and confirm the
   * read-back. Only a confirmed (or session-only, on an older host) commit
   * updates the store and resolves `{ok:true}`; a failure leaves the store and
   * the dialog untouched and gives the dialog the host reason to show.
   */
  async function commitViewOptions(next: ToolPalettesViewState): Promise<ToolPalettesViewOptionsCommit> {
    const commit = await applyToolPalettesViewPreference(invoke, next, hostPersists, {
      hostError: () => statusErrorRef.current,
    });
    if (commit.kind === 'failed') return { ok: false, error: commit.error };
    setToolPalettesView(commit.view);
    return { ok: true };
  }

  function runMenuItem(item: ToolPalettesMenuItem): void {
    if (item.opens === null) return;
    // The dialog shell restores focus to the element that was active when it
    // opened. A menu item is about to unmount with the menu, so hand the
    // keyboard to the header button first instead of stranding it on <body>.
    menuButtonRef.current?.focus({ preventScroll: true });
    setMenuOpen(false);
    if (item.opens === 'viewOptions') {
      void openViewOptions();
      return;
    }
    setDialog(item.opens);
  }

  function onMenuKeyDown(event: React.KeyboardEvent<HTMLUListElement>): void {
    if (event.key === 'Escape') {
      // The palette's own Escape listener sits on the window; stopping the press
      // here keeps "close the menu" from also closing the float.
      event.preventDefault();
      event.stopPropagation();
      setMenuOpen(false);
      menuButtonRef.current?.focus({ preventScroll: true });
      return;
    }
    if (event.key === 'Tab') {
      // A menu is transient: leaving it with Tab closes it and keeps the
      // keyboard in the palette (previous control: menu button; next: tab).
      event.preventDefault();
      setMenuOpen(false);
      (event.shiftKey ? menuButtonRef.current : tabRef.current)?.focus({ preventScroll: true });
      return;
    }
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return;
    const items = Array.from(event.currentTarget.querySelectorAll<HTMLButtonElement>(
      'button[role="menuitem"]:not([disabled])',
    ));
    if (items.length === 0) return;
    event.preventDefault();
    const index = items.indexOf(document.activeElement as HTMLButtonElement);
    const next = event.key === 'Home'
      ? 0
      : event.key === 'End'
        ? items.length - 1
        : (index + (event.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length;
    items[next]?.focus({ preventScroll: true });
  }

  const insertReason = admission.reasonKey !== null
    ? t(admission.reasonKey)
    : selectedRow === null
      ? t('toolpalettes.tools.none_selected')
      : t('classicinsert.action.insert');
  const pendingTitle = t('toolpalettes.menu.pending');
  const selectedLabel = selectedRow === null
    ? t('toolpalettes.tools.none_selected')
    : selectedRow.name ?? t('classicinsert.unnamed');
  const selectedMeta = selectedRow === null
    ? null
    : `${t('classicinsert.memberCount', { count: selectedRow.memberCount })} · `
      + `${t('classicinsert.basePoint')}: `
      + `${formatToolPoint(selectedRow.basePoint) ?? t('toolpalettes.view.none')}`;
  const emptyKey = toolPalettesEmptyStateKey({ documentOpen, loading });

  return (
    <aside
      ref={panelRef}
      tabIndex={-1}
      className="quick-view tool-palettes"
      role="dialog"
      aria-label={t('toolpalettes.title')}
      data-view-style={view.style}
      data-image-size={view.size}
      style={rootStyle}
      // The reference palette menu is a right-click menu; this float draws one,
      // and the header button opens the same list for the keyboard.
      onContextMenu={event => {
        event.preventDefault();
        setMenuOpen(true);
      }}
    >
      <header className="quick-view__head">
        <span className="quick-view__title" title={t('toolpalettes.tpstate_pending')}>
          <Icon name="palette" size={14} />
          <span className="tool-palettes__title-text" title={t('toolpalettes.title')}>
            {t('toolpalettes.title')}
          </span>
        </span>
        <IconButton
          ref={viewOptionsButtonRef}
          icon="grid"
          size="xs"
          label={t('toolpalettes.view_options')}
          onClick={() => {
            // The dialog restores focus to its opener even on carriers that do
            // not focus a button on click; name that opener explicitly.
            viewOptionsButtonRef.current?.focus({ preventScroll: true });
            void openViewOptions();
          }}
        />
        <IconButton
          icon="more"
          size="xs"
          label={t('toolpalettes.menu.label')}
          aria-haspopup="menu"
          aria-expanded={menuOpen}
          onClick={() => setMenuOpen(open => !open)}
          ref={menuButtonRef}
        />
        <IconButton icon="close" size="xs" label={t('toolpalettes.close')} onClick={onClose} />
      </header>
      {menuOpen ? (
        <ul
          ref={menuRef}
          className="tool-palettes__menu"
          role="menu"
          aria-label={t('toolpalettes.menu.label')}
          onKeyDown={onMenuKeyDown}
        >
          {TOOL_PALETTES_MENU.map(item => (
            <li key={item.id} role="none">
              <button
                type="button"
                role="menuitem"
                className="tool-palettes__menu-item"
                disabled={item.opens === null}
                title={item.opens === null ? pendingTitle : t(item.labelKey)}
                onClick={() => runMenuItem(item)}
              >
                {t(item.labelKey)}
              </button>
            </li>
          ))}
        </ul>
      ) : null}
      {/* One tab, and it is the panel's real state: `TPNAVIGATE Blocks` is this
          tab, so the tablist is one honest row rather than a fake chooser. */}
      <div className="quick-view__tabs" role="tablist" aria-label={t('toolpalettes.title')}>
        <button
          ref={tabRef}
          type="button"
          role="tab"
          aria-selected
          className="quick-view__tab is-active"
          tabIndex={0}
          title={t('toolpalettes.tab.only_blocks')}
        >
          {t('toolpalettes.tab.blocks')}
        </button>
      </div>
      {rows.length === 0 ? (
        <p className="quick-view__empty" role="status">{t(emptyKey)}</p>
      ) : isList ? (
        <div
          ref={listHostRef}
          className="tool-palettes__list"
          onPointerDown={selectListRow}
        >
          <BlockList
            rows={rows}
            documentOpen={documentOpen}
            loading={loading}
            toolActive={toolActive}
            onInsert={onInsert}
          />
        </div>
      ) : (
        <>
          <div className="tool-palettes__tiles" role="group" aria-label={t('toolpalettes.tab.blocks')}>
            {rows.map((row, index) => {
              const label = row.name ?? t('classicinsert.unnamed');
              const selected = row.name !== null && row.name === selectedName;
              const rowAdmission = toolAdmission({
                documentOpen,
                loading,
                toolActive,
                insertable: row.insertable,
              });
              return (
                <button
                  key={`${row.name ?? ''}:${row.memberCount}:${index}`}
                  type="button"
                  className={['tool-palettes__tile', selected ? 'is-selected' : '']
                    .filter(Boolean).join(' ')}
                  aria-label={label}
                  aria-pressed={row.name === null ? undefined : selected}
                  title={row.name === null ? t('classicinsert.refusal.no_metadata') : label}
                  onClick={() => {
                    // A row with no stored name cannot be the selected tool;
                    // pressing it must not clear a real selection.
                    if (row.name !== null) setSelectedName(row.name);
                  }}
                  onDoubleClick={() => {
                    if (rowAdmission.enabled) insertRow(row);
                  }}
                >
                  <Icon name="copy" size={iconPx} />
                  {showsText ? <span className="tool-palettes__tile-label">{label}</span> : null}
                </button>
              );
            })}
          </div>
          <div className="tool-palettes__actionbar">
            <p className="tool-palettes__selected" aria-live="polite">
              <span className="tool-palettes__selected-name" title={selectedLabel}>
                {selectedLabel}
              </span>
              {selectedMeta === null ? null : (
                <span className="tool-palettes__selected-meta" title={selectedMeta}>
                  {selectedMeta}
                </span>
              )}
            </p>
            <Button
              variant="solid"
              size="sm"
              disabled={!admission.enabled}
              title={insertReason}
              onClick={() => insertRow(selectedRow)}
            >
              {t('classicinsert.action.insert')}
            </Button>
          </div>
        </>
      )}
      {dialog === 'viewOptions' ? (
        <ToolPalettesViewOptionsDialog
          applied={view}
          hostPersists={hostPersists}
          onOk={commitViewOptions}
          onClose={() => setDialog(null)}
        />
      ) : null}
      {dialog === 'toolProperties' ? (
        <ToolPalettesToolPropertiesDialog
          toolName={selectedRow?.name ?? null}
          onClose={() => setDialog(null)}
        />
      ) : null}
      {dialog === 'flyoutOptions' ? (
        <ToolPalettesFlyoutOptionsDialog onClose={() => setDialog(null)} />
      ) : null}
    </aside>
  );
}
