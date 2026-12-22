// The concept profile's Materials tray body.
//
// The Select tab draws the selected material's real colour, transparency and
// CSS-rendered cube preview, a 5-column thumbnail grid and a real source filter
// (document rows, the frozen built-in palette, or the de-duplicated merge). A
// tile click still dispatches the ordinary `PAINT <name>` command for the
// current selection; the Edit tab keeps the real rename/colour/transparency/
// texture fields and their `MATERIAL ...` commands. No document values are
// fabricated and the thumbnail preview mode is session-only chrome state.
import React, { useEffect, useMemo, useState, useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { openMaterialsBrowser } from '../../chrome/surfaces.ts';
import {
  BUILTIN_MATERIALS,
  materialDeleteCommand,
  materialEditCommands,
  paintCommand,
  readMaterials,
} from './materials.ts';
import type { DocumentMaterial, MaterialDraft, MaterialsAnswer } from './materials.ts';
import {
  MATERIAL_PALETTE_SOURCES,
  MATERIAL_THUMBNAIL_MODES,
  materialCubeFaces,
  materialPanelCopyCommand,
  materialPanelEntries,
  materialPanelNewCommand,
  materialSourceLabelKey,
  materialThumbnailModeLabelKey,
  materialThumbnailModeSnapshot,
  materialThumbnailShape,
  setMaterialThumbnailMode,
  subscribeMaterialThumbnailMode,
} from './materials-panel.ts';
import type {
  MaterialCubeFaces,
  MaterialPaletteSource,
} from './materials-panel.ts';
import './concept-materials.css';

/** One materials read's state; the last good answer survives a failed refresh. */
type MaterialsState =
  | { readonly phase: 'ready'; readonly answer: MaterialsAnswer | null; readonly reason: '' }
  | { readonly phase: 'loading'; readonly answer: MaterialsAnswer | null; readonly reason: '' }
  | { readonly phase: 'error'; readonly answer: MaterialsAnswer | null; readonly reason: string };

interface MenuAnchor {
  readonly x: number;
  readonly y: number;
}

const NO_DOCUMENT_MATERIALS: readonly DocumentMaterial[] = Object.freeze([]);

function clampedMenuPosition(anchor: MenuAnchor): { readonly left: number; readonly top: number } {
  const width = typeof window === 'undefined' ? 320 : window.innerWidth;
  const height = typeof window === 'undefined' ? 480 : window.innerHeight;
  return {
    left: Math.max(4, Math.min(anchor.x, width - 140)),
    top: Math.max(4, Math.min(anchor.y, height - 116)),
  };
}

function renderCube(faces: MaterialCubeFaces, modifier: string) {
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

/**
 * The Materials panel.
 *
 * A tile click dispatches `PAINT <name>` through the ordinary command path, so
 * painting applies to the **current selection** (the command owns every
 * refusal). Document materials come from `cad_materials`; the built-in entries
 * are the frozen palette, and the merged source de-duplicates same-name rows in
 * favour of the document row.
 */
export function MaterialsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const entityCount = shell.status?.entityCount ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [state, setState] = useState<MaterialsState>({ phase: 'ready', answer: null, reason: '' });
  const [tab, setTab] = useState<'select' | 'edit'>('select');
  const [paletteSource, setPaletteSource] = useState<MaterialPaletteSource>('document');
  const [selectedName, setSelectedName] = useState<string | null>(null);
  const [editing, setEditing] = useState<string | null>(null);
  const [editDraft, setEditDraft] = useState<MaterialDraft | null>(null);
  const [modeMenu, setModeMenu] = useState<MenuAnchor | null>(null);
  const thumbnailMode = useSyncExternalStore(
    subscribeMaterialThumbnailMode,
    materialThumbnailModeSnapshot,
    materialThumbnailModeSnapshot,
  );

  const documentMaterials = state.answer?.materials ?? NO_DOCUMENT_MATERIALS;
  const entries = useMemo(
    () => materialPanelEntries(documentMaterials, paletteSource),
    [documentMaterials, paletteSource],
  );
  const knownNames = useMemo(
    () => [
      ...documentMaterials.map(material => material.name),
      ...BUILTIN_MATERIALS.map(material => material.name),
    ],
    [documentMaterials],
  );
  const selectedEntry = entries.find(entry => entry.name === selectedName) ?? entries[0] ?? null;
  const selectedFaces = selectedEntry === null ? null : materialCubeFaces(selectedEntry);

  const beginEdit = (material: DocumentMaterial) => {
    setPaletteSource('document');
    setSelectedName(material.name);
    setEditing(material.name);
    setEditDraft({
      name: material.name,
      color: material.color,
      transparency: material.transparency,
      texture: material.texture,
    });
  };
  const commitEdit = (material: DocumentMaterial) => {
    if (editDraft === null) return;
    const commands = materialEditCommands(material, editDraft);
    if (commands === null || commands.length === 0) return;
    for (const command of commands) shell.runCommand(command);
    setEditing(null);
    setEditDraft(null);
  };

  useEffect(() => {
    if (documentLabel === null) {
      setState({ phase: 'ready', answer: null, reason: '' });
      return undefined;
    }
    let live = true;
    setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readMaterials(invoke)
      .then(answer => {
        if (live) setState({ phase: 'ready', answer, reason: '' });
      })
      .catch((error: unknown) => {
        if (!live) return;
        const reason = error instanceof Error ? error.message : String(error);
        setState(previous => ({ phase: 'error', answer: previous.answer, reason }));
      });
    return () => { live = false; };
  }, [documentLabel, entityCount, commandCount]);

  useEffect(() => {
    if (modeMenu === null) return undefined;
    const dismissOutside = (event: Event) => {
      const target = event.target;
      if (target instanceof Element && target.closest('.concept-materialsPanel__modeMenu') !== null) {
        return;
      }
      setModeMenu(null);
    };
    const dismissKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return;
      event.preventDefault();
      setModeMenu(null);
    };
    const dismissWindow = () => setModeMenu(null);
    document.addEventListener('pointerdown', dismissOutside, true);
    window.addEventListener('keydown', dismissKey, true);
    window.addEventListener('resize', dismissWindow);
    window.addEventListener('blur', dismissWindow);
    return () => {
      document.removeEventListener('pointerdown', dismissOutside, true);
      window.removeEventListener('keydown', dismissKey, true);
      window.removeEventListener('resize', dismissWindow);
      window.removeEventListener('blur', dismissWindow);
    };
  }, [modeMenu]);

  const available = shell.canCommand('PAINT');
  const canEditMaterial = shell.canCommand('MATERIAL');
  const canReadReport = shell.canCommand('MATERIALS');
  const newCommand = materialPanelNewCommand(knownNames);
  const copyCommand = selectedEntry === null
    ? null
    : materialPanelCopyCommand(selectedEntry.name, knownNames);

  const createMaterial = () => {
    if (newCommand === null) return;
    shell.runCommand(newCommand);
    if (paletteSource === 'builtin') setPaletteSource('document');
  };
  const copySelectedMaterial = () => {
    if (copyCommand === null) return;
    shell.runCommand(copyCommand);
    if (paletteSource === 'builtin') setPaletteSource('document');
  };
  const paintSelected = () => {
    if (selectedEntry === null || !available) return;
    setSelectedName(selectedEntry.name);
    shell.runCommand(paintCommand(selectedEntry.name));
  };

  const notice = state.phase === 'error' ? (
    <p className="concept-materialsPanel__notice" role="alert">
      {t('concept.materials.error')}: {state.reason}
    </p>
  ) : documentLabel === null ? (
    <p className="concept-materialsPanel__notice">{t('concept.materials.no_document')}</p>
  ) : state.phase === 'loading' && state.answer === null ? (
    <p className="concept-materialsPanel__notice">{t('concept.materials.loading')}</p>
  ) : null;

  const empty = documentLabel !== null && state.phase === 'ready' && entries.length === 0 ? (
    <p className="concept-materialsPanel__empty">{t('concept.materials.empty')}</p>
  ) : null;
  const documentEmpty = documentLabel !== null && state.phase === 'ready'
    && documentMaterials.length === 0 ? (
      <p className="concept-materialsPanel__empty">{t('concept.materials.empty')}</p>
    ) : null;

  const modeMenuPoint = modeMenu === null ? null : clampedMenuPosition(modeMenu);

  return (
    <div className="concept-materialsPanel">
      <div
        className="concept-materialsPanel__preview"
        role="img"
        aria-label={t('concept.materials.panel.preview_label')}
      >
        {selectedEntry !== null && selectedFaces !== null
          ? renderCube(selectedFaces, 'concept-materialsPanel__cube--preview')
          : null}
        {selectedEntry !== null && selectedEntry.texture !== null ? (
          <span
            className="concept-materialsPanel__textureBadge"
            title={t('concept.materials.panel.textured')}
          >
            <Icon name="image" size={12} />
          </span>
        ) : null}
      </div>

      <label className="concept-materialsPanel__nameRow">
        <span className="concept-materialsPanel__nameLabel">{t('concept.materials.edit_name')}</span>
        <input
          type="text"
          className="concept-materialsPanel__nameInput"
          value={selectedEntry?.name ?? ''}
          readOnly
          aria-readonly="true"
        />
      </label>

      <div className="concept-materialsPanel__tabs" role="tablist" aria-label={t('concept.panel.materials')}>
        <button
          type="button"
          role="tab"
          aria-selected={tab === 'select'}
          className="concept-materialsPanel__tab"
          onClick={() => setTab('select')}
        >
          {t('concept.materials.select')}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === 'edit'}
          className="concept-materialsPanel__tab"
          onClick={() => setTab('edit')}
        >
          {t('concept.materials.edit')}
        </button>
      </div>

      {notice}

      {tab === 'select' ? (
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
              disabled={!canEditMaterial || newCommand === null}
              title={t('concept.materials.panel.new')}
              aria-label={t('concept.materials.panel.new')}
              onClick={createMaterial}
            >
              <Icon name="plus" size={14} />
            </button>
            <button
              type="button"
              className="concept-materialsPanel__iconButton"
              disabled={!canEditMaterial || copyCommand === null}
              title={t('concept.materials.panel.copy')}
              aria-label={t('concept.materials.panel.copy')}
              onClick={copySelectedMaterial}
            >
              <Icon name="copy" size={14} />
            </button>
            <button
              type="button"
              className={[
                'concept-materialsPanel__iconButton',
                modeMenu !== null ? 'is-active' : '',
              ].filter(Boolean).join(' ')}
              title={`${t('concept.materials.panel.preview_mode')}: ${
                t(materialThumbnailModeLabelKey(thumbnailMode))
              }`}
              aria-label={t('concept.materials.panel.preview_mode')}
              aria-haspopup="menu"
              aria-expanded={modeMenu !== null}
              onClick={event => {
                if (modeMenu !== null) {
                  setModeMenu(null);
                  return;
                }
                const rect = event.currentTarget.getBoundingClientRect();
                setModeMenu({ x: rect.left, y: rect.bottom + 2 });
              }}
            >
              <Icon name="settings" size={14} />
            </button>
            <button
              type="button"
              className="concept-materialsPanel__iconButton"
              title={t('concept.materials.panel.source.document')}
              aria-label={t('concept.materials.panel.source.document')}
              onClick={() => setPaletteSource('document')}
            >
              <Icon name="home" size={14} />
            </button>
            <select
              className="concept-materialsPanel__source"
              aria-label={t('concept.materials.panel.source_label')}
              value={paletteSource}
              onChange={event => setPaletteSource(event.currentTarget.value as MaterialPaletteSource)}
            >
              {MATERIAL_PALETTE_SOURCES.map(option => (
                <option key={option} value={option}>{t(materialSourceLabelKey(option))}</option>
              ))}
            </select>
            <button
              type="button"
              className="concept-materialsPanel__iconButton"
              disabled={!available || selectedEntry === null}
              title={selectedEntry === null
                ? t('concept.materials.no_document')
                : t('concept.materials.paint', { name: selectedEntry.name })}
              aria-label={selectedEntry === null
                ? t('concept.materials.no_document')
                : t('concept.materials.paint', { name: selectedEntry.name })}
              onClick={paintSelected}
            >
              <Icon name="matchprop" size={14} />
            </button>
          </div>

          {empty}

          {entries.length > 0 ? (
            <ul
              className="concept-materialsPanel__grid"
              aria-label={t('concept.materials.panel.grid_label')}
              onContextMenu={event => {
                event.preventDefault();
                setModeMenu({ x: event.clientX, y: event.clientY });
              }}
            >
              {entries.map(entry => {
                const shape = materialThumbnailShape(thumbnailMode, entry);
                const faces = materialCubeFaces(entry);
                const isSelected = selectedEntry !== null && selectedEntry.name === entry.name;
                return (
                  <li key={`${entry.origin}:${entry.name}`}>
                    <button
                      type="button"
                      className={[
                        'concept-materialsPanel__tile',
                        isSelected ? 'is-selected' : '',
                      ].filter(Boolean).join(' ')}
                      data-origin={entry.origin}
                      data-preview={shape}
                      title={entry.name}
                      aria-label={available
                        ? t('concept.materials.paint', { name: entry.name })
                        : t('concept.materials.no_document')}
                      aria-pressed={isSelected}
                      disabled={!available}
                      onClick={() => {
                        setSelectedName(entry.name);
                        shell.runCommand(paintCommand(entry.name));
                      }}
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
      ) : (
        <div
          className="concept-materialsPanel__edit"
          role="tabpanel"
          aria-label={t('concept.materials.edit')}
        >
          {documentEmpty}
          {documentMaterials.length > 0 ? (
            <ul className="concept-material-edit-list">
              {documentMaterials.map(material => (
                <li key={material.name}>
                  <div className="concept-material-edit__row">
                    <span
                      className="concept-material-edit__swatch"
                      style={{ backgroundColor: material.color, opacity: 1 - material.transparency }}
                      aria-hidden="true"
                    />
                    <span className="concept-material-edit__name" title={material.name}>{material.name}</span>
                    <button
                      type="button"
                      className="concept-panel__action"
                      disabled={!canEditMaterial}
                      title={t('concept.materials.edit_named', { name: material.name })}
                      onClick={() => beginEdit(material)}
                    >
                      {t('concept.materials.edit')}
                    </button>
                    <button
                      type="button"
                      className="concept-panel__action"
                      disabled={materialDeleteCommand(material.name) === null || !canEditMaterial}
                      title={t('concept.materials.delete_named', { name: material.name })}
                      onClick={() => {
                        const command = materialDeleteCommand(material.name);
                        if (command !== null) shell.runCommand(command);
                      }}
                    >
                      {t('concept.materials.delete')}
                    </button>
                  </div>
                  {editing === material.name && editDraft !== null ? (
                    <div className="concept-material-edit__form">
                      <label className="concept-material-edit__field">
                        <span>{t('concept.materials.edit_name')}</span>
                        <input
                          type="text"
                          className="concept-scenes__name"
                          value={editDraft.name}
                          onChange={event => setEditDraft({
                            ...editDraft,
                            name: event.currentTarget.value,
                          })}
                        />
                      </label>
                      <label className="concept-material-edit__field">
                        <span>{t('concept.materials.edit_color')}</span>
                        <input
                          type="color"
                          value={editDraft.color}
                          onChange={event => setEditDraft({
                            ...editDraft,
                            color: event.currentTarget.value,
                          })}
                        />
                      </label>
                      <label className="concept-material-edit__field">
                        <span>{t('concept.materials.edit_transparency')}</span>
                        <input
                          type="number"
                          min={0}
                          max={1}
                          step={0.05}
                          className="concept-scenes__name"
                          value={editDraft.transparency}
                          onChange={event => setEditDraft({
                            ...editDraft,
                            transparency: Number(event.currentTarget.value),
                          })}
                        />
                      </label>
                      <label className="concept-material-edit__field">
                        <span>{t('concept.materials.edit_texture')}</span>
                        <input
                          type="text"
                          className="concept-scenes__name"
                          value={editDraft.texture ?? ''}
                          onChange={event => setEditDraft({
                            ...editDraft,
                            texture: event.currentTarget.value === ''
                              ? null
                              : event.currentTarget.value,
                          })}
                        />
                      </label>
                      <div className="concept-material-edit__actions">
                        <button
                          type="button"
                          className="concept-panel__action"
                          disabled={(() => {
                            const commands = materialEditCommands(material, editDraft);
                            return commands === null || commands.length === 0 || !canEditMaterial;
                          })()}
                          onClick={() => commitEdit(material)}
                        >
                          {t('concept.materials.edit_save')}
                        </button>
                        <button
                          type="button"
                          className="concept-panel__action"
                          onClick={() => {
                            setEditing(null);
                            setEditDraft(null);
                          }}
                        >
                          {t('concept.materials.edit_cancel')}
                        </button>
                      </div>
                    </div>
                  ) : null}
                </li>
              ))}
            </ul>
          ) : null}
        </div>
      )}

      <div className="concept-materialsPanel__actions">
        <button
          type="button"
          className="concept-panel__action"
          onClick={() => openMaterialsBrowser()}
        >
          {t('concept.materials.browser')}
        </button>
        <button
          type="button"
          className="concept-panel__action"
          disabled={!canReadReport}
          onClick={() => shell.runCommand('MATERIALS')}
        >
          {t('concept.materials.report')}
        </button>
      </div>

      {modeMenu !== null && modeMenuPoint !== null ? (
        <div
          className="concept-materialsPanel__modeMenu"
          role="menu"
          aria-label={t('concept.materials.panel.mode_menu')}
          style={{ left: `${modeMenuPoint.left}px`, top: `${modeMenuPoint.top}px` }}
          onContextMenu={event => event.preventDefault()}
        >
          {MATERIAL_THUMBNAIL_MODES.map(option => (
            <button
              key={option}
              type="button"
              role="menuitemradio"
              aria-checked={thumbnailMode === option}
              className={[
                'concept-materialsPanel__modeOption',
                thumbnailMode === option ? 'is-checked' : '',
              ].filter(Boolean).join(' ')}
              onClick={() => {
                setMaterialThumbnailMode(option);
                setModeMenu(null);
              }}
            >
              <span className="concept-materialsPanel__modeCheck" aria-hidden="true">
                {thumbnailMode === option ? '✓' : ''}
              </span>
              <span>{t(materialThumbnailModeLabelKey(option))}</span>
            </button>
          ))}
        </div>
      ) : null}
    </div>
  );
}
