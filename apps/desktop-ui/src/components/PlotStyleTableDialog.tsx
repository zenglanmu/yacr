// Plot Style Table inspector (bare `STYLESMANAGER`).
//
// A read-only dialog over the host's `cad_plot_style_table` read: type a
// `.ctb`/`.stb` path, choose Inspect, and the host reads the file (native
// filesystem bridge) and parses it with acadrust's `plot_style` codec. The
// General tab shows the real metadata (file, type, description, scale factor,
// lineweight table, load warnings); the TableView tab lists the real entries
// (colour, lineweight, screening, greyscale policy, pen, name).
//
// What this dialog never does: apply a table to plotting, edit or save the
// file, or change the drawing. It has no Apply/Save/Edit button by design; the
// read-only notice is always visible, and a host refusal is shown verbatim.
// There is no file-picker bridge for plot style tables, so the path is typed
// (the Plot dialog's pencil opens this inspector prefilled from the stored name).
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import {
  PLOT_STYLE_TABLE_COLUMNS,
  PLOT_STYLE_TABLE_TABS,
  formatPlotStyleNumber,
  plotStyleEntryColorHex,
  plotStyleEntryDisplayName,
  plotStyleEntryLineweightMm,
  plotStyleEntryPen,
  plotStylePathErrorKey,
  plotStyleTableTypeKey,
  readPlotStyleTable,
} from '../cad/plot-style-table.ts';
import type { PlotStyleTableAnswer, PlotStyleTableTabId } from '../cad/plot-style-table.ts';
import './PlotStyleTable.css';

export interface PlotStyleTableDialogProps {
  /** Prefilled path when opened from the Plot dialog's stored table name. */
  readonly initialPath?: string;
  readonly onClose: () => void;
}

type InspectPhase = 'idle' | 'loading' | 'ready' | 'error';

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function PlotStyleTableDialog({ initialPath = '', onClose }: PlotStyleTableDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const pathRef = useRef<HTMLInputElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);
  const mountedRef = useRef(true);
  const [path, setPath] = useState(initialPath);
  const [tab, setTab] = useState<PlotStyleTableTabId>('general');
  const [phase, setPhase] = useState<InspectPhase>('idle');
  const [answer, setAnswer] = useState<PlotStyleTableAnswer | null>(null);
  const [reason, setReason] = useState('');
  const [inputError, setInputError] = useState<string | null>(null);
  const loading = phase === 'loading';

  useEffect(() => {
    previousFocusRef.current = document.activeElement instanceof HTMLElement
      ? document.activeElement
      : null;
    (pathRef.current ?? dialogRef.current)?.focus({ preventScroll: true });
    return () => {
      const target = previousFocusRef.current;
      previousFocusRef.current = null;
      if (target && document.contains(target) && typeof target.focus === 'function') {
        try {
          target.focus({ preventScroll: true });
        } catch {
          // The opener may have unmounted with the owner.
        }
      }
    };
  }, []);

  useEffect(() => {
    mountedRef.current = true;
    return () => { mountedRef.current = false; };
  }, []);

  // Capture phase: the inspector may be opened over the Plot dialog (a sibling
  // portal), so it claims Escape/Tab before the Plot dialog's window listener
  // can close or redirect focus. The in-flight read keeps the inspector open
  // and still stops the event so the dialog behind it never closes instead.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        if (!loading) onClose();
        return;
      }
      if (event.key !== 'Tab') return;
      const node = dialogRef.current;
      if (!node) return;
      event.stopPropagation();
      const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
        .filter(element => element.getClientRects().length > 0);
      if (focusable.length === 0) {
        event.preventDefault();
        node.focus();
        return;
      }
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const active = document.activeElement;
      const inside = active !== null && node.contains(active);
      if (event.shiftKey && (!inside || active === first)) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && (!inside || active === last)) {
        event.preventDefault();
        first.focus();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [loading, onClose]);

  async function inspect(): Promise<void> {
    if (loading) return;
    const trimmed = path.trim();
    const key = plotStylePathErrorKey(trimmed);
    if (key !== null) {
      setInputError(t(key));
      return;
    }
    setInputError(null);
    setPhase('loading');
    setReason('');
    try {
      const next = await readPlotStyleTable(invoke, trimmed);
      if (!mountedRef.current) return;
      setAnswer(next);
      setPhase('ready');
      setReason('');
    } catch (error) {
      if (!mountedRef.current) return;
      setReason(reasonText(error));
      setPhase('error');
    }
  }

  function selectTab(next: PlotStyleTableTabId): void {
    setTab(next);
  }

  const describedBy = [
    'plot-style-table-read-only-note',
    inputError !== null ? 'plot-style-table-input-error' : null,
    phase === 'error' ? 'plot-style-table-error' : null,
  ].filter(Boolean).join(' ');

  return createPortal(
    <div
      className="plot-style-table__backdrop"
      onPointerDown={event => {
        if (event.target === event.currentTarget && !loading) onClose();
      }}
    >
      <section
        ref={dialogRef}
        className="plot-style-table"
        role="dialog"
        aria-modal="true"
        aria-labelledby="plot-style-table-heading"
        aria-describedby={describedBy}
        aria-busy={loading || undefined}
        data-testid="plot-style-table"
        tabIndex={-1}
      >
        <header className="plot-style-table__head">
          <h2 id="plot-style-table-heading">{t('plot_style_table.title')}</h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('plot_style_table.close')}
            disabled={loading}
            onClick={onClose}
          />
        </header>

        <div className="plot-style-table__body">
          <p id="plot-style-table-read-only-note" className="plot-style-table__notice" role="note">
            {t('plot_style_table.read_only_note')}
          </p>

          <form
            className="plot-style-table__path"
            onSubmit={event => { event.preventDefault(); void inspect(); }}
          >
            <label htmlFor="plot-style-table-path">{t('plot_style_table.path_label')}</label>
            <input
              id="plot-style-table-path"
              ref={pathRef}
              type="text"
              value={path}
              placeholder={t('plot_style_table.path_placeholder')}
              spellCheck={false}
              autoComplete="off"
              disabled={loading}
              onChange={event => { setPath(event.target.value); setInputError(null); }}
            />
            <Button type="submit" size="xs" disabled={loading}>
              {t('plot_style_table.inspect')}
            </Button>
          </form>

          {inputError !== null ? (
            <p id="plot-style-table-input-error" className="plot-style-table__error" role="alert">{inputError}</p>
          ) : null}

          {phase === 'loading' ? (
            <p className="plot-style-table__status" role="status">{t('plot_style_table.loading')}</p>
          ) : null}

          {phase === 'idle' ? (
            <p className="plot-style-table__status" role="note">{t('plot_style_table.idle')}</p>
          ) : null}

          {phase === 'error' ? (
            <div id="plot-style-table-error" className="plot-style-table__error" role="alert" data-testid="plot-style-table-error">
              <p>{t('plot_style_table.error.failed')}</p>
              <pre className="plot-style-table__reason">{reason}</pre>
            </div>
          ) : null}

          {phase === 'ready' && answer !== null ? (
            <>
              <div className="plot-style-table__tabs" role="tablist" aria-label={t('plot_style_table.title')}>
                {PLOT_STYLE_TABLE_TABS.map(item => (
                  <button
                    key={item.id}
                    id={`plot-style-table-tab-${item.id}`}
                    type="button"
                    role="tab"
                    aria-selected={tab === item.id}
                    aria-controls={`plot-style-table-panel-${item.id}`}
                    className={tab === item.id ? 'is-active' : undefined}
                    onClick={() => selectTab(item.id)}
                  >
                    {t(item.labelKey)}
                  </button>
                ))}
              </div>

              {tab === 'general' ? (
                <section
                  id="plot-style-table-panel-general"
                  role="tabpanel"
                  aria-labelledby="plot-style-table-tab-general"
                  data-testid="plot-style-table-general"
                >
                  <dl className="plot-style-table__facts">
                    <dt>{t('plot_style_table.general.file')}</dt>
                    <dd>{answer.name}</dd>
                    <dt>{t('plot_style_table.general.path')}</dt>
                    <dd>{answer.path}</dd>
                    <dt>{t('plot_style_table.general.type')}</dt>
                    <dd>{t(plotStyleTableTypeKey(answer.isStb))}</dd>
                    <dt>{t('plot_style_table.general.description')}</dt>
                    <dd>{answer.description.length > 0 ? answer.description : t('plot_style_table.value.none')}</dd>
                    <dt>{t('plot_style_table.general.scale_factor')}</dt>
                    <dd>{formatPlotStyleNumber(answer.scaleFactor)}</dd>
                    <dt>{t('plot_style_table.general.apply_factor')}</dt>
                    <dd>{t(answer.applyFactor ? 'plot_style_table.value.yes' : 'plot_style_table.value.no')}</dd>
                    <dt>{t('plot_style_table.general.display_units')}</dt>
                    <dd>{String(answer.customLineweightDisplayUnits)}</dd>
                    <dt>{t('plot_style_table.general.lineweights')}</dt>
                    <dd>
                      {answer.lineweights.length > 0
                        ? answer.lineweights.map(value => formatPlotStyleNumber(value)).join(', ')
                        : t('plot_style_table.value.none')}
                    </dd>
                    <dt>{t('plot_style_table.general.warnings')}</dt>
                    <dd>
                      {answer.loadWarnings.length === 0 ? (
                        t('plot_style_table.general.no_warnings')
                      ) : (
                        <ul className="plot-style-table__warnings">
                          {answer.loadWarnings.map((note, index) => (
                            <li key={`${index}-${note}`}>{note}</li>
                          ))}
                        </ul>
                      )}
                    </dd>
                  </dl>
                </section>
              ) : (
                <section
                  id="plot-style-table-panel-table"
                  role="tabpanel"
                  aria-labelledby="plot-style-table-tab-table"
                  data-testid="plot-style-table-entries"
                >
                  <p className="plot-style-table__count">
                    {t('plot_style_table.table_count', { count: answer.entries.length })}
                  </p>
                  {answer.entries.length === 0 ? (
                    <p className="plot-style-table__status">{t('plot_style_table.empty')}</p>
                  ) : (
                    <div className="plot-style-table__grid-wrap">
                      <table className="plot-style-table__grid">
                        <thead>
                          <tr>
                            {PLOT_STYLE_TABLE_COLUMNS.map(column => (
                              <th key={column.id} scope="col">{t(column.labelKey)}</th>
                            ))}
                          </tr>
                        </thead>
                        <tbody>
                          {answer.entries.map(entry => {
                            const color = plotStyleEntryColorHex(entry);
                            const lineweight = plotStyleEntryLineweightMm(entry);
                            const rowKey = `${entry.aci === null ? 'named' : entry.aci}-${entry.name}`;
                            return (
                              <tr key={rowKey}>
                                <th scope="row" title={entry.description.length > 0 ? entry.description : undefined}>
                                  {plotStyleEntryDisplayName(entry)}
                                </th>
                                <td>{entry.aci === null ? '—' : String(entry.aci)}</td>
                                <td>
                                  {color === null ? (
                                    t('plot_style_table.value.object_color')
                                  ) : (
                                    <span className="plot-style-table__color">
                                      <span className="plot-style-table__swatch" style={{ background: color }} aria-hidden="true" />
                                      {color}
                                    </span>
                                  )}
                                </td>
                                <td>{lineweight === null ? t('plot_style_table.value.object_lineweight') : lineweight}</td>
                                <td>{`${entry.screening}%`}</td>
                                <td>{t(entry.grayscale ? 'plot_style_table.value.yes' : 'plot_style_table.value.no')}</td>
                                <td>{plotStyleEntryPen(entry)}</td>
                              </tr>
                            );
                          })}
                        </tbody>
                      </table>
                    </div>
                  )}
                </section>
              )}
            </>
          ) : null}
        </div>

        <footer className="plot-style-table__footer">
          <Button size="xs" onClick={onClose}>{t('plot_style_table.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
