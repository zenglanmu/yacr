// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// UCS dialog (bare UCSMAN): title `UCS`, three tabs (`Named UCSs`,
// `Orthographic UCSs`, `Settings`) and the OK / Cancel / Help footer.
//
// The Named UCSs tab is real: it reads the active UCS and the named UCS table
// (saved with the drawing) from `cad_status.ucs` / `cad_status.ucsNamed`, lists
// World + saved rows (+ the unnamed current plane when active), and dispatches
// the existing commands (`UCS WORLD`, `UCS SAVE <name>`, `UCSMAN RESTORE
// <name>` and `UCSMAN DELETE <name>`). Its right-click menu uses the shared
// `ContextMenu`: Set Current and Delete are real (World/unnamed protected),
// Rename is disabled+pending because the host has no rename syntax. Details
// opens the separate read-only UCS Details dialog.
//
// The Orthographic UCSs tab is real for the six standard presets: selecting a
// row and pressing Set Current submits that preset's typed `UCS` line
// (`UCS WORLD` for Top, `UCS 3POINT ...` for the other five), and the current
// row is derived from `cad_status.ucs` alone, so its Set Current is disabled
// while it *is* the active plane. Per-preset Depth, `Relative to`, the
// Reset/Depth shortcut items and the depth dialog stay explicit disabled
// placeholders.
//
// The Settings tab really wires only the icon `On` switch: it reads
// `cad_status.ucs.iconVisible` and writes `UCSICON ON|OFF`, with no local
// mirror. The other icon options and both UCS settings stay disabled
// placeholders showing reference defaults.
//
// The named UCS list is saved with the drawing (`.ymodel`); the active work
// plane and `UCS Previous` history remain session/view state, and the dialog
// says so. Every real action submits immediately; OK only closes the dialog (no
// staged apply or undo is fabricated).
import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { ContextMenu } from './ContextMenu.tsx';
import { useI18n, useShell } from '../context.ts';
import { UcsDetailsDialog } from './UcsDetailsDialog.tsx';
import {
  UCS_ICON_SETTINGS_ROWS,
  UCS_NAMED_MENU_IDS,
  UCS_ORTHO_ROWS,
  UCS_SETTINGS_ROWS,
  UCS_TABS,
  formatUcsVector,
  ucsCurrentNameKey,
  ucsDeleteCommand,
  ucsDialogRows,
  ucsIconCommand,
  ucsIconVisible,
  ucsNameErrorKey,
  ucsNamedContextMenu,
  ucsOrthoCurrentKey,
  ucsOrthoPlane,
  ucsOrthoRow,
  ucsOrthoSetCurrentCommand,
  ucsOrthographicContextMenu,
  ucsRowIsCurrent,
  ucsSaveCommand,
  ucsSetCurrentCommand,
} from '../cad/ucs-manager.ts';
import type { UcsListRow, UcsTabId } from '../cad/ucs-manager.ts';
import type { CadNamedUcs } from '../cad/cad-status.ts';
import type { ContextMenuItem } from '../commands/context-menu.ts';
import './ucs-manager.css';

export interface UcsManagerDialogProps {
  readonly onClose: () => void;
}

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

interface UcsMenuState {
  readonly x: number;
  readonly y: number;
  readonly kind: 'named' | 'orthographic';
  readonly row: UcsListRow | null;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

function PlaneDetails({
  label,
  plane,
  nameOverride,
}: {
  readonly label: string;
  readonly plane: Pick<CadNamedUcs, 'name' | 'origin' | 'xAxis' | 'yAxis' | 'zAxis'>;
  /** Present for a preset plane, whose name token is a machine key, not a UCS name. */
  readonly nameOverride?: string;
}) {
  const { t } = useI18n();
  const nameKey = ucsCurrentNameKey(plane.name);
  const planeName = nameOverride ?? (nameKey !== null ? t(nameKey) : plane.name);
  const origin = formatUcsVector(plane.origin);
  const xAxis = formatUcsVector(plane.xAxis);
  const yAxis = formatUcsVector(plane.yAxis);
  const zAxis = formatUcsVector(plane.zAxis);
  return (
    <div className="ucs-manager__card">
      <h3 className="ucs-manager__card-title">{label}</h3>
      <p className="ucs-manager__plane-name" title={planeName}>{planeName}</p>
      <dl className="ucs-manager__vectors">
        <dt>{t('ucs_manager.origin')}</dt><dd title={origin}>{origin}</dd>
        <dt>{t('ucs_manager.x_axis')}</dt><dd title={xAxis}>{xAxis}</dd>
        <dt>{t('ucs_manager.y_axis')}</dt><dd title={yAxis}>{yAxis}</dd>
        <dt>{t('ucs_manager.z_axis')}</dt><dd title={zAxis}>{zAxis}</dd>
      </dl>
    </div>
  );
}

/** The read-only Details dialog's input: a real plane plus its display label. */
interface UcsDetailsState {
  readonly plane: CadNamedUcs;
  /** Already-localized label for a preset plane; omitted for a real UCS row. */
  readonly label?: string;
}

export function UcsManagerDialog({ onClose }: UcsManagerDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const [tab, setTab] = useState<UcsTabId>('named');
  const rows = useMemo(
    () => ucsDialogRows(shell.status),
    [shell.status?.ucsNamed, shell.status?.ucs],
  );
  const active = shell.status?.ucs ?? null;
  const activeName = active?.name ?? null;
  const activeNameKey = ucsCurrentNameKey(activeName);
  const activeLabel = active === null
    ? '—'
    : activeNameKey !== null
      ? t(activeNameKey)
      : active.name;
  const currentLine = active === null
    ? ''
    : t('ucs_manager.current_ucs', { name: activeLabel });
  const [selected, setSelected] = useState<string | null>(() => {
    const list = ucsDialogRows(shell.status);
    const activeKey = shell.status?.ucs?.name ?? null;
    const current = list.find(row => ucsRowIsCurrent(row, activeKey));
    return current?.name ?? list[0]?.name ?? null;
  });
  const [saveName, setSaveName] = useState('');
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [menu, setMenu] = useState<UcsMenuState | null>(null);
  const [details, setDetails] = useState<UcsDetailsState | null>(null);
  const [orthoSelected, setOrthoSelected] = useState<string | null>(null);
  const pendingRef = useRef<string | null>(null);
  const nameRef = useRef<HTMLInputElement | null>(null);
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const firstTabRef = useRef<HTMLButtonElement | null>(null);
  const menuTriggerRef = useRef<HTMLElement | null>(null);
  const loading = shell.status?.loading === true;
  const hasDocument = Boolean(shell.status?.documentLabel) && !loading;
  const shellBusy = busy || shell.pending;
  const disabled = shellBusy || !hasDocument;
  const busyTitle = busy ? t('linux.busy') : undefined;
  const disabledTitle = shellBusy
    ? t('linux.busy')
    : !hasDocument
      ? t(loading ? 'field.loading' : 'ucs_manager.no_document')
      : undefined;
  // The active notice is the only one in view (the hidden panel is not the
  // current tab), so aria-describedby points at that one and the error line.
  const noticeId = tab === 'named'
    ? 'ucs-named-notice'
    : tab === 'orthographic'
      ? 'ucs-ortho-notice'
      : 'ucs-settings-notice';
  const describedBy = [
    !hasDocument || active === null ? noticeId : null,
    error !== null ? 'ucs-manager-error' : null,
  ].filter(Boolean).join(' ');

  // A submit in flight keeps the dialog open: Escape, the backdrop and the
  // close buttons all share this lock instead of dismissing behind a pending
  // command and hiding its refusal.
  const requestClose = useCallback(() => {
    if (busy) return;
    onClose();
  }, [busy, onClose]);

  const selectedRow = rows.find(row => row.name === selected) ?? null;
  const selectedIsCurrent = selectedRow !== null && ucsRowIsCurrent(selectedRow, activeName);
  const hasSavedRow = rows.some(row => row.kind === 'named');
  // The active orthographic preset is decided from the host's own plane report,
  // never from the row that was last clicked.
  const orthoCurrentKey = ucsOrthoCurrentKey(shell.status);
  const orthoSelectedKey = orthoSelected ?? orthoCurrentKey ?? UCS_ORTHO_ROWS[0]?.key ?? null;
  const orthoSelectedRow = ucsOrthoRow(orthoSelectedKey);
  const orthoIsCurrent = orthoSelectedKey !== null && orthoSelectedKey === orthoCurrentKey;
  // `null` means the status carries no UCS block: the switch is not readable and
  // must not pretend to be off.
  const iconVisible = ucsIconVisible(shell.status);

  const menuModel = useMemo(() => {
    if (menu === null) return null;
    if (menu.kind === 'orthographic') return ucsOrthographicContextMenu();
    const row = menu.row;
    return ucsNamedContextMenu({
      rowName: row?.name ?? null,
      rowKind: row?.kind ?? null,
      ready: hasDocument,
      busy: shellBusy,
    });
  }, [menu, hasDocument, shellBusy]);

  useEffect(() => {
    const pending = pendingRef.current;
    const pendingRow = pending === null
      ? undefined
      : rows.find(row => row.kind !== 'unnamed' && row.name.toLowerCase() === pending.toLowerCase());
    if (pendingRow) {
      pendingRef.current = null;
      setSelected(pendingRow.name);
      return;
    }
    if (selected !== null && rows.some(row => row.name === selected)) return;
    const current = rows.find(row => ucsRowIsCurrent(row, activeName));
    const fallback = current?.name ?? rows[0]?.name ?? null;
    if (selected !== fallback) setSelected(fallback);
  }, [rows, selected, activeName]);

  useEffect(() => {
    if (confirmDelete !== null && !rows.some(row => row.name === confirmDelete && row.kind === 'named')) {
      setConfirmDelete(null);
    }
  }, [rows, confirmDelete]);

  // The read-only Details dialog shows a snapshot of the plane it was opened
  // on. If the drawing closes or starts loading, close it with the document so
  // it never sits above the no-document notice with stale values.
  useEffect(() => {
    if (!hasDocument && details !== null) setDetails(null);
  }, [hasDocument, details]);

  // Initial focus on the first tab, focus restored to the opener on close.
  useEffect(() => {
    const previous = document.activeElement;
    const restore = previous instanceof HTMLElement ? previous : null;
    firstTabRef.current?.focus({ preventScroll: true });
    return () => {
      if (restore && document.contains(restore)) {
        try {
          restore.focus({ preventScroll: true });
        } catch {
          // The opener may have unmounted with its owner.
        }
      }
    };
  }, []);

  // Modal keyboard mechanics: Escape closes the UCS dialog (the nested Details
  // dialog and the shared ContextMenu own Escape/Tab while they are open), and
  // Tab stays inside the dialog.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (details !== null || menu !== null) return;
      if (event.key === 'Escape') {
        if (event.defaultPrevented) return;
        event.preventDefault();
        event.stopPropagation();
        requestClose();
        return;
      }
      if (event.key !== 'Tab') return;
      const node = dialogRef.current;
      if (!node) return;
      const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
        .filter(element => element.getClientRects().length > 0);
      if (focusable.length === 0) {
        event.preventDefault();
        node.focus();
        return;
      }
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const activeElement = document.activeElement;
      const inside = activeElement !== null && node.contains(activeElement);
      if (event.shiftKey && (!inside || activeElement === first)) {
        event.preventDefault();
        last?.focus({ preventScroll: true });
      } else if (!event.shiftKey && (!inside || activeElement === last)) {
        event.preventDefault();
        first?.focus({ preventScroll: true });
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [details, menu, requestClose]);

  function rowLabel(row: UcsListRow): string {
    if (row.kind === 'world') return t('ucs_manager.world');
    if (row.kind === 'unnamed') return t('ucs_manager.unnamed');
    return row.name;
  }

  function selectTab(id: UcsTabId) {
    setTab(id);
    setMenu(null);
    setConfirmDelete(null);
    setError(null);
  }

  function onTabKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, current: UcsTabId) {
    if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
    const index = UCS_TABS.findIndex(item => item.id === current);
    if (index < 0) return;
    let nextIndex = index;
    if (event.key === 'ArrowRight') nextIndex = (index + 1) % UCS_TABS.length;
    else if (event.key === 'ArrowLeft') nextIndex = (index - 1 + UCS_TABS.length) % UCS_TABS.length;
    else if (event.key === 'Home') nextIndex = 0;
    else nextIndex = UCS_TABS.length - 1;
    const target = UCS_TABS[nextIndex];
    if (!target) return;
    event.preventDefault();
    selectTab(target.id);
    document.getElementById(`ucs-tab-${target.id}`)?.focus({ preventScroll: true });
  }

  async function run(line: string | null, pendingName: string | null = null): Promise<boolean> {
    if (line === null) {
      setError(t('ucs_manager.error.invalid_name'));
      return false;
    }
    if (shellBusy) return false;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      if (pendingName !== null) pendingRef.current = pendingName;
      return true;
    } catch (reason) {
      setError(t('ucs_manager.error.failed', { reason: reasonText(reason) }));
      return false;
    } finally {
      setBusy(false);
    }
  }

  async function saveCurrent(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (disabled) return;
    const errorKey = ucsNameErrorKey(saveName);
    if (errorKey !== null) {
      setError(t(errorKey));
      return;
    }
    const name = saveName.trim();
    if (await run(ucsSaveCommand(name), name)) setSaveName('');
  }

  async function setCurrentRow(row: UcsListRow | null) {
    if (row === null || row.kind === 'unnamed') return;
    await run(ucsSetCurrentCommand(row.name));
  }

  async function setCurrentSelected() {
    await setCurrentRow(selectedRow);
  }

  async function setCurrentOrtho() {
    const line = ucsOrthoSetCurrentCommand(orthoSelectedKey);
    if (line === null || disabled || orthoIsCurrent) return;
    await run(line);
  }

  async function setIconVisible(visible: boolean) {
    if (disabled || iconVisible === null) return;
    await run(ucsIconCommand(visible));
  }

  async function deleteSelected() {
    if (confirmDelete === null || shellBusy) return;
    const target = confirmDelete;
    setConfirmDelete(null);
    await run(ucsDeleteCommand(target));
  }

  function requestDelete(row: UcsListRow | null) {
    if (row === null || row.kind !== 'named' || disabled) return;
    setSelected(row.name);
    setConfirmDelete(row.name);
    setError(null);
  }

  function openDetails(row: UcsListRow | null) {
    if (row === null || !hasDocument || shellBusy) return;
    setMenu(null);
    setError(null);
    setDetails({ plane: row });
  }

  function openOrthoDetails() {
    const row = orthoSelectedRow;
    if (row === null || !hasDocument || shellBusy) return;
    setMenu(null);
    setError(null);
    setDetails({ plane: ucsOrthoPlane(row), label: t(row.labelKey) });
  }

  function rememberMenuTrigger(target: EventTarget | null) {
    if (!(target instanceof HTMLElement)) return;
    menuTriggerRef.current = target.matches('button')
      ? target
      : target.querySelector<HTMLElement>('button') ?? target;
  }

  function closeMenu(restoreFocus = false) {
    const trigger = menuTriggerRef.current;
    menuTriggerRef.current = null;
    setMenu(null);
    if (restoreFocus && trigger !== null && document.contains(trigger)) {
      trigger.focus({ preventScroll: true });
    }
  }

  function openNamedMenu(event: React.MouseEvent, row: UcsListRow) {
    event.preventDefault();
    event.stopPropagation();
    if (disabled) return;
    rememberMenuTrigger(event.currentTarget);
    setSelected(row.name);
    setError(null);
    setMenu({ x: event.clientX, y: event.clientY, kind: 'named', row });
  }

  function openOrthoMenu(event: React.MouseEvent) {
    event.preventDefault();
    event.stopPropagation();
    if (disabled) return;
    rememberMenuTrigger(event.currentTarget);
    setMenu({ x: event.clientX, y: event.clientY, kind: 'orthographic', row: null });
  }

  function openMenuFromKeyboard(
    event: React.KeyboardEvent,
    kind: 'named' | 'orthographic',
    row: UcsListRow | null,
  ) {
    if (event.key !== 'ContextMenu' && !(event.shiftKey && event.key === 'F10')) return;
    event.preventDefault();
    event.stopPropagation();
    if (disabled) return;
    rememberMenuTrigger(event.currentTarget);
    if (row !== null) {
      setSelected(row.name);
      setError(null);
    }
    const target = event.currentTarget instanceof HTMLElement ? event.currentTarget : null;
    const rect = target?.getBoundingClientRect();
    setMenu({
      x: rect ? rect.left + 8 : 0,
      y: rect ? rect.bottom : 0,
      kind,
      row,
    });
  }

  function runMenu(item: ContextMenuItem) {
    const context = menu;
    closeMenu(true);
    if (context === null || context.kind !== 'named' || context.row === null) return;
    if (shellBusy) return;
    if (item.id === UCS_NAMED_MENU_IDS.setCurrent) {
      void setCurrentRow(context.row);
      return;
    }
    if (item.id === UCS_NAMED_MENU_IDS.delete) {
      requestDelete(context.row);
    }
  }

  return createPortal(
    <>
      <div
        className="ucs-manager__backdrop"
        onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
      >
        <div
          ref={dialogRef}
          className="ucs-manager"
          role="dialog"
          aria-modal="true"
          aria-labelledby="ucs-manager-heading"
          aria-describedby={describedBy.length > 0 ? describedBy : undefined}
          aria-busy={shellBusy || undefined}
          tabIndex={-1}
          data-testid="ucs-manager"
        >
          <header className="ucs-manager__head">
            <h2 id="ucs-manager-heading"><Icon name="axes" size={15} />{t('ucs_manager.title')}</h2>
            <IconButton
              icon="close"
              size="xs"
              label={t('dialog.options.close')}
              title={busy ? t('linux.busy') : t('dialog.options.close')}
              disabled={busy}
              onClick={requestClose}
            />
          </header>
          <div className="ucs-manager__body">
            <div className="ucs-manager__tabs" role="tablist" aria-label={t('ucs_manager.tabs_label')}>
              {UCS_TABS.map((item, index) => (
                <button
                  key={item.id}
                  id={`ucs-tab-${item.id}`}
                  type="button"
                  role="tab"
                  aria-selected={tab === item.id}
                  aria-controls={`ucs-panel-${item.id}`}
                  tabIndex={tab === item.id ? 0 : -1}
                  className={[
                    'ucs-manager__tab',
                    tab === item.id ? 'is-selected' : '',
                  ].filter(Boolean).join(' ')}
                  ref={index === 0 ? firstTabRef : undefined}
                  onClick={() => selectTab(item.id)}
                  onKeyDown={event => onTabKeyDown(event, item.id)}
                >
                  {t(item.labelKey)}
                </button>
              ))}
            </div>
            <p className="ucs-manager__hint">{t('ucs_manager.hint')}</p>

            <div className="ucs-manager__panels">
              <div
                id="ucs-panel-named"
                className="ucs-manager__panel"
                role="tabpanel"
                aria-labelledby="ucs-tab-named"
                hidden={tab !== 'named'}
              >
                {!hasDocument || active === null ? (
                  <p id="ucs-named-notice" className="ucs-manager__notice" role="status">
                    {t(loading ? 'field.loading' : 'ucs_manager.no_document')}
                  </p>
                ) : (
                  <>
                    <p
                      className="ucs-manager__current-line"
                      data-testid="ucs-current-line"
                      title={currentLine}
                    >
                      {currentLine}
                    </p>
                    <div className="ucs-manager__layout">
                      <div className="ucs-manager__left">
                        <div className="ucs-manager__list-head">{t('ucs_manager.names_list')}</div>
                        <ul className="ucs-manager__list" role="list" aria-label={t('ucs_manager.names_list')}>
                          {rows.map(row => {
                            const current = ucsRowIsCurrent(row, activeName);
                            return (
                              <li
                                key={`${row.kind}:${row.name}`}
                                onContextMenu={event => openNamedMenu(event, row)}
                              >
                                <button
                                  type="button"
                                  className={[
                                    'ucs-manager__row',
                                    row.name === selected ? 'is-selected' : '',
                                    current ? 'is-current' : '',
                                  ].filter(Boolean).join(' ')}
                                  aria-pressed={row.name === selected}
                                  aria-current={current ? 'true' : undefined}
                                  data-ucs-name={row.name}
                                  data-ucs-kind={row.kind}
                                  disabled={disabled}
                                  title={shellBusy ? t('linux.busy') : undefined}
                                  onClick={() => { setSelected(row.name); setError(null); }}
                                  onKeyDown={event => openMenuFromKeyboard(event, 'named', row)}
                                >
                                  <span className="ucs-manager__row-marker" aria-hidden="true">
                                    {current ? <Icon name="chevronRight" size={10} /> : null}
                                  </span>
                                  <span className="ucs-manager__row-name" title={rowLabel(row)}>
                                    {rowLabel(row)}
                                  </span>
                                  {current ? <span className="ucs-manager__badge">{t('ucs_manager.current')}</span> : null}
                                </button>
                              </li>
                            );
                          })}
                        </ul>
                        {!hasSavedRow ? (
                          <p className="ucs-manager__empty">{t('ucs_manager.empty')}</p>
                        ) : null}
                        {confirmDelete !== null ? (
                          <div className="ucs-manager__confirm" role="alert">
                            <span>{t('ucs_manager.delete_confirm', { name: confirmDelete })}</span>
                            <Button
                              size="xs"
                              variant="solid"
                              icon="trash"
                              iconSize={13}
                              disabled={disabled}
                              title={disabledTitle}
                              onClick={() => { void deleteSelected(); }}
                            >
                              {t('ucs_manager.delete')}
                            </Button>
                            <Button
                              size="xs"
                              disabled={disabled}
                              title={disabledTitle}
                              onClick={() => setConfirmDelete(null)}
                            >
                              {t('dialog.options.cancel')}
                            </Button>
                          </div>
                        ) : null}
                        <form className="ucs-manager__save" onSubmit={event => { void saveCurrent(event); }}>
                          <label className="ucs-manager__save-field">
                            <span>{t('ucs_manager.save_current')}</span>
                            <input
                              id="ucs-manager-name"
                              ref={nameRef}
                              type="text"
                              value={saveName}
                              autoComplete="off"
                              spellCheck={false}
                              disabled={disabled}
                              aria-invalid={(saveName.length > 0 && ucsNameErrorKey(saveName) !== null) || undefined}
                              onChange={event => { setSaveName(event.target.value); setError(null); }}
                            />
                          </label>
                          <Button
                            type="submit"
                            variant="solid"
                            size="xs"
                            disabled={disabled}
                            title={disabledTitle}
                          >
                            {t('ucs_manager.save')}
                          </Button>
                        </form>
                      </div>
                      <div className="ucs-manager__right">
                        <div className="ucs-manager__side">
                          <Button
                            size="xs"
                            icon="check"
                            iconSize={13}
                            disabled={disabled || selectedRow === null || selectedRow.kind === 'unnamed'}
                            title={shellBusy
                              ? t('linux.busy')
                              : selectedRow?.kind === 'unnamed'
                                ? t('ucs_manager.pending.unnamed_current')
                                : undefined}
                            onClick={() => { void setCurrentSelected(); }}
                          >
                            {t('ucs_manager.set_current')}
                          </Button>
                          <Button
                            size="xs"
                            disabled={disabled || selectedRow === null}
                            title={disabledTitle}
                            onClick={() => openDetails(selectedRow)}
                          >
                            {t('ucs_manager.details')}
                          </Button>
                          <Button
                            size="xs"
                            icon="trash"
                            iconSize={13}
                            disabled={disabled || selectedRow === null || selectedRow.kind !== 'named'}
                            title={shellBusy
                              ? t('linux.busy')
                              : selectedRow?.kind === 'world'
                                ? t('ucs_manager.pending.world_protected')
                                : selectedRow?.kind === 'unnamed'
                                  ? t('ucs_manager.pending.unnamed_current')
                                  : undefined}
                            onClick={() => requestDelete(selectedRow)}
                          >
                            {t('ucs_manager.delete')}
                          </Button>
                        </div>
                        <PlaneDetails label={t('ucs_manager.current_section')} plane={active} />
                        {selectedRow && !selectedIsCurrent ? (
                          <PlaneDetails label={t('ucs_manager.selected_section')} plane={selectedRow} />
                        ) : null}
                        <p className="ucs-manager__instant-note">{t('ucs_manager.ok_note')}</p>
                      </div>
                    </div>
                  </>
                )}
              </div>

              <div
                id="ucs-panel-orthographic"
                className="ucs-manager__panel"
                role="tabpanel"
                aria-labelledby="ucs-tab-orthographic"
                hidden={tab !== 'orthographic'}
              >
                {!hasDocument || active === null ? (
                  <p id="ucs-ortho-notice" className="ucs-manager__notice" role="status">
                    {t(loading ? 'field.loading' : 'ucs_manager.no_document')}
                  </p>
                ) : (
                  <>
                    <p className="ucs-manager__current-line" title={currentLine}>
                      {currentLine}
                    </p>
                    <div className="ucs-manager__layout">
                      <div className="ucs-manager__left">
                        <table className="ucs-manager__ortho" aria-label={t('ucs_manager.tab.orthographic')}>
                          <thead>
                            <tr>
                              <th scope="col">{t('ucs_manager.name')}</th>
                              <th scope="col">{t('ucs_manager.depth')}</th>
                            </tr>
                          </thead>
                          <tbody>
                            {UCS_ORTHO_ROWS.map(row => {
                              const current = row.key === orthoCurrentKey;
                              const chosen = row.key === orthoSelectedKey;
                              return (
                                <tr
                                  key={row.key}
                                  className={[
                                    'ucs-manager__ortho-row',
                                    chosen ? 'is-selected' : '',
                                    current ? 'is-current' : '',
                                  ].filter(Boolean).join(' ')}
                                  data-ortho-row={row.key}
                                  onContextMenu={openOrthoMenu}
                                >
                                  <td>
                                    <button
                                      type="button"
                                      className="ucs-manager__ortho-name"
                                      aria-pressed={chosen}
                                      aria-current={current ? 'true' : undefined}
                                      data-ucs-ortho={row.key}
                                      data-ortho-current={current ? 'true' : undefined}
                                      disabled={disabled}
                                      title={shellBusy ? t('linux.busy') : t(row.labelKey)}
                                      onClick={() => { setOrthoSelected(row.key); setError(null); }}
                                      onKeyDown={event => openMenuFromKeyboard(event, 'orthographic', null)}
                                    >
                                      <span className="ucs-manager__row-marker" aria-hidden="true">
                                        {current ? <Icon name="chevronRight" size={10} /> : null}
                                      </span>
                                      <span className="ucs-manager__ortho-label" title={t(row.labelKey)}>
                                        {t(row.labelKey)}
                                      </span>
                                      {current ? (
                                        <span className="ucs-manager__badge">{t('ucs_manager.current')}</span>
                                      ) : null}
                                    </button>
                                  </td>
                                  <td className="ucs-manager__ortho-depth">{row.depth}</td>
                                </tr>
                              );
                            })}
                          </tbody>
                        </table>
                        <label className="ucs-manager__field">
                          <span>{t('ucs_manager.ortho_relative_to')}</span>
                          <select
                            disabled
                            value="world"
                            aria-describedby="ucs-ortho-pending"
                            data-pending="true"
                            onChange={() => {}}
                          >
                            <option value="world">{t('ucs_manager.world')}</option>
                          </select>
                        </label>
                      </div>
                      <div className="ucs-manager__right">
                        <div className="ucs-manager__side">
                          <Button
                            size="xs"
                            icon="check"
                            iconSize={13}
                            disabled={disabled || orthoSelectedKey === null || orthoIsCurrent}
                            data-ortho-set-current="true"
                            title={shellBusy
                              ? t('linux.busy')
                              : orthoIsCurrent
                                ? t('ucs_manager.ortho_already_current')
                                : undefined}
                            onClick={() => { void setCurrentOrtho(); }}
                          >
                            {t('ucs_manager.set_current')}
                          </Button>
                          <Button
                            size="xs"
                            disabled={disabled || orthoSelectedRow === null}
                            title={disabledTitle}
                            data-ortho-details="true"
                            onClick={openOrthoDetails}
                          >
                            {t('ucs_manager.details')}
                          </Button>
                        </div>
                        {orthoSelectedRow !== null ? (
                          <PlaneDetails
                            label={t('ucs_manager.ortho_preset_section')}
                            plane={ucsOrthoPlane(orthoSelectedRow)}
                            nameOverride={t(orthoSelectedRow.labelKey)}
                          />
                        ) : null}
                        <p id="ucs-ortho-pending" className="ucs-manager__pending-note" data-pending="true">
                          {t('ucs_manager.pending.orthographic')}
                        </p>
                        <p className="ucs-manager__instant-note">{t('ucs_manager.ortho_note')}</p>
                      </div>
                    </div>
                  </>
                )}
              </div>

              <div
                id="ucs-panel-settings"
                className="ucs-manager__panel"
                role="tabpanel"
                aria-labelledby="ucs-tab-settings"
                hidden={tab !== 'settings'}
              >
                {!hasDocument || active === null ? (
                  <p id="ucs-settings-notice" className="ucs-manager__notice" role="status">
                    {t(loading ? 'field.loading' : 'ucs_manager.no_document')}
                  </p>
                ) : null}
                <section className="ucs-manager__group" aria-labelledby="ucs-settings-icon-heading">
                  <h3 id="ucs-settings-icon-heading" className="ucs-manager__group-title">
                    {t('ucs_manager.settings.icon_group')}
                  </h3>
                  {UCS_ICON_SETTINGS_ROWS.map(row => (
                    row.wired ? (
                      <label
                        key={row.key}
                        className="ucs-manager__setting"
                        htmlFor={`ucs-setting-${row.key}`}
                        title={shellBusy || !hasDocument
                          ? disabledTitle
                          : iconVisible === null
                            ? t('ucs_manager.settings.icon_unreadable')
                            : t('ucs_manager.settings.icon_note')}
                      >
                        <input
                          id={`ucs-setting-${row.key}`}
                          type="checkbox"
                          checked={iconVisible === true}
                          disabled={disabled || iconVisible === null}
                          data-settings-key={row.key}
                          data-settings-live="true"
                          aria-describedby="ucs-settings-icon-note"
                          onChange={event => { void setIconVisible(event.target.checked); }}
                        />
                        <span>{t(row.labelKey)}</span>
                      </label>
                    ) : (
                      <label
                        key={row.key}
                        className="ucs-manager__setting"
                        htmlFor={`ucs-setting-${row.key}`}
                        title={t('ucs_manager.pending.settings')}
                      >
                        <input
                          id={`ucs-setting-${row.key}`}
                          type="checkbox"
                          checked={row.referenceChecked}
                          disabled
                          data-pending="true"
                          aria-describedby="ucs-settings-pending"
                          onChange={() => {}}
                        />
                        <span>{t(row.labelKey)}</span>
                      </label>
                    )
                  ))}
                  <p id="ucs-settings-icon-note" className="ucs-manager__instant-note">
                    {t('ucs_manager.settings.icon_note')}
                  </p>
                </section>
                <section className="ucs-manager__group" aria-labelledby="ucs-settings-ucs-heading">
                  <h3 id="ucs-settings-ucs-heading" className="ucs-manager__group-title">
                    {t('ucs_manager.settings.ucs_group')}
                  </h3>
                  {UCS_SETTINGS_ROWS.map(row => (
                    <label
                      key={row.key}
                      className="ucs-manager__setting"
                      htmlFor={`ucs-setting-${row.key}`}
                      title={t('ucs_manager.pending.settings')}
                    >
                      <input
                        id={`ucs-setting-${row.key}`}
                        type="checkbox"
                        checked={row.referenceChecked}
                        disabled
                        data-pending="true"
                        aria-describedby="ucs-settings-pending"
                        onChange={() => {}}
                      />
                      <span>{t(row.labelKey)}</span>
                    </label>
                  ))}
                </section>
                <p id="ucs-settings-pending" className="ucs-manager__pending-note" data-pending="true">
                  {t('ucs_manager.pending.settings')}
                </p>
              </div>
            </div>
            {error !== null ? (
              <p id="ucs-manager-error" className="ucs-manager__error" role="alert">{error}</p>
            ) : null}
          </div>
          <footer className="ucs-manager__footer">
            <span className="ucs-manager__spacer" />
            <Button
              type="button"
              variant="solid"
              disabled={busy}
              title={busyTitle}
              onClick={requestClose}
            >
              {t('dialog.options.ok')}
            </Button>
            <Button type="button" disabled={busy} title={busyTitle} onClick={requestClose}>
              {t('dialog.options.cancel')}
            </Button>
            <Button
              type="button"
              disabled
              data-pending="true"
              title={t('dialog.options.help_pending')}
              aria-describedby="ucs-help-pending"
            >
              {t('dialog.options.help')}
            </Button>
            <span id="ucs-help-pending" className="sr-only">{t('dialog.options.help_pending')}</span>
          </footer>
        </div>
      </div>
      {menu !== null && menuModel !== null ? (
        <div className="ucs-manager__menu-layer">
          <ContextMenu
            menu={menuModel}
            anchor={{ x: menu.x, y: menu.y }}
            onRun={runMenu}
            onDismiss={options => closeMenu(options.restoreFocus === true)}
          />
        </div>
      ) : null}
      {details !== null ? (
        <UcsDetailsDialog
          plane={details.plane}
          label={details.label}
          noteKey={details.label === undefined
            ? 'ucs_manager.details_relative_note'
            : 'ucs_manager.details_preset_note'}
          onClose={() => setDetails(null)}
        />
      ) : null}
    </>,
    document.body,
  );
}
