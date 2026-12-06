// The classic group panel (`CLASSICGROUP`).
//
// Rows are the authoritative document group table projected by `groupRows`
// (`cad_status.groups[]` → `tables/groups.json`, `.ymodel` minor 17). Groups are
// document data, not session state: they are saved with the drawing and
// imported/exported as `AcDbGroup`. The panel keeps no second list; it only
// sends the real typed commands and reads the next status poll.
//
// Create captures the current CAD selection (`GROUP CREATE "<name>"`) and does
// **not** clear it. Rename, delete and per-member remove use the persisted
// `GROUPEDIT` / `GROUP DELETE` forms, which write one transaction / one undo
// step each. `Select members` replaces the CAD selection through the shared
// `cad_select_entities` seam and shows the host's own refusal text; it refuses
// up front (disabled with a reason) for zero members, a nested `instancePath`,
// or a decimal id that is not a safe JS integer.
//
// The panel is non-modal: no backdrop and no focus trap. It takes the keyboard
// on open, closes on Escape and restores the previous focus.
import React, { useRef, useState } from 'react';
import { Icon } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { groupRows } from '../classic/classic-rows.ts';
import {
  createGroupCommand,
  deleteGroupCommand,
  groupMemberSelection,
  groupNameError,
  removeGroupMemberCommand,
  renameGroupCommand,
  selectGroupMembers,
} from '../classic/group-commands.ts';
import type { CadGroupStatus } from '../cad/cad-status.ts';
import { invoke } from '../host/invoke.ts';
import { useSurfacePanelFocus } from './surface-focus.ts';

interface ClassicGroupPanelProps {
  readonly onClose: () => void;
}

function GroupRow({
  group,
  expanded,
  focused,
  onFocus,
  onToggle,
  onRename,
  onDelete,
  onRemove,
  onSelect,
}: {
  readonly group: CadGroupStatus;
  readonly expanded: boolean;
  readonly focused: boolean;
  readonly onFocus: () => void;
  readonly onToggle: () => void;
  readonly onRename: (name: string, newName: string) => void;
  readonly onDelete: (name: string) => void;
  readonly onRemove: (name: string, entityId: string) => void;
  readonly onSelect: (group: CadGroupStatus) => void;
}) {
  const { t } = useI18n();
  const rowRef = useRef<HTMLLIElement | null>(null);
  const [renaming, setRenaming] = useState(false);
  const [renameValue, setRenameValue] = useState(group.name);
  const [renameError, setRenameError] = useState('');

  const selection = groupMemberSelection(group.members);
  const selectReason = selection.ok ? '' : t(selection.reasonKey, selection.params);

  const beginRename = () => {
    onFocus();
    setRenameValue(group.name);
    setRenameError('');
    setRenaming(true);
  };
  const commitRename = () => {
    const error = groupNameError(renameValue);
    if (error !== null) {
      setRenameError(t(error));
      return;
    }
    setRenameError('');
    setRenaming(false);
    onRename(group.name, renameValue.trim());
  };

  return (
    <li
      ref={rowRef}
      tabIndex={-1}
      className={['references__row', 'is-muted', focused ? 'is-focused' : ''].filter(Boolean).join(' ')}
      aria-current={focused ? 'true' : undefined}
    >
      <div className="references__head">
        <span className="references__name" title={group.name}>{group.name}</span>
        <button
          type="button"
          className="quick-view__badge is-muted"
          onClick={() => { onFocus(); onToggle(); rowRef.current?.focus({ preventScroll: true }); }}
          aria-expanded={expanded}
        >
          {expanded ? t('classicgroup.hideMembers') : t('classicgroup.showMembers')}
        </button>
        <button
          type="button"
          className="quick-view__badge is-muted"
          disabled={!selection.ok}
          title={selectReason}
          onClick={() => { onFocus(); onSelect(group); }}
        >
          {t('classicgroup.action.select')}
        </button>
        <button type="button" className="quick-view__badge is-muted" onClick={beginRename}>
          {t('classicgroup.action.rename')}
        </button>
        <button
          type="button"
          className="quick-view__badge is-muted"
          onClick={() => { onFocus(); onDelete(group.name); }}
        >
          {t('classicgroup.action.delete')}
        </button>
      </div>
      <p className="references__meta">
        <span>{t('classicgroup.memberCount', { count: group.memberCount })}</span>
        <span>{focused ? t('classicgroup.focused') : ''}</span>
      </p>
      {renaming ? (
        <div className="assembly-mates__apply">
          <input
            className="params__input"
            type="text"
            autoFocus
            aria-label={t('classicgroup.rename.label')}
            placeholder={t('classicgroup.rename.label')}
            value={renameValue}
            onChange={event => setRenameValue(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key === 'Enter') {
                event.preventDefault();
                commitRename();
              }
            }}
          />
          <button type="button" className="assembly-mates__apply-button" onClick={commitRename}>
            {t('classicgroup.action.renameSave')}
          </button>
          <button
            type="button"
            className="assembly-mates__apply-button"
            onClick={() => { setRenaming(false); setRenameError(''); }}
          >
            {t('classicgroup.action.renameCancel')}
          </button>
        </div>
      ) : null}
      {renameError !== '' ? <p className="references__hint" role="alert">{renameError}</p> : null}
      {expanded ? (
        group.members.length === 0 ? (
          <p className="references__hint">{t('classicgroup.membersEmpty')}</p>
        ) : (
          <ul className="references__list">
            {group.members.map((member, index) => (
              <li key={`${member.entityId}:${index}`} className="references__field">
                <span className="references__label">{t('classicgroup.memberId')}</span>
                <code className="references__path">{member.entityId}</code>
                {member.instancePath.length === 0 ? null : (
                  <code className="references__path">{member.instancePath.join(' / ')}</code>
                )}
                <button
                  type="button"
                  className="assembly-mates__apply-button"
                  onClick={() => onRemove(group.name, member.entityId)}
                >
                  {t('classicgroup.action.remove')}
                </button>
              </li>
            ))}
          </ul>
        )
      ) : null}
    </li>
  );
}

export function ClassicGroupPanel({ onClose }: ClassicGroupPanelProps) {
  const { t } = useI18n();
  const shell = useShell();
  const { panelRef } = useSurfacePanelFocus(onClose);
  const [focusedKey, setFocusedKey] = useState<string | null>(null);
  const [expandedKey, setExpandedKey] = useState<string | null>(null);
  const [createName, setCreateName] = useState('');
  const [createError, setCreateError] = useState('');
  const [selectError, setSelectError] = useState('');
  const rows = groupRows(shell.status);

  const create = () => {
    const error = groupNameError(createName);
    if (error !== null) {
      setCreateError(t(error));
      return;
    }
    setCreateError('');
    shell.runCommand(createGroupCommand(createName));
    setCreateName('');
  };

  const select = async (group: CadGroupStatus) => {
    setSelectError('');
    const result = await selectGroupMembers(invoke, group.members);
    if (!result.ok) setSelectError(t(result.reasonKey, result.params));
  };

  // `GROUPEDIT REMOVE` uses a non-empty CAD selection in preference to the typed
  // id list (`group_edit_command.rs`), so make the selection exactly that one
  // member first; the typed id form then names the same entity.
  const removeMember = async (name: string, entityId: string) => {
    setSelectError('');
    const selection = groupMemberSelection([{ entityId, instancePath: [] }]);
    if (!selection.ok) {
      setSelectError(t(selection.reasonKey, selection.params));
      return;
    }
    try {
      const answer = await invoke('cad_select_entities', { entityIds: [...selection.entityIds] });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(t('classicgroup.select_failed', { reason: 'CAD_COMMAND_NOT_ACCEPTED' }));
      }
      shell.runCommand(removeGroupMemberCommand(name, entityId));
    } catch (reason: unknown) {
      setSelectError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  return (
    <aside
      ref={panelRef}
      tabIndex={-1}
      className="quick-view classic-group"
      role="dialog"
      aria-label={t('classicgroup.title')}
    >
      <header className="quick-view__head">
        <span className="quick-view__title">
          <Icon name="selectAll" size={14} />
          {t('classicgroup.title')}
        </span>
        <IconButton icon="close" size="xs" label={t('resources.close')} onClick={onClose} />
      </header>
      <p className="quick-view__subtitle">{t('classicgroup.subtitle')}</p>
      <div className="quick-view__body">
        <p className="quick-view__section">{t('classicgroup.create.title')}</p>
        <div className="assembly-mates__apply">
          <input
            className="params__input"
            type="text"
            aria-label={t('classicgroup.create.name')}
            placeholder={t('classicgroup.create.name')}
            value={createName}
            onChange={event => setCreateName(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key === 'Enter') {
                event.preventDefault();
                create();
              }
            }}
          />
          <button type="button" className="assembly-mates__apply-button" onClick={create}>
            {t('classicgroup.create.action')}
          </button>
        </div>
        <p className="references__hint">{t('classicgroup.create.hint')}</p>
        {createError !== '' ? <p className="references__hint" role="alert">{createError}</p> : null}
        {rows.length === 0 ? (
          <p className="quick-view__empty">{t('classicgroup.empty')}</p>
        ) : (
          <ul className="references__list">
            {rows.map((group, index) => {
              const key = `${group.name}:${index}`;
              return (
                <GroupRow
                  key={key}
                  group={group}
                  expanded={expandedKey === key}
                  focused={focusedKey === key}
                  onFocus={() => setFocusedKey(key)}
                  onToggle={() => setExpandedKey(current => current === key ? null : key)}
                  onRename={(name, newName) => shell.runCommand(renameGroupCommand(name, newName))}
                  onDelete={name => shell.runCommand(deleteGroupCommand(name))}
                  onRemove={(name, entityId) => { void removeMember(name, entityId); }}
                  onSelect={group => { void select(group); }}
                />
              );
            })}
          </ul>
        )}
      </div>
      <footer className="quick-view__foot">
        {selectError !== '' ? <p className="references__hint" role="alert">{selectError}</p> : null}
        <p className="references__hint">{t('classicgroup.hint')}</p>
      </footer>
    </aside>
  );
}
