// Compare Dimension Styles (read-only): two stored styles, differing real host
// variables only, description / variable / value columns, clipboard copy.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import type { CadDimStyleStatus } from '../cad/cad-status.ts';
import {
  dimStyleCompareDisplayValue,
  dimStyleCompareRows,
  dimStyleCompareText,
} from '../properties/dimension-style-compare.ts';

export interface DimensionStyleCompareProps {
  readonly dialogRef?: React.Ref<HTMLElement>;
  readonly styles: readonly CadDimStyleStatus[];
  readonly initialCompare: string;
  readonly initialWith: string;
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function DimensionStyleCompare({
  dialogRef,
  styles,
  initialCompare,
  initialWith,
  onClose,
}: DimensionStyleCompareProps) {
  const { t } = useI18n();
  const [compareName, setCompareName] = useState(initialCompare);
  const [withName, setWithName] = useState(initialWith);
  const [status, setStatus] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const firstSelectRef = useRef<HTMLSelectElement | null>(null);

  useEffect(() => {
    firstSelectRef.current?.focus?.({ preventScroll: true });
  }, []);

  const compareStyle = styles.find(style => style.name === compareName) ?? null;
  const withStyle = styles.find(style => style.name === withName) ?? null;
  const rows = useMemo(
    () => (compareStyle && withStyle ? dimStyleCompareRows(compareStyle, withStyle) : []),
    [compareStyle, withStyle],
  );
  const sameName = compareName === withName;
  const columnCount = sameName ? 3 : 4;

  async function copyToClipboard() {
    setStatus(null);
    setError(null);
    const text = compareStyle && withStyle
      ? dimStyleCompareText(compareName, withName, rows, t)
      : '';
    try {
      const clipboard = typeof navigator === 'undefined' ? undefined : navigator.clipboard;
      if (!clipboard || typeof clipboard.writeText !== 'function') {
        throw new Error(t('dim_style.compare.clipboard_unavailable'));
      }
      await clipboard.writeText(text);
      setStatus(t('dim_style.compare.copied'));
    } catch (reason) {
      setError(t('dim_style.compare.copy_failed', { reason: reasonText(reason) }));
    }
  }

  return (
    <div
      className="dim-style__backdrop dim-style__backdrop--compare"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={dialogRef}
        className="dim-style dim-style--compare"
        role="dialog"
        aria-modal="true"
        aria-labelledby="dim-style-compare-heading"
        data-testid="dimension-style-compare"
      >
        <header className="dim-style__head">
          <h2 id="dim-style-compare-heading">
            <Icon name="list" size={15} />{t('dim_style.compare.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="dim-style__body">
          <div className="dim-style__compare-selects">
            <label className="dim-style__compare-field">
              <span>{t('dim_style.compare.heading')}</span>
              <select
                ref={firstSelectRef}
                id="dim-style-compare"
                value={compareName}
                title={compareName || undefined}
                onChange={event => { setCompareName(event.target.value); setStatus(null); setError(null); }}
              >
                {styles.map(style => (
                  <option key={style.name} value={style.name}>{style.name}</option>
                ))}
              </select>
            </label>
            <label className="dim-style__compare-field">
              <span>{t('dim_style.compare.with')}</span>
              <select
                id="dim-style-compare-with"
                value={withName}
                title={withName || undefined}
                onChange={event => { setWithName(event.target.value); setStatus(null); setError(null); }}
              >
                {styles.map(style => (
                  <option key={style.name} value={style.name}>{style.name}</option>
                ))}
              </select>
            </label>
          </div>
          <div className="dim-style__compare-summary">
            <span>{t('dim_style.compare.summary', { compare: compareName, with: withName })}</span>
            <IconButton
              icon="clipboard"
              size="xs"
              label={t('dim_style.compare.copy')}
              disabled={!compareStyle || !withStyle}
              onClick={() => { void copyToClipboard(); }}
            />
          </div>
          <div className="dim-style__compare-table-wrap">
            <table
              className="dim-style__compare-table"
              aria-label={t('dim_style.compare.summary', { compare: compareName, with: withName })}
            >
              <thead>
                <tr>
                  <th scope="col">{t('dim_style.compare.description')}</th>
                  <th scope="col">{t('dim_style.compare.variable')}</th>
                  <th scope="col" title={compareName}>{compareName}</th>
                  {sameName ? null : <th scope="col" title={withName}>{withName}</th>}
                </tr>
              </thead>
              <tbody>
                {rows.length === 0 ? (
                  <tr>
                    <td className="dim-style__compare-empty" colSpan={columnCount} role="status">
                      {t('dim_style.compare.no_diff', { compare: compareName, with: withName })}
                    </td>
                  </tr>
                ) : rows.map(row => (
                  <tr key={row.field} data-variable={row.variable}>
                    <td>{t(row.descriptionKey)}</td>
                    <td><code>{row.variable}</code></td>
                    <td>{dimStyleCompareDisplayValue(row.field, row.compareValue)}</td>
                    {sameName
                      ? null
                      : <td>{dimStyleCompareDisplayValue(row.field, row.withValue)}</td>}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className="dim-style__preview-note">{t('dim_style.compare.readonly')}</p>
          {error !== null ? <p className="dim-style__error" role="alert">{error}</p> : null}
          {status !== null ? <p className="dim-style__notice" role="status">{status}</p> : null}
        </div>
        <footer className="dim-style__footer">
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
          <Button disabled data-pending="true" title={t('dim_style.pending_tip')}>{t('dim_style.help')}</Button>
        </footer>
      </section>
    </div>
  );
}
