// The BIM assembly tools panel.
//
// The host owns the current selection, the document's assembly list and every
// refusal. This panel reads the typed name, builds `ASSEMBLY <name...>` and
// `ASSEMBLYDELETE <name...>` / `ASSEMBLYVIEW <name...>` /
// `ASSEMBLYRENAME <old> <new>` through `./assembly-tools-model.ts`, and
// dispatches them on the shell's one command funnel. The list is the host's
// `shell.status.assemblies` projection: no local copy and no optimistic row
// removal; the next status push is the real list. Creating a view only
// dispatches `ASSEMBLYVIEW`; the host creates the named view and the panel
// neither reads nor paints a view channel. It never writes
// `shell.status`, never paints an optimistic selection or assembly, never
// reads or writes a file and never reports success on its own; the host's
// command status and error channel own the outcome.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  assemblyCommand,
  assemblyDeleteCommand,
  assemblyInputError,
  assemblyRenameCommand,
  assemblyRenameInputError,
  assemblyRowKey,
  assemblyRows,
  assemblyViewCommand,
} from './assembly-tools-model.ts';
import './assembly-tools.css';

export function BimAssemblyToolsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [name, setName] = useState('');
  const [renameTarget, setRenameTarget] = useState<string | null>(null);
  const [renameDraft, setRenameDraft] = useState('');
  const command = assemblyCommand(name);
  const error = assemblyInputError(name);
  // Quiet before anything is typed: an empty input must not paint the invalid
  // alert (the model still reports the key for the disabled gate).
  const showError = error !== null && name !== '';
  const rows = assemblyRows(shell.status?.assemblies);

  const commitRename = (renameCommand: string | null) => {
    if (renameCommand === null) return;
    shell.runCommand(renameCommand);
    setRenameTarget(null);
    setRenameDraft('');
  };
  const cancelRename = () => {
    setRenameTarget(null);
    setRenameDraft('');
  };

  return (
    <div className="bim-assembly">
      <p className="concept-panel__hint">{t('bim.assembly.hint')}</p>
      <div className="bim-assembly__fields">
        <label className="bim-assembly__field">
          <span>{t('bim.assembly.name')}</span>
          <input
            className="bim-schedule__input bim-assembly__name"
            type="text"
            value={name}
            title={t('bim.assembly.name')}
            aria-label={t('bim.assembly.name')}
            aria-invalid={showError ? true : undefined}
            onChange={event => setName(event.currentTarget.value)}
          />
        </label>
        <button
          type="button"
          className="concept-panel__action bim-assembly__create"
          title={command === null ? t('bim.assembly.invalid') : t('bim.assembly.create')}
          aria-label={t('bim.assembly.create')}
          disabled={command === null}
          onClick={() => {
            if (command !== null) shell.runCommand(command);
          }}
        >
          {t('bim.assembly.create')}
        </button>
      </div>
      {error !== null && name !== '' ? (
        <p className="concept-panel__hint bim-assembly__error" role="alert">{t(error)}</p>
      ) : null}
      {rows.length === 0 ? (
        <p className="concept-panel__hint bim-assembly__empty">{t('bim.assembly.empty')}</p>
      ) : (
        <ul className="bim-assembly__list">
          {rows.map((row, index) => {
            const rowKey = assemblyRowKey(rows, index);
            const deleteCommand = assemblyDeleteCommand(row.name);
            const viewCommand = assemblyViewCommand(row.name);
            const editing = renameTarget === rowKey;
            const renameCommand = assemblyRenameCommand(row.name, renameDraft);
            const renameError = assemblyRenameInputError(row.name, renameDraft);
            // Opening the editor prefills the current name; that unchanged
            // state disables Apply but is not an invalid input, so stay quiet
            // until the draft really changes.
            const renameShowError = renameError !== null && renameDraft.trim() !== row.name;
            return (
              <li className="bim-assembly__item" key={rowKey}>
                {editing ? (
                  <div className="bim-assembly__rename-editor">
                    <input
                      className="bim-assembly__rename-input"
                      type="text"
                      value={renameDraft}
                      title={t('bim.assembly.rename')}
                      aria-label={t('bim.assembly.rename')}
                      aria-invalid={renameShowError ? true : undefined}
                      autoFocus
                      onChange={event => setRenameDraft(event.currentTarget.value)}
                      onKeyDown={event => {
                        if (event.key === 'Enter') {
                          event.preventDefault();
                          commitRename(renameCommand);
                        } else if (event.key === 'Escape') {
                          event.preventDefault();
                          cancelRename();
                        }
                      }}
                    />
                    <button
                      type="button"
                      className="bim-assembly__rename-apply"
                      title={t('bim.assembly.rename_apply')}
                      aria-label={t('bim.assembly.rename_apply')}
                      disabled={renameCommand === null}
                      onClick={() => commitRename(renameCommand)}
                    >
                      {t('bim.assembly.rename_apply')}
                    </button>
                    <button
                      type="button"
                      className="bim-assembly__rename-cancel"
                      title={t('tool.cancel')}
                      aria-label={t('tool.cancel')}
                      onClick={cancelRename}
                    >
                      {t('tool.cancel')}
                    </button>
                    {renameError !== null && renameDraft.trim() !== row.name ? (
                      <p className="concept-panel__hint bim-assembly__rename-error" role="alert">{t(renameError)}</p>
                    ) : null}
                  </div>
                ) : (
                  <>
                    <span className="bim-assembly__name" title={row.name}>{row.name}</span>
                    <span className="bim-assembly__members">
                      {t('bim.assembly.members', { count: row.memberCount })}
                    </span>
                    <button
                      type="button"
                      className="bim-assembly__rename"
                      title={t('bim.assembly.rename')}
                      aria-label={t('bim.assembly.rename')}
                      onClick={() => {
                        setRenameTarget(rowKey);
                        setRenameDraft(row.name);
                      }}
                    >
                      {t('bim.assembly.rename')}
                    </button>
                    <button
                      type="button"
                      className="bim-assembly__view"
                      title={t('bim.assembly.view')}
                      aria-label={t('bim.assembly.view')}
                      disabled={viewCommand === null}
                      onClick={() => {
                        if (viewCommand !== null) shell.runCommand(viewCommand);
                      }}
                    >
                      {t('bim.assembly.view')}
                    </button>
                    <button
                      type="button"
                      className="bim-assembly__delete"
                      title={t('bim.assembly.delete')}
                      aria-label={t('bim.assembly.delete')}
                      disabled={deleteCommand === null}
                      onClick={() => {
                        if (deleteCommand !== null) shell.runCommand(deleteCommand);
                      }}
                    >
                      {t('bim.assembly.delete')}
                    </button>
                  </>
                )}
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
