// The Materials tray preview box, split out of `MaterialsPanel.tsx` so the
// panel keeps every piece of shared state, its handlers and the command
// dispatch while this module only draws the selected material's real colour,
// transparency and texture indicator. The cube faces and the flat plate are
// also reused by the Select tile grid through `renderCube`.
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import type { MaterialCubeFaces } from './materials-panel.ts';

/** The real values the preview box needs to draw one selected material. */
interface MaterialPreviewEntry {
  readonly color: string;
  readonly texture: string | null;
}

/**
 * Draw the three CSS faces of one cube from the material's real sRGB bytes.
 *
 * The faces and opacity are already derived by `materialCubeFaces`; this only
 * places the spans. No bitmap or external image is ever involved.
 */
export function renderCube(faces: MaterialCubeFaces, modifier: string) {
  return (
    <span
      className={`concept-materialsPanel__cube ${modifier}`}
      style={{ opacity: faces.opacity }}
      aria-hidden="true"
    >
      <span
        className="concept-materialsPanel__face concept-materialsPanel__face--top"
        style={{ backgroundColor: faces.top }}
      />
      <span
        className="concept-materialsPanel__face concept-materialsPanel__face--left"
        style={{ backgroundColor: faces.left }}
      />
      <span
        className="concept-materialsPanel__face concept-materialsPanel__face--right"
        style={{ backgroundColor: faces.right }}
      />
    </span>
  );
}

interface MaterialsPreviewProps {
  readonly entry: MaterialPreviewEntry | null;
  readonly faces: MaterialCubeFaces | null;
  readonly shape: 'cube' | 'flat' | null;
}

/**
 * The shared preview box over the currently effective material entry.
 *
 * The body owns which entry is effective (the selected row, or the Edit draft
 * while editing) and the thumbnail mode; this component draws the cube or the
 * flat plate with the same opacity and the real texture badge only when the
 * row carries a texture key.
 */
export function MaterialsPreview({ entry, faces, shape }: MaterialsPreviewProps) {
  const { t } = useI18n();
  return (
    <div
      className="concept-materialsPanel__preview"
      role="img"
      aria-label={t('concept.materials.panel.preview_label')}
    >
      {entry !== null && faces !== null && shape !== null
        ? (shape === 'cube'
            ? renderCube(faces, 'concept-materialsPanel__cube--preview')
            : (
                <span
                  className="concept-materialsPanel__flat concept-materialsPanel__flat--preview"
                  style={{ backgroundColor: entry.color, opacity: faces.opacity }}
                  aria-hidden="true"
                />
              ))
        : null}
      {entry !== null && entry.texture !== null ? (
        <span
          className="concept-materialsPanel__textureBadge"
          title={t('concept.materials.panel.textured')}
        >
          <Icon name="image" size={12} />
        </span>
      ) : null}
    </div>
  );
}
