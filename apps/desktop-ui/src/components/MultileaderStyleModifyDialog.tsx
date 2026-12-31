// Modify Multileader Style dialog body: the three official tabs.
//
// Rendered inside MultileaderStyleDialog's portal so the Manager and the
// Modify dialog share one modal shell (title, backdrop, Escape, focus return).
// The host-backed fields (the base fields plus the 22 extended fields) stay
// editable controls; the vertical landing-gap row binds the same `landingGap`
// draft field as the horizontal one; the text style browse button opens the
// Text Style Manager. `scaleToLayout` and `extendLeader` are the only pending
// reference controls, and real rows are conditionally disabled by the draft
// (multileader type, annotative state).
import React from 'react';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import {
  MLEADER_STYLE_BOOLEAN_FIELDS,
  MLEADER_STYLE_NUMERIC_FIELDS,
  MLEADER_STYLE_SELECT_FIELDS,
  mleaderStyleFieldErrorKey,
  mleaderStyleOptionKey,
} from '../properties/mleader-style.ts';
import type {
  MLeaderStyleDraft,
  MLeaderStyleField,
  MLeaderStyleModifyPlan,
} from '../properties/mleader-style.ts';
import {
  MLEADER_STYLE_TABS,
  mleaderStyleTab,
  mleaderStyleRowDisabled,
} from '../properties/mleader-style-layout.ts';
import type {
  MLeaderStyleActionRow,
  MLeaderStyleFormGroup,
  MLeaderStyleFormRow,
  MLeaderStylePendingRow,
  MLeaderStyleRealRow,
  MLeaderStyleTabId,
} from '../properties/mleader-style-layout.ts';

export interface MultileaderStyleModifyDialogProps {
  readonly styleName: string;
  readonly draft: MLeaderStyleDraft;
  readonly plan: MLeaderStyleModifyPlan;
  readonly textStyleOptions: readonly string[];
  readonly onOpenTextStyle: () => void;
  readonly activeTab: MLeaderStyleTabId;
  readonly disabled: boolean;
  readonly busy: boolean;
  readonly preview: React.ReactNode;
  readonly firstTabRef?: React.Ref<HTMLButtonElement>;
  readonly onTabChange: (tab: MLeaderStyleTabId) => void;
  readonly onFieldChange: (field: MLeaderStyleField, value: string) => void;
  readonly onSubmit: (event: React.FormEvent<HTMLFormElement>) => void;
}

export function MultileaderStyleModifyDialog({
  styleName,
  draft,
  plan,
  textStyleOptions,
  onOpenTextStyle,
  activeTab,
  disabled,
  busy,
  preview,
  firstTabRef,
  onTabChange,
  onFieldChange,
  onSubmit,
}: MultileaderStyleModifyDialogProps) {
  const { t } = useI18n();
  const tab = mleaderStyleTab(activeTab);

  function handleTabKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, index: number) {
    const last = MLEADER_STYLE_TABS.length - 1;
    let next = index;
    if (event.key === 'ArrowRight' || event.key === 'ArrowDown') next = index === last ? 0 : index + 1;
    else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') next = index === 0 ? last : index - 1;
    else if (event.key === 'Home') next = 0;
    else if (event.key === 'End') next = last;
    else return;
    event.preventDefault();
    onTabChange(MLEADER_STYLE_TABS[next].id);
    const tabs = event.currentTarget.parentElement?.querySelectorAll<HTMLButtonElement>('[role="tab"]');
    tabs?.[next]?.focus();
  }

  function renderRealRow(row: MLeaderStyleRealRow) {
    const selectSpec = MLEADER_STYLE_SELECT_FIELDS.find(spec => spec.key === row.field);
    const booleanSpec = MLEADER_STYLE_BOOLEAN_FIELDS.find(spec => spec.key === row.field);
    const numericSpec = MLEADER_STYLE_NUMERIC_FIELDS.find(spec => spec.key === row.field);
    const fieldError = mleaderStyleFieldErrorKey(row.field, draft[row.field]);
    const rowDisabled = disabled || mleaderStyleRowDisabled(row.field, draft);
    if (booleanSpec) {
      return (
        <div key={row.id} className="mleader-style__field-wrap">
          <label
            className={['mleader-style__check', fieldError !== null ? 'is-invalid' : ''].filter(Boolean).join(' ')}
          >
            <input
              id={`mleader-style-${row.id.replace(/^real\./, '')}`}
              type="checkbox"
              checked={String(draft[row.field]) === 'true'}
              disabled={rowDisabled}
              data-disabled-by-state={disabled ? undefined : (rowDisabled ? 'true' : undefined)}
              aria-invalid={fieldError !== null || undefined}
              onChange={event => onFieldChange(row.field, event.target.checked ? 'true' : 'false')}
            />
            <span>{t(row.labelKey)}</span>
          </label>
          {row.noteKey ? (
            <p className="mleader-style__mapnote" data-mapping-note={row.field}>{t(row.noteKey)}</p>
          ) : null}
        </div>
      );
    }
    return (
      <div key={row.id} className="mleader-style__field-wrap">
        <label
          className={['mleader-style__field', 'mleader-style__field--inline', fieldError !== null ? 'is-invalid' : ''].filter(Boolean).join(' ')}
        >
          <span className="mleader-style__field-label">{t(row.labelKey)}</span>
          {row.field === 'textStyleName' ? (
            <select
              id="mleader-style-textStyleName"
              value={draft.textStyleName}
              disabled={rowDisabled}
              data-disabled-by-state={disabled ? undefined : (rowDisabled ? 'true' : undefined)}
              title={draft.textStyleName.length > 0 ? draft.textStyleName : undefined}
              aria-invalid={fieldError !== null || undefined}
              onChange={event => onFieldChange(row.field, event.target.value)}
            >
              {textStyleOptions.map(name => (
                <option key={name} value={name}>{name}</option>
              ))}
            </select>
          ) : selectSpec ? (
            <select
              id={`mleader-style-${row.field}`}
              value={draft[row.field]}
              disabled={rowDisabled}
              data-disabled-by-state={disabled ? undefined : (rowDisabled ? 'true' : undefined)}
              aria-invalid={fieldError !== null || undefined}
              onChange={event => onFieldChange(row.field, event.target.value)}
            >
              {selectSpec.options.map(value => (
                <option key={value} value={value}>{t(mleaderStyleOptionKey(selectSpec.key, value))}</option>
              ))}
            </select>
          ) : (
            <input
              id={`mleader-style-${row.id.replace(/^real\./, '')}`}
              type="text"
              inputMode={numericSpec === undefined
                ? 'text'
                : (numericSpec.kind === 'integer' ? 'numeric' : 'decimal')}
              value={draft[row.field]}
              autoComplete="off"
              spellCheck={false}
              disabled={rowDisabled}
              data-disabled-by-state={disabled ? undefined : (rowDisabled ? 'true' : undefined)}
              aria-invalid={fieldError !== null || undefined}
              onChange={event => onFieldChange(row.field, event.target.value)}
            />
          )}
        </label>
        {row.noteKey ? (
          <p className="mleader-style__mapnote" data-mapping-note={row.field}>{t(row.noteKey)}</p>
        ) : null}
      </div>
    );
  }

  function renderPendingRow(row: MLeaderStylePendingRow) {
    const pending = t(row.pendingKey);
    const reference = row.referenceKey !== undefined
      ? t(row.referenceKey)
      : (row.referenceValue ?? '');
    if (row.control === 'checkbox') {
      return (
        <label
          key={row.id}
          className="mleader-style__check mleader-style__field--pending"
          data-pending="true"
          title={pending}
        >
          <input type="checkbox" defaultChecked={row.referenceChecked === true} disabled data-pending="true" />
          <span>{t(row.labelKey)}</span>
        </label>
      );
    }
    if (row.control === 'button') {
      return (
        <div
          key={row.id}
          className="mleader-style__field-wrap mleader-style__field--pending"
          data-pending="true"
          title={pending}
        >
          <span className="mleader-style__field-label">{t(row.labelKey)}</span>
          <Button size="xs" disabled data-pending="true" title={pending} aria-label={t(row.labelKey)}>...</Button>
        </div>
      );
    }
    if (row.control === 'select') {
      return (
        <label
          key={row.id}
          className="mleader-style__field mleader-style__field--inline mleader-style__field--pending"
          data-pending="true"
          title={pending}
        >
          <span className="mleader-style__field-label">{t(row.labelKey)}</span>
          <select
            value={reference}
            disabled
            data-pending="true"
            aria-label={t(row.labelKey)}
            onChange={() => undefined}
          >
            <option value={reference}>{reference}</option>
          </select>
        </label>
      );
    }
    return (
      <label
        key={row.id}
        className="mleader-style__field mleader-style__field--inline mleader-style__field--pending"
        data-pending="true"
        title={pending}
      >
        <span className="mleader-style__field-label">{t(row.labelKey)}</span>
        <input
          type="text"
          value={reference}
          readOnly
          disabled
          data-pending="true"
          aria-label={t(row.labelKey)}
        />
      </label>
    );
  }

  function renderActionRow(row: MLeaderStyleActionRow) {
    return (
      <div key={row.id} className="mleader-style__field-wrap">
        <span className="mleader-style__field-label">{t(row.labelKey)}</span>
        <Button
          type="button"
          size="xs"
          disabled={disabled}
          aria-label={t(row.labelKey)}
          title={busy ? t('linux.busy') : t('mleader_style.text_style_button_title')}
          onClick={onOpenTextStyle}
        >
          ...
        </Button>
      </div>
    );
  }

  function renderRows(rows: readonly MLeaderStyleFormRow[]) {
    return rows.map(row => {
      if (row.kind === 'real') return renderRealRow(row);
      if (row.kind === 'action') return renderActionRow(row);
      return renderPendingRow(row);
    });
  }

  function renderGroup(groupSpec: MLeaderStyleFormGroup) {
    return (
      <fieldset key={groupSpec.id} className="mleader-style__group">
        <legend>{t(groupSpec.titleKey)}</legend>
        {renderRows(groupSpec.rows)}
        {(groupSpec.subgroups ?? []).map(subgroup => (
          <fieldset key={subgroup.id} className="mleader-style__subgroup">
            <legend>{t(subgroup.titleKey)}</legend>
            {renderRows(subgroup.rows)}
          </fieldset>
        ))}
      </fieldset>
    );
  }

  return (
    <form
      id="mleader-style-modify-form"
      className="mleader-style__modify"
      onSubmit={onSubmit}
      aria-label={t('mleader_style.modify_title', { name: styleName })}
      aria-busy={busy || undefined}
    >
      <div className="mleader-style__tabs" role="tablist" aria-label={t('mleader_style.tabs_label')}>
        {MLEADER_STYLE_TABS.map((spec, index) => {
          const selected = spec.id === tab.id;
          return (
            <button
              key={spec.id}
              ref={index === 0 ? firstTabRef : undefined}
              type="button"
              id={`mleader-style-tab-${spec.id}`}
              className={['mleader-style__tab', selected ? 'is-active' : ''].filter(Boolean).join(' ')}
              role="tab"
              aria-selected={selected}
              aria-controls={`mleader-style-tabpanel-${spec.id}`}
              tabIndex={selected ? 0 : -1}
              data-tab-id={spec.id}
              onClick={() => onTabChange(spec.id)}
              onKeyDown={event => handleTabKeyDown(event, index)}
            >
              {t(spec.labelKey)}
            </button>
          );
        })}
      </div>
      <div className="mleader-style__modify-body">
        <div
          id={`mleader-style-tabpanel-${tab.id}`}
          className="mleader-style__tabpanel"
          role="tabpanel"
          aria-labelledby={`mleader-style-tab-${tab.id}`}
        >
          {tab.groups.map(renderGroup)}
          <p className="mleader-style__pending-note" role="status" data-pending="true">
            {t(tab.pendingNoticeKey)}
          </p>
          {plan.errorKey !== null ? (
            <p className="mleader-style__error" role="alert">{t(plan.errorKey)}</p>
          ) : null}
        </div>
        <div className="mleader-style__modify-preview">{preview}</div>
      </div>
    </form>
  );
}
