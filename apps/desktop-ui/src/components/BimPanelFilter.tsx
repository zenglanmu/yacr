// The BIM panel's property-filter bar: the applied-term chip and the
// `pset.property op value` form, split out of `BimPanel.tsx` so that file stays
// under the code-file ceiling. The form is presentational: the draft, the
// validation note and the open/closed flag are the panel's own state.
import React from 'react';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import {
  bimOperatorKey,
  bimValueKindKey,
} from '../bim/bim-query.ts';
import type { BimPropertyDraft, BimPropertyFilter, BimValueKind } from '../bim/bim-query.ts';

/** Everything the bar needs from the panel (the panel owns the state). */
export interface BimPropertyBarProps {
  readonly open: boolean;
  readonly triggerRef: React.RefObject<HTMLButtonElement | null>;
  readonly psetRef: React.RefObject<HTMLInputElement | null>;
  readonly draft: BimPropertyDraft;
  readonly draftError: string | null;
  readonly kind: BimValueKind | null;
  readonly applied: BimPropertyFilter | null;
  readonly onToggle: () => void;
  readonly onDraftEntry: (entry: Partial<BimPropertyDraft>) => void;
  readonly onApply: () => void;
  readonly onClose: () => void;
  readonly onRemove: () => void;
  readonly onFormKeyDown: (event: React.KeyboardEvent<HTMLFormElement>) => void;
}

export function BimPropertyBar({
  open: propertyOpen,
  triggerRef: propertyTriggerRef,
  psetRef,
  draft,
  draftError,
  kind: propertyKind,
  applied,
  onToggle: toggleProperty,
  onDraftEntry: setDraftEntry,
  onApply: applyProperty,
  onClose: closeProperty,
  onRemove: removeProperty,
  onFormKeyDown,
}: BimPropertyBarProps) {
  const { t } = useI18n();
  return (
    <>
            <div className="bim__property-bar">
              <Button
                ref={propertyTriggerRef}
                variant="ghost"
                size="xs"
                icon="filter"
                iconSize={13}
                aria-expanded={propertyOpen}
                onClick={toggleProperty}
              >
                {t('bim.property.title')}
              </Button>
              {applied ? (
                <span className="bim__applied">
                  <span className="bim__applied-text" title={t('bim.property.applied', {
                    pset: applied.pset,
                    property: applied.property,
                    op: t(bimOperatorKey(applied.op)),
                    value: String(applied.value.value),
                  })}>
                    {t('bim.property.applied', {
                      pset: applied.pset,
                      property: applied.property,
                      op: t(bimOperatorKey(applied.op)),
                      value: String(applied.value.value),
                    })}
                  </span>
                  <IconButton
                    icon="close"
                    size="xs"
                    iconSize={12}
                    label={t('bim.property.remove')}
                    onClick={removeProperty}
                  />
                </span>
              ) : null}
            </div>

            {propertyOpen ? (
              <form className="bim__form" aria-label={t('bim.property.title')} onKeyDown={onFormKeyDown} onSubmit={event => {
                event.preventDefault();
                applyProperty();
              }}>
                <label className="bim__field">
                  <span className="bim__field-label">{t('bim.property.pset')}</span>
                  <input
                    ref={psetRef}
                    type="text"
                    className="bim__input"
                    value={draft.pset}
                    placeholder={t('bim.property.pset_placeholder')}
                    aria-invalid={draftError ? true : undefined}
                    autoComplete="off"
                    spellCheck={false}
                    onChange={event => { setDraftEntry({ pset: event.target.value }); }}
                  />
                </label>
                <label className="bim__field">
                  <span className="bim__field-label">{t('bim.property.name')}</span>
                  <input
                    type="text"
                    className="bim__input"
                    value={draft.property}
                    placeholder={t('bim.property.name_placeholder')}
                    aria-invalid={draftError ? true : undefined}
                    autoComplete="off"
                    spellCheck={false}
                    onChange={event => { setDraftEntry({ property: event.target.value }); }}
                  />
                </label>
                <div className="bim__field-row">
                  <label className="bim__field bim__field--op">
                    <span className="bim__field-label">{t('bim.property.op')}</span>
                    <select
                      className="bim__input bim__select"
                      value={draft.op}
                      onChange={event => { setDraftEntry({ op: event.target.value as BimPropertyDraft['op'] }); }}
                    >
                      <option value="eq">{t('bim.property.op.eq')}</option>
                      <option value="ne">{t('bim.property.op.ne')}</option>
                      <option value="contains">{t('bim.property.op.contains')}</option>
                    </select>
                  </label>
                  <label className="bim__field bim__field--value">
                    <span className="bim__field-label">
                      {t('bim.property.value')}
                      {propertyKind === null ? null : (
                        <em className="bim__kind">{t(bimValueKindKey(propertyKind))}</em>
                      )}
                    </span>
                    <input
                      type="text"
                      className="bim__input"
                      value={draft.value}
                      placeholder={t('bim.property.value_placeholder')}
                      aria-invalid={draftError ? true : undefined}
                      autoComplete="off"
                      spellCheck={false}
                      onChange={event => { setDraftEntry({ value: event.target.value }); }}
                    />
                  </label>
                </div>
                {draftError ? <p className="bim__form-error" role="alert">{t(draftError)}</p> : null}
                <div className="bim__form-actions">
                  <Button variant="ghost" size="xs" onClick={closeProperty}>{t('tool.cancel')}</Button>
                  <Button variant="solid" size="xs" type="submit">{t('bim.property.apply')}</Button>
                </div>
              </form>
            ) : null}
    </>
  );
}
