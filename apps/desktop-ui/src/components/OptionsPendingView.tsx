// Disabled official page layouts for Options pages without full host backing,
// plus the text-only omitted-content notice for the remaining real page.
//
// Every placeholder renders a native control in its official group box and
// column, disabled and carrying the same short "Unavailable" reason (tooltip +
// screen-reader description) with no event handler of its own. The grouped
// parity pages additionally place their existing real rows inside those group
// positions through the `renderReal` callback handed in by the dialog.
import React from 'react';
import { Icon } from '../icons.tsx';
import type { Translator } from '../i18n.ts';
import { PENDING_UNAVAILABLE_KEY } from '../options/options-pending.ts';
import type {
  PendingAction,
  PendingField,
  PendingGroup,
  PendingGroupField,
  PendingPage,
} from '../options/options-pending.ts';
import { OMITTED_BODY_KEY, OMITTED_TITLE_KEY } from '../options/options-omitted.ts';
import type { OmittedPage } from '../options/options-omitted.ts';

const PENDING_ID_PREFIX = 'options-pending';

function pendingControlId(page: PendingPage, field: PendingField): string {
  return `${PENDING_ID_PREFIX}-${page.tab}-${field.id}`;
}

/** The screen-reader description that pairs with each disabled control. */
function PendingReason({ id, text }: { readonly id: string; readonly text: string }) {
  return <span id={id} className="sr-only">{text}</span>;
}

/**
 * One disabled official control. Every branch renders a native control with
 * `disabled`, `aria-disabled`, the short reason as `title`/description and the
 * stable `data-pending` marker; none of them carries an event handler.
 */
function PendingControl({ page, group, field, t }: {
  readonly page: PendingPage;
  readonly group: PendingGroup;
  readonly field: PendingField;
  readonly t: Translator;
}) {
  const id = pendingControlId(page, field);
  const label = t(field.labelKey);
  const reference = t(field.referenceKey);
  const reasonId = `${id}-reason`;
  const radioName = `${PENDING_ID_PREFIX}-${page.tab}-${group.id}`;
  const options = field.choices ?? [];
  switch (field.kind) {
    case 'checkbox':
      return (
        <input
          id={id}
          type="checkbox"
          className="options-pending__checkbox"
          disabled
          aria-disabled="true"
          aria-describedby={reasonId}
          title={reference}
          data-pending="true"
        />
      );
    case 'radio':
      return (
        <input
          id={id}
          type="radio"
          name={radioName}
          className="options-pending__radio"
          disabled
          aria-disabled="true"
          aria-describedby={reasonId}
          title={reference}
          data-pending="true"
        />
      );
    case 'radio_group':
      return (
        <div
          className="options-pending__choices"
          role="radiogroup"
          aria-labelledby={`${id}-label`}
          aria-describedby={reasonId}
          aria-disabled="true"
          data-pending="true"
        >
          {options.map(choice => (
            <label key={choice.id} className="options-pending__check" htmlFor={`${id}-${choice.id}`}>
              <input
                id={`${id}-${choice.id}`}
                type="radio"
                name={radioName}
                disabled
                aria-disabled="true"
                title={reference}
                data-pending="true"
              />
              <span>{t(choice.labelKey)}</span>
            </label>
          ))}
        </div>
      );
    case 'select':
      return (
        <select
          id={id}
          className="select options-pending__select"
          aria-label={label}
          aria-describedby={reasonId}
          defaultValue={options[0]?.id ?? ''}
          title={reference}
          disabled
          aria-disabled="true"
          data-pending="true"
        >
          {options.map(choice => (
            <option key={choice.id} value={choice.id} disabled>{t(choice.labelKey)}</option>
          ))}
        </select>
      );
    case 'list':
      return (
        <select
          id={id}
          className="select options-pending__list"
          size={8}
          aria-label={label}
          aria-describedby={reasonId}
          title={reference}
          disabled
          aria-disabled="true"
          data-pending="true"
        />
      );
    case 'text':
    case 'path':
      return (
        <input
          id={id}
          type="text"
          className="options-pending__input"
          value=""
          readOnly
          aria-describedby={reasonId}
          title={reference}
          disabled
          aria-disabled="true"
          data-pending="true"
        />
      );
    case 'button':
    default:
      return (
        <button
          type="button"
          className="options-pending__button"
          aria-describedby={reasonId}
          title={reference}
          disabled
          aria-disabled="true"
          data-pending="true"
        >
          {label}
        </button>
      );
  }
}

/**
 * A renderer for a page's real settings rows. The six grouped parity pages put
 * their existing real rows back inside the official group boxes through this
 * callback; the shell pages never pass one.
 */
export type RealFieldRenderer = (fieldId: string) => React.ReactNode;

/** One pending field row, shaped like its official control. */
function PendingFieldRow({ page, group, field, t, renderReal }: {
  readonly page: PendingPage;
  readonly group: PendingGroup;
  readonly field: PendingGroupField;
  readonly t: Translator;
  readonly renderReal?: RealFieldRenderer;
}) {
  if (field.kind === 'real') {
    return (
      <div
        className="options-pending__field options-pending__field--real"
        data-real-field={field.fieldId}
      >
        {renderReal ? renderReal(field.fieldId) : null}
      </div>
    );
  }
  const id = pendingControlId(page, field);
  const label = t(field.labelKey);
  const reference = t(field.referenceKey);
  const reason = <PendingReason id={`${id}-reason`} text={reference} />;
  const control = <PendingControl page={page} group={group} field={field} t={t} />;
  if (field.kind === 'button') {
    return (
      <div className="options-pending__field options-pending__field--button" data-pending="true" data-pending-field={field.id}>
        {control}
        {reason}
      </div>
    );
  }
  if (field.kind === 'checkbox' || field.kind === 'radio') {
    return (
      <div className="options-pending__field" data-pending="true" data-pending-field={field.id}>
        <label className="options-pending__check" htmlFor={id}>
          {control}
          <span>{label}</span>
        </label>
        {reason}
      </div>
    );
  }
  if (field.kind === 'radio_group' || field.kind === 'list') {
    return (
      <div className="options-pending__field options-pending__field--stack" data-pending="true" data-pending-field={field.id}>
        {field.kind === 'radio_group'
          ? <span id={`${id}-label`} className="options-pending__label">{label}</span>
          : <label className="options-pending__label" htmlFor={id}>{label}</label>}
        {control}
        {reason}
      </div>
    );
  }
  if (field.kind === 'select') {
    // A drop-down whose own current choice names the setting hides the extra
    // label; every other drop-down shows its label above the control.
    return (
      <div className="options-pending__field options-pending__field--stack" data-pending="true" data-pending-field={field.id}>
        {field.hideLabel
          ? null
          : <label className="options-pending__label" htmlFor={id}>{label}</label>}
        {control}
        {reason}
      </div>
    );
  }
  return (
    <div className="options-pending__field" data-pending="true" data-pending-field={field.id}>
      <label className="options-pending__label" htmlFor={id}>{label}</label>
      {control}
      {reason}
    </div>
  );
}

/** One official group box, or a leaf row when the group title is the label. */
function PendingGroupBlock({ page, group, t, renderReal }: {
  readonly page: PendingPage;
  readonly group: PendingGroup;
  readonly t: Translator;
  readonly renderReal?: RealFieldRenderer;
}) {
  const only = group.fields.length === 1 ? group.fields[0] : undefined;
  const leaf = only !== undefined && only.kind !== 'real' && only.labelKey === group.labelKey;
  const rows = group.fields.map(field => (
    <PendingFieldRow
      key={field.id}
      page={page}
      group={group}
      field={field}
      t={t}
      renderReal={renderReal}
    />
  ));
  if (leaf) {
    return (
      <section
        className="options-pending__group options-pending__group--leaf"
        data-pending="true"
        data-pending-group={group.id}
      >
        {rows}
      </section>
    );
  }
  const titleId = `${PENDING_ID_PREFIX}-${page.tab}-${group.id}-title`;
  return (
    <fieldset
      className="options-pending__group"
      data-pending="true"
      data-pending-group={group.id}
      aria-labelledby={titleId}
    >
      <legend id={titleId} className="options-pending__group-title">{t(group.labelKey)}</legend>
      {rows}
    </fieldset>
  );
}

/** One column of disabled official action buttons beside the page content. */
function PendingActions({ actions, placement, t }: {
  readonly actions: readonly PendingAction[];
  readonly placement: 'right' | 'bottom';
  readonly t: Translator;
}) {
  const reference = t(PENDING_UNAVAILABLE_KEY);
  return (
    <div
      className={`options-pending__actions options-pending__actions--${placement}`}
      data-pending="true"
      data-pending-actions={placement}
    >
      {actions.map(action => (
        <button
          key={action.id}
          type="button"
          className="options-pending__button"
          title={reference}
          disabled
          aria-disabled="true"
          data-pending="true"
          data-pending-action={action.id}
        >
          {t(action.labelKey)}
        </button>
      ))}
    </div>
  );
}

/** The whole pending page body: official columns and optional action column. */
export function PendingPageView({ page, tabLabel, t, renderReal }: {
  readonly page: PendingPage;
  readonly tabLabel: string;
  readonly t: Translator;
  readonly renderReal?: RealFieldRenderer;
}) {
  const placement = page.actionsPlacement ?? 'bottom';
  return (
    <section
      className={`options-pending options-pending--${page.layout}`}
      aria-label={tabLabel}
      data-pending="true"
      data-pending-page={page.tab}
      data-pending-layout={page.layout}
    >
      {page.noticeKey ? <p className="options-pending__note">{t(page.noticeKey)}</p> : null}
      <div className="options-pending__layout">
        <div className="options-pending__columns" data-pending-columns={page.columns.length}>
          {page.columns.map((groups, index) => (
            <div key={index} className="options-pending__column" data-pending-column={index}>
              {groups.map(group => (
                <PendingGroupBlock
                  key={group.id}
                  page={page}
                  group={group}
                  t={t}
                  renderReal={renderReal}
                />
              ))}
            </div>
          ))}
        </div>
        {page.actions && page.actions.length > 0 ? (
          <PendingActions actions={page.actions} placement={placement} t={t} />
        ) : null}
      </div>
    </section>
  );
}

/**
 * The omitted-content notice for a real settings page: the remaining official
 * group and field names this build has no setting for. It renders text only (no
 * controls, no stored values); the rows above it are the page's real settings.
 */
export function OmittedNotice({ page, t }: {
  readonly page: OmittedPage;
  readonly t: Translator;
}) {
  return (
    <section
      className="options-pending options-omitted"
      aria-label={t(OMITTED_TITLE_KEY)}
      data-pending="true"
      data-omitted="true"
      data-omitted-page={page.tab}
    >
      <p className="options-pending__title">
        <Icon name="info" size={13} />
        <span>{t(OMITTED_TITLE_KEY)}</span>
      </p>
      <p className="options-pending__body">{t(OMITTED_BODY_KEY)}</p>
      <p className="options-pending__note">{t(page.noteKey)}</p>
      {page.groups.map(group => (
        <section
          key={group.id}
          className="options-pending__group"
          data-omitted-group={group.id}
        >
          <h4 className="options-pending__group-title">{t(group.labelKey)}</h4>
          <p className="options-pending__body">{t(group.fieldsKey)}</p>
        </section>
      ))}
    </section>
  );
}
