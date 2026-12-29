// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Materials Editor dialog (document-material subset, chrome-local).
//
// Vertical tool-palette layout: Appearance and Information tabs on top, a title
// rail on the left, and the official section rhythm in Appearance. The real
// document fields are name, sRGB colour, transparency and document texture key
// (the texture list comes from `cad_textures`; a failed read disables the
// control with a pending reason instead of inventing keys). The preview is a
// CSS sphere painted from the draft's real colour and transparency. Colour by
// Object, Image, Image Fade, Glossiness, Highlights and the Reflectivity /
// Cutouts / Self Illumination / Bump / Tint sections are not part of the
// document-material model and stay disabled with a short neutral badge. Saving
// emits typed `MATERIAL` commands and verifies the result by re-reading
// `cad_materials`; each command is one undo step.
import { useEffect, useMemo, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import {
  materialEditCommands,
  readMaterials,
} from '../domains/concept/materials.ts';
import type { DocumentMaterial, MaterialDraft } from '../domains/concept/materials.ts';
import {
  builtinMaterialRows,
  documentMaterialTypeKey,
  duplicateMaterialName,
  materialCopyCommand,
  materialMatchesDraft,
  materialNameErrorKey,
  materialNewCommand,
  materialSphereStyle,
  parseHexColor,
  readTextures,
  validTransparency,
} from '../cad/materials-browser.ts';
import type { TexturesAnswer } from '../cad/materials-browser.ts';
import { openMaterialsBrowser } from '../chrome/surfaces.ts';
import type { MaterialsEditorRequest } from '../chrome/surfaces.ts';
import './materials-browser.css';

export interface MaterialsEditorDialogProps {
  readonly request: MaterialsEditorRequest;
  readonly onClose: () => void;
}

type EditorMode = 'create' | 'copy' | 'edit';
type EditorTab = 'appearance' | 'information';
type LoadPhase = 'loading' | 'ready' | 'error';
type PendingSection = 'reflectivity' | 'cutouts' | 'self_illumination' | 'bump' | 'tint';

const DEFAULT_COLOR = '#ecf0f1';

const PENDING_GENERIC = ['image', 'image_fade', 'glossiness', 'highlights'] as const;
const PENDING_SECTIONS: readonly PendingSection[] = [
  'reflectivity', 'cutouts', 'self_illumination', 'bump', 'tint',
];
const PENDING_INFORMATION = ['description', 'keywords', 'about', 'texture_paths'] as const;

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

function formatTransparency(value: number): string {
  return Number.isFinite(value) ? String(Number(value.toPrecision(4))) : '—';
}

export function MaterialsEditorDialog({ request, onClose }: MaterialsEditorDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const hasDocument = documentLabel !== null && !shell.status?.loading;
  const builtins = useMemo(() => builtinMaterialRows(), []);
  const [phase, setPhase] = useState<LoadPhase>('loading');
  const [initError, setInitError] = useState('');
  const [knownMaterials, setKnownMaterials] = useState<readonly DocumentMaterial[]>([]);
  const [mode, setMode] = useState<EditorMode | null>(null);
  const [initialDraft, setInitialDraft] = useState<MaterialDraft | null>(null);
  const [sourceLabel, setSourceLabel] = useState<string | null>(null);
  const [sourceDocumentRow, setSourceDocumentRow] = useState<DocumentMaterial | null>(null);
  const [draft, setDraft] = useState<MaterialDraft>({
    name: '',
    color: DEFAULT_COLOR,
    transparency: 0,
    texture: null,
  });
  const [textures, setTextures] = useState<TexturesAnswer | null>(null);
  const [textureError, setTextureError] = useState('');
  const [tab, setTab] = useState<EditorTab>('appearance');
  const [genericOpen, setGenericOpen] = useState(true);
  const [transparencyOpen, setTransparencyOpen] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let live = true;
    setPhase('loading');
    setInitError('');
    setError(null);
    if (documentLabel === null) {
      setPhase('error');
      setInitError(t('materials.no_document'));
      return undefined;
    }
    readMaterials(invoke)
      .then(answer => {
        if (!live) return;
        const rows = answer.materials;
        setKnownMaterials(rows);
        const existingNames = rows.map(row => row.name);
        const openCreate = () => {
          setMode('create');
          setInitialDraft(null);
          setSourceLabel(null);
          setSourceDocumentRow(null);
          setDraft({ name: '', color: DEFAULT_COLOR, transparency: 0, texture: null });
          setTab('information');
          setPhase('ready');
        };
        const openEdit = (row: DocumentMaterial) => {
          const baseline: MaterialDraft = {
            name: row.name,
            color: row.color,
            transparency: row.transparency,
            texture: row.texture,
          };
          setMode('edit');
          setInitialDraft(baseline);
          setSourceLabel(null);
          setSourceDocumentRow(row);
          setDraft(baseline);
          setTab('appearance');
          setPhase('ready');
        };
        if (request.mode === 'create') {
          openCreate();
          return;
        }
        if (request.mode === 'auto') {
          const first = rows[0];
          if (first) openEdit(first);
          else openCreate();
          return;
        }
        if (request.mode === 'edit') {
          const row = request.material !== null
            ? rows.find(material => material.name === request.material) ?? null
            : null;
          if (row === null) {
            setPhase('error');
            setInitError(t('materials.editor.missing', { name: request.material ?? '' }));
            return;
          }
          openEdit(row);
          return;
        }
        // copy
        if (request.material === null) {
          setPhase('error');
          setInitError(t('materials.editor.missing', { name: '' }));
          return;
        }
        const documentRow = rows.find(material => material.name === request.material) ?? null;
        const builtinRow = builtins.find(material => material.name === request.material) ?? null;
        if (documentRow === null && builtinRow === null) {
          setPhase('error');
          setInitError(t('materials.editor.missing', { name: request.material }));
          return;
        }
        const sourceName = documentRow?.name ?? builtinRow?.name ?? request.material;
        const targetName = duplicateMaterialName(sourceName, existingNames);
        const baseline: MaterialDraft = {
          name: targetName,
          color: documentRow?.color ?? builtinRow?.color ?? DEFAULT_COLOR,
          transparency: documentRow?.transparency ?? builtinRow?.transparency ?? 0,
          texture: documentRow?.texture ?? null,
        };
        setMode('copy');
        setInitialDraft(baseline);
        setSourceLabel(sourceName);
        setSourceDocumentRow(documentRow);
        setDraft(baseline);
        setTab('appearance');
        setPhase('ready');
      })
      .catch((reason: unknown) => {
        if (!live) return;
        setPhase('error');
        setInitError(reasonText(reason));
      });
    readTextures(invoke)
      .then(answer => {
        if (!live) return;
        setTextures(answer);
        setTextureError('');
      })
      .catch((reason: unknown) => {
        if (!live) return;
        setTextures(null);
        setTextureError(reasonText(reason));
      });
    return () => { live = false; };
  }, [documentLabel, request.mode, request.material, builtins, t]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      if (!busy) onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose, busy]);

  const existingNames = useMemo(
    () => knownMaterials.map(material => material.name),
    [knownMaterials],
  );
  const nameErrorKey = materialNameErrorKey(
    draft.name,
    existingNames,
    mode === 'edit' ? initialDraft?.name ?? null : null,
  );
  const colorErrorKey = parseHexColor(draft.color) === null ? 'materials.error.color_invalid' : null;
  const transparencyErrorKey = validTransparency(draft.transparency)
    ? null
    : 'materials.error.transparency_invalid';
  const textureKeys = textures?.textures ?? [];
  const textureErrorKey = draft.texture !== null
    && textures !== null
    && !textureKeys.some(item => item.key === draft.texture)
    && !(initialDraft?.texture === draft.texture)
    ? 'materials.error.texture_unknown'
    : null;
  const validationErrorKey = nameErrorKey ?? colorErrorKey ?? transparencyErrorKey ?? textureErrorKey;
  const canSave = hasDocument && shell.canCommand('MATERIAL') && phase === 'ready'
    && initError === '' && mode !== null && validationErrorKey === null && !busy;
  const titleKey = mode === 'create'
    ? 'materials.editor.title.create'
    : mode === 'copy'
      ? 'materials.editor.title.copy'
      : mode === 'edit'
        ? 'materials.editor.title.edit'
        : 'materials.editor.title';

  function updateDraft(patch: Partial<MaterialDraft>): void {
    setDraft(previous => ({ ...previous, ...patch }));
    setError(null);
  }

  async function submit(): Promise<void> {
    if (!canSave || mode === null) return;
    const color = parseHexColor(draft.color);
    if (color === null) return;
    const normalized: MaterialDraft = {
      name: draft.name.trim(),
      color: color.hex,
      transparency: draft.transparency,
      texture: draft.texture === '' ? null : draft.texture,
    };
    const commands: string[] = [];
    if (mode === 'create') {
      const create = materialNewCommand(normalized);
      if (create === null) {
        setError(t('materials.editor.invalid_draft'));
        return;
      }
      commands.push(create);
      if (normalized.texture !== null) {
        commands.push(`MATERIAL "${normalized.name}" TEXTURE ${normalized.texture}`);
      }
    } else if (mode === 'copy') {
      if (sourceLabel === null || initialDraft === null) {
        setError(t('materials.editor.invalid_draft'));
        return;
      }
      const copy = materialCopyCommand(sourceLabel, normalized.name);
      if (copy === null) {
        setError(t('materials.editor.invalid_draft'));
        return;
      }
      commands.push(copy);
      const baseline: MaterialDraft = {
        name: normalized.name,
        color: initialDraft.color.toLowerCase(),
        transparency: initialDraft.transparency,
        texture: initialDraft.texture,
      };
      const edits = materialEditCommands(baseline, normalized);
      if (edits === null) {
        setError(t('materials.editor.invalid_draft'));
        return;
      }
      commands.push(...edits);
    } else {
      if (initialDraft === null) {
        setError(t('materials.editor.invalid_draft'));
        return;
      }
      const current: MaterialDraft = {
        name: initialDraft.name,
        color: initialDraft.color.toLowerCase(),
        transparency: initialDraft.transparency,
        texture: initialDraft.texture,
      };
      const edits = materialEditCommands(current, normalized);
      if (edits === null) {
        setError(t('materials.editor.invalid_draft'));
        return;
      }
      if (edits.length === 0) {
        onClose();
        return;
      }
      commands.push(...edits);
    }
    if (commands.length === 0) {
      onClose();
      return;
    }
    setBusy(true);
    setError(null);
    try {
      for (const command of commands) await shell.submitCommand(command);
      // The host is the authority: verify the row by re-reading `cad_materials`
      // rather than trusting the dispatch. A mismatch keeps the editor open and
      // reports the failure.
      const fresh = await readMaterials(invoke);
      const applied = fresh.materials.find(material => material.name === normalized.name);
      if (!applied || !materialMatchesDraft(applied, normalized)) {
        setError(t('materials.editor.apply_failed', { name: normalized.name }));
        return;
      }
      onClose();
    } catch (reason) {
      setError(t('materials.editor.action_failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const infoRows: Array<{ readonly key: string; readonly value: string }> = [
    { key: 'materials.editor.field.color', value: draft.color },
    { key: 'materials.editor.field.transparency', value: formatTransparency(draft.transparency) },
    { key: 'materials.editor.field.texture', value: draft.texture ?? t('materials.browser.flat') },
  ];
  if (mode === 'copy' && sourceLabel !== null) {
    infoRows.push({ key: 'materials.editor.field.source', value: sourceLabel });
  }
  if (mode === 'edit' && sourceDocumentRow !== null) {
    infoRows.push({
      key: 'materials.editor.field.painted',
      value: t('materials.browser.counts', {
        entities: sourceDocumentRow.entities.length,
        faces: sourceDocumentRow.faces.length,
      }),
    });
  }

  const ready = phase === 'ready' && initError === '' && mode !== null;

  function renderPendingSection(section: PendingSection) {
    const label = t(`materials.editor.pending.${section}`);
    return (
      <button
        key={section}
        type="button"
        className="mateditor__section-head is-disabled"
        disabled
        aria-expanded="false"
        title={`${label} — ${t('materials.pending')}`}
      >
        <span className="mateditor__toggle" aria-hidden="true" />
        <span>{label}</span>
        <span className="mateditor__pending-badge">{t('materials.pending')}</span>
      </button>
    );
  }

  return createPortal(
    <div
      className="mateditor__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget && !busy) onClose(); }}
    >
      <section
        className="mateditor"
        role="dialog"
        aria-modal="true"
        aria-labelledby="materials-editor-heading"
        data-testid="materials-editor"
      >
        <aside className="mateditor__rail">
          <div className="mateditor__rail-grip" aria-hidden="true"><span /><span /></div>
          <h2 id="materials-editor-heading" className="mateditor__rail-title">{t(titleKey)}</h2>
        </aside>
        <div className="mateditor__main">
          <div className="mateditor__tabsbar">
            <div className="mateditor__tabs" role="tablist" aria-label={t('materials.editor.tabs')}>
              <button
                type="button"
                role="tab"
                id="mateditor-tab-appearance"
                aria-selected={tab === 'appearance'}
                aria-controls="mateditor-panel-appearance"
                className={['mateditor__tab', tab === 'appearance' ? 'is-active' : ''].filter(Boolean).join(' ')}
                onClick={() => setTab('appearance')}
              >
                {t('materials.editor.tab.appearance')}
              </button>
              <button
                type="button"
                role="tab"
                id="mateditor-tab-information"
                aria-selected={tab === 'information'}
                aria-controls="mateditor-panel-information"
                className={['mateditor__tab', tab === 'information' ? 'is-active' : ''].filter(Boolean).join(' ')}
                onClick={() => setTab('information')}
              >
                {t('materials.editor.tab.information')}
              </button>
            </div>
            <button
              type="button"
              className="mateditor__icon"
              aria-label={t('dialog.options.close')}
              title={t('dialog.options.close')}
              onClick={onClose}
            >
              <Icon name="close" size={15} />
            </button>
          </div>
          <div className="mateditor__body">
            {phase === 'loading' ? (
              <p className="mateditor__notice" role="status">{t('materials.loading')}</p>
            ) : !ready ? (
              <p className="mateditor__error" role="alert">{initError !== '' ? initError : t('materials.loading')}</p>
            ) : (
              <>
                {error !== null ? <p className="mateditor__error" role="alert">{error}</p> : null}
                {validationErrorKey !== null ? (
                  <p className="mateditor__warning" role="status">{t(validationErrorKey)}</p>
                ) : null}
                {tab === 'appearance' ? (
                  <div
                    className="mateditor__panel"
                    role="tabpanel"
                    id="mateditor-panel-appearance"
                    aria-labelledby="mateditor-tab-appearance"
                  >
                    <div
                      className="mateditor__preview"
                      role="group"
                      aria-label={t('materials.editor.preview_label')}
                    >
                      <span
                        className="mateditor__sphere"
                        style={materialSphereStyle(draft.color, draft.transparency)}
                        aria-hidden="true"
                      />
                      <div className="mateditor__preview-meta">
                        <span className="mateditor__type">{t(documentMaterialTypeKey(draft))}</span>
                        <button
                          type="button"
                          className="mateditor__preview-tool"
                          disabled
                          title={`${t('materials.editor.thumbnail')} — ${t('materials.pending')}`}
                          aria-label={t('materials.editor.thumbnail')}
                        >
                          <Icon name="image" size={14} />
                        </button>
                      </div>
                    </div>

                    <section className="mateditor__group">
                      <button
                        type="button"
                        className="mateditor__section-head"
                        aria-expanded={genericOpen}
                        onClick={() => setGenericOpen(value => !value)}
                      >
                        <Icon name={genericOpen ? 'chevronDown' : 'chevronRight'} size={11} />
                        <span>{t('materials.editor.section.generic')}</span>
                      </button>
                      {genericOpen ? (
                        <div className="mateditor__section-body">
                          <div className="mateditor__row">
                            <span className="mateditor__label">{t('materials.editor.pending.color_by_object')}</span>
                            <span className="mateditor__pending-value" data-pending="true">{t('materials.pending')}</span>
                          </div>
                          <div className="mateditor__row">
                            <label className="mateditor__label" htmlFor="mateditor-color">{t('materials.editor.field.color')}</label>
                            <span className="mateditor__color">
                              <input
                                id="mateditor-color"
                                type="color"
                                value={/^#[0-9a-fA-F]{6}$/.test(draft.color) ? draft.color : DEFAULT_COLOR}
                                disabled={busy}
                                aria-label={t('materials.editor.field.color')}
                                onChange={event => updateDraft({ color: event.currentTarget.value })}
                              />
                              <span className="mateditor__value">{draft.color}</span>
                            </span>
                          </div>
                          {PENDING_GENERIC.map(field => (
                            <div key={field} className="mateditor__row">
                              <span className="mateditor__label">{t(`materials.editor.pending.${field}`)}</span>
                              <span className="mateditor__pending-value" data-pending="true">{t('materials.pending')}</span>
                            </div>
                          ))}
                          <div className="mateditor__row">
                            <label className="mateditor__label" htmlFor="mateditor-texture">{t('materials.editor.field.texture')}</label>
                            <select
                              id="mateditor-texture"
                              value={draft.texture ?? ''}
                              disabled={busy || textures === null}
                              aria-label={t('materials.editor.field.texture')}
                              onChange={event => updateDraft({
                                texture: event.currentTarget.value === '' ? null : event.currentTarget.value,
                              })}
                            >
                              <option value="">{t('materials.editor.texture_none')}</option>
                              {draft.texture !== null && !textureKeys.some(item => item.key === draft.texture) ? (
                                <option value={draft.texture}>{draft.texture}</option>
                              ) : null}
                              {textureKeys.map(item => (
                                <option key={item.key} value={item.key}>{`${item.key} (${item.bytes} B)`}</option>
                              ))}
                            </select>
                          </div>
                          {textures === null ? (
                            <p className="mateditor__pending" data-pending="true" role="status">
                              {textureError !== ''
                                ? t('materials.editor.texture_pending_reason', { reason: textureError })
                                : t('materials.editor.texture_loading')}
                            </p>
                          ) : textures.textures.length === 0 ? (
                            <p className="mateditor__note">{t('materials.editor.texture_empty')}</p>
                          ) : null}
                          {textures !== null && textures.truncated ? (
                            <p className="mateditor__note">{t('materials.editor.texture_truncated')}</p>
                          ) : null}
                        </div>
                      ) : null}
                    </section>

                    <section className="mateditor__group">
                      {renderPendingSection(PENDING_SECTIONS[0])}
                      <button
                        type="button"
                        className="mateditor__section-head"
                        aria-expanded={transparencyOpen}
                        onClick={() => setTransparencyOpen(value => !value)}
                      >
                        <Icon name={transparencyOpen ? 'chevronDown' : 'chevronRight'} size={11} />
                        <span className="mateditor__toggle" aria-hidden="true" />
                        <span>{t('materials.editor.section.transparency')}</span>
                      </button>
                      {transparencyOpen ? (
                        <div className="mateditor__section-body">
                          <div className="mateditor__row">
                            <label className="mateditor__label" htmlFor="mateditor-transparency">{t('materials.editor.field.transparency')}</label>
                            <input
                              id="mateditor-transparency"
                              type="number"
                              min={0}
                              max={1}
                              step={0.05}
                              value={Number.isFinite(draft.transparency) ? draft.transparency : ''}
                              disabled={busy}
                              aria-label={t('materials.editor.field.transparency')}
                              onChange={event => updateDraft({ transparency: Number(event.currentTarget.value) })}
                            />
                          </div>
                        </div>
                      ) : null}
                      {PENDING_SECTIONS.slice(1).map(renderPendingSection)}
                    </section>
                    <p className="mateditor__note">{t('materials.editor.pbr_pending')}</p>
                  </div>
                ) : (
                  <div
                    className="mateditor__panel"
                    role="tabpanel"
                    id="mateditor-panel-information"
                    aria-labelledby="mateditor-tab-information"
                  >
                    <div className="mateditor__row">
                      <label className="mateditor__label" htmlFor="mateditor-name">{t('materials.editor.field.name')}</label>
                      <input
                        id="mateditor-name"
                        type="text"
                        value={draft.name}
                        disabled={busy}
                        aria-label={t('materials.editor.field.name')}
                        onChange={event => updateDraft({ name: event.currentTarget.value })}
                      />
                    </div>
                    <dl className="mateditor__info">
                      {infoRows.map(row => (
                        <div key={row.key} className="mateditor__info-row">
                          <dt>{t(row.key)}</dt>
                          <dd>{row.value}</dd>
                        </div>
                      ))}
                    </dl>
                    <h3 className="mateditor__section">{t('materials.editor.info_pending')}</h3>
                    <ul className="mateditor__pending-list">
                      {PENDING_INFORMATION.map(field => (
                        <li key={field} data-pending="true">
                          <span>{t(`materials.editor.pending.${field}`)}</span>
                          <span className="mateditor__pending-badge">{t('materials.pending')}</span>
                        </li>
                      ))}
                    </ul>
                  </div>
                )}
              </>
            )}
          </div>
          <footer className="mateditor__foot">
            <span className="mateditor__foot-note">{t('materials.editor.scope_note')}</span>
            <button
              type="button"
              className="mateditor__button"
              disabled={busy}
              onClick={() => openMaterialsBrowser()}
            >
              {t('materials.editor.show_browser')}
            </button>
            <span className="mateditor__foot-spacer" />
            <button type="button" className="mateditor__button" disabled={busy} onClick={onClose}>
              {t('dialog.options.cancel')}
            </button>
            <button
              type="button"
              className="mateditor__button is-primary"
              disabled={!canSave}
              onClick={() => { void submit(); }}
            >
              {t('dialog.options.ok')}
            </button>
          </footer>
        </div>
      </section>
    </div>,
    document.body,
  );
}
