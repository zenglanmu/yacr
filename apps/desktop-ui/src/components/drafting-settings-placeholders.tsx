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
  PendingTabLayout,
} from './drafting-settings-fields.ts';

/** The shared "Not modelled in this build" boundary block. */
export function DraftingSettingsBoundary({ messageKey }: { readonly messageKey: string }) {
  const { t } = useI18n();
  return (
    <section className="drafting-settings__boundary">
      <h3 className="drafting-settings__section">{t('drafting_settings.unmodelled.title')}</h3>
      <p className="drafting-settings__note">{t(messageKey)}</p>
    </section>
  );
}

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

/** One titled group of disabled placeholders. */
export function PendingGroup({ group }: { readonly group: PendingGroupSpec }) {
  const { t } = useI18n();
  return (
    <section
      className="drafting-settings__placeholder-group"
      role="group"
      aria-label={t(group.titleKey)}
      data-pending="true"
    >
      <div className="drafting-settings__group-head">
        <h3 className="drafting-settings__section">{t(group.titleKey)}</h3>
        <span className="drafting-settings__pending-tag">{t('drafting_settings.pending_tag')}</span>
      </div>
      {group.prefaceKey ? (
        <span className="drafting-settings__pending-label">{t(group.prefaceKey)}</span>
      ) : null}
      {group.fields.map(field => <PendingField key={field.id} field={field} />)}
    </section>
  );
}

/**
 * One official group box of disabled fields.
 *
 * Unlike `PendingGroup`, this renderer does not attach a pending tag or a
 * boundary note: the group keeps the official box layout and every disabled
 * control carries the short neutral reason from `PendingField`.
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

/** Render a complete placeholder layout: top switches, columns, actions, note. */
export function PendingLayout({ layout }: { readonly layout: PendingTabLayout }) {
  const { t } = useI18n();
  return (
    <>
      {(layout.topFields ?? []).map(field => <PendingField key={field.id} field={field} />)}
      <div className="drafting-settings__placeholder-grid">
        {layout.columns.map(column => (
          <div key={column.id} className="drafting-settings__placeholder-column">
            {column.groups.map(group => <PendingGroup key={group.id} group={group} />)}
          </div>
        ))}
      </div>
      {(layout.actionFields ?? []).length > 0 ? (
        <div className="drafting-settings__placeholder-actions">
          {(layout.actionFields ?? []).map(field => <PendingField key={field.id} field={field} />)}
        </div>
      ) : null}
      {layout.warningKey ? (
        <p className="drafting-settings__note">{t(layout.warningKey)}</p>
      ) : null}
    </>
  );
}
