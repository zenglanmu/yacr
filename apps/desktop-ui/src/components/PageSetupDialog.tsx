// AutoCAD Page Setup dialog (the Manager's `Modify...` form; also the surface
// a host/test opens for one layout).
//
// Lists the drawing's paper layouts and edits the layout's stored page setup
// (paper name, width/height, scale and rotation). Apply dispatches the existing
// `PAGESETUP <layout> <paper> <width> <height> <num>:<den> <rotation>` command;
// the host remains the authority for layout resolution, validation, one
// transaction/undo step and the stored PLOTSETTINGS row.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  PAGE_SETUP_ROTATIONS,
  initialPageSetupLayout,
  pageSetupChanged,
  pageSetupCommand,
  pageSetupDraft,
  pageSetupFieldErrorKey,
  pageSetupLayoutErrorKey,
  pageSetupLayouts,
} from '../cad/page-setup.ts';
import type { PageSetupDraft } from '../cad/page-setup.ts';
import type { CadLayoutTab } from '../cad/drawing-status.ts';
import './page-setup.css';

export interface PageSetupDialogProps {
  readonly onClose: () => void;
  /** The Manager's selected layout; ignored when it is not a real layout row. */
  readonly initialLayout?: string | null;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function PageSetupDialog({ onClose, initialLayout = null }: PageSetupDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const layouts = useMemo(() => pageSetupLayouts(shell.status), [shell.status?.layouts]);
  const [selected, setSelected] = useState<string | null>(() => (
    typeof initialLayout === 'string' && layouts.some(layout => layout.name === initialLayout)
      ? initialLayout
      : initialPageSetupLayout(shell.status)
  ));
  const [draft, setDraft] = useState<PageSetupDraft | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const firstFieldRef = useRef<HTMLInputElement | null>(null);
  const sectionRef = useRef<HTMLElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;
  const activeLayoutId = shell.status?.activeSpace?.kind === 'paper' ? shell.status.activeSpace.id : null;

  const selectedLayout: CadLayoutTab | null = layouts.find(layout => layout.name === selected) ?? null;
  const paper = selectedLayout?.paper ?? null;
  const values = draft ?? (paper ? pageSetupDraft(paper) : null);
  const layoutError = selectedLayout ? pageSetupLayoutErrorKey(selectedLayout.name) : null;
  const fieldErrors = values ? {
    paperName: pageSetupFieldErrorKey('paperName', values.paperName),
    width: pageSetupFieldErrorKey('width', values.width),
    height: pageSetupFieldErrorKey('height', values.height),
    scale: pageSetupFieldErrorKey('scale', values.scale),
    rotation: pageSetupFieldErrorKey('rotation', values.rotation),
  } : null;
  const firstErrorKey = layoutError
    ?? fieldErrors?.paperName ?? fieldErrors?.width ?? fieldErrors?.height
    ?? fieldErrors?.scale ?? fieldErrors?.rotation ?? null;
  const changed = paper && values && firstErrorKey === null ? pageSetupChanged(paper, values) === true : false;
  const disabled = busy || !hasDocument || !selectedLayout || !paper;

  useEffect(() => {
    if (selected !== null && layouts.some(layout => layout.name === selected)) return;
    const fallback = initialPageSetupLayout(shell.status);
    if (selected !== fallback) setSelected(fallback);
  }, [layouts, selected, shell.status?.activeSpace]);

  useEffect(() => {
    previousFocusRef.current = document.activeElement instanceof HTMLElement
      ? document.activeElement
      : null;
    (firstFieldRef.current ?? sectionRef.current)?.focus?.({ preventScroll: true });
    return () => {
      const target = previousFocusRef.current;
      if (target && target.isConnected !== false) target.focus?.({ preventScroll: true });
    };
  }, []);

  useEffect(() => {
    setDraft(null);
    setError(null);
  }, [selected]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  function updateField(field: keyof PageSetupDraft, value: string) {
    if (!paper) return;
    setDraft(previous => ({ ...(previous ?? pageSetupDraft(paper)), [field]: value }));
    setError(null);
  }

  async function submit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedLayout || !values || !paper || disabled) return;
    if (firstErrorKey !== null) {
      setError(t(firstErrorKey));
      return;
    }
    const line = pageSetupCommand(selectedLayout.name, values);
    if (line === null) {
      setError(t('page_setup.error.paper_name'));
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      setDraft(null);
    } catch (reason) {
      setError(t('page_setup.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  return createPortal(
    <div
      className="page-setup__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={sectionRef}
        tabIndex={-1}
        className="page-setup"
        role="dialog"
        aria-modal="true"
        aria-labelledby="page-setup-heading"
        data-testid="page-setup"
      >
        <header className="page-setup__head">
          <h2 id="page-setup-heading"><Icon name="printer" size={15} />{t('page_setup.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="page-setup__body">
          <p className="page-setup__hint">{t('page_setup.hint')}</p>
          {!hasDocument ? (
            <p className="page-setup__notice" role="status">{t('page_setup.no_document')}</p>
          ) : layouts.length === 0 ? (
            <p className="page-setup__notice" role="status">{t('page_setup.empty')}</p>
          ) : (
            <div className="page-setup__layout">
              <div className="page-setup__left">
                <h3 className="page-setup__section">{t('page_setup.layouts')}</h3>
                <ul className="page-setup__list" role="list">
                  {layouts.map(layout => (
                    <li key={layout.name}>
                      <button
                        type="button"
                        className={['page-setup__row', layout.name === selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                        aria-pressed={layout.name === selected}
                        data-layout-name={layout.name}
                        disabled={busy}
                        onClick={() => setSelected(layout.name)}
                      >
                        <span className="page-setup__row-name" title={layout.name}>{layout.name}</span>
                        {layout.id === activeLayoutId ? <span className="page-setup__badge">{t('page_setup.active')}</span> : null}
                      </button>
                    </li>
                  ))}
                </ul>
              </div>
              <div className="page-setup__right">
                {selectedLayout && paper && values && fieldErrors ? (
                  <>
                    <div className="page-setup__detail-head">
                      <h3 className="page-setup__section" title={selectedLayout.name}>{selectedLayout.name}</h3>
                      <span className="page-setup__badge">{t(`page_setup.provenance.${paper.provenance}`)}</span>
                    </div>
                    <form className="page-setup__form" onSubmit={event => { void submit(event); }}>
                      <div className="page-setup__fields">
                        <label className="page-setup__field page-setup__field--wide">
                          <span>{t('page_setup.paper_name')}</span>
                          <input
                            id="page-setup-paperName"
                            ref={firstFieldRef}
                            type="text"
                            value={values.paperName}
                            autoComplete="off"
                            spellCheck={false}
                            disabled={disabled}
                            aria-invalid={fieldErrors.paperName !== null || undefined}
                            onChange={event => updateField('paperName', event.target.value)}
                          />
                        </label>
                        <label className="page-setup__field">
                          <span>{t('page_setup.width')}</span>
                          <input
                            id="page-setup-width"
                            type="text"
                            inputMode="decimal"
                            value={values.width}
                            autoComplete="off"
                            spellCheck={false}
                            disabled={disabled}
                            aria-invalid={fieldErrors.width !== null || undefined}
                            onChange={event => updateField('width', event.target.value)}
                          />
                        </label>
                        <label className="page-setup__field">
                          <span>{t('page_setup.height')}</span>
                          <input
                            id="page-setup-height"
                            type="text"
                            inputMode="decimal"
                            value={values.height}
                            autoComplete="off"
                            spellCheck={false}
                            disabled={disabled}
                            aria-invalid={fieldErrors.height !== null || undefined}
                            onChange={event => updateField('height', event.target.value)}
                          />
                        </label>
                        <label className="page-setup__field">
                          <span>{t('page_setup.scale')}</span>
                          <input
                            id="page-setup-scale"
                            type="text"
                            value={values.scale}
                            autoComplete="off"
                            spellCheck={false}
                            disabled={disabled}
                            aria-invalid={fieldErrors.scale !== null || undefined}
                            onChange={event => updateField('scale', event.target.value)}
                          />
                        </label>
                        <label className="page-setup__field">
                          <span>{t('page_setup.rotation')}</span>
                          <select
                            id="page-setup-rotation"
                            value={values.rotation}
                            disabled={disabled}
                            onChange={event => updateField('rotation', event.target.value)}
                          >
                            {PAGE_SETUP_ROTATIONS.map(rotation => (
                              <option key={rotation} value={rotation}>{t(`page_setup.rotation.${rotation}`)}</option>
                            ))}
                          </select>
                        </label>
                      </div>
                      {firstErrorKey !== null ? (
                        <p className="page-setup__error" role="alert">{t(firstErrorKey)}</p>
                      ) : null}
                      <div className="page-setup__actions">
                        <Button
                          size="xs"
                          disabled={disabled || draft === null}
                          onClick={() => { setDraft(null); setError(null); }}
                        >
                          {t('page_setup.reset')}
                        </Button>
                        <Button
                          type="submit"
                          variant="solid"
                          size="xs"
                          icon="check"
                          iconSize={13}
                          disabled={disabled || !changed}
                          aria-busy={busy || undefined}
                        >
                          {t('page_setup.apply')}
                        </Button>
                      </div>
                    </form>
                  </>
                ) : (
                  <p className="page-setup__notice">{t('page_setup.no_paper')}</p>
                )}
              </div>
            </div>
          )}
          {error !== null ? <p className="page-setup__error" role="alert">{error}</p> : null}
        </div>
        <footer className="page-setup__footer">
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
