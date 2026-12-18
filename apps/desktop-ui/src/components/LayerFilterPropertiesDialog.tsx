// Layer Filter Properties dialog: AutoCAD 2024's Layer Properties Manager
// property-filter editor reached from the Filters pane's `New Property Filter`
// button and the Filter List shortcut menu's `New Properties Filter` /
// `Properties` entries.
//
// Layout follows the official 2024 reference screenshot: the title, `Filter
// name` text field, the `Filter definition` row list (Property / Operator /
// Value columns plus row add/remove buttons; one row is AND, rows are OR) and
// the `Filter preview` grid (Status / Name / On / Freeze / Lock / Plot / Color),
// then OK / Cancel / Help.
//
// Honest gap: this build has no named/user layer filter storage (no host wire,
// no persisted filter model), so every field, row button and `OK` / `Help` is
// disabled with `data-pending="true"` and a visible pending sentence. `Cancel`,
// Escape and a backdrop press close the dialog. Nothing here writes, creates or
// saves a filter.
//
// The dialog is portalled to `document.body` (`.palette-window` clips and
// transforms its children), installs a capture-phase Escape handler so the
// shell does not also cancel a tool behind it, focuses the live Cancel button
// on open, and the Filters pane hands focus back to the trigger/panel on close.
import React, { useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import {
  LAYER_FILTER_PROPERTIES_DEFINITION_COLUMNS,
  LAYER_FILTER_PROPERTIES_DEFINITION_ROWS,
  LAYER_FILTER_PROPERTIES_OPERATOR_OPTIONS,
  LAYER_FILTER_PROPERTIES_PREVIEW_COLUMNS,
  LAYER_FILTER_PROPERTIES_PREVIEW_ROWS,
  LAYER_FILTER_PROPERTIES_PROPERTY_OPTIONS,
} from '../layers/layer-filter-menu.ts';
import './layer-filter-properties.css';

export interface LayerFilterPropertiesDialogProps {
  /** Cancel / Escape / backdrop: close the dialog and return focus. */
  readonly onClose: () => void;
}

export function LayerFilterPropertiesDialog({ onClose }: LayerFilterPropertiesDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLElement | null>(null);
  const cancelRef = useRef<HTMLButtonElement | null>(null);

  // Initial focus lands on the only live control (Cancel); the section itself
  // is programmatically focusable so assistive tech can announce the dialog.
  useEffect(() => {
    cancelRef.current?.focus?.({ preventScroll: true });
  }, []);

  // Escape closes the dialog; capture phase keeps the shell's tool cancel from
  // also firing on the same press. An IME composition owns its Escape.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key !== 'Escape') return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  const fieldPending = t('layers.filter_props.pending.field');
  const okPending = t('layers.filter_props.pending.ok');
  const helpPending = t('layers.filter_props.pending.help');
  const pendingNoteId = 'layer-filter-properties-pending';

  return createPortal(
    <div
      className="layer-filter-props__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={dialogRef}
        className="layer-filter-props"
        role="dialog"
        aria-modal="true"
        aria-labelledby="layer-filter-properties-title"
        aria-describedby={pendingNoteId}
        tabIndex={-1}
        data-testid="layer-filter-properties-dialog"
      >
        <header className="layer-filter-props__head">
          <h2 id="layer-filter-properties-title">
            <Icon name="filter" size={15} />
            {t('layers.filter_props.title')}
          </h2>
        </header>
        <div className="layer-filter-props__body">
          <p
            id={pendingNoteId}
            className="layer-filter-props__pending"
            role="status"
            data-pending="true"
          >
            {t('layers.filter_props.pending.note')}
          </p>

          <div className="layer-filter-props__field">
            <label className="layer-filter-props__label" htmlFor="layer-filter-properties-name">
              {t('layers.filter_props.filter_name')}
            </label>
            <input
              id="layer-filter-properties-name"
              className="layer-filter-props__name"
              type="text"
              defaultValue=""
              readOnly
              disabled
              data-pending="true"
              title={fieldPending}
              placeholder={t('layers.filter_props.filter_name_sample')}
              aria-describedby={pendingNoteId}
            />
          </div>

          <section className="layer-filter-props__section" aria-labelledby="layer-filter-properties-definition-label">
            <h3 id="layer-filter-properties-definition-label" className="layer-filter-props__label">
              {t('layers.filter_props.filter_definition')}
            </h3>
            <p className="layer-filter-props__semantics">{t('layers.filter_props.semantics')}</p>
            <div className="layer-filter-props__grid-wrap">
              <table
                className="layer-filter-props__grid layer-filter-props__grid--definition"
                aria-label={t('layers.filter_props.filter_definition')}
                data-pending="true"
              >
                <thead>
                  <tr>
                    {LAYER_FILTER_PROPERTIES_DEFINITION_COLUMNS.map(column => (
                      <th key={column.id} scope="col">{t(column.labelKey)}</th>
                    ))}
                    <th scope="col">{t('layers.filter_props.column.actions')}</th>
                  </tr>
                </thead>
                <tbody>
                  {LAYER_FILTER_PROPERTIES_DEFINITION_ROWS.map(row => (
                    <tr key={row.id} data-definition-row={row.id}>
                      <td>
                        <select
                          className="layer-filter-props__control"
                          defaultValue={row.property}
                          disabled
                          data-pending="true"
                          title={fieldPending}
                          aria-label={t('layers.filter_props.control.property_aria')}
                        >
                          {LAYER_FILTER_PROPERTIES_PROPERTY_OPTIONS.map(option => (
                            <option key={option.id} value={option.id}>{t(option.labelKey)}</option>
                          ))}
                        </select>
                      </td>
                      <td>
                        <select
                          className="layer-filter-props__control layer-filter-props__control--operator"
                          defaultValue={row.operator}
                          disabled
                          data-pending="true"
                          title={fieldPending}
                          aria-label={t('layers.filter_props.control.operator_aria')}
                        >
                          {LAYER_FILTER_PROPERTIES_OPERATOR_OPTIONS.map(option => (
                            <option key={option.id} value={option.id}>{t(option.labelKey)}</option>
                          ))}
                        </select>
                      </td>
                      <td>
                        <input
                          className="layer-filter-props__control"
                          type="text"
                          defaultValue={row.value}
                          readOnly
                          disabled
                          data-pending="true"
                          title={fieldPending}
                          aria-label={t('layers.filter_props.control.value_aria')}
                        />
                      </td>
                      <td className="layer-filter-props__row-actions">
                        <Button
                          variant="ghost"
                          size="xs"
                          icon="minus"
                          iconSize={12}
                          disabled
                          data-pending="true"
                          title={fieldPending}
                          aria-label={t('layers.filter_props.row.remove_aria')}
                        />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            <div className="layer-filter-props__rows-tools">
              <Button
                variant="ghost"
                size="xs"
                icon="plus"
                iconSize={12}
                disabled
                data-pending="true"
                title={fieldPending}
                aria-label={t('layers.filter_props.row.add_aria')}
              >
                {t('layers.filter_props.row.add')}
              </Button>
            </div>
          </section>

          <section className="layer-filter-props__section" aria-labelledby="layer-filter-properties-preview-label">
            <h3 id="layer-filter-properties-preview-label" className="layer-filter-props__label">
              {t('layers.filter_props.filter_preview')}
            </h3>
            <div className="layer-filter-props__grid-wrap">
              <table
                className="layer-filter-props__grid layer-filter-props__grid--preview"
                aria-label={t('layers.filter_props.filter_preview')}
                data-pending="true"
              >
                <thead>
                  <tr>
                    {LAYER_FILTER_PROPERTIES_PREVIEW_COLUMNS.map(column => (
                      <th key={column.id} scope="col">{t(column.labelKey)}</th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {LAYER_FILTER_PROPERTIES_PREVIEW_ROWS.map(row => (
                    <tr key={row.id} data-preview-row={row.id}>
                      <td className="layer-filter-props__status-cell">
                        <span className="layer-filter-props__status" aria-hidden="true" />
                      </td>
                      <td className="layer-filter-props__name-cell">{row.name}</td>
                      <td>{t(row.onKey)}</td>
                      <td>{t(row.freezeKey)}</td>
                      <td>{t(row.lockKey)}</td>
                      <td>{t(row.plotKey)}</td>
                      <td>
                        <span className="layer-filter-props__color-cell">
                          <span className="layer-filter-props__swatch" data-color={row.color} aria-hidden="true" />
                          <span>{row.color}</span>
                        </span>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </section>
        </div>
        <footer className="layer-filter-props__footer">
          <Button
            variant="solid"
            size="xs"
            className="layer-filter-props__ok"
            disabled
            data-pending="true"
            title={okPending}
            aria-describedby={pendingNoteId}
          >
            {t('layers.filter_props.ok')}
          </Button>
          <Button
            ref={cancelRef}
            variant="ghost"
            size="xs"
            className="layer-filter-props__cancel"
            onClick={onClose}
          >
            {t('layers.filter_props.cancel')}
          </Button>
          <span className="layer-filter-props__spacer" />
          <Button
            variant="ghost"
            size="xs"
            className="layer-filter-props__help"
            disabled
            data-pending="true"
            title={helpPending}
          >
            {t('layers.filter_props.help')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
