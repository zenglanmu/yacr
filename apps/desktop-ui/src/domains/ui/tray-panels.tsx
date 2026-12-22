// Match Photo, Overlays, Materials and Outliner tray bodies, split out of
// `DomainTray.tsx` for the file-size gate. All are host-read-backed; none of
// the reads writes anything (painting still goes through `PAINT`).

import { useEffect, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { readMatchPhoto, readOverlays } from '../concept/panels.ts';
import {
  BUILTIN_MATERIALS,
  materialDeleteCommand,
  materialEditCommands,
  paintCommand,
  readMaterials,
} from '../concept/materials.ts';
import type { MaterialDraft } from '../concept/materials.ts';
import type { DocumentMaterial } from '../concept/materials.ts';
import type { MaterialsAnswer } from '../concept/materials.ts';
import type { MatchPhotoAnswer, OverlaysAnswer } from '../concept/panels.ts';
import { openMaterialsBrowser } from '../../chrome/surfaces.ts';

/**
 * The Match Photo panel.
 *
 * Photo matching is not modeled: the host read reports `modeled: false` with a
 * stable reason, and the action dispatches `MATCHPHOTO`, whose refusal names the
 * same missing model. The panel never shows a fake photo list.
 */
export function MatchPhotoBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const [state, setState] = useState<{
    phase: 'ready' | 'loading' | 'error';
    answer: MatchPhotoAnswer | null;
    reason: string;
  }>({ phase: 'ready', answer: null, reason: '' });
  useEffect(() => {
    if (documentLabel === null) {
      setState({ phase: 'ready', answer: null, reason: '' });
      return undefined;
    }
    let live = true;
    setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readMatchPhoto(invoke)
      .then(answer => {
        if (live) setState({ phase: 'ready', answer, reason: '' });
      })
      .catch((error: unknown) => {
        if (!live) return;
        const reason = error instanceof Error ? error.message : String(error);
        setState(previous => ({ phase: 'error', answer: previous.answer, reason }));
      });
    return () => { live = false; };
  }, [documentLabel]);
  if (documentLabel === null) {
    return <p className="concept-panel__hint">{t('concept.panels.no_document')}</p>;
  }
  return (
    <>
      <p className="concept-panel__hint">{t('concept.match_photo.hint')}</p>
      {state.phase === 'error' ? (
        <p className="concept-panel__hint" role="alert">
          {t('concept.match_photo.error', { reason: state.reason })}
        </p>
      ) : null}
      {state.answer !== null && !state.answer.modeled ? (
        <p className="concept-panel__hint" role="status">{state.answer.reason}</p>
      ) : null}
      <button
        type="button"
        className="concept-panel__action"
        onClick={() => shell.runCommand('MATCHPHOTO')}
      >
        {t('concept.match_photo.action')}
      </button>
    </>
  );
}

/**
 * The Overlays panel.
 *
 * The rows are the renderer-owned overlay channels this build really draws, with
 * their current on/off state. There is no user-managed overlay definition model,
 * so the management action dispatches `OVERLAYS`, whose refusal says so.
 */
export function OverlaysBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const [state, setState] = useState<{
    phase: 'ready' | 'loading' | 'error';
    answer: OverlaysAnswer | null;
    reason: string;
  }>({ phase: 'ready', answer: null, reason: '' });
  useEffect(() => {
    if (documentLabel === null) {
      setState({ phase: 'ready', answer: null, reason: '' });
      return undefined;
    }
    let live = true;
    setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readOverlays(invoke)
      .then(answer => {
        if (live) setState({ phase: 'ready', answer, reason: '' });
      })
      .catch((error: unknown) => {
        if (!live) return;
        const reason = error instanceof Error ? error.message : String(error);
        setState(previous => ({ phase: 'error', answer: previous.answer, reason }));
      });
    return () => { live = false; };
  }, [documentLabel]);
  if (documentLabel === null) {
    return <p className="concept-panel__hint">{t('concept.panels.no_document')}</p>;
  }
  const rows = state.answer?.rows ?? [];
  return (
    <>
      <p className="concept-panel__hint">{t('concept.overlays.hint')}</p>
      {state.phase === 'error' ? (
        <p className="concept-panel__hint" role="alert">
          {t('concept.overlays.error', { reason: state.reason })}
        </p>
      ) : null}
      {rows.length === 0 ? (
        <p className="concept-panel__hint">
          {state.phase === 'loading' ? t('concept.panels.loading') : t('concept.overlays.hint')}
        </p>
      ) : (
        <ul className="concept-rows">
          {rows.map(row => (
            <li key={row.key}>
              <span className="concept-rows__label">{t(`concept.overlays.row.${row.key}`)}</span>
              <span className="concept-rows__value">
                {t(row.active ? 'concept.overlays.on' : 'concept.overlays.off')}
              </span>
            </li>
          ))}
        </ul>
      )}
      <button
        type="button"
        className="concept-panel__action"
        onClick={() => shell.runCommand('OVERLAYS')}
      >
        {t('concept.overlays.manage')}
      </button>
    </>
  );
}


/** One materials read's state; the last good answer survives a failed refresh. */
type MaterialsState =
  | { readonly phase: 'ready'; readonly answer: MaterialsAnswer | null; readonly reason: '' }
  | { readonly phase: 'loading'; readonly answer: MaterialsAnswer | null; readonly reason: '' }
  | { readonly phase: 'error'; readonly answer: MaterialsAnswer | null; readonly reason: string };

/**
 * The built-in material palette: one swatch per flat material.
 *
 * A click dispatches `PAINT <name>` through the ordinary command path, so the
 * paint applies to the **current selection** (the command owns every refusal).
 * Document materials are listed by the `MATERIALS` report this panel can open;
 * the swatches are the built-in palette, not a copy of the document table.
 */
export function MaterialsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const entityCount = shell.status?.entityCount ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [state, setState] = useState<MaterialsState>({ phase: 'ready', answer: null, reason: '' });
  const [tab, setTab] = useState<'select' | 'edit'>('select');
  const [editing, setEditing] = useState<string | null>(null);
  const [editDraft, setEditDraft] = useState<MaterialDraft | null>(null);
  const beginEdit = (material: DocumentMaterial) => {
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

  const available = shell.canCommand('PAINT');
  const documentMaterials = state.answer?.materials ?? [];
  const notice = state.phase === 'error' ? (
    <p className="concept-panel__hint" role="alert">
      {t('concept.materials.error')}: {state.reason}
    </p>
  ) : documentLabel === null ? (
    <p className="concept-panel__hint">{t('concept.materials.no_document')}</p>
  ) : state.phase === 'loading' && state.answer === null ? (
    <p className="concept-panel__hint">{t('concept.materials.loading')}</p>
  ) : null;
  const empty = documentLabel !== null && state.phase !== 'error' && documentMaterials.length === 0
    ? <p className="concept-panel__hint">{t('concept.materials.empty')}</p>
    : null;
  return (
    <>
      <div className="concept-materials__tabs" role="tablist" aria-label={t('concept.panel.materials')}>
        <button
          type="button"
          role="tab"
          aria-selected={tab === 'select'}
          className="concept-materials__tab"
          onClick={() => setTab('select')}
        >
          {t('concept.materials.select')}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === 'edit'}
          className="concept-materials__tab"
          onClick={() => setTab('edit')}
        >
          {t('concept.materials.edit')}
        </button>
      </div>
      {tab === 'select' ? (
        <div className="concept-materials__panel" role="tabpanel" aria-label={t('concept.materials.select')}>
          <p className="concept-panel__hint">{t('concept.materials.hint')}</p>
          {notice}
          {empty}
          {documentMaterials.length > 0 ? (
            <>
              <p className="concept-materials__caption">{t('concept.materials.document')}</p>
              <ul className="concept-materials">
                {documentMaterials.map(material => (
                  <li key={material.name}>
                    <button
                      type="button"
                      className="concept-materials__swatch"
                      style={{ backgroundColor: material.color, opacity: 1 - material.transparency }}
                      disabled={!available}
                      title={available ? t('concept.materials.paint', { name: material.name }) : t('concept.materials.no_document')}
                      aria-label={material.name}
                      onClick={() => shell.runCommand(paintCommand(material.name))}
                    >
                      <span>{material.name}</span>
                    </button>
                  </li>
                ))}
              </ul>
            </>
          ) : null}
          <p className="concept-materials__caption">{t('concept.materials.builtin')}</p>
          <ul className="concept-materials">
            {BUILTIN_MATERIALS.map(material => (
              <li key={material.name}>
                <button
                  type="button"
                  className="concept-materials__swatch"
                  style={{ backgroundColor: material.color, opacity: 1 - (material.transparency ?? 0) }}
                  disabled={!available}
                  title={available ? t('concept.materials.paint', { name: material.name }) : t('concept.materials.no_document')}
                  aria-label={material.name}
                  onClick={() => shell.runCommand(paintCommand(material.name))}
                >
                  <span>{material.name}</span>
                </button>
              </li>
            ))}
          </ul>
        </div>
      ) : (
        <div className="concept-materials__panel" role="tabpanel" aria-label={t('concept.materials.edit')}>
          {notice}
          {empty}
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
                      disabled={!shell.canCommand('MATERIAL')}
                      title={t('concept.materials.edit_named', { name: material.name })}
                      onClick={() => beginEdit(material)}
                    >
                      {t('concept.materials.edit')}
                    </button>
                    <button
                      type="button"
                      className="concept-panel__action"
                      disabled={materialDeleteCommand(material.name) === null
                        || !shell.canCommand('MATERIAL')}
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
                            return commands === null || commands.length === 0
                              || !shell.canCommand('MATERIAL');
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
      <div className="concept-materials__actions">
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
          disabled={!shell.canCommand('MATERIALS')}
          onClick={() => shell.runCommand('MATERIALS')}
        >
          {t('concept.materials.report')}
        </button>
      </div>
    </>
  );
}

// The Outliner body lives in its own module (it is the largest of the four).
export { OutlinerBody } from './outliner-body.tsx';
