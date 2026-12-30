// The Materials tray Select tab, split out of `MaterialsPanel.tsx` so the
// panel keeps every piece of shared state, its handlers, the tile refs and the
// command dispatch while this module only draws the toolbar, the real source
// filter and the 5-column thumbnail grid from explicit props. Tile clicks and
// the grid's Arrow/Home/End handler are forwarded to the body's callbacks.
import type { KeyboardEvent, MouseEvent } from 'react';
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import {
  MATERIAL_PALETTE_SOURCES,
  materialCubeFaces,
  materialSourceLabelKey,
  materialThumbnailModeLabelKey,
  materialThumbnailShape,
} from './materials-panel.ts';
import type {
  MaterialPaletteSource,
  MaterialPanelEntry,
  MaterialThumbnailMode,
} from './materials-panel.ts';
import { MaterialsSearch } from './MaterialsSearch.tsx';
import { renderCube } from './MaterialsPreview.tsx';

interface MaterialsGalleryProps {
  readonly entries: readonly MaterialPanelEntry[];
  readonly selectedEntry: MaterialPanelEntry | null;
  readonly query: string;
  readonly paletteSource: MaterialPaletteSource;
  readonly available: boolean;
  readonly hasDocument: boolean;
  readonly canEditMaterial: boolean;
  readonly canCreate: boolean;
  readonly canCopy: boolean;
  readonly thumbnailMode: MaterialThumbnailMode;
  readonly modeMenuOpen: boolean;
  readonly showEmpty: boolean;
  readonly noMatches: boolean;
  readonly tileRefs: { readonly current: Array<HTMLButtonElement | null> };
  readonly onGridKeyDown: (event: KeyboardEvent<HTMLUListElement>) => void;
  readonly onGridContextMenu: (event: MouseEvent<HTMLUListElement>) => void;
  readonly onCreate: () => void;
  readonly onCopy: () => void;
  readonly onSearch: (text: string) => void;
  readonly onToggleModeMenu: (event: MouseEvent<HTMLButtonElement>) => void;
  readonly onPaletteSource: (source: MaterialPaletteSource) => void;
  readonly onPaintSelected: () => void;
  readonly onPaintEntry: (entry: MaterialPanelEntry) => void;
}

/**
 * The Select tab over the real material entries.
 *
 * Every actionable control forwards to the body: New/Copy build their real
 * `MATERIAL ...` lines there, a tile click dispatches `PAINT <name>` there, the
 * preview-mode menu is anchored there and the grid's keyboard handler keeps the
 * tile refs. This module only renders and forwards.
 */
export function MaterialsGallery({
  entries,
  selectedEntry,
  query,
  paletteSource,
  available,
  hasDocument,
  canEditMaterial,
  canCreate,
  canCopy,
  thumbnailMode,
  modeMenuOpen,
  showEmpty,
  noMatches,
  tileRefs,
  onGridKeyDown,
  onGridContextMenu,
  onCreate,
  onCopy,
  onSearch,
  onToggleModeMenu,
  onPaletteSource,
  onPaintSelected,
  onPaintEntry,
}: MaterialsGalleryProps) {
  const { t } = useI18n();
  const paintSelectedLabel = !hasDocument
    ? t('concept.materials.no_document')
    : selectedEntry === null
      ? t('concept.materials.empty')
      : t('concept.materials.paint', { name: selectedEntry.name });
  return (
    <div
      className="concept-materialsPanel__select"
      role="tabpanel"
      aria-label={t('concept.materials.select')}
    >
      <div
        className="concept-materialsPanel__toolbar"
        role="toolbar"
        aria-label={t('concept.materials.panel.toolbar')}
      >
        <button
          type="button"
          className="concept-materialsPanel__iconButton"
          disabled={!canEditMaterial || !canCreate}
          title={t('concept.materials.panel.new')}
          aria-label={t('concept.materials.panel.new')}
          onClick={onCreate}
        >
          <Icon name="plus" size={14} />
        </button>
        <button
          type="button"
          className="concept-materialsPanel__iconButton"
          disabled={!canEditMaterial || !canCopy}
          title={t('concept.materials.panel.copy')}
          aria-label={t('concept.materials.panel.copy')}
          onClick={onCopy}
        >
          <Icon name="copy" size={14} />
        </button>
        <button
          type="button"
          className={[
            'concept-materialsPanel__iconButton',
            modeMenuOpen ? 'is-active' : '',
          ].filter(Boolean).join(' ')}
          title={`${t('concept.materials.panel.preview_mode')}: ${
            t(materialThumbnailModeLabelKey(thumbnailMode))
          }`}
          aria-label={t('concept.materials.panel.preview_mode')}
          aria-haspopup="menu"
          aria-expanded={modeMenuOpen}
          onClick={onToggleModeMenu}
        >
          <Icon name="settings" size={14} />
        </button>
        <button
          type="button"
          className="concept-materialsPanel__iconButton"
          title={t('concept.materials.panel.source.document')}
          aria-label={t('concept.materials.panel.source.document')}
          onClick={() => onPaletteSource('document')}
        >
          <Icon name="home" size={14} />
        </button>
        <select
          className="concept-materialsPanel__source"
          aria-label={t('concept.materials.panel.source_label')}
          value={paletteSource}
          onChange={event => onPaletteSource(event.currentTarget.value as MaterialPaletteSource)}
        >
          {MATERIAL_PALETTE_SOURCES.map(option => (
            <option key={option} value={option}>{t(materialSourceLabelKey(option))}</option>
          ))}
        </select>
        <button
          type="button"
          className="concept-materialsPanel__iconButton"
          disabled={!available || selectedEntry === null}
          title={paintSelectedLabel}
          aria-label={paintSelectedLabel}
          onClick={onPaintSelected}
        >
          <Icon name="matchprop" size={14} />
        </button>
      </div>

      <MaterialsSearch query={query} onSearch={onSearch} />

      {noMatches ? (
        <p className="concept-materialsPanel__empty" role="status">
          {t('concept.materials.no_matches')}
        </p>
      ) : null}

      {showEmpty ? (
        <p className="concept-materialsPanel__empty">{t('concept.materials.empty')}</p>
      ) : null}

      {entries.length > 0 ? (
        <ul
          className="concept-materialsPanel__grid"
          aria-label={t('concept.materials.panel.grid_label')}
          onKeyDown={onGridKeyDown}
          onContextMenu={onGridContextMenu}
        >
          {entries.map((entry, index) => {
            const shape = materialThumbnailShape(thumbnailMode, entry);
            const faces = materialCubeFaces(entry);
            const isSelected = selectedEntry !== null && selectedEntry.name === entry.name;
            return (
              <li key={`${entry.origin}:${entry.name}`}>
                <button
                  ref={element => { tileRefs.current[index] = element; }}
                  type="button"
                  className={[
                    'concept-materialsPanel__tile',
                    isSelected ? 'is-selected' : '',
                  ].filter(Boolean).join(' ')}
                  data-origin={entry.origin}
                  data-preview={shape}
                  title={entry.name}
                  aria-label={hasDocument
                    ? t('concept.materials.paint', { name: entry.name })
                    : t('concept.materials.no_document')}
                  aria-pressed={isSelected}
                  disabled={!available}
                  onClick={() => onPaintEntry(entry)}
                >
                  {shape === 'cube'
                    ? renderCube(faces, 'concept-materialsPanel__cube--tile')
                    : (
                      <span
                        className="concept-materialsPanel__flat"
                        style={{ backgroundColor: entry.color, opacity: faces.opacity }}
                        aria-hidden="true"
                      />
                    )}
                </button>
              </li>
            );
          })}
        </ul>
      ) : null}
    </div>
  );
}
