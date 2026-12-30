// The BIM keynote library panel.
//
// The host owns the keynote key/text table and every refusal. The list is the
// host's keynote library status projection and every entry is rendered
// verbatim; this panel keeps no local copy and never paints an optimistic
// list. Pressing a row fills the key field with the text before the host's
// `" = "` separator and the text field with the display text after it. The
// two buttons build
// `KEYNOTEKEY ADD <key> <text...>` and `KEYNOTEKEY DELETE <key>` through
// `./keynote-library-model.ts` and dispatch on the shell's one command
// funnel. The next status push is the real list.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  keynoteEntryText,
  keynoteKeyAddCommand,
  keynoteKeyDeleteCommand,
  keynoteKeyEntry,
  keynoteKeyError,
  normalizedKeynoteKey,
  normalizedKeynoteText,
} from './keynote-library-model.ts';
import './keynote-library.css';

export function BimKeynoteLibraryBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [key, setKey] = useState('');
  const [text, setText] = useState('');
  const rawEntries = shell.status?.keynoteLibrary;
  const entries = Array.isArray(rawEntries)
    ? rawEntries.filter(
        (entry): entry is string => typeof entry === 'string' && entry.trim() !== '',
      )
    : [];
  const addCommand = keynoteKeyAddCommand(key, text);
  const deleteCommand = keynoteKeyDeleteCommand(key);
  const error = keynoteKeyError(key, text);
  const keyInvalid = normalizedKeynoteKey(key) === null;
  const textInvalid = normalizedKeynoteText(text) === null;

  return (
    <section className="bim-keynotelib" aria-label={t('bim.keynotelib.title')}>
      <p className="concept-panel__hint">{t('bim.keynotelib.hint')}</p>
      <div className="bim-keynotelib__fields">
        <label className="bim-keynotelib__field">
          <span>{t('bim.keynotelib.key')}</span>
          <input
            className="bim-keynotelib__key"
            type="text"
            value={key}
            title={t('bim.keynotelib.key')}
            aria-label={t('bim.keynotelib.key')}
            aria-invalid={keyInvalid ? true : undefined}
            onChange={event => setKey(event.currentTarget.value)}
          />
        </label>
        <label className="bim-keynotelib__field">
          <span>{t('bim.keynotelib.text')}</span>
          <input
            className="bim-keynotelib__text"
            type="text"
            value={text}
            title={t('bim.keynotelib.text')}
            aria-label={t('bim.keynotelib.text')}
            aria-invalid={textInvalid ? true : undefined}
            onChange={event => setText(event.currentTarget.value)}
          />
        </label>
      </div>
      <div className="bim-keynotelib__list-wrap">
        {entries.length === 0 ? (
          <p className="concept-panel__hint bim-keynotelib__empty" role="status">
            {t('bim.keynotelib.empty')}
          </p>
        ) : (
          <ul className="bim-keynotelib__list">
            {entries.map((entry, index) => (
              <li className="bim-keynotelib__item" key={`${entry}:${index}`}>
                <button
                  type="button"
                  className="bim-keynotelib__pick"
                  title={entry}
                  onClick={() => {
                    const picked = keynoteKeyEntry(entry);
                    if (picked !== null) {
                      setKey(picked);
                      setText(keynoteEntryText(entry) ?? '');
                    }
                  }}
                >
                  {entry}
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>
      <div className="bim-keynotelib__actions">
        <button
          type="button"
          className="concept-panel__action bim-keynotelib__add"
          title={addCommand === null ? t('bim.keynotelib.invalid') : t('bim.keynotelib.add')}
          disabled={addCommand === null}
          onClick={() => {
            if (addCommand !== null) shell.runCommand(addCommand);
          }}
        >
          {t('bim.keynotelib.add')}
        </button>
        <button
          type="button"
          className="concept-panel__action bim-keynotelib__delete"
          title={deleteCommand === null ? t('bim.keynotelib.invalid') : t('bim.keynotelib.delete')}
          disabled={deleteCommand === null}
          onClick={() => {
            if (deleteCommand !== null) shell.runCommand(deleteCommand);
          }}
        >
          {t('bim.keynotelib.delete')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint bim-keynotelib__error" role="alert">{t(error)}</p>
      )}
    </section>
  );
}
