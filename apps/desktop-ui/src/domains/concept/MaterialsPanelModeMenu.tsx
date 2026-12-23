// The Materials tray thumbnail-mode menu, split out of `MaterialsPanel.tsx` so
// the panel keeps the open anchor, the clamped position, the dismissal
// listeners and the shared mode store write while this module only draws the
// menu from explicit props.
import { useI18n } from '../../context.ts';
import {
  MATERIAL_THUMBNAIL_MODES,
  materialThumbnailModeLabelKey,
} from './materials-panel.ts';
import type { MaterialThumbnailMode } from './materials-panel.ts';

interface MaterialsPanelModeMenuProps {
  readonly left: number;
  readonly top: number;
  readonly mode: MaterialThumbnailMode;
  readonly onSelect: (mode: MaterialThumbnailMode) => void;
}

/**
 * The thumbnail preview mode menu. The checked option reflects the shared
 * mode; a click forwards the chosen mode to the body, which writes the shared
 * store and closes the menu.
 */
export function MaterialsPanelModeMenu({
  left,
  top,
  mode,
  onSelect,
}: MaterialsPanelModeMenuProps) {
  const { t } = useI18n();
  return (
    <div
      className="concept-materialsPanel__modeMenu"
      role="menu"
      aria-label={t('concept.materials.panel.mode_menu')}
      style={{ left: `${left}px`, top: `${top}px` }}
      onContextMenu={event => event.preventDefault()}
    >
      {MATERIAL_THUMBNAIL_MODES.map(option => (
        <button
          key={option}
          type="button"
          role="menuitemradio"
          aria-checked={mode === option}
          className={[
            'concept-materialsPanel__modeOption',
            mode === option ? 'is-checked' : '',
          ].filter(Boolean).join(' ')}
          onClick={() => onSelect(option)}
        >
          <span className="concept-materialsPanel__modeCheck" aria-hidden="true">
            {mode === option ? '✓' : ''}
          </span>
          <span>{t(materialThumbnailModeLabelKey(option))}</span>
        </button>
      ))}
    </div>
  );
}
