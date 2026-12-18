// New/Modify Multiline Style dialog body.
//
// Rendered inside MultilineStyleDialog's portal so the Manager, Create New and
// Modify views share one modal shell. The host session store only holds `name`
// and `spacing`, so only Spacing is editable here (mapped into Elements with a
// visible note); Description, Caps, Fill, Display joints and the Elements table
// are disabled reference controls carrying `data-pending`.
import React from 'react';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import {
  MULTILINE_STYLE_CAPS_ANGLE,
  MULTILINE_STYLE_CAPS_COLUMNS,
  MULTILINE_STYLE_CAPS_ROWS,
  MULTILINE_STYLE_DISPLAY_JOINTS,
  MULTILINE_STYLE_ELEMENT_BUTTONS,
  MULTILINE_STYLE_ELEMENT_COLUMNS,
  MULTILINE_STYLE_ELEMENT_FIELDS,
  MULTILINE_STYLE_ELEMENT_REFERENCE_ROWS,
  MULTILINE_STYLE_FILL,
} from '../cad/multiline-style-layout.ts';
import type { CadMultilineStyleStatus } from '../cad/cad-status.ts';

export interface MultilineStyleModifyDialogProps {
  readonly style: CadMultilineStyleStatus;
  readonly spacing: string;
  readonly disabled: boolean;
  readonly busy: boolean;
  readonly spacingRef?: React.Ref<HTMLInputElement>;
  readonly onSpacingChange: (value: string) => void;
  readonly onSubmit: (event: React.FormEvent<HTMLFormElement>) => void;
}

export function MultilineStyleModifyDialog({
  style,
  spacing,
  disabled,
  busy,
  spacingRef,
  onSpacingChange,
  onSubmit,
}: MultilineStyleModifyDialogProps) {
  const { t } = useI18n();

  return (
    <form
      id="ml-style-modify-form"
      className="ml-style__modify"
      onSubmit={onSubmit}
      aria-label={t('ml_style.modify_title', { name: style.name })}
      aria-busy={busy || undefined}
    >
      <div className="ml-style__desc-row">
        <label
          className="ml-style__field ml-style__pending"
          data-pending="true"
          title={t('ml_style.description_pending')}
        >
          <span>{t('ml_style.description')}</span>
          <textarea
            rows={1}
            value=""
            readOnly
            disabled
            data-pending="true"
            title={t('ml_style.description_pending')}
            aria-label={t('ml_style.description')}
          />
        </label>
        <p className="ml-style__pending-note" role="status" data-pending="true">
          {t('ml_style.description_pending')}
        </p>
      </div>
      <div className="ml-style__modify-grid">
        <div className="ml-style__modify-left">
          <fieldset
            className="ml-style__group ml-style__pending"
            data-pending="true"
            title={t('ml_style.pending.caps')}
          >
            <legend>{t('ml_style.caps')}</legend>
            <table
              className="ml-style__caps"
              aria-label={t('ml_style.caps')}
              data-pending="true"
              title={t('ml_style.pending.caps')}
            >
              <thead>
                <tr>
                  <th scope="col" aria-label={t('ml_style.caps')} />
                  {MULTILINE_STYLE_CAPS_COLUMNS.map(column => (
                    <th key={column.id} scope="col">{t(column.labelKey)}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {MULTILINE_STYLE_CAPS_ROWS.map(row => (
                  <tr key={row.id}>
                    <th scope="row">{t(row.labelKey)}</th>
                    {MULTILINE_STYLE_CAPS_COLUMNS.map(column => (
                      <td key={column.id}>
                        <input
                          type="checkbox"
                          disabled
                          data-pending="true"
                          title={t('ml_style.pending.caps')}
                          aria-label={`${t(row.labelKey)} ${t(column.labelKey)}`}
                        />
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
            <div className="ml-style__caps-angle">
              <span>{t(MULTILINE_STYLE_CAPS_ANGLE.labelKey)}</span>
              <input
                type="text"
                value={MULTILINE_STYLE_CAPS_ANGLE.startReference}
                readOnly
                disabled
                data-pending="true"
                title={t(MULTILINE_STYLE_CAPS_ANGLE.pendingKey)}
                aria-label={t('ml_style.caps.angle_start')}
              />
              <input
                type="text"
                value={MULTILINE_STYLE_CAPS_ANGLE.endReference}
                readOnly
                disabled
                data-pending="true"
                title={t(MULTILINE_STYLE_CAPS_ANGLE.pendingKey)}
                aria-label={t('ml_style.caps.angle_end')}
              />
            </div>
            <p className="ml-style__pending-note" role="status" data-pending="true">
              {t(MULTILINE_STYLE_CAPS_ANGLE.pendingKey)}
            </p>
          </fieldset>
          <fieldset
            className="ml-style__group ml-style__pending"
            data-pending="true"
            title={t(MULTILINE_STYLE_FILL.pendingKey)}
          >
            <legend>{t(MULTILINE_STYLE_FILL.titleKey)}</legend>
            <label
              className="ml-style__field ml-style__pending"
              data-pending="true"
              title={t(MULTILINE_STYLE_FILL.pendingKey)}
            >
              <span>{t(MULTILINE_STYLE_FILL.colorLabelKey)}</span>
              <select
                value={t(MULTILINE_STYLE_FILL.referenceKey)}
                disabled
                data-pending="true"
                title={t(MULTILINE_STYLE_FILL.pendingKey)}
                aria-label={t(MULTILINE_STYLE_FILL.colorLabelKey)}
                onChange={() => undefined}
              >
                <option value={t(MULTILINE_STYLE_FILL.referenceKey)}>
                  {t(MULTILINE_STYLE_FILL.referenceKey)}
                </option>
              </select>
            </label>
            <p className="ml-style__pending-note" role="status" data-pending="true">
              {t(MULTILINE_STYLE_FILL.pendingKey)}
            </p>
          </fieldset>
          <label
            className="ml-style__check ml-style__pending"
            data-pending="true"
            title={t(MULTILINE_STYLE_DISPLAY_JOINTS.pendingKey)}
          >
            <input
              type="checkbox"
              disabled
              data-pending="true"
              title={t(MULTILINE_STYLE_DISPLAY_JOINTS.pendingKey)}
            />
            <span>{t(MULTILINE_STYLE_DISPLAY_JOINTS.labelKey)}</span>
          </label>
          <p className="ml-style__pending-note" role="status" data-pending="true">
            {t(MULTILINE_STYLE_DISPLAY_JOINTS.pendingKey)}
          </p>
        </div>
        <div className="ml-style__modify-right">
          <fieldset className="ml-style__group">
            <legend>{t('ml_style.elements')}</legend>
            <table
              className="ml-style__elements"
              aria-label={t('ml_style.elements')}
              data-pending="true"
              title={t('ml_style.pending.elements')}
            >
              <thead>
                <tr>
                  {MULTILINE_STYLE_ELEMENT_COLUMNS.map(column => (
                    <th key={column.id} scope="col">{t(column.labelKey)}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {MULTILINE_STYLE_ELEMENT_REFERENCE_ROWS.map(row => (
                  <tr
                    key={row.id}
                    data-pending="true"
                    title={t('ml_style.pending.elements')}
                  >
                    <td>{row.offset}</td>
                    <td>{t(row.colorKey)}</td>
                    <td>{t(row.linetypeKey)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
            <p className="ml-style__pending-note" role="status" data-pending="true">
              {t('ml_style.pending.elements')}
            </p>
            <div className="ml-style__element-buttons">
              {MULTILINE_STYLE_ELEMENT_BUTTONS.map(button => (
                <Button
                  key={button.id}
                  size="xs"
                  disabled
                  data-pending="true"
                  title={button.pendingKey !== undefined ? t(button.pendingKey) : undefined}
                >
                  {t(button.labelKey)}
                </Button>
              ))}
            </div>
            <div className="ml-style__element-fields">
              {MULTILINE_STYLE_ELEMENT_FIELDS.map(field => {
                if (field.kind === 'real') {
                  return (
                    <div key={field.id} className="ml-style__field-wrap">
                      <label className="ml-style__field">
                        <span>{t(field.labelKey)}</span>
                        <input
                          id="ml-style-spacing"
                          ref={spacingRef}
                          type="text"
                          inputMode="decimal"
                          value={spacing}
                          autoComplete="off"
                          spellCheck={false}
                          disabled={disabled}
                          onChange={event => onSpacingChange(event.target.value)}
                        />
                      </label>
                      {field.noteKey !== undefined ? (
                        <p className="ml-style__mapnote" data-mapping-note="spacing">
                          {t(field.noteKey)}
                        </p>
                      ) : null}
                    </div>
                  );
                }
                const pending = field.pendingKey !== undefined ? t(field.pendingKey) : '';
                if (field.control === 'select') {
                  const reference = field.referenceKey !== undefined ? t(field.referenceKey) : '—';
                  return (
                    <label
                      key={field.id}
                      className="ml-style__field ml-style__pending"
                      data-pending="true"
                      title={pending}
                    >
                      <span>{t(field.labelKey)}</span>
                      <select
                        value={reference}
                        disabled
                        data-pending="true"
                        title={pending}
                        aria-label={t(field.labelKey)}
                        onChange={() => undefined}
                      >
                        <option value={reference}>{reference}</option>
                      </select>
                    </label>
                  );
                }
                if (field.control === 'button') {
                  return (
                    <div
                      key={field.id}
                      className="ml-style__field-wrap ml-style__pending"
                      data-pending="true"
                      title={pending}
                    >
                      <span className="ml-style__field-label">{t(field.labelKey)}</span>
                      <Button
                        size="xs"
                        disabled
                        data-pending="true"
                        title={pending}
                        aria-label={t('ml_style.linetype_button')}
                      >
                        {t('ml_style.linetype_button')}
                      </Button>
                    </div>
                  );
                }
                const reference = field.referenceValue ?? '';
                return (
                  <label
                    key={field.id}
                    className="ml-style__field ml-style__pending"
                    data-pending="true"
                    title={pending}
                  >
                    <span>{t(field.labelKey)}</span>
                    <input
                      type="text"
                      value={reference}
                      readOnly
                      disabled
                      data-pending="true"
                      title={pending}
                      aria-label={t(field.labelKey)}
                    />
                  </label>
                );
              })}
            </div>
          </fieldset>
        </div>
      </div>
    </form>
  );
}
