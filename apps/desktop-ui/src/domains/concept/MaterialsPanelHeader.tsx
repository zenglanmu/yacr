// The Materials tray name row, split out of `MaterialsPanel.tsx` so the panel
// keeps the shared state, the draft owner and every handler while this module
// only draws the material name field from explicit props. The field is
// editable only on the Edit tab for a document material; otherwise it shows
// the selected material name read-only.
import { useI18n } from '../../context.ts';
import type { MaterialDraft } from './materials.ts';

interface MaterialsPanelHeaderProps {
  readonly nameDraft: MaterialDraft | null;
  readonly selectedName: string | null;
  readonly canEditMaterial: boolean;
  readonly onNameChange: (name: string) => void;
}

/**
 * The name row above the Select/Edit tabs. This module only renders and
 * forwards the typed value; the draft update and its command stay in the body.
 */
export function MaterialsPanelHeader({
  nameDraft,
  selectedName,
  canEditMaterial,
  onNameChange,
}: MaterialsPanelHeaderProps) {
  const { t } = useI18n();
  const nameText = nameDraft !== null ? nameDraft.name : (selectedName ?? '');
  const nameInvalid = nameDraft !== null && canEditMaterial
    && (nameDraft.name.trim() === '' || /["\r\n]/.test(nameDraft.name));
  return (
    <label className="concept-materialsPanel__nameRow">
      <span className="concept-materialsPanel__nameLabel">{t('concept.materials.edit_name')}</span>
      <input
        type="text"
        className="concept-materialsPanel__nameInput"
        value={nameDraft !== null ? nameDraft.name : (selectedName ?? '')}
        readOnly={nameDraft === null || !canEditMaterial}
        aria-readonly={nameDraft === null || !canEditMaterial}
        aria-invalid={nameInvalid}
        title={nameText}
        aria-label={t('concept.materials.edit_name')}
        onChange={event => {
          if (nameDraft === null || !canEditMaterial) return;
          onNameChange(event.currentTarget.value);
        }}
      />
    </label>
  );
}
