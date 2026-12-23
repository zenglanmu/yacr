// The Concept Tags inline colour editor, split out of `ConceptTagsPanel.tsx`.
// The panel keeps the colour draft, the plan, the guarded write and the
// focus/ref ownership; this module only draws the hex/ACI fields and the
// Apply/Cancel controls from explicit props and callbacks.
import type { KeyboardEvent, RefObject } from 'react';
import { useI18n } from '../../context.ts';
import type { ConceptTagColorDraft, ConceptTagColorPlan } from './tags.ts';

interface TagsColorEditorProps {
  readonly draft: ConceptTagColorDraft;
  readonly pickerValue: string;
  readonly plan: ConceptTagColorPlan | null;
  readonly busy: boolean;
  readonly fieldRef: RefObject<HTMLInputElement | null>;
  readonly onPickHex: (value: string) => void;
  readonly onHexText: (value: string) => void;
  readonly onAciText: (value: string) => void;
  readonly onFieldKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
  readonly onApply: () => void;
  readonly onCancel: () => void;
  readonly onGroupKeyDown: (event: KeyboardEvent<HTMLDivElement>) => void;
}

/** The inline colour editor for one tag row: native picker, hex, ACI, hint and buttons. */
export function TagsColorEditor({
  draft,
  pickerValue,
  plan,
  busy,
  fieldRef,
  onPickHex,
  onHexText,
  onAciText,
  onFieldKeyDown,
  onApply,
  onCancel,
  onGroupKeyDown,
}: TagsColorEditorProps) {
  const { t } = useI18n();
  return (
    <div
      id="concept-tags-color-editor"
      className="concept-tags__color"
      role="group"
      aria-label={t('concept.tags.color_edit', { name: draft.layer })}
      onKeyDown={onGroupKeyDown}
    >
      <div className="concept-tags__color-title">
        {t('concept.tags.color_title', { name: draft.layer })}
      </div>
      <div className="concept-tags__color-row">
        <span className="concept-tags__color-label">{t('concept.tags.color_hex')}</span>
        <input
          type="color"
          className="concept-tags__color-native"
          value={pickerValue}
          disabled={busy}
          aria-label={t('concept.tags.color_pick', { name: draft.layer })}
          aria-describedby="concept-tags-color-hint"
          title={t('concept.tags.color_pick', { name: draft.layer })}
          onChange={event => { onPickHex(event.currentTarget.value); }}
          onKeyDown={onFieldKeyDown}
        />
        <input
          ref={fieldRef}
          type="text"
          className="concept-tags__color-hex"
          value={draft.hexText}
          placeholder={t('concept.tags.color_hex_placeholder')}
          aria-label={t('concept.tags.color_hex')}
          aria-describedby="concept-tags-color-hint"
          readOnly={busy}
          onChange={event => { onHexText(event.currentTarget.value); }}
          onKeyDown={onFieldKeyDown}
        />
      </div>
      <div className="concept-tags__color-row">
        <span className="concept-tags__color-label">{t('concept.tags.color_aci')}</span>
        <input
          type="text"
          className="concept-tags__color-aci"
          value={draft.aciText}
          placeholder={t('concept.tags.color_aci_placeholder')}
          aria-label={t('concept.tags.color_aci')}
          aria-describedby="concept-tags-color-hint"
          readOnly={busy}
          onChange={event => { onAciText(event.currentTarget.value); }}
          onKeyDown={onFieldKeyDown}
        />
      </div>
      <p id="concept-tags-color-hint" className="concept-tags__color-hint">
        {t('concept.tags.color_hint')}
      </p>
      {draft.errorKey !== null ? (
        <p className="concept-tags__color-error" role="alert">{t(draft.errorKey)}</p>
      ) : null}
      <div className="concept-tags__color-buttons">
        <button
          type="button"
          className="concept-tags__confirm-yes concept-tags__color-apply"
          disabled={busy || (plan !== null && plan.kind === 'noop')}
          title={plan !== null && plan.kind === 'noop'
            ? t('concept.tags.color_no_change')
            : undefined}
          onClick={onApply}
        >
          {t('concept.tags.color_apply')}
        </button>
        <button
          type="button"
          className="concept-tags__confirm-no concept-tags__color-cancel"
          disabled={busy}
          onClick={onCancel}
        >
          {t('concept.tags.color_cancel')}
        </button>
      </div>
    </div>
  );
}
