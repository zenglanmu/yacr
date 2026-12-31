// New Page Setup dialog, opened by the Page Setup Manager's `New...`.
//
// It collects the new setup's name and its `Start with` base, then hands both
// to the Manager, which opens the Page Setup dialog prefilled from that base.
// `<None>`, the target layout's page setup (`*Layout1*`) and the drawing's
// named page setups are real rows; the two output-device templates this
// drawing does not store stay disabled with a short neutral reason. OK only
// proceeds with a representable, unused name: `PAGESETUP SAVE` would otherwise
// overwrite an existing entry.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Button, IconButton } from './primitives.tsx';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import { useI18n, useShell } from '../context.ts';
import {
  newPageSetupModel,
  pageSetupLibraryEntry,
  pageSetupLibraryNameToken,
} from '../cad/page-setup.ts';
import type { NewPageSetupBase, PageSetupLibrary } from '../cad/page-setup.ts';
import './page-setup.css';

export interface NewPageSetupDialogProps {
  readonly onClose: () => void;
  /** The drawing's named page-setup library (the Manager requires it loaded). */
  readonly library: PageSetupLibrary | null;
  /** The layout whose stored page setup is the `*Layout*` base and the target. */
  readonly targetLayout: string | null;
  readonly onCreate: (name: string, base: NewPageSetupBase) => void;
}

export function NewPageSetupDialog({
  onClose,
  library,
  targetLayout,
  onCreate,
}: NewPageSetupDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const model = useMemo(
    () => newPageSetupModel(shell.status, library, targetLayout),
    [shell.status?.layouts, shell.status?.activeSpace, shell.status?.documentLabel, library, targetLayout],
  );
  const [name, setName] = useState<string>(() => model.defaultName);
  const [baseId, setBaseId] = useState<string>(() => model.defaultBaseId);
  const [error, setError] = useState<string | null>(null);
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const nameRef = useRef<HTMLInputElement | null>(null);

  useConfirmDialogFocus({ dialog: dialogRef, initial: nameRef }, onClose);

  useEffect(() => {
    nameRef.current?.focus?.({ preventScroll: true });
    nameRef.current?.select?.();
  }, []);

  function submit(event?: React.FormEvent<HTMLFormElement>): void {
    event?.preventDefault();
    const typed = name.trim();
    if (pageSetupLibraryNameToken(typed) === null) {
      setError(t(model.nameInvalidKey));
      return;
    }
    if (pageSetupLibraryEntry(library, typed) !== null) {
      setError(t(model.nameExistsKey));
      return;
    }
    const chosen = model.options.find(option => option.id === baseId && option.pendingKey === null)
      ?? model.options.find(option => option.pendingKey === null)
      ?? null;
    const base: NewPageSetupBase = chosen?.base ?? { kind: 'none' };
    onCreate(typed, base);
  }

  return createPortal(
    <div
      className="page-setup__backdrop page-setup__backdrop--nested"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="page-setup page-setup-new"
        role="dialog"
        aria-modal="true"
        aria-labelledby="new-page-setup-heading"
        data-testid="new-page-setup"
        tabIndex={-1}
      >
        <header className="page-setup__head">
          <h2 id="new-page-setup-heading">{t(model.titleKey)}</h2>
          <IconButton icon="close" size="xs" label={t('new_page_setup.cancel')} onClick={onClose} />
        </header>
        <form
          id="new-page-setup-form"
          className="page-setup__body page-setup-new__body"
          onSubmit={submit}
        >
          <label className="page-setup__field">
            <span>{t(model.nameLabelKey)}</span>
            <input
              ref={nameRef}
              type="text"
              value={name}
              autoComplete="off"
              spellCheck={false}
              aria-label={t(model.nameLabelKey)}
              aria-invalid={error !== null || undefined}
              aria-describedby={error !== null ? 'new-page-setup-error' : undefined}
              data-testid="new-page-setup-name"
              onChange={event => { setName(event.target.value); setError(null); }}
            />
          </label>
          <div className="page-setup__field">
            <span>{t(model.baseLabelKey)}</span>
            <div
              className="page-setup__list page-setup-new__list"
              role="listbox"
              aria-label={t(model.baseLabelKey)}
              data-testid="new-page-setup-base"
            >
              {model.options.map(option => {
                const selected = baseId === option.id;
                const disabled = option.pendingKey !== null;
                const label = option.labelKey !== null ? t(option.labelKey) : option.label ?? '';
                return (
                  <button
                    key={option.id}
                    type="button"
                    role="option"
                    aria-selected={selected}
                    className={[
                      'page-setup__row',
                      'page-setup-new__option',
                      selected ? 'is-selected' : '',
                    ].filter(Boolean).join(' ')}
                    disabled={disabled}
                    title={option.pendingKey !== null ? t(option.pendingKey) : label}
                    data-option={option.id}
                    onClick={() => { if (!disabled) setBaseId(option.id); }}
                  >
                    <span className="page-setup__row-name">
                      {label}
                    </span>
                  </button>
                );
              })}
            </div>
          </div>
          {error !== null ? (
            <p
              id="new-page-setup-error"
              className="page-setup__error"
              role="alert"
              data-testid="new-page-setup-error"
            >
              {error}
            </p>
          ) : null}
        </form>
        <footer className="page-setup__footer page-setup-new__footer">
          <Button size="sm" variant="solid" type="submit" form="new-page-setup-form">
            {t('new_page_setup.ok')}
          </Button>
          <Button size="sm" onClick={onClose}>
            {t('new_page_setup.cancel')}
          </Button>
          <Button size="sm" disabled title={t(model.helpPendingKey)}>
            {t('new_page_setup.help')}
          </Button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
