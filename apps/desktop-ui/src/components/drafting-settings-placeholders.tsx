// Shared disabled-placeholder primitives for the Drafting Settings pages. Every
// control rendered here is `disabled` and carries `data-pending="true"`; none of
// them has an `onChange`/`onClick` write path, so a field without a live model
// can never mutate a sysvar or mirror a local value. Disabled controls carry a
// short neutral reason in their title instead of implementation notes.
import { useI18n } from '../context.ts';
import { Button } from './primitives.tsx';
import type {
  PendingFieldSpec,
  PendingGroupSpec,
} from './drafting-settings-fields.ts';

/** Render one disabled placeholder control from its pure descriptor. */
export function PendingField({ field }: { readonly field: PendingFieldSpec }) {
  const { t } = useI18n();
  const reason = t(field.reasonKey ?? 'drafting_settings.unavailable');
  switch (field.kind) {
    case 'checkbox':
      return (
        <label
          className={['drafting-settings__check', field.nested ? 'drafting-settings__check--nested' : '']
            .filter(Boolean).join(' ')}
          data-pending="true"
          title={reason}
        >
          <input
            id={field.id}
            type="checkbox"
            checked={field.checked === true}
            disabled
            readOnly
            data-pending="true"
            title={reason}
          />
          <span>{t(field.labelKey)}</span>
        </label>
      );
    case 'radio':
      return (
        <label
          className={['drafting-settings__radio-row', field.nested ? 'drafting-settings__radio-row--nested' : '']
            .filter(Boolean).join(' ')}
          data-pending="true"
          title={reason}
        >
          <input
            id={field.id}
            type="radio"
            name={field.name ?? field.id}
            checked={field.checked === true}
            disabled
            readOnly
            data-pending="true"
            title={reason}
          />
          <span>{t(field.labelKey)}</span>
        </label>
      );
    case 'text':
      return (
        <label className="drafting-settings__pending-field" data-pending="true" title={reason}>
          <span>{t(field.labelKey)}</span>
          <input
            id={field.id}
            type="text"
            value={field.value ?? ''}
            readOnly
            disabled
            data-pending="true"
            title={reason}
          />
        </label>
      );
    case 'select':
      return (
        <label className="drafting-settings__pending-field" data-pending="true" title={reason}>
          <span>{t(field.labelKey)}</span>
          <select id={field.id} disabled data-pending="true" title={reason}
            defaultValue={field.value ?? ''}>
            {(field.options ?? []).map(option => (
              <option key={option} value={option}>{option}</option>
            ))}
          </select>
        </label>
      );
    case 'listbox':
      return (
        <div className="drafting-settings__pending-field drafting-settings__pending-field--stack"
          data-pending="true" title={reason}>
          <span>{t(field.labelKey)}</span>
          <select
            id={field.id}
            multiple
            size={4}
            disabled
            data-pending="true"
            aria-label={t(field.labelKey)}
            title={reason}
          />
        </div>
      );
    case 'button':
      return (
        <Button id={field.id} size="xs" disabled data-pending="true" title={reason}>
          {t(field.labelKey)}
        </Button>
      );
    default:
      return null;
  }
}

/**
 * One official group box of disabled fields. It keeps the official box layout;
 * every disabled control carries the short neutral reason from `PendingField`.
 */
export function PendingGroupBox({ group }: { readonly group: PendingGroupSpec }) {
  const { t } = useI18n();
  return (
    <fieldset
      className="drafting-settings__group-box"
      aria-label={t(group.titleKey)}
      data-pending="true"
    >
      <legend>{t(group.titleKey)}</legend>
      {group.prefaceKey ? (
        <span className="drafting-settings__group-preface">{t(group.prefaceKey)}</span>
      ) : null}
      {group.fields.map(field => <PendingField key={field.id} field={field} />)}
    </fieldset>
  );
}
