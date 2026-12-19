// Block Attribute Manager dialog (bare `BATTMAN`).
//
// The layout follows the reference manager: the `Block:` dropdown with the
// `Sync` button beside it, the `Tag`/`Prompt`/`Default`/`Modes` table, the
// right-hand `Move Up`/`Move Down`/`Edit...`/`Remove` column, the
// `Found in drawing/current space` counts and the
// `Settings...`/`Apply`/`OK`/`Cancel`/`Help` footer.
//
// Real: the dropdown lists the blocks the host reports (a definition with no
// stored name keeps its `block#<id>` identity), the table shows the real
// definition rows and their real `ATTDEF` flags as `Modes`, the counts are the
// host's own reference counts, `Sync` submits the typed `ATTSYNC <block>`, and a
// selected row's `Move Up`/`Move Down` submits the typed
// `BATTORDER <block> <tag>,<tag>,...` with the whole projected definition order.
// Both go through the one command funnel — the host's verdict (one transaction,
// or its named refusal) lands on the command line exactly like a typed line.
// Constant attributes keep their position: their Move Up/Move Down is disabled
// here and refused by the host.
//
// Pending (visible, disabled): `Select block` (a host-driven pick this chrome
// cannot request), `Edit...`/`Remove` (no modelled definition write), `Apply`
// (no modelled pending change), `Settings...` opens the Settings shell whose
// controls are all pending, and `Help`. No control ever pretends to rename or
// delete an attribute.
import React, { useCallback, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import {
  BLOCK_ATTRIBUTE_MANAGER_COLUMNS,
  attributeOrderMoveCommand,
  attributeSyncCommand,
  blockAttributeBlock,
  blockAttributeBlockOptions,
  blockAttributeModes,
  blockAttributeModel,
  duplicateAttributeTags,
} from '../cad/block-attribute-dialog.ts';
import type {
  AttributeCommandPlan,
  BlockAttributeMoveDirection,
} from '../cad/block-attribute-dialog.ts';
import { BlockAttributeSettingsDialog } from './BlockAttributeSettingsDialog.tsx';
import './block-attribute-dialogs.css';

export interface BlockAttributeManagerDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

/** The block the manager should start on: the selected `INSERT`'s block, else the first. */
function initialBlockId(status: CadStatus | null): string | null {
  const model = blockAttributeModel(status);
  const options = blockAttributeBlockOptions(model);
  const selectedBlockId = model.selectedInsert?.blockId ?? null;
  if (selectedBlockId !== null && options.some(option => option.blockId === selectedBlockId)) {
    return selectedBlockId;
  }
  return options[0]?.blockId ?? null;
}

export function BlockAttributeManagerDialog({ onClose }: BlockAttributeManagerDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const closeRef = useRef<HTMLButtonElement | null>(null);
  const [blockId, setBlockId] = useState<string | null>(() =>
    initialBlockId(shell.status as CadStatus | null));
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [selectedTag, setSelectedTag] = useState<string | null>(null);
  // The focus hook installs one keydown handler at mount, so its cancel callback
  // must read the live state through a ref: Escape closes the Settings layer
  // first and only then the manager itself.
  const settingsOpenRef = useRef(settingsOpen);
  useEffect(() => { settingsOpenRef.current = settingsOpen; }, [settingsOpen]);
  const cancel = useCallback(() => {
    if (settingsOpenRef.current) setSettingsOpen(false);
    else onClose();
  }, [onClose]);
  useConfirmDialogFocus({ dialog: dialogRef, initial: closeRef }, cancel);

  const model = blockAttributeModel(shell.status as CadStatus | null);
  const options = blockAttributeBlockOptions(model);
  // A live poll can drop the chosen block (document replaced, block purged):
  // fall back to the first real option instead of showing stale rows.
  const selectedId = blockId !== null && options.some(option => option.blockId === blockId)
    ? blockId
    : options[0]?.blockId ?? null;
  const active = blockAttributeBlock(model, selectedId);
  const definitions = active?.attributes ?? [];
  const duplicates = duplicateAttributeTags(definitions);
  const pendingTitle = t('block_attribute.pending.hint');
  const shellBusy = busy || shell.pending;
  const selectedIndex = selectedTag === null
    ? -1
    : definitions.findIndex(row => row.tag === selectedTag);
  const effectiveIndex = selectedIndex >= 0 ? selectedIndex : null;

  // A block switch or a fresh host projection can drop the selected tag; never
  // keep a selection that is no longer a real definition row.
  useEffect(() => { setSelectedTag(null); }, [selectedId]);
  useEffect(() => {
    if (selectedTag !== null && !definitions.some(row => row.tag === selectedTag)) {
      setSelectedTag(null);
    }
  }, [definitions, selectedTag]);

  const syncPlan = active === null ? null : attributeSyncCommand(active.name);
  const syncAdmitted = syncPlan?.kind === 'command' && shell.canCommand(syncPlan.command);

  function syncTitle(): string {
    if (active === null) return t('block_attribute.manager.empty.no_blocks');
    if (shellBusy) return t('linux.busy');
    if (syncPlan?.kind === 'refused') return t(syncPlan.reasonKey);
    if (syncPlan !== null && syncPlan.kind === 'command' && !syncAdmitted) {
      return t('block_attribute.error.not_admitted');
    }
    return t('block_attribute.manager.sync_hint');
  }

  async function sync(): Promise<void> {
    if (active === null || shellBusy || syncPlan === null) return;
    if (syncPlan.kind === 'refused') {
      setError(t(syncPlan.reasonKey));
      return;
    }
    if (!shell.canCommand(syncPlan.command)) {
      setError(t('block_attribute.error.not_admitted'));
      return;
    }
    setError(null);
    setBusy(true);
    try {
      // The one funnel: admission, the router and the command log. The host's
      // report is what says the sync happened; this dialog never claims it.
      await shell.submitCommand(syncPlan.command);
    } catch (reason) {
      setError(t('block_attribute.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  function movePlan(direction: BlockAttributeMoveDirection): AttributeCommandPlan | null {
    if (active === null) return null;
    return attributeOrderMoveCommand(active.name, definitions, effectiveIndex, direction);
  }

  const moveUpPlan = movePlan('up');
  const moveDownPlan = movePlan('down');

  function moveAdmitted(plan: AttributeCommandPlan | null): boolean {
    return plan !== null && plan.kind === 'command' && shell.canCommand(plan.command);
  }

  function moveTitle(plan: AttributeCommandPlan | null, hintKey: string): string {
    if (plan === null) return t('block_attribute.manager.empty.no_blocks');
    if (plan.kind === 'refused') return t(plan.reasonKey);
    if (!shell.canCommand(plan.command)) return t('block_attribute.error.not_admitted');
    if (shellBusy) return t('linux.busy');
    return t(hintKey);
  }

  async function move(plan: AttributeCommandPlan | null): Promise<void> {
    if (plan === null || shellBusy) return;
    if (plan.kind === 'refused') {
      setError(t(plan.reasonKey));
      return;
    }
    if (!shell.canCommand(plan.command)) {
      setError(t('block_attribute.error.not_admitted'));
      return;
    }
    setError(null);
    setBusy(true);
    try {
      // The one funnel; the host's BATTORDER rewrite (one transaction) and its
      // verdict are what the command line reports.
      await shell.submitCommand(plan.command);
    } catch (reason) {
      setError(t('block_attribute.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const emptyKey = !model.hasDocument
    ? 'block_attribute.empty.no_document'
    : model.report === null
      ? 'block_attribute.empty.no_report'
      : options.length === 0
        ? 'block_attribute.manager.empty.no_blocks'
        : null;

  return createPortal(
    <div
      className="block-attribute-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="block-attribute-dialog block-attribute-dialog--manager"
        role="dialog"
        aria-modal="true"
        aria-labelledby="block-attribute-manager-heading"
        data-testid="block-attribute-manager"
      >
        <div className="block-attribute-dialog__head">
          <h2 id="block-attribute-manager-heading">
            <Icon name="properties" size={13} />
            <span>{t('block_attribute.manager.title')}</span>
          </h2>
          <IconButton
            ref={closeRef}
            icon="close"
            size="xs"
            label={t('block_attribute.close')}
            onClick={onClose}
          />
        </div>

        <div className="block-attribute-dialog__body">
          <div className="block-attribute-manager__toolbar">
            <Button
              icon="select"
              size="xs"
              disabled
              data-pending="true"
              title={pendingTitle}
              aria-describedby="block-attribute-manager-pending"
            >
              {t('block_attribute.manager.select_block')}
            </Button>
            <label className="block-attribute-manager__block-label" htmlFor="block-attribute-manager-block">
              {t('block_attribute.manager.block')}
            </label>
            <select
              id="block-attribute-manager-block"
              className="block-attribute-dialog__control"
              value={selectedId ?? ''}
              disabled={options.length === 0}
              title={options.length === 0 ? t('block_attribute.manager.empty.no_blocks') : undefined}
              onChange={event => { setBlockId(event.target.value === '' ? null : event.target.value); }}
            >
              {options.length === 0 ? <option value="">{t('block_attribute.manager.no_block')}</option> : null}
              {options.map(option => (
                <option key={option.blockId} value={option.blockId}>{option.label}</option>
              ))}
            </select>
            <Button
              size="xs"
              disabled={!syncAdmitted || shellBusy}
              title={syncTitle()}
              onClick={() => { void sync(); }}
            >
              {t('block_attribute.manager.sync')}
            </Button>
          </div>

          {emptyKey !== null ? (
            <p className="block-attribute-dialog__empty" data-testid="block-attribute-manager-empty">
              {t(emptyKey)}
            </p>
          ) : (
            <div className="block-attribute-manager__rows">
              <div
                className="block-attribute-manager__table"
                role="table"
                aria-label={t('block_attribute.manager.table_label')}
              >
                <div className="block-attribute-manager__row block-attribute-manager__row--head" role="row">
                  {BLOCK_ATTRIBUTE_MANAGER_COLUMNS.map(column => (
                    <span key={column.id} role="columnheader">{t(column.labelKey)}</span>
                  ))}
                </div>
                {definitions.length === 0 ? (
                  <div className="block-attribute-manager__row" role="row">
                    <span role="cell" className="block-attribute-manager__cell-empty">
                      {t('block_attribute.manager.empty.no_attributes')}
                    </span>
                  </div>
                ) : definitions.map((row, index) => {
                  const duplicate = duplicates.has(row.tag.trim().toLowerCase());
                  const selected = effectiveIndex === index;
                  return (
                    <div
                      key={`${row.tag}:${row.order}:${index}`}
                      className="block-attribute-manager__row"
                      role="row"
                      aria-selected={selected}
                      data-selected={selected ? 'true' : undefined}
                      tabIndex={0}
                      data-duplicate={duplicate ? 'true' : undefined}
                      title={t('block_attribute.manager.row_select_hint')}
                      onClick={() => setSelectedTag(row.tag)}
                      onKeyDown={event => {
                        if (event.key === 'Enter' || event.key === ' ') {
                          event.preventDefault();
                          setSelectedTag(row.tag);
                        }
                      }}
                    >
                      <span role="cell" title={duplicate ? t('block_attribute.duplicate_tag') : undefined}>
                        {row.tag}
                      </span>
                      <span role="cell">{row.prompt}</span>
                      <span role="cell">{row.defaultValue}</span>
                      <span role="cell">{blockAttributeModes(row.flags)}</span>
                    </div>
                  );
                })}
              </div>

              <div className="block-attribute-manager__side">
                <Button
                  size="xs"
                  disabled={!moveAdmitted(moveUpPlan) || shellBusy}
                  title={moveTitle(moveUpPlan, 'block_attribute.manager.move_up_hint')}
                  onClick={() => { void move(moveUpPlan); }}
                >
                  {t('block_attribute.manager.move_up')}
                </Button>
                <Button
                  size="xs"
                  disabled={!moveAdmitted(moveDownPlan) || shellBusy}
                  title={moveTitle(moveDownPlan, 'block_attribute.manager.move_down_hint')}
                  onClick={() => { void move(moveDownPlan); }}
                >
                  {t('block_attribute.manager.move_down')}
                </Button>
                <Button size="xs" disabled data-pending="true" title={pendingTitle}
                  aria-describedby="block-attribute-manager-pending">
                  {t('block_attribute.manager.edit')}
                </Button>
                <Button size="xs" disabled data-pending="true" title={pendingTitle}
                  aria-describedby="block-attribute-manager-pending">
                  {t('block_attribute.manager.remove')}
                </Button>
              </div>
            </div>
          )}

          <p id="block-attribute-manager-pending" className="block-attribute-dialog__pending">
            {t('block_attribute.manager.pending')}
          </p>
          {error !== null ? (
            <p className="block-attribute-dialog__error" role="alert">{error}</p>
          ) : null}

          <div className="block-attribute-manager__counts">
            <span>
              {t('block_attribute.manager.found_in_drawing', {
                count: active === null ? '—' : active.referenceCount,
              })}
            </span>
            <span>
              {t('block_attribute.manager.found_in_space', {
                count: active === null ? '—' : active.currentSpaceReferenceCount,
              })}
            </span>
          </div>
        </div>

        <div className="block-attribute-dialog__footer">
          <Button
            size="xs"
            onClick={() => setSettingsOpen(true)}
            title={t('block_attribute.manager.settings_hint')}
          >
            {t('block_attribute.manager.settings')}
          </Button>
          <span className="block-attribute-dialog__footer-gap" />
          <Button
            size="xs"
            disabled
            data-pending="true"
            title={pendingTitle}
            aria-describedby="block-attribute-manager-pending"
          >
            {t('block_attribute.apply')}
          </Button>
          <Button size="xs" onClick={onClose} title={t('block_attribute.ok_hint')}>
            {t('block_attribute.ok')}
          </Button>
          <Button size="xs" onClick={onClose}>
            {t('block_attribute.cancel')}
          </Button>
          <Button size="xs" disabled data-pending="true" title={pendingTitle}>
            {t('block_attribute.help')}
          </Button>
        </div>

        {settingsOpen ? (
          <div
            className="block-attribute-manager__settings-layer"
            onPointerDown={event => {
              if (event.target === event.currentTarget) setSettingsOpen(false);
            }}
          >
            <BlockAttributeSettingsDialog onClose={() => setSettingsOpen(false)} />
          </div>
        ) : null}
      </div>
    </div>,
    document.body,
  );
}
