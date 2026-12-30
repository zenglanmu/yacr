// The Materials tray Edit tab, split out of `MaterialsPanel.tsx` so the panel
// keeps the shared state, the draft owner, the command dispatch and every
// handler while this module only draws the Edit fields and their disabled
// official rows from explicit props. The opacity field keeps its local text
// buffer so a number can be cleared while typing; every commit goes back to the
// body's draft update callback.
import { useEffect, useState } from 'react';
import type { ReactNode } from 'react';
import { useI18n } from '../../context.ts';
import { materialUnavailableLabelKey } from './materials-panel.ts';
import type { MaterialUnavailableField } from './materials-panel.ts';
import type { DocumentMaterial, MaterialDraft } from './materials.ts';

interface OpacityFieldProps {
  readonly percent: number;
  readonly disabled: boolean;
  readonly label: string;
  readonly onCommit: (percent: number) => void;
}

/**
 * The real opacity slider and percent field. The local text state lets the
 * number field be cleared while typing; only a finite 0..100 value reaches the
 * draft, and the draft's own change test decides whether anything is emitted.
 */
function MaterialOpacityField({ percent, disabled, label, onCommit }: OpacityFieldProps) {
  const [text, setText] = useState(String(percent));
  useEffect(() => {
    setText(String(percent));
  }, [percent]);
  const numeric = text.trim() === '' ? null : Number(text);
  const textInvalid = numeric !== null
    && (!Number.isFinite(numeric) || numeric < 0 || numeric > 100);
  return (
    <div className="concept-materialsPanel__group">
      <span className="concept-materialsPanel__groupTitle">{label}</span>
      <div className="concept-materialsPanel__opacityRow">
        <input
          type="range"
          min={0}
          max={100}
          step={1}
          value={percent}
          disabled={disabled}
          aria-label={label}
          onChange={event => {
            const next = Number(event.currentTarget.value);
            setText(String(next));
            onCommit(next);
          }}
        />
        <input
          type="number"
          min={0}
          max={100}
          step={1}
          value={text}
          disabled={disabled}
          aria-label={label}
          aria-invalid={textInvalid}
          onChange={event => {
            const raw = event.currentTarget.value;
            setText(raw);
            if (raw.trim() === '') return;
            const parsed = Number(raw);
            if (!Number.isFinite(parsed)) return;
            onCommit(Math.min(100, Math.max(0, Math.round(parsed))));
          }}
          onBlur={() => setText(String(percent))}
        />
      </div>
    </div>
  );
}

interface MaterialsPanelEditProps {
  readonly material: DocumentMaterial | null;
  readonly draft: MaterialDraft | null;
  readonly opacityPercent: number;
  readonly textureValid: boolean;
  readonly canEditMaterial: boolean;
  readonly canSave: boolean;
  readonly canDelete: boolean;
  readonly draftInvalid: boolean;
  readonly showChoose: boolean;
  readonly documentEmpty: ReactNode;
  readonly onTextureChange: (texture: string | null) => void;
  readonly onColorChange: (color: string) => void;
  readonly onOpacityCommit: (percent: number) => void;
  readonly onSave: () => void;
  readonly onCancel: () => void;
  readonly onDelete: () => void;
}

/**
 * The Edit tab over the current document material and draft.
 *
 * Every actionable control forwards to the body: the Save/Cancel/Delete buttons
 * call the body's command handler, the field edits call its draft update
 * callback and the unavailable official rows stay disabled with their neutral
 * title. This module only renders and forwards.
 */
export function MaterialsPanelEdit({
  material,
  draft,
  opacityPercent,
  textureValid,
  canEditMaterial,
  canSave,
  canDelete,
  draftInvalid,
  showChoose,
  documentEmpty,
  onTextureChange,
  onColorChange,
  onOpacityCommit,
  onSave,
  onCancel,
  onDelete,
}: MaterialsPanelEditProps) {
  const { t } = useI18n();
  const unavailable = t('concept.materials.edit_unavailable');
  const renderUnavailableCheck = (field: MaterialUnavailableField) => {
    const label = t(materialUnavailableLabelKey(field));
    return (
      <label
        className="concept-materialsPanel__checkRow concept-materialsPanel__checkRow--disabled"
        title={unavailable}
      >
        <input type="checkbox" checked={false} readOnly disabled />
        <span>{label}</span>
      </label>
    );
  };
  return (
    <div
      className="concept-materialsPanel__edit"
      role="tabpanel"
      aria-label={t('concept.materials.edit')}
    >
      {documentEmpty}
      {showChoose ? (
        <p className="concept-materialsPanel__notice">
          {t('concept.materials.edit_choose')}
        </p>
      ) : null}
      {material !== null && draft !== null ? (
        <div
          className="concept-materialsPanel__form"
          role="group"
          aria-label={t('concept.materials.edit_named', { name: material.name })}
        >
          <div className="concept-materialsPanel__group">
            <label
              className="concept-materialsPanel__checkRow"
              title={textureValid
                ? undefined
                : t('concept.materials.edit_use_texture_hint')}
            >
              <input
                type="checkbox"
                checked={textureValid}
                disabled={!canEditMaterial || !textureValid}
                onChange={event => {
                  if (draft === null || event.currentTarget.checked) return;
                  onTextureChange(null);
                }}
              />
              <span>{t('concept.materials.edit_use_texture')}</span>
            </label>
            <input
              type="text"
              className="concept-materialsPanel__textureInput"
              value={draft.texture ?? ''}
              disabled={!canEditMaterial}
              spellCheck={false}
              aria-label={t('concept.materials.edit_texture')}
              aria-invalid={draft.texture !== null && !textureValid}
              title={t('concept.materials.edit_texture_hint')}
              onChange={event => {
                if (draft === null) return;
                const value = event.currentTarget.value.trim();
                onTextureChange(value === '' ? null : value);
              }}
            />
            <p className="concept-materialsPanel__hint">
              {t('concept.materials.edit_texture_hint')}
            </p>
            <div
              className="concept-materialsPanel__row concept-materialsPanel__row--disabled"
              title={unavailable}
            >
              <span className="concept-materialsPanel__fieldLabel">
                {t(materialUnavailableLabelKey('image_size'))}
              </span>
              <input
                type="text"
                className="concept-materialsPanel__disabledField"
                value=""
                readOnly
                disabled
                aria-label={t(materialUnavailableLabelKey('image_size'))}
                title={unavailable}
              />
              <input
                type="text"
                className="concept-materialsPanel__disabledField"
                value=""
                readOnly
                disabled
                aria-label={t(materialUnavailableLabelKey('image_size'))}
                title={unavailable}
              />
            </div>
            <div
              className="concept-materialsPanel__row concept-materialsPanel__row--disabled"
              title={unavailable}
            >
              {renderUnavailableCheck('colorize')}
              <button
                type="button"
                className="concept-panel__action"
                disabled
                title={unavailable}
              >
                {t(materialUnavailableLabelKey('reset_color'))}
              </button>
            </div>
          </div>

          <div className="concept-materialsPanel__group">
            <div className="concept-materialsPanel__row">
              <label
                htmlFor="concept-material-color"
                className="concept-materialsPanel__fieldLabel"
              >
                {t('concept.materials.edit_color')}
              </label>
              <input
                id="concept-material-color"
                type="color"
                className="concept-materialsPanel__color"
                value={draft.color}
                disabled={!canEditMaterial}
                aria-label={t('concept.materials.edit_color')}
                onChange={event => {
                  if (draft === null) return;
                  onColorChange(event.currentTarget.value);
                }}
              />
              <span className="concept-materialsPanel__colorValue">
                {draft.color}
              </span>
            </div>
          </div>

          <MaterialOpacityField
            key={material.name}
            percent={opacityPercent}
            disabled={!canEditMaterial}
            label={t('concept.materials.edit_opacity')}
            onCommit={onOpacityCommit}
          />

          <div className="concept-materialsPanel__group">
            <button
              type="button"
              className="concept-materialsPanel__disabledAction"
              disabled
              title={unavailable}
            >
              {t(materialUnavailableLabelKey('section_fill'))}
            </button>
          </div>

          <div className="concept-materialsPanel__group">
            {renderUnavailableCheck('metalness')}
            <div className="concept-materialsPanel__row">
              {renderUnavailableCheck('roughness')}
              {renderUnavailableCheck('invert')}
            </div>
            {renderUnavailableCheck('normal')}
            {renderUnavailableCheck('ambient_occlusion')}
          </div>

          {draftInvalid ? (
            <p className="concept-materialsPanel__invalid" role="alert">
              {t('concept.materials.edit_invalid')}
            </p>
          ) : null}

          <div className="concept-materialsPanel__editActions">
            <button
              type="button"
              className="concept-panel__action"
              disabled={!canSave}
              onClick={onSave}
            >
              {t('concept.materials.edit_save')}
            </button>
            <button
              type="button"
              className="concept-panel__action"
              onClick={onCancel}
            >
              {t('concept.materials.edit_cancel')}
            </button>
            <button
              type="button"
              className="concept-panel__action"
              disabled={!canDelete}
              title={t('concept.materials.delete_named', { name: material.name })}
              onClick={onDelete}
            >
              {t('concept.materials.delete')}
            </button>
          </div>
        </div>
      ) : null}
    </div>
  );
}
