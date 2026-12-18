// The official `Add Custom Property` dialog opened by Drawing Properties'
// `Add...` button.
//
// It owns only the two inputs and the local name/value validation: a name must
// be non-empty, unique among the current and staged rows, and expressible by the
// host tokenizer; the value is optional and follows the same quote/control
// character rule. A valid submit hands the row back to the parent dialog, which
// stages it like the inline form did and writes it through the existing
// `DWGPROPS CUSTOM <name> <value>` plan on OK.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { customPropertyDraftErrorKey } from '../properties/drawing-properties.ts';

export interface AddCustomPropertyDialogProps {
  /** Names already shown or staged; the new name must not collide with them. */
  readonly existingNames: readonly string[];
  readonly onAdd: (name: string, value: string) => void;
  readonly onClose: () => void;
}

export function AddCustomPropertyDialog({ existingNames, onAdd, onClose }: AddCustomPropertyDialogProps) {
  const { t } = useI18n();
  const [name, setName] = useState('');
  const [value, setValue] = useState('');
  const [error, setError] = useState<string | null>(null);
  const nameRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    nameRef.current?.focus?.({ preventScroll: true });
  }, []);

  function submit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const errorKey = customPropertyDraftErrorKey(name, value, existingNames);
    if (errorKey !== null) {
      setError(t(errorKey));
      return;
    }
    onAdd(name.trim(), value.trim());
  }

  return createPortal(
    <div
      className="drawing-properties__backdrop drawing-properties__backdrop--stacked"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="add-custom-property"
        role="dialog"
        aria-modal="true"
        aria-labelledby="add-custom-property-heading"
        data-testid="add-custom-property"
      >
        <header className="add-custom-property__head">
          <h2 id="add-custom-property-heading">{t('drawing_properties.add_custom.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.cancel')} onClick={onClose} />
        </header>
        <form className="add-custom-property__form" onSubmit={submit}>
          <div className="add-custom-property__body">
            <label className="add-custom-property__field">
              <span>{t('drawing_properties.custom.name')}</span>
              <input
                id="add-custom-property-name"
                ref={nameRef}
                type="text"
                value={name}
                autoComplete="off"
                spellCheck={false}
                onChange={event => { setName(event.target.value); setError(null); }}
              />
            </label>
            <label className="add-custom-property__field">
              <span>{t('drawing_properties.custom.value')}</span>
              <input
                id="add-custom-property-value"
                type="text"
                value={value}
                autoComplete="off"
                spellCheck={false}
                onChange={event => { setValue(event.target.value); setError(null); }}
              />
            </label>
            {error !== null ? <p className="add-custom-property__error" role="alert">{error}</p> : null}
          </div>
          <footer className="add-custom-property__footer">
            <Button onClick={onClose}>{t('dialog.options.cancel')}</Button>
            <Button type="submit" variant="solid" icon="check" iconSize={14}>
              {t('dialog.options.ok')}
            </Button>
          </footer>
        </form>
      </section>
    </div>,
    document.body,
  );
}
