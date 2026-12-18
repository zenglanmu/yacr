// AutoCAD 2024 Purge dialog (bare `PURGE`).
//
// The layout follows the official 2024 dialog: two view tabs (Purgeable Items /
// Find Non-Purgeable Items), the `Named Items Not Used` tree on the left, the
// Preview / Options / Purge Unnamed Objects column on the right, and the
// Purge Checked Items / Purge All / Close / Help footer. The second view is an
// explicit disabled placeholder: this host has no read-only in-use query.
//
// Only four categories have a host purge path in this build (Blocks, Layers,
// Linetypes, Text styles). Checking them builds the exact per-category
// `PURGE BLOCK|LAYER|LINETYPE|STYLE` lines through the shared command funnel;
// bare `PURGE` is never submitted (it is the local dialog selector). The host
// remains the authority for what is unused and for every refusal, and its answer
// stays on the command line / banner — the dialog only reports what it submitted.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import {
  PURGE_MODELED_KINDS,
  PURGE_OPTIONS_ROWS,
  PURGE_TABS,
  PURGE_TYPE_ROWS,
  PURGE_UNNAMED_ROWS,
  purgeAllAllowed,
  purgeAllCommands,
  purgeCheckedAllowed,
  purgeCheckedCommands,
  purgeRootCheckState,
} from '../commands/purge-dialog.ts';
import type { PurgeKind, PurgeTabId } from '../commands/purge-dialog.ts';
import './purge-dialog.css';

export interface PurgeDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function PurgeDialog({ onClose }: PurgeDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const firstTabRef = useRef<HTMLButtonElement | null>(null);
  const rootCheckRef = useRef<HTMLInputElement | null>(null);
  const [view, setView] = useState<PurgeTabId>('purgeable');
  const [checked, setChecked] = useState<Set<PurgeKind>>(() => new Set(PURGE_MODELED_KINDS));
  const [busy, setBusy] = useState(false);
  const [submitted, setSubmitted] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  // Modal mechanics shared with the other dialogs: initial focus on the first
  // tab, a Tab trap, Escape to close and focus restored to the opener.
  useConfirmDialogFocus({ dialog: dialogRef, initial: firstTabRef }, onClose);

  const documentOpen = shell.documentOpen;
  const rootState = useMemo(() => purgeRootCheckState(checked), [checked]);

  useEffect(() => {
    if (rootCheckRef.current) rootCheckRef.current.indeterminate = rootState === 'partial';
  }, [rootState]);

  const canChecked = view === 'purgeable' && purgeCheckedAllowed(checked, documentOpen, busy);
  const canAll = view === 'purgeable' && purgeAllAllowed(documentOpen, busy);
  const checkedTitle = !documentOpen
    ? t('purge.no_document')
    : checked.size === 0
      ? t('purge.checked_none')
      : undefined;
  const allTitle = documentOpen ? undefined : t('purge.no_document');

  function selectTab(id: PurgeTabId) {
    setView(id);
    setSubmitted(null);
    setError(null);
  }

  function onTabKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, current: PurgeTabId) {
    if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
    const index = PURGE_TABS.findIndex(tab => tab.id === current);
    if (index < 0) return;
    let nextIndex = index;
    if (event.key === 'ArrowRight') nextIndex = (index + 1) % PURGE_TABS.length;
    else if (event.key === 'ArrowLeft') nextIndex = (index - 1 + PURGE_TABS.length) % PURGE_TABS.length;
    else if (event.key === 'Home') nextIndex = 0;
    else nextIndex = PURGE_TABS.length - 1;
    const target = PURGE_TABS[nextIndex];
    if (!target) return;
    event.preventDefault();
    selectTab(target.id);
    document.getElementById(`purge-tab-${target.id}`)?.focus({ preventScroll: true });
  }

  function toggleKind(kind: PurgeKind) {
    setChecked(previous => {
      const next = new Set(previous);
      if (next.has(kind)) next.delete(kind);
      else next.add(kind);
      return next;
    });
    setSubmitted(null);
    setError(null);
  }

  function toggleAll(select: boolean) {
    setChecked(select ? new Set(PURGE_MODELED_KINDS) : new Set<PurgeKind>());
    setSubmitted(null);
    setError(null);
  }

  async function submitLines(lines: readonly string[]): Promise<void> {
    if (busy || !documentOpen || lines.length === 0) return;
    setBusy(true);
    setError(null);
    setSubmitted(null);
    const done: string[] = [];
    try {
      for (const line of lines) {
        await shell.submitCommand(line);
        done.push(line);
      }
      setSubmitted(done.join(', '));
    } catch (reason) {
      if (done.length > 0) setSubmitted(done.join(', '));
      setError(t('purge.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  return createPortal(
    <div
      className="purge-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="purge-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="purge-dialog-heading"
        tabIndex={-1}
      >
        <header className="purge-dialog__head">
          <h2 id="purge-dialog-heading">
            <Icon name="trash" size={15} />
            {t('purge.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('purge.close')} onClick={onClose} />
        </header>
        <div className="purge-dialog__body">
          <div className="purge-dialog__tabs" role="tablist" aria-label={t('purge.tabs_label')}>
            {PURGE_TABS.map((tab, index) => (
              <button
                key={tab.id}
                id={`purge-tab-${tab.id}`}
                type="button"
                role="tab"
                aria-selected={view === tab.id}
                aria-controls={`purge-panel-${tab.id}`}
                tabIndex={view === tab.id ? 0 : -1}
                className={[
                  'purge-dialog__tab',
                  view === tab.id ? 'is-selected' : '',
                ].filter(Boolean).join(' ')}
                ref={index === 0 ? firstTabRef : undefined}
                onClick={() => selectTab(tab.id)}
                onKeyDown={event => onTabKeyDown(event, tab.id)}
              >
                {t(tab.labelKey)}
              </button>
            ))}
          </div>

          <div className="purge-dialog__panels">
            <div
              id="purge-panel-purgeable"
              className="purge-dialog__split"
              role="tabpanel"
              aria-labelledby="purge-tab-purgeable"
              hidden={view !== 'purgeable'}
            >
              <div className="purge-dialog__pane">
                <div className="purge-dialog__pane-head">
                  <span>{t('purge.tree.named_not_used')}</span>
                </div>
                <div className="purge-dialog__tree" role="tree" aria-label={t('purge.tree.named_not_used')}>
                  <div className="purge-dialog__tree-row is-root" role="treeitem" aria-level={1}>
                    <span className="purge-dialog__twisty" aria-hidden="true">
                      <Icon name="chevronDown" size={10} />
                    </span>
                    <label className="purge-dialog__check">
                      <input
                        ref={rootCheckRef}
                        type="checkbox"
                        checked={rootState === 'all'}
                        disabled={busy}
                        aria-checked={rootState === 'partial' ? 'mixed' : rootState === 'all'}
                        aria-label={t('purge.tree.all_items')}
                        onChange={() => toggleAll(rootState !== 'all')}
                      />
                      <span className="purge-dialog__row-label">{t('purge.tree.all_items')}</span>
                    </label>
                  </div>
                  {PURGE_TYPE_ROWS.map(row => (
                    <div
                      key={row.key}
                      className={[
                        'purge-dialog__tree-row is-type',
                        row.kind === null ? 'is-unmodeled' : '',
                      ].filter(Boolean).join(' ')}
                      role="treeitem"
                      aria-level={2}
                      aria-disabled={row.kind === null ? 'true' : undefined}
                      title={row.kind === null ? t('purge.type.unmodeled_hint') : undefined}
                    >
                      <span className="purge-dialog__twisty" aria-hidden="true">
                        <Icon name="chevronRight" size={10} />
                      </span>
                      {row.kind === null ? (
                        <label className="purge-dialog__check">
                          <input type="checkbox" disabled aria-label={t(row.labelKey)} />
                          <span className="purge-dialog__row-label">{t(row.labelKey)}</span>
                        </label>
                      ) : (
                        <label
                          className="purge-dialog__check"
                          title={t('purge.type.command_hint', { kind: row.kind })}
                        >
                          <input
                            type="checkbox"
                            checked={checked.has(row.kind)}
                            disabled={busy}
                            aria-label={t(row.labelKey)}
                            onChange={() => toggleKind(row.kind as PurgeKind)}
                          />
                          <span className="purge-dialog__row-label">{t(row.labelKey)}</span>
                        </label>
                      )}
                      {row.kind === null ? (
                        <span className="purge-dialog__tag">{t('purge.unmodeled')}</span>
                      ) : null}
                    </div>
                  ))}
                </div>
                <p className="purge-dialog__tree-hint">{t('purge.tree.hint')}</p>
              </div>

              <div className="purge-dialog__side">
                <section className="purge-dialog__group" aria-labelledby="purge-preview-heading">
                  <h3 id="purge-preview-heading" className="purge-dialog__group-title">
                    {t('purge.preview.title')}
                  </h3>
                  <p className="purge-dialog__placeholder">{t('purge.preview.placeholder')}</p>
                </section>
                <section className="purge-dialog__group" aria-labelledby="purge-options-heading">
                  <h3 id="purge-options-heading" className="purge-dialog__group-title">
                    {t('purge.options.title')}
                  </h3>
                  {PURGE_OPTIONS_ROWS.map(row => (
                    <label
                      key={row.key}
                      className="purge-dialog__pending-row"
                      htmlFor={`purge-option-${row.key}`}
                      title={t('purge.options.pending')}
                    >
                      <input
                        id={`purge-option-${row.key}`}
                        type="checkbox"
                        disabled
                        aria-describedby="purge-options-pending"
                      />
                      <span>{t(row.labelKey)}</span>
                    </label>
                  ))}
                  <p id="purge-options-pending" className="purge-dialog__pending">
                    {t('purge.options.pending')}
                  </p>
                </section>
                <section className="purge-dialog__group" aria-labelledby="purge-unnamed-heading">
                  <h3 id="purge-unnamed-heading" className="purge-dialog__group-title">
                    {t('purge.unnamed.title')}
                  </h3>
                  {PURGE_UNNAMED_ROWS.map(row => (
                    <label
                      key={row.key}
                      className="purge-dialog__pending-row"
                      htmlFor={`purge-unnamed-${row.key}`}
                      title={t('purge.unnamed.pending')}
                    >
                      <input
                        id={`purge-unnamed-${row.key}`}
                        type="checkbox"
                        disabled
                        aria-describedby="purge-unnamed-pending"
                      />
                      <span>{t(row.labelKey)}</span>
                    </label>
                  ))}
                  <p id="purge-unnamed-pending" className="purge-dialog__pending">
                    {t('purge.unnamed.pending')}
                  </p>
                </section>
              </div>
            </div>

            <div
              id="purge-panel-nonPurgeable"
              className="purge-dialog__split"
              role="tabpanel"
              aria-labelledby="purge-tab-nonPurgeable"
              hidden={view !== 'nonPurgeable'}
            >
              <div className="purge-dialog__pane">
                <div className="purge-dialog__pane-head">
                  <span>{t('purge.tree.named_in_use')}</span>
                </div>
                <div
                  className="purge-dialog__tree is-disabled"
                  role="tree"
                  aria-label={t('purge.tree.named_in_use')}
                  aria-disabled="true"
                >
                  <div className="purge-dialog__tree-row is-root is-unmodeled" role="treeitem" aria-level={1}>
                    <span className="purge-dialog__twisty" aria-hidden="true">
                      <Icon name="chevronRight" size={10} />
                    </span>
                    <label className="purge-dialog__check">
                      <input type="checkbox" disabled aria-label={t('purge.tree.all_items')} />
                      <span className="purge-dialog__row-label">{t('purge.tree.all_items')}</span>
                    </label>
                  </div>
                </div>
                <p className="purge-dialog__pending" role="note">
                  {t('purge.nonpurgeable.pending')}
                </p>
              </div>

              <div className="purge-dialog__side">
                <section className="purge-dialog__group" aria-labelledby="purge-non-preview-heading">
                  <h3 id="purge-non-preview-heading" className="purge-dialog__group-title">
                    {t('purge.preview.title')}
                  </h3>
                  <p className="purge-dialog__placeholder">{t('purge.preview.placeholder')}</p>
                </section>
                <section className="purge-dialog__group" aria-labelledby="purge-reasons-heading">
                  <h3 id="purge-reasons-heading" className="purge-dialog__group-title">
                    {t('purge.nonpurgeable.reasons')}
                  </h3>
                  <p className="purge-dialog__placeholder">{t('purge.nonpurgeable.reasons_pending')}</p>
                </section>
                <section className="purge-dialog__group" aria-labelledby="purge-details-heading">
                  <h3 id="purge-details-heading" className="purge-dialog__group-title">
                    {t('purge.nonpurgeable.details')}
                  </h3>
                  <div className="purge-dialog__details" aria-disabled="true">
                    <span>{t('purge.nonpurgeable.named_item')}</span>
                    <span>{t('purge.nonpurgeable.size')}</span>
                    <span>{t('purge.nonpurgeable.usage_count')}</span>
                  </div>
                  <Button
                    size="xs"
                    disabled
                    title={t('purge.nonpurgeable.pending')}
                    aria-describedby="purge-details-pending"
                  >
                    {t('purge.nonpurgeable.select_objects')}
                  </Button>
                  <p id="purge-details-pending" className="purge-dialog__pending">
                    {t('purge.nonpurgeable.pending')}
                  </p>
                </section>
              </div>
            </div>
          </div>

          <div className="purge-dialog__messages">
            {documentOpen ? null : (
              <p className="purge-dialog__notice" role="status">{t('purge.no_document')}</p>
            )}
            {submitted !== null ? (
              <div className="purge-dialog__submitted" role="status">
                <p>{t('purge.submitted', { commands: submitted })}</p>
                <p className="purge-dialog__submitted-hint">{t('purge.submitted_hint')}</p>
              </div>
            ) : null}
            {error !== null ? <p className="purge-dialog__error" role="alert">{error}</p> : null}
          </div>
        </div>
        <footer className="purge-dialog__footer">
          <Button
            size="xs"
            variant="solid"
            icon="check"
            iconSize={13}
            disabled={!canChecked}
            title={checkedTitle}
            aria-busy={busy || undefined}
            onClick={() => { void submitLines(purgeCheckedCommands(checked)); }}
          >
            {t('purge.checked')}
          </Button>
          <Button
            size="xs"
            disabled={!canAll}
            title={allTitle}
            onClick={() => { void submitLines(purgeAllCommands()); }}
          >
            {t('purge.all')}
          </Button>
          <span className="purge-dialog__spacer" />
          <Button onClick={onClose}>{t('purge.close')}</Button>
          <Button disabled title={t('purge.help_pending')}>{t('purge.help')}</Button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
