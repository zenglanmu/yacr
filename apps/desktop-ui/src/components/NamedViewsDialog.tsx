// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// View Manager (the bare VIEW command dialog).
//
// The layout follows the reference View Manager: a `Current View:` line, a
// `Views` tree (Current / Model Views / Layout Views / Preset Views), the
// View/Value property list (General, Animation, View, Clipping), the action
// column (Set Current / New... / Update Layers / Edit Boundaries... / Delete)
// and the OK / Cancel / Apply / Help footer.
//
// Real host paths: the tree and property panel read `cad_status.views[]`
// (`tables/views.json`) plus the active drawing space. Set Current sends
// `VIEW RESTORE "<name>"`, Delete sends `VIEW DELETE "<name>"` after an inline
// confirmation, and saving goes through New... -> New View / Shot Properties OK
// (`VIEW SAVE "<name>"`). Every action waits for the host's fresh status/answer:
// success refreshes the list and shows a notice, failure shows the host's own
// words and leaves the selection untouched. A saved row's stored camera
// (eye/target, projection, perspective FOV) is projected read-only by the host;
// fields absent from the saved-view model stay disabled with a short reason.
// The stored work plane and view range stay in `cad_status` and are not shown
// in this manager. Update Layers and Edit Boundaries... have no stored layer
// snapshot/boundary and stay disabled pending; Apply has no editable property
// changes to apply and Help is pending. Named view commands apply immediately;
// OK and Cancel both close the manager.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import type { Translator } from '../i18n.ts';
import { activeSpaceOf, viewsOf } from '../cad/cad-status.ts';
import {
  NAMED_VIEW_PROPERTY_GROUPS,
  NEW_VIEW_TABS,
  namedViewActionDisabledReason,
  namedViewActions,
  namedViewCurrentValueKey,
  namedViewNameErrorKey,
  namedViewPendingKey,
  namedViewPropertyValue,
  namedViewSelected,
  namedViewSelectionIs,
  namedViewSuccessKey,
  namedViewTree,
  newViewTabStep,
} from '../cad/named-views.ts';
import type {
  NamedViewActionFailure,
  NamedViewActionId,
  NamedViewPropertyValue,
  NamedViewSelection,
  NewViewTabId,
} from '../cad/named-views.ts';
import { useNamedViewActionController } from '../cad/use-named-view-actions.ts';
import type { NamedViewActionController } from '../cad/use-named-view-actions.ts';
import './named-views.css';

export interface NamedViewsDialogProps {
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

/** The failure sentence: a host refusal verbatim, or a local catalog key. */
function failureText(failure: NamedViewActionFailure | null, t: Translator): string | null {
  if (failure === null) return null;
  if (failure.kind === 'host') {
    return t('named_views.error.failed', { reason: failure.detail });
  }
  return t(failure.key, { ...failure.params });
}

/** Render one resolved property value; pending rows name the exact missing reason. */
function propertyValueText(
  value: NamedViewPropertyValue,
  t: (key: string) => string,
): React.ReactNode {
  if (value.kind === 'text') return value.text;
  if (value.kind === 'key') return t(value.key);
  const key = namedViewPendingKey(value.reason);
  return (
    <span className="named-views__pending-value" title={t(key)}>
      {t(key)}
    </span>
  );
}

function trapTabKey(event: KeyboardEvent, node: HTMLElement | null): void {
  if (node === null) return;
  const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
    .filter(element => element.getClientRects().length > 0);
  const first = focusable[0];
  if (first === undefined) {
    event.preventDefault();
    node.focus();
    return;
  }
  const last = focusable[focusable.length - 1] ?? first;
  const activeElement = document.activeElement;
  const inside = activeElement !== null && node.contains(activeElement);
  if (event.shiftKey && (!inside || activeElement === first)) {
    event.preventDefault();
    last.focus({ preventScroll: true });
  } else if (!event.shiftKey && (!inside || activeElement === last)) {
    event.preventDefault();
    first.focus({ preventScroll: true });
  }
}

function restoreFocus(target: HTMLElement | null): void {
  if (target === null || !document.contains(target)) return;
  try {
    target.focus({ preventScroll: true });
  } catch {
    // The opener may have unmounted with its owner.
  }
}

export function NamedViewsDialog({ onClose }: NamedViewsDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const views = viewsOf(shell.status);
  const activeSpace = activeSpaceOf(shell.status);
  const loading = shell.status?.loading === true;
  const hasDocument = Boolean(shell.status?.documentLabel) && !loading;
  const controller = useNamedViewActionController();
  const [selection, setSelection] = useState<NamedViewSelection>({ kind: 'current' });
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);
  const [newOpen, setNewOpen] = useState(false);
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const currentRowRef = useRef<HTMLButtonElement | null>(null);

  const busy = controller.busy;
  const outcome = controller.outcome;
  const tree = namedViewTree(views);
  const selectedView = namedViewSelected(views, selection);
  const actions = namedViewActions({ selection, hasDocument, busy });
  const actionInput = { selection, hasDocument, busy, loading };
  const failure = outcome !== null && outcome.phase === 'failed' ? outcome.failure : null;
  const errorText = failureText(failure, t);
  const notice = outcome !== null && outcome.phase === 'succeeded'
    ? t(namedViewSuccessKey(outcome.action), { name: outcome.targetName })
    : null;

  // Success side effects only: drop the deleted selection back to Current.
  // A failure never touches it.
  const outcomeId = outcome?.id ?? 0;
  useEffect(() => {
    if (outcome === null || outcome.phase !== 'succeeded') return;
    if (outcome.action === 'delete' && selection.kind === 'view'
      && selection.name === outcome.targetName) {
      setSelection({ kind: 'current' });
    }
  }, [outcomeId]);

  useEffect(() => {
    if (selection.kind === 'view' && !views.some(view => view.name === selection.name)) {
      setSelection({ kind: 'current' });
    }
  }, [views, selection]);

  useEffect(() => {
    if (confirmDelete !== null && !views.some(view => view.name === confirmDelete)) {
      setConfirmDelete(null);
    }
  }, [views, confirmDelete]);

  // Initial focus on the current tree row, restored to the opener on close.
  useEffect(() => {
    const previous = document.activeElement;
    const restore = previous instanceof HTMLElement ? previous : null;
    currentRowRef.current?.focus?.({ preventScroll: true });
    return () => restoreFocus(restore);
  }, []);

  // Modal keyboard mechanics: Escape closes the manager and Tab stays inside.
  // While the nested New View / Shot Properties dialog is open it owns both.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (newOpen) return;
      if (event.key === 'Escape') {
        if (event.defaultPrevented) return;
        event.preventDefault();
        event.stopPropagation();
        if (busy) return;
        onClose();
        return;
      }
      if (event.key === 'Tab') trapTabKey(event, dialogRef.current);
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [newOpen, onClose, busy]);

  function actionReason(action: NamedViewActionId): string | undefined {
    const key = namedViewActionDisabledReason(action, actionInput);
    return key === null ? undefined : t(key);
  }

  function restoreSelected(): void {
    const view = selectedView;
    if (view === null || busy || !hasDocument) return;
    controller.clearOutcome();
    controller.submit('restore', view.name);
  }

  function deleteSelected(): void {
    if (confirmDelete === null || busy) return;
    const target = confirmDelete;
    setConfirmDelete(null);
    controller.clearOutcome();
    controller.submit('delete', target);
  }

  function selectRow(next: NamedViewSelection): void {
    setSelection(next);
    setConfirmDelete(null);
    controller.clearOutcome();
  }

  function requestDelete(): void {
    if (selection.kind !== 'view' || !actions.delete) return;
    controller.clearOutcome();
    setConfirmDelete(selection.name);
  }

  function requestClose(): void {
    if (busy) return;
    onClose();
  }

  return createPortal(
    <>
      <div
        className="named-views__backdrop"
        onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
      >
        <div
          ref={dialogRef}
          className="named-views"
          role="dialog"
          aria-modal="true"
          aria-labelledby="named-views-title"
          aria-busy={busy || undefined}
          aria-hidden={newOpen || undefined}
          tabIndex={-1}
          data-testid="named-views"
        >
          <header className="named-views__head">
            <h2 id="named-views-title"><Icon name="view" size={15} />{t('named_views.title')}</h2>
            <IconButton
              icon="close"
              size="xs"
              label={t('dialog.options.close')}
              title={busy ? t('named_views.pending.busy') : t('dialog.options.close')}
              disabled={busy}
              onClick={requestClose}
            />
          </header>
          <div className="named-views__form">
            <div className="named-views__body">
              <p className="named-views__current-line">
                <span className="named-views__current-label">{t('named_views.current_view_label')}</span>
                <span className="named-views__current-value" data-testid="named-views-current-view">
                  {t(namedViewCurrentValueKey(activeSpace))}
                </span>
              </p>
              {!hasDocument ? (
                <p className="named-views__pending-note" data-pending="true">
                  {t(loading ? 'field.loading' : 'named_views.no_document')}
                </p>
              ) : null}
              <div className="named-views__top">
                <fieldset className="named-views__views">
                  <legend>{t(tree.labelKey)}</legend>
                  <div className="named-views__tree" role="tree" aria-label={t(tree.labelKey)}>
                    <button
                      type="button"
                      ref={currentRowRef}
                      role="treeitem"
                      aria-selected={selection.kind === 'current'}
                      className={[
                        'named-views__node',
                        selection.kind === 'current' ? 'is-selected' : '',
                      ].filter(Boolean).join(' ')}
                      data-testid="named-views-current"
                      onClick={() => selectRow({ kind: 'current' })}
                    >
                      <Icon name="view" size={12} />
                      <span className="named-views__node-label">{t(tree.currentLabelKey)}</span>
                    </button>
                    {tree.groups.map(group => (
                      <div key={group.id} className="named-views__group" role="group" aria-label={t(group.labelKey)}>
                        <div className="named-views__group-head" data-tree-group={group.id}>
                          <Icon name={group.pending ? 'info' : 'chevronDown'} size={10} />
                          <span>{t(group.labelKey)}</span>
                        </div>
                        {group.views.map(view => (
                          <button
                            key={view.name}
                            type="button"
                            role="treeitem"
                            aria-selected={namedViewSelectionIs(selection, view.name)}
                            className={[
                              'named-views__node',
                              'is-child',
                              namedViewSelectionIs(selection, view.name) ? 'is-selected' : '',
                            ].filter(Boolean).join(' ')}
                            data-view-name={view.name}
                            onClick={() => selectRow({ kind: 'view', name: view.name })}
                          >
                            <span className="named-views__node-label" title={view.name}>{view.name}</span>
                          </button>
                        ))}
                        {group.pending ? (
                          <p className="named-views__tree-note" data-pending="true">
                            {t('named_views.tree.preset_pending')}
                          </p>
                        ) : null}
                        {!group.pending && group.views.length === 0 ? (
                          <p className="named-views__tree-note">{t('named_views.tree.empty')}</p>
                        ) : null}
                      </div>
                    ))}
                  </div>
                </fieldset>

                <div className="named-views__props">
                  <table className="named-views__table" aria-label={t('named_views.props_label')}>
                    <thead>
                      <tr>
                        <th scope="col">{t('named_views.column.view')}</th>
                        <th scope="col">{t('named_views.column.value')}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {NAMED_VIEW_PROPERTY_GROUPS.map(group => (
                        <React.Fragment key={group.id}>
                          <tr className="named-views__group-row" data-property-group={group.id}>
                            <th scope="colgroup" colSpan={2}>{t(group.labelKey)}</th>
                          </tr>
                          {group.rows.map(row => {
                            const value = namedViewPropertyValue(row, selection, selectedView, activeSpace);
                            const pending = value.kind === 'pending';
                            return (
                              <tr
                                key={row.key}
                                className={pending ? 'is-pending' : ''}
                                data-property={row.key}
                                data-pending={pending ? 'true' : undefined}
                                aria-disabled={pending ? true : undefined}
                              >
                                <th scope="row">{t(row.labelKey)}</th>
                                <td>{propertyValueText(value, t)}</td>
                              </tr>
                            );
                          })}
                        </React.Fragment>
                      ))}
                    </tbody>
                  </table>
                </div>

                <div className="named-views__actions">
                  <Button
                    size="xs"
                    icon="check"
                    iconSize={13}
                    disabled={!actions.setCurrent}
                    title={actionReason('setCurrent')}
                    onClick={restoreSelected}
                  >
                    {t('named_views.set_current')}
                  </Button>
                  <Button
                    size="xs"
                    icon="new"
                    iconSize={13}
                    disabled={!actions.newView}
                    title={actionReason('newView')}
                    onClick={() => {
                      controller.clearOutcome();
                      setNewOpen(true);
                    }}
                  >
                    {t('named_views.new')}
                  </Button>
                  <Button
                    size="xs"
                    disabled
                    data-pending="true"
                    title={t('named_views.pending.update_layers')}
                    aria-describedby="named-views-update-layers-pending"
                  >
                    {t('named_views.update_layers')}
                  </Button>
                  <Button
                    size="xs"
                    disabled
                    data-pending="true"
                    title={t('named_views.pending.edit_boundaries')}
                    aria-describedby="named-views-edit-boundaries-pending"
                  >
                    {t('named_views.edit_boundaries')}
                  </Button>
                  <Button
                    size="xs"
                    icon="trash"
                    iconSize={13}
                    disabled={!actions.delete}
                    title={actionReason('delete')}
                    onClick={requestDelete}
                  >
                    {t('named_views.delete')}
                  </Button>
                  <span id="named-views-update-layers-pending" className="sr-only">
                    {t('named_views.pending.update_layers')}
                  </span>
                  <span id="named-views-edit-boundaries-pending" className="sr-only">
                    {t('named_views.pending.edit_boundaries')}
                  </span>
                </div>
              </div>
              {confirmDelete !== null ? (
                <div className="named-views__confirm" role="alert">
                  <span>{t('named_views.delete_confirm', { name: confirmDelete })}</span>
                  <Button
                    size="xs"
                    variant="solid"
                    icon="trash"
                    iconSize={13}
                    disabled={busy}
                    title={busy ? t('named_views.pending.busy') : undefined}
                    onClick={deleteSelected}
                  >
                    {t('named_views.delete')}
                  </Button>
                  <Button
                    size="xs"
                    disabled={busy}
                    title={busy ? t('named_views.pending.busy') : undefined}
                    onClick={() => setConfirmDelete(null)}
                  >
                    {t('dialog.options.cancel')}
                  </Button>
                </div>
              ) : null}
              {errorText !== null ? (
                <p className="named-views__error" role="alert">{errorText}</p>
              ) : null}
              {notice !== null ? (
                <p className="named-views__notice" role="status">{notice}</p>
              ) : null}
            </div>
            <footer className="named-views__footer">
              <span className="named-views__spacer" />
              <Button
                variant="solid"
                disabled={busy}
                title={busy ? t('named_views.pending.busy') : undefined}
                onClick={requestClose}
              >
                {t('dialog.options.ok')}
              </Button>
              <Button
                disabled={busy}
                title={busy ? t('named_views.pending.busy') : undefined}
                onClick={requestClose}
              >
                {t('dialog.options.cancel')}
              </Button>
              <Button
                disabled
                data-pending="true"
                title={t('named_views.pending.apply')}
                aria-describedby="named-views-apply-pending"
              >
                {t('dialog.options.apply')}
              </Button>
              <Button
                disabled
                data-pending="true"
                title={t('named_views.pending.help')}
                aria-describedby="named-views-help-pending"
              >
                {t('dialog.options.help')}
              </Button>
              <span id="named-views-apply-pending" className="sr-only">
                {t('named_views.pending.apply')}
              </span>
              <span id="named-views-help-pending" className="sr-only">
                {t('named_views.pending.help')}
              </span>
            </footer>
          </div>
        </div>
      </div>
      {newOpen ? <NewViewDialog controller={controller} onClose={() => setNewOpen(false)} /> : null}
    </>,
    document.body,
  );
}

export interface NewViewDialogProps {
  readonly onClose: () => void;
  readonly controller: NamedViewActionController;
}

/**
 * The New View / Shot Properties shell. The host has no create-view model for
 * the category/type/boundary/property/shot settings: those controls stay
 * disabled placeholders. The View name is editable and OK saves the current
 * display under that name through `VIEW SAVE "<name>"`, waiting for the host's
 * answer: failure shows the host's own words, success closes the shell and the
 * manager list refreshes from `cad_status.views[]`. Cancel closes the shell;
 * Help is disabled with a pending reason.
 */
export function NewViewDialog({ onClose, controller }: NewViewDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const [name, setName] = useState('');
  const [tab, setTab] = useState<NewViewTabId>('view');
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const nameRef = useRef<HTMLInputElement | null>(null);
  const loading = shell.status?.loading === true;
  const hasDocument = Boolean(shell.status?.documentLabel) && !loading;
  const busy = controller.busy;
  const nameErrorKey = namedViewNameErrorKey(name);
  const outcome = controller.outcome;
  const outcomeId = outcome?.id ?? 0;

  // Initial focus on View name, restored to the opener (New...) on close.
  useEffect(() => {
    const previous = document.activeElement;
    const restore = previous instanceof HTMLElement ? previous : null;
    nameRef.current?.focus?.({ preventScroll: true });
    return () => restoreFocus(restore);
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Escape') {
        if (event.defaultPrevented) return;
        event.preventDefault();
        event.stopPropagation();
        if (busy) return;
        onClose();
        return;
      }
      if (event.key === 'Tab') trapTabKey(event, dialogRef.current);
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [busy, onClose]);

  useEffect(() => {
    if (outcome !== null && outcome.phase === 'succeeded' && outcome.action === 'save') {
      onClose();
    }
  }, [outcomeId]);

  function onTabKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, current: NewViewTabId): void {
    const next = newViewTabStep(current, event.key);
    if (next === null) return;
    event.preventDefault();
    setTab(next);
    document.getElementById(`new-view-tab-${next}`)?.focus({ preventScroll: true });
  }

  function submitNew(): void {
    if (busy || !hasDocument || nameErrorKey !== null) return;
    controller.clearOutcome();
    controller.submit('save', name);
  }

  function requestClose(): void {
    if (busy) return;
    onClose();
  }

  const failure = outcome !== null && outcome.phase === 'failed' ? outcome.failure : null;
  const errorText = failureText(failure, t);
  const okDisabledReason = !hasDocument
    ? t(loading ? 'field.loading' : 'named_views.no_document')
    : busy
      ? t('named_views.pending.busy')
      : nameErrorKey === null ? undefined : t(nameErrorKey);

  return createPortal(
    <div
      className="named-views__new-backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
    >
      <div
        ref={dialogRef}
        className="named-views__new"
        role="dialog"
        aria-modal="true"
        aria-labelledby="new-view-title"
        aria-busy={busy || undefined}
        tabIndex={-1}
        data-testid="new-view-dialog"
      >
        <header className="named-views__head">
          <h2 id="new-view-title"><Icon name="view" size={15} />{t('new_view.title')}</h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('dialog.options.cancel')}
            title={busy ? t('named_views.pending.busy') : t('dialog.options.cancel')}
            disabled={busy}
            onClick={requestClose}
          />
        </header>
        <div className="named-views__new-body">
          <p id="new-view-pending" className="named-views__pending-note" data-pending="true">
            {t('new_view.pending')}
          </p>
          {!hasDocument ? (
            <p className="named-views__pending-note" data-pending="true">
              {t(loading ? 'field.loading' : 'named_views.no_document')}
            </p>
          ) : null}
          <label className="named-views__new-field" htmlFor="new-view-name">
            <span>{t('new_view.name_label')}</span>
            <input
              id="new-view-name"
              ref={nameRef}
              type="text"
              value={name}
              autoComplete="off"
              spellCheck={false}
              disabled={busy}
              aria-invalid={(name.length > 0 && nameErrorKey !== null) || undefined}
              aria-describedby={
                name.length > 0 && nameErrorKey !== null
                  ? 'new-view-name-note new-view-name-error'
                  : 'new-view-name-note'
              }
              onChange={event => {
                setName(event.target.value);
                controller.clearOutcome();
              }}
            />
          </label>
          <p id="new-view-name-note" className="named-views__field-note">{t('new_view.name_note')}</p>
          {name.length > 0 && nameErrorKey !== null ? (
            <p id="new-view-name-error" className="named-views__error" role="alert">{t(nameErrorKey)}</p>
          ) : null}
          {errorText !== null ? (
            <p className="named-views__error" role="alert">{errorText}</p>
          ) : null}
          <label className="named-views__new-field" htmlFor="new-view-category">
            <span>{t('new_view.category_label')}</span>
            <select
              id="new-view-category"
              value="none"
              disabled
              data-pending="true"
              aria-describedby="new-view-pending"
              onChange={() => {}}
            >
              <option value="none">{t('new_view.category_none')}</option>
            </select>
          </label>
          <label className="named-views__new-field" htmlFor="new-view-type">
            <span>{t('new_view.type_label')}</span>
            <select
              id="new-view-type"
              value="still"
              disabled
              data-pending="true"
              aria-describedby="new-view-pending"
              onChange={() => {}}
            >
              <option value="still">{t('new_view.type_still')}</option>
            </select>
          </label>
          <fieldset className="named-views__boundary">
            <legend>{t('new_view.boundary')}</legend>
            <label className="named-views__radio">
              <input
                type="radio"
                name="new-view-boundary"
                checked
                disabled
                data-pending="true"
                aria-describedby="new-view-pending"
                onChange={() => {}}
              />
              <span>{t('new_view.boundary_current')}</span>
            </label>
            <div className="named-views__boundary-row">
              <label className="named-views__radio">
                <input
                  type="radio"
                  name="new-view-boundary"
                  checked={false}
                  disabled
                  data-pending="true"
                  aria-describedby="new-view-pending"
                  onChange={() => {}}
                />
                <span>{t('new_view.boundary_window')}</span>
              </label>
              <IconButton
                icon="select"
                size="xs"
                label={t('new_view.boundary_pick')}
                title={t('new_view.pending_control')}
                disabled
                data-pending="true"
                aria-describedby="new-view-pending"
              />
            </div>
          </fieldset>
          <div className="named-views__tabs" role="tablist" aria-label={t('new_view.tabs_label')}>
            {NEW_VIEW_TABS.map(item => (
              <button
                key={item.id}
                id={`new-view-tab-${item.id}`}
                type="button"
                role="tab"
                aria-selected={tab === item.id}
                aria-controls={`new-view-panel-${item.id}`}
                tabIndex={tab === item.id ? 0 : -1}
                className={['named-views__tab', tab === item.id ? 'is-selected' : ''].filter(Boolean).join(' ')}
                onClick={() => setTab(item.id)}
                onKeyDown={event => onTabKeyDown(event, item.id)}
              >
                {t(item.labelKey)}
              </button>
            ))}
          </div>
          <div
            id="new-view-panel-view"
            className="named-views__new-panel"
            role="tabpanel"
            aria-labelledby="new-view-tab-view"
            hidden={tab !== 'view'}
          >
            <p id="new-view-view-pending" className="named-views__pending-note" data-pending="true">
              {t('new_view.pending_control')}
            </p>
            <fieldset className="named-views__group-box">
              <legend>{t('new_view.settings')}</legend>
              <label className="named-views__check">
                <input
                  type="checkbox"
                  checked={false}
                  disabled
                  data-pending="true"
                  aria-describedby="new-view-view-pending"
                  onChange={() => {}}
                />
                <span>{t('new_view.save_layer_snapshot')}</span>
              </label>
              <label className="named-views__new-field" htmlFor="new-view-ucs">
                <span>{t('new_view.ucs_label')}</span>
                <select
                  id="new-view-ucs"
                  value="world"
                  disabled
                  data-pending="true"
                  aria-describedby="new-view-view-pending"
                  onChange={() => {}}
                >
                  <option value="world">{t('new_view.ucs_world')}</option>
                </select>
              </label>
              <label className="named-views__new-field" htmlFor="new-view-live-section">
                <span>{t('new_view.live_section_label')}</span>
                <select
                  id="new-view-live-section"
                  value="none"
                  disabled
                  data-pending="true"
                  aria-describedby="new-view-view-pending"
                  onChange={() => {}}
                >
                  <option value="none">{t('new_view.live_section_none')}</option>
                </select>
              </label>
              <label className="named-views__new-field" htmlFor="new-view-visual-style">
                <span>{t('new_view.visual_style_label')}</span>
                <select
                  id="new-view-visual-style"
                  value="current"
                  disabled
                  data-pending="true"
                  aria-describedby="new-view-view-pending"
                  onChange={() => {}}
                >
                  <option value="current">{t('new_view.visual_style_current')}</option>
                </select>
              </label>
            </fieldset>
            <fieldset className="named-views__group-box">
              <legend>{t('new_view.background')}</legend>
              <div className="named-views__background-row">
                <select
                  aria-label={t('new_view.background')}
                  value="default"
                  disabled
                  data-pending="true"
                  aria-describedby="new-view-view-pending"
                  onChange={() => {}}
                >
                  <option value="default">{t('new_view.background_default')}</option>
                </select>
                <div
                  className="named-views__background-preview"
                  role="img"
                  aria-label={t('new_view.background_preview')}
                  data-pending="true"
                />
                <IconButton
                  icon="more"
                  size="xs"
                  label={t('new_view.background_browse')}
                  title={t('new_view.pending_control')}
                  disabled
                  data-pending="true"
                  aria-describedby="new-view-view-pending"
                />
              </div>
              <label className="named-views__check">
                <input
                  type="checkbox"
                  checked={false}
                  disabled
                  data-pending="true"
                  aria-describedby="new-view-view-pending"
                  onChange={() => {}}
                />
                <span>{t('new_view.save_sun_properties')}</span>
              </label>
              <p className="named-views__override">{t('new_view.current_override')}</p>
            </fieldset>
          </div>
          <div
            id="new-view-panel-shot"
            className="named-views__new-panel"
            role="tabpanel"
            aria-labelledby="new-view-tab-shot"
            hidden={tab !== 'shot'}
          >
            <p className="named-views__pending-note" data-pending="true">
              {t('new_view.shot_pending')}
            </p>
          </div>
        </div>
        <footer className="named-views__footer">
          <span className="named-views__spacer" />
          <Button
            variant="solid"
            disabled={busy || !hasDocument || nameErrorKey !== null}
            title={okDisabledReason}
            onClick={submitNew}
          >
            {t('dialog.options.ok')}
          </Button>
          <Button
            disabled={busy}
            title={busy ? t('named_views.pending.busy') : undefined}
            onClick={requestClose}
          >
            {t('dialog.options.cancel')}
          </Button>
          <Button
            disabled
            data-pending="true"
            title={t('named_views.pending.help')}
            aria-describedby="new-view-help-pending"
          >
            {t('dialog.options.help')}
          </Button>
          <span id="new-view-help-pending" className="sr-only">{t('named_views.pending.help')}</span>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
