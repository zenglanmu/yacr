// AutoCAD UCS Manager dialog (bare UCSMAN).
//
// Reads the active UCS and the session-scoped named UCS table from
// `cad_status.ucs` / `cad_status.ucsNamed` and dispatches the existing real
// commands: `UCS WORLD`, `UCS SAVE <name>`, `UCSMAN RESTORE <name>` and
// `UCSMAN DELETE <name>`. The table is session state and is not persisted to
// `.ymodel`; the dialog says so in its hint.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  formatUcsVector,
  ucsDeleteCommand,
  ucsManagerRows,
  ucsNameErrorKey,
  ucsRestoreCommand,
  ucsSaveCommand,
  ucsWorldCommand,
} from '../cad/ucs-manager.ts';
import type { CadNamedUcs } from '../cad/cad-status.ts';
import './ucs-manager.css';

export interface UcsManagerDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

function PlaneDetails({
  label,
  plane,
}: {
  readonly label: string;
  readonly plane: Pick<CadNamedUcs, 'name' | 'origin' | 'xAxis' | 'yAxis' | 'zAxis'>;
}) {
  const { t } = useI18n();
  return (
    <div className="ucs-manager__card">
      <h3 className="ucs-manager__card-title">{label}</h3>
      <p className="ucs-manager__plane-name">{plane.name}</p>
      <dl className="ucs-manager__vectors">
        <dt>{t('ucs_manager.origin')}</dt><dd>{formatUcsVector(plane.origin)}</dd>
        <dt>{t('ucs_manager.x_axis')}</dt><dd>{formatUcsVector(plane.xAxis)}</dd>
        <dt>{t('ucs_manager.y_axis')}</dt><dd>{formatUcsVector(plane.yAxis)}</dd>
        <dt>{t('ucs_manager.z_axis')}</dt><dd>{formatUcsVector(plane.zAxis)}</dd>
      </dl>
    </div>
  );
}

export function UcsManagerDialog({ onClose }: UcsManagerDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const rows = useMemo(() => ucsManagerRows(shell.status), [shell.status?.ucsNamed]);
  const active = shell.status?.ucs ?? null;
  const activeName = active?.name ?? null;
  const [selected, setSelected] = useState<string | null>(() => {
    const list = ucsManagerRows(shell.status);
    const activeKey = shell.status?.ucs?.name ?? null;
    return activeKey !== null && list.some(row => row.name === activeKey)
      ? activeKey
      : list[0]?.name ?? null;
  });
  const [saveName, setSaveName] = useState('');
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pendingRef = useRef<string | null>(null);
  const nameRef = useRef<HTMLInputElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const selectedRow = rows.find(row => row.name === selected) ?? null;

  useEffect(() => {
    const pending = pendingRef.current;
    const pendingRow = pending === null
      ? undefined
      : rows.find(row => row.name.toLowerCase() === pending.toLowerCase());
    if (pendingRow) {
      pendingRef.current = null;
      setSelected(pendingRow.name);
      return;
    }
    if (selected !== null && rows.some(row => row.name === selected)) return;
    const fallback = activeName !== null && rows.some(row => row.name === activeName)
      ? activeName
      : rows[0]?.name ?? null;
    if (selected !== fallback) setSelected(fallback);
  }, [rows, selected, activeName]);

  useEffect(() => {
    if (confirmDelete !== null && !rows.some(row => row.name === confirmDelete)) {
      setConfirmDelete(null);
    }
  }, [rows, confirmDelete]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  async function run(line: string | null, pendingName: string | null = null): Promise<boolean> {
    if (line === null) {
      setError(t('ucs_manager.error.invalid_name'));
      return false;
    }
    if (busy) return false;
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
    const errorKey = ucsNameErrorKey(saveName);
    if (errorKey !== null) {
      setError(t(errorKey));
      return;
    }
    const name = saveName.trim();
    if (await run(ucsSaveCommand(name), name)) setSaveName('');
  }

  async function restoreSelected() {
    if (!selectedRow) return;
    await run(ucsRestoreCommand(selectedRow.name));
  }

  async function deleteSelected() {
    if (confirmDelete === null) return;
    const target = confirmDelete;
    setConfirmDelete(null);
    await run(ucsDeleteCommand(target));
  }

  async function setWorld() {
    await run(ucsWorldCommand());
  }

  const disabled = busy || !hasDocument;

  return createPortal(
    <div
      className="ucs-manager__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="ucs-manager"
        role="dialog"
        aria-modal="true"
        aria-labelledby="ucs-manager-heading"
        data-testid="ucs-manager"
      >
        <header className="ucs-manager__head">
          <h2 id="ucs-manager-heading"><Icon name="axes" size={15} />{t('ucs_manager.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="ucs-manager__body">
          <p className="ucs-manager__hint">{t('ucs_manager.hint')}</p>
          {!hasDocument || active === null ? (
            <p className="ucs-manager__notice" role="status">{t('ucs_manager.no_document')}</p>
          ) : (
            <div className="ucs-manager__layout">
              <div className="ucs-manager__left">
                <h3 className="ucs-manager__section">{t('ucs_manager.named')}</h3>
                {rows.length === 0 ? (
                  <p className="ucs-manager__notice">{t('ucs_manager.empty')}</p>
                ) : (
                  <ul className="ucs-manager__list" role="list">
                    {rows.map(row => (
                      <li key={row.name}>
                        <button
                          type="button"
                          className={['ucs-manager__row', row.name === selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                          aria-pressed={row.name === selected}
                          aria-current={row.name === activeName ? 'true' : undefined}
                          data-ucs-name={row.name}
                          disabled={disabled}
                          onClick={() => { setSelected(row.name); setError(null); }}
                        >
                          <span className="ucs-manager__row-name" title={row.name}>{row.name}</span>
                          {row.name === activeName ? <span className="ucs-manager__badge">{t('ucs_manager.current')}</span> : null}
                        </button>
                      </li>
                    ))}
                  </ul>
                )}
                <div className="ucs-manager__actions">
                  <Button
                    size="xs"
                    icon="check"
                    iconSize={13}
                    disabled={disabled || !selectedRow}
                    onClick={() => { void restoreSelected(); }}
                  >
                    {t('ucs_manager.restore')}
                  </Button>
                  <Button
                    size="xs"
                    icon="trash"
                    iconSize={13}
                    disabled={disabled || !selectedRow}
                    onClick={() => { if (selectedRow) setConfirmDelete(selectedRow.name); }}
                  >
                    {t('ucs_manager.delete')}
                  </Button>
                  <Button size="xs" disabled={disabled} onClick={() => { void setWorld(); }}>
                    {t('ucs_manager.world')}
                  </Button>
                </div>
                {confirmDelete !== null ? (
                  <div className="ucs-manager__confirm" role="alert">
                    <span>{t('ucs_manager.delete_confirm', { name: confirmDelete })}</span>
                    <Button
                      size="xs"
                      variant="solid"
                      icon="trash"
                      iconSize={13}
                      disabled={busy}
                      onClick={() => { void deleteSelected(); }}
                    >
                      {t('ucs_manager.delete')}
                    </Button>
                    <Button size="xs" disabled={busy} onClick={() => setConfirmDelete(null)}>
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
                      onChange={event => { setSaveName(event.target.value); setError(null); }}
                    />
                  </label>
                  <Button type="submit" variant="solid" size="xs" disabled={disabled}>
                    {t('ucs_manager.save')}
                  </Button>
                </form>
              </div>
              <div className="ucs-manager__right">
                <PlaneDetails label={t('ucs_manager.current_section')} plane={active} />
                {selectedRow && selectedRow.name !== activeName ? (
                  <PlaneDetails label={t('ucs_manager.selected_section')} plane={selectedRow} />
                ) : null}
              </div>
            </div>
          )}
          {error !== null ? <p className="ucs-manager__error" role="alert">{error}</p> : null}
        </div>
        <footer className="ucs-manager__footer">
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
