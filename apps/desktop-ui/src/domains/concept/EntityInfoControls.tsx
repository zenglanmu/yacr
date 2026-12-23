// Display-only "Other Attributes" section for the Entity Info panel: editable
// color / linetype / lineweight / transparency controls and the remaining
// read-only rows, driven entirely by the panel's props and callbacks. No
// state, stores, commands or IPC live here.
import { useI18n } from '../../context.ts';
import {
  entityInfoAttributeFailureText,
  entityInfoAttributeField,
} from './entity-info-attributes.ts';
import type {
  EntityInfoAttributeFailure,
  EntityInfoAttributeWrite,
} from './entity-info-attributes.ts';
import type { EntityInfoAttribute } from './entity-info.ts';

const EMPTY_VALUE = '\u2014';

export interface EntityInfoAttributesProps {
  readonly attributes: readonly EntityInfoAttribute[];
  readonly baseId: string;
  readonly attrWrite: EntityInfoAttributeWrite | null;
  readonly attrFailure: EntityInfoAttributeFailure | null;
  readonly drafts: Readonly<Record<string, string>>;
  readonly onSubmit: (key: string, draft: string) => void;
  readonly onChange: (key: string, value: string) => void;
  readonly onBlur: (attribute: EntityInfoAttribute, draft: string) => void;
  readonly onReset: (key: string) => void;
}

/** The other-attributes heading plus its editable and read-only rows. */
export function EntityInfoAttributes({
  attributes,
  baseId,
  attrWrite,
  attrFailure,
  drafts,
  onSubmit,
  onChange,
  onBlur,
  onReset,
}: EntityInfoAttributesProps) {
  const { t } = useI18n();
  return (
    <>
      <h3 className="concept-entityinfo__section">{t('concept.entity_info.more_attributes')}</h3>
      <ul className="concept-entityinfo__list">
        {attributes.map(attribute => {
          const field = entityInfoAttributeField(attribute);
          if (field.editable && field.value !== null) {
            const busy = attrWrite !== null;
            const rowBusy = attrWrite?.key === attribute.key;
            const draft = drafts[attribute.key] ?? field.value;
            const failure = attrFailure !== null && attrFailure.key === attribute.key
              ? attrFailure
              : null;
            const failureText = entityInfoAttributeFailureText(t, failure);
            const title = busy
              ? t('concept.entity_info.attr_busy')
              : failure?.reason ?? field.value;
            const inputId = `${baseId}-attr-${attribute.key}`;
            return (
              <li key={attribute.key} className="concept-entityinfo__attr-field">
                <div className="concept-entityinfo__row">
                  <label
                    className="concept-entityinfo__label"
                    htmlFor={inputId}
                    title={attribute.label}
                  >
                    {attribute.label}
                  </label>
                  {field.control === 'select' ? (
                    <select
                      id={inputId}
                      className="concept-entityinfo__field concept-entityinfo__attr-input"
                      value={field.value}
                      disabled={busy}
                      aria-disabled={busy ? 'true' : undefined}
                      aria-busy={rowBusy ? 'true' : undefined}
                      aria-label={attribute.label}
                      title={title}
                      onChange={event => {
                        onSubmit(attribute.key, event.currentTarget.value);
                      }}
                    >
                      {field.choices.map(choice => (
                        <option key={choice} value={choice}>{choice}</option>
                      ))}
                    </select>
                  ) : (
                    <input
                      id={inputId}
                      type="text"
                      className="concept-entityinfo__field concept-entityinfo__attr-input"
                      value={draft}
                      disabled={busy}
                      aria-disabled={busy ? 'true' : undefined}
                      aria-busy={rowBusy ? 'true' : undefined}
                      aria-label={attribute.label}
                      title={title}
                      spellCheck={false}
                      autoComplete="off"
                      onChange={event => {
                        onChange(attribute.key, event.currentTarget.value);
                      }}
                      onBlur={event => {
                        onBlur(attribute, event.currentTarget.value);
                      }}
                      onKeyDown={event => {
                        if (event.key === 'Enter') {
                          event.preventDefault();
                          onSubmit(attribute.key, event.currentTarget.value);
                        } else if (event.key === 'Escape') {
                          event.preventDefault();
                          onReset(attribute.key);
                        }
                      }}
                    />
                  )}
                </div>
                {failureText !== null ? (
                  <p
                    className="concept-entityinfo__attr-message is-error"
                    role="alert"
                    title={failure?.reason ?? undefined}
                  >
                    {failureText}
                    {failure?.kind === 'unconfirmed' ? (
                      <button
                        type="button"
                        className="concept-entityinfo__attr-retry"
                        onClick={() => {
                          onSubmit(attribute.key, failure.target ?? draft);
                        }}
                      >
                        {t('concept.entity_info.attr_retry')}
                      </button>
                    ) : null}
                  </p>
                ) : null}
              </li>
            );
          }
          const empty = attribute.value === null;
          const title = field.titleKey !== null
            ? t(field.titleKey)
            : empty
              ? t(attribute.mixed ? 'concept.entity_info.mixed' : 'concept.entity_info.unavailable')
              : attribute.value ?? undefined;
          return (
            <li key={attribute.key} className="concept-entityinfo__row">
              <span className="concept-entityinfo__label" title={attribute.label}>{attribute.label}</span>
              <span className={`concept-entityinfo__value${empty ? ' is-empty' : ''}`} title={title}>
                {attribute.value ?? EMPTY_VALUE}
              </span>
            </li>
          );
        })}
      </ul>
    </>
  );
}
