// The drawing surface's sheet list and its sheet-management row actions.
//
// The rows are the host's real `cad_status.layouts[]` (name, viewport count, and
// whether the representation layer can draw it). Clicking a row sends the same
// `SPACE` command as the layout tabs; the active sheet is marked from
// `cad_status.activeSpace`.
//
// Sheet management uses only the commands the host already accepts: the toolbar
// `+` sends `NEWSHEET` for A4 or `NEWSHEET <format>` for any other selected
// A3/A2/A1/A0/ANSI_A/ANSI_B/ANSI_C/ANSI_D/ANSI_E format, and each row can
// rename (`LAYOUT RENAME`), copy (`LAYOUT COPY`) or delete (`LAYOUT DELETE`)
// itself. The format row's ten buttons send the host's `SHEETFORMAT <format>`
// for the active sheet; with the
// "apply to all sheets" checkbox on they send `SHEETFORMAT <format> ALL`, which
// migrates every drawing layout in one transaction (the select above only
// chooses the format of the next `+`). The checkbox does not change the active
// format highlight or the current-format sentence, which still describe the
// active sheet. Names are validated by
// `sheet-actions.ts` before any IPC — the typed grammar cannot carry a name with
// whitespace, quotes or control characters. The rows are always re-read from
// `cad_status.layouts`; nothing is patched optimistically, so a host refusal
// (deleting the last sheet is `layout.last_layout`) leaves the real row in place
// and its sentence is shown verbatim.
import React, { useEffect, useRef, useState } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { activeSpaceOf, layoutTabsOf } from '../../cad/cad-status.ts';
import type { CadLayoutTab } from '../../cad/cad-status.ts';
import {
  DEFAULT_SHEET_FORMAT,
  SHEET_FORMATS,
  copySheetCommand,
  deleteSheetCommand,
  isSheetFormat,
  newSheetCommand,
  renameSheetCommand,
  sheetFormatApplyCommand,
} from './sheet-actions.ts';
import type { SheetFormat } from './sheet-actions.ts';

/**
 * The one row that is currently being edited.
 *
 * A single state (rather than one flag per mode) is what guarantees a row is in
 * at most one of rename/copy/delete-confirm mode: entering a mode replaces the
 * whole value and therefore clears the previous one.
 */
type SheetEdit =
  | { readonly kind: 'rename'; readonly id: number; readonly value: string }
  | { readonly kind: 'copy'; readonly id: number; readonly value: string }
  | { readonly kind: 'delete'; readonly id: number };

export function DrawingSheetsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const layouts = layoutTabsOf(shell.status);
  const active = activeSpaceOf(shell.status);
  const activeId = active.kind === 'paper' ? active.id : null;
  // `SHEETFORMAT` rewrites the active paper sheet; with no active sheet (no
  // document, no sheet, or model space active) the format buttons are disabled.
  // With the "apply to all sheets" option on, `SHEETFORMAT ... ALL` needs no
  // active paper sheet, only at least one layout to migrate.
  const activeSheet = layouts.find(layout => layout.id === activeId) ?? null;
  // The host reports the active sheet's standard paper format from the drawn
  // frame (`cad_status.sheetFormat`). An older host omits it, so nothing is
  // highlighted and no current-value sentence is rendered.
  const currentFormat = shell.status?.sheetFormat ?? null;
  const [error, setError] = useState('');
  const [edit, setEdit] = useState<SheetEdit | null>(null);
  // Focus return. Closing an editor (cancel, Escape or an accepted write)
  // removes the focused control, so the row that owned it receives focus back
  // unless that row is gone (a successful delete focuses the neighbouring row
  // or, with no rows left, the new-sheet button). The ids are local view
  // state; no command or host row is patched here.
  const restoreFocus = useRef<number | null>(null);
  const rowSelects = useRef(new Map<number, HTMLButtonElement>());
  const newButtonRef = useRef<HTMLButtonElement | null>(null);
  // The format the next `+` creates; it never rewrites existing sheets.
  const [format, setFormat] = useState<SheetFormat>(DEFAULT_SHEET_FORMAT);
  // When checked, the format buttons send `SHEETFORMAT <format> ALL` and
  // migrate every layout instead of only the active sheet. Off by default so
  // the buttons keep their single-sheet behaviour unless the user opts in.
  const [applyAll, setApplyAll] = useState(false);

  // A row that disappears (deleted, or a document switch) must not keep a stale
  // editor open. This is local view state; the rows themselves stay the host's.
  useEffect(() => {
    if (edit === null) return;
    if (!layouts.some(layout => layout.id === edit.id)) {
      if (restoreFocus.current === null) restoreFocus.current = edit.id;
      setEdit(null);
    }
  }, [layouts, edit]);

  // Runs after the row controls of the new render are committed, so the row's
  // select button (unmounted while its editor was open) exists again when the
  // stored focus target is resolved. A missing target falls back to the first
  // remaining row, then to the new-sheet button.
  useEffect(() => {
    if (edit !== null) return;
    const targetId = restoreFocus.current;
    if (targetId === null) return;
    restoreFocus.current = null;
    const own = rowSelects.current.get(targetId);
    if (own !== undefined && own.isConnected) {
      own.focus();
      return;
    }
    const first = layouts[0];
    const fallback = first === undefined ? undefined : rowSelects.current.get(first.id);
    if (fallback !== undefined && fallback.isConnected) fallback.focus();
    else newButtonRef.current?.focus();
  }, [edit, layouts]);

  const open = async (layout: CadLayoutTab) => {
    setError('');
    try {
      const answer = await invoke('cad_command', { command: `SPACE #${layout.id}` });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(t('drawing.sheet.refused'));
      }
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  /**
   * Send one built line and surface the real refusal.
   *
   * `null` means the name is not one the typed grammar can carry; it is reported
   * before any IPC. On a synchronous carrier the host's own sentence is thrown by
   * `invoke` and shown verbatim; on the queued native carrier the refusal lands in
   * `cad_status.error`, which the panel also renders below.
   */
  const run = async (command: string | null): Promise<boolean> => {
    setError('');
    if (command === null) {
      setError(t('drawing.sheets.name_invalid'));
      return false;
    }
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        const refusal = (answer as { error?: unknown } | null)?.error;
        throw new Error(typeof refusal === 'string' && refusal !== '' ? refusal : t('drawing.sheet.refused'));
      }
      return true;
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
      return false;
    }
  };

  const create = async () => {
    if (await run(newSheetCommand(format))) setEdit(null);
  };

  const beginRename = (layout: CadLayoutTab) => {
    setError('');
    restoreFocus.current = null;
    setEdit({ kind: 'rename', id: layout.id, value: layout.name });
  };

  const beginCopy = (layout: CadLayoutTab) => {
    setError('');
    restoreFocus.current = null;
    setEdit({
      kind: 'copy',
      id: layout.id,
      value: layout.name === '' ? 'SheetCopy' : `${layout.name}Copy`,
    });
  };

  const beginDelete = (layout: CadLayoutTab) => {
    setError('');
    restoreFocus.current = null;
    setEdit({ kind: 'delete', id: layout.id });
  };

  /** Close the open editor of `layout` and give the row its focus back. */
  const cancelEdit = (layout: CadLayoutTab) => {
    restoreFocus.current = layout.id;
    setEdit(null);
  };

  const commitRename = async (layout: CadLayoutTab) => {
    if (edit?.kind !== 'rename' || edit.id !== layout.id) return;
    restoreFocus.current = layout.id;
    if (await run(renameSheetCommand(layout.name, edit.value))) setEdit(null);
    else restoreFocus.current = null;
  };

  const commitCopy = async (layout: CadLayoutTab) => {
    if (edit?.kind !== 'copy' || edit.id !== layout.id) return;
    restoreFocus.current = layout.id;
    if (await run(copySheetCommand(layout.name, edit.value))) setEdit(null);
    else restoreFocus.current = null;
  };

  const commitDelete = async (layout: CadLayoutTab) => {
    if (edit?.kind !== 'delete' || edit.id !== layout.id) return;
    // The row is removed once the host accepts, so its neighbour (or the
    // new-sheet button when it was the only row) receives focus instead.
    const index = layouts.findIndex(entry => entry.id === layout.id);
    const neighbour = layouts[index + 1] ?? layouts[index - 1] ?? null;
    restoreFocus.current = neighbour === null ? layout.id : neighbour.id;
    if (await run(deleteSheetCommand(layout.name))) setEdit(null);
    else restoreFocus.current = null;
  };

  // The queued native carrier reports a refused layout or sheet-format write
  // through `cad_status.error`; show that sentence in the panel as well as the
  // banner (`SHEETFORMAT` refusals use the `drawing.` code prefix).
  const hostError = shell.status?.error ?? '';
  const shownHostError =
    error === '' && (hostError.startsWith('layout.') || hostError.startsWith('drawing.'))
      ? hostError
      : '';

  return (
    <div className="drawing-sheets">
      <div className="sw-tree__toolbar drawing-sheets__toolbar">
        <span className="sw-tree__count">{t('drawing.sheets.count', { count: layouts.length })}</span>
        <select
          className="drawing-sheets__format"
          aria-label={t('drawing.sheets.format')}
          value={format}
          onChange={event => {
            const next = event.currentTarget.value;
            if (isSheetFormat(next)) setFormat(next);
          }}
        >
          {SHEET_FORMATS.map(option => (
            <option key={option} value={option}>{option}</option>
          ))}
        </select>
        <button
          type="button"
          className="sw-tree__refresh drawing-sheets__new"
          ref={newButtonRef}
          title={t('drawing.sheets.new')}
          aria-label={t('drawing.sheets.new')}
          onClick={() => void create()}
        >
          <Icon name="plus" size={12} />
        </button>
      </div>
      <div
        className="drawing-sheet-format"
        role="group"
        aria-label={t('drawing.sheet.format')}
      >
        <span className="drawing-sheet-format__label">{t('drawing.sheet.format')}</span>
        <label className="drawing-sheet-format__apply">
          <input
            type="checkbox"
            checked={applyAll}
            onChange={event => setApplyAll(event.currentTarget.checked)}
          />
          {t('drawing.sheet.apply_all')}
        </label>
        {currentFormat !== null ? (
          <span className="drawing-sheet-format__current">
            {t('drawing.sheet.format_current', { format: currentFormat })}
          </span>
        ) : null}
        <div className="drawing-sheet-format__grid">
          {SHEET_FORMATS.map(option => (
            <button
              key={`sheet-format:${option}`}
              type="button"
              className={`drawing-sheet-format__button${currentFormat === option ? ' is-active' : ''}`}
              aria-label={
                applyAll
                  ? t('drawing.sheet.format_action_all', { format: option })
                  : t('drawing.sheet.format_action', { format: option })
              }
              aria-pressed={currentFormat === option}
              disabled={applyAll ? layouts.length === 0 : activeSheet === null}
              onClick={() => void run(sheetFormatApplyCommand(option, applyAll))}
            >
              {option}
            </button>
          ))}
        </div>
      </div>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
      {shownHostError !== '' ? (
        <p className="concept-panel__hint" role="alert">{shownHostError}</p>
      ) : null}
      <ul className="sw-tree">
        {layouts.map(layout => {
          const isActive = activeId === layout.id;
          const editing = edit !== null && edit.id === layout.id ? edit : null;
          const sheetLabel = layout.name === '' ? `#${layout.id}` : layout.name;
          // The check is enabled only when the shared builder can produce the
          // typed line; an unsafe draft stays in the editor (Enter reports
          // `drawing.sheets.name_invalid`) and never reaches the host.
          const renameReady =
            editing?.kind === 'rename' && renameSheetCommand(layout.name, editing.value) !== null;
          const copyReady =
            editing?.kind === 'copy' && copySheetCommand(layout.name, editing.value) !== null;
          return (
            <li
              key={`sheet:${layout.id}`}
              className={`drawing-sheets__row${isActive ? ' is-active' : ''}`}
            >
              {editing === null ? (
                <>
                  <div className="drawing-sheets__line">
                    <button
                      type="button"
                      className="drawing-sheets__select"
                      ref={node => {
                        if (node === null) rowSelects.current.delete(layout.id);
                        else rowSelects.current.set(layout.id, node);
                      }}
                      aria-pressed={isActive}
                      onClick={() => void open(layout)}
                    >
                      <Icon name={isActive ? 'check' : 'open'} size={13} />
                      <span className="drawing-sheets__name">{sheetLabel}</span>
                      <span className="drawing-sheets__meta">
                        {layout.supported
                          ? t('drawing.sheets.views', { count: layout.viewportCount })
                          : t('drawing.sheets.unsupported')}
                      </span>
                    </button>
                    <span className="drawing-sheets__actions">
                      <button
                        type="button"
                        className="drawing-sheets__action"
                        title={t('drawing.sheets.rename')}
                        aria-label={t('drawing.sheets.rename')}
                        onClick={() => beginRename(layout)}
                      >
                        <Icon name="pencil" size={12} />
                      </button>
                      <button
                        type="button"
                        className="drawing-sheets__action"
                        title={t('drawing.sheets.copy')}
                        aria-label={t('drawing.sheets.copy')}
                        onClick={() => beginCopy(layout)}
                      >
                        <Icon name="copy" size={12} />
                      </button>
                      <button
                        type="button"
                        className="drawing-sheets__action"
                        title={t('drawing.sheets.delete')}
                        aria-label={t('drawing.sheets.delete')}
                        onClick={() => beginDelete(layout)}
                      >
                        <Icon name="trash" size={12} />
                      </button>
                    </span>
                  </div>
                  {layout.supported ? null : (
                    <p className="concept-panel__hint">{layout.reason ?? ''}</p>
                  )}
                </>
              ) : editing.kind === 'rename' ? (
                <div className="drawing-sheets__editor">
                  <input
                    type="text"
                    autoFocus
                    aria-label={t('drawing.sheets.rename')}
                    value={editing.value}
                    onChange={event =>
                      setEdit({ kind: 'rename', id: layout.id, value: event.currentTarget.value })
                    }
                    onKeyDown={event => {
                      if (event.key === 'Enter') {
                        event.preventDefault();
                        void commitRename(layout);
                      } else if (event.key === 'Escape') {
                        event.preventDefault();
                        cancelEdit(layout);
                      }
                    }}
                  />
                  <button
                    type="button"
                    className="drawing-sheets__action"
                    title={t('drawing.sheets.rename')}
                    aria-label={t('drawing.sheets.rename')}
                    disabled={!renameReady}
                    onClick={() => void commitRename(layout)}
                  >
                    <Icon name="check" size={12} />
                  </button>
                  <button
                    type="button"
                    className="drawing-sheets__action"
                    title={t('tool.cancel')}
                    aria-label={t('tool.cancel')}
                    onClick={() => cancelEdit(layout)}
                  >
                    <Icon name="close" size={12} />
                  </button>
                </div>
              ) : editing.kind === 'copy' ? (
                <div className="drawing-sheets__editor">
                  <input
                    type="text"
                    autoFocus
                    aria-label={t('drawing.sheets.copy_name')}
                    value={editing.value}
                    onChange={event =>
                      setEdit({ kind: 'copy', id: layout.id, value: event.currentTarget.value })
                    }
                    onKeyDown={event => {
                      if (event.key === 'Enter') {
                        event.preventDefault();
                        void commitCopy(layout);
                      } else if (event.key === 'Escape') {
                        event.preventDefault();
                        cancelEdit(layout);
                      }
                    }}
                  />
                  <button
                    type="button"
                    className="drawing-sheets__action"
                    title={t('drawing.sheets.copy')}
                    aria-label={t('drawing.sheets.copy')}
                    disabled={!copyReady}
                    onClick={() => void commitCopy(layout)}
                  >
                    <Icon name="check" size={12} />
                  </button>
                  <button
                    type="button"
                    className="drawing-sheets__action"
                    title={t('tool.cancel')}
                    aria-label={t('tool.cancel')}
                    onClick={() => cancelEdit(layout)}
                  >
                    <Icon name="close" size={12} />
                  </button>
                </div>
              ) : (
                <div
                  className="drawing-sheets__confirm"
                  onKeyDown={event => {
                    if (event.key === 'Escape') {
                      event.preventDefault();
                      cancelEdit(layout);
                    }
                  }}
                >
                  <span className="concept-panel__hint">{t('drawing.sheets.delete_hint')}</span>
                  <button
                    type="button"
                    className="drawing-sheets__action"
                    title={`${t('drawing.sheets.delete')} ${sheetLabel}`}
                    aria-label={`${t('drawing.sheets.delete')} ${sheetLabel}`}
                    onClick={() => void commitDelete(layout)}
                  >
                    <Icon name="check" size={12} />
                  </button>
                  <button
                    type="button"
                    className="drawing-sheets__action"
                    title={t('tool.cancel')}
                    aria-label={t('tool.cancel')}
                    onClick={() => cancelEdit(layout)}
                  >
                    <Icon name="close" size={12} />
                  </button>
                </div>
              )}
            </li>
          );
        })}
      </ul>
      {layouts.length === 0 ? (
        <p className="concept-panel__hint">{t('drawing.sheets.empty')}</p>
      ) : null}
      <p className="concept-panel__hint">{t('drawing.sheets.hint')}</p>
    </div>
  );
}
