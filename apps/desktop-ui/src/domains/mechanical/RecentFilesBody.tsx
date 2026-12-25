// Recent Files content body for the mechanical Task Pane drawer.
//
// It reuses the shipped `useRecentFiles()` controller from `files/recent.ts`
// (the same hook the start panel reads) so the host owns the list, the open
// request and the pinned marker; this body adds no IPC, command, path parsing
// or fabricated entry. Every row shows the host's real `displayName`, real
// `location` when supplied (never invented when `null`) and the real
// `openedAtMs` formatted by the existing `recentLastOpened` helper; the file
// type comes from `recentFileType`. States stay explicit: loading, unsupported,
// failed (the host's reason), empty and the supported list capped at ten rows.
// Open dispatches the existing `recent.open(entry)` wrapper and is disabled
// while the shell is loading or OPEN is not admitted, mirroring the
// start panel's real admission rule. The optional pin control reuses
// `recent.pin(entry, !entry.pinned)`. Styles live in the mechanical-scoped
// stylesheet and never reach outside the drawer.
// A local refresh nonce remounts the inner body (through its React `key`) so
// the shipped `useRecentFiles()` effect re-reads its existing list IPC; the
// refresh button in the panel header increments only that nonce and adds no
// command, IPC, storage or fabricated list. It stays disabled while the real
// read is in flight (or a pin write is pending) to avoid duplicate requests.
// A local search field narrows the already-loaded supported list through the
// shared `filterRecentEntries()` helper (case-insensitive displayName/location);
// it adds no IPC, command, storage or fabricated row. The query lives in the
// outer body so it survives the refresh remount, while clearing it restores the
// full real list. A non-empty query with no match shows the existing no-match
// copy instead of pretending the host has no recent files. A real clear button
// appears beside the input only while the query is non-empty; it clears the
// local query through the same `onQueryChange('')` path and does nothing else.
// A local `pinnedOnly` toggle (default off) narrows the same real supported
// list to rows whose host `pinned` marker is true, after the query filter; it
// adds no command, IPC, storage or fabricated row. The flag lives in the outer
// body so it survives the refresh remount. When no real row is pinned it shows
// the explicit pinned-empty copy instead of claiming the host has no recents.
// When the local query is non-empty or the pinned-only toggle is active, a real
// clear-filters button in the header resets both local flags through the same
// outer setters and restores the complete real list; it adds no command, IPC,
// storage or fabricated row and is not rendered when both flags are off.
import { useState } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { unavailableReasonKey } from '../../commands/commands.ts';
import {
  MAX_RECENT_ENTRIES,
  filterRecentEntries,
  recentFileType,
  recentLastOpened,
  sortRecentEntries,
  useRecentFiles,
} from '../../files/recent.ts';
import type { RecentFileEntry } from '../../files/recent.ts';
import './mechanical-taskpane-recent.css';

export function RecentFilesBody() {
  const [refreshNonce, setRefreshNonce] = useState(0);
  const [query, setQuery] = useState('');
  const [pinnedOnly, setPinnedOnly] = useState(false);
  return (
    <RecentFilesContent
      key={refreshNonce}
      query={query}
      pinnedOnly={pinnedOnly}
      onPinnedOnlyChange={setPinnedOnly}
      onQueryChange={setQuery}
      onRefresh={() => setRefreshNonce(value => value + 1)}
    />
  );
}

function RecentFilesContent({
  query,
  pinnedOnly,
  onPinnedOnlyChange,
  onQueryChange,
  onRefresh,
}: {
  readonly query: string;
  readonly pinnedOnly: boolean;
  readonly onPinnedOnlyChange: (value: boolean) => void;
  readonly onQueryChange: (value: string) => void;
  readonly onRefresh: () => void;
}) {
  const { t } = useI18n();
  const shell = useShell();
  const recent = useRecentFiles();
  const canOpen = shell.canCommand('OPEN');
  const openDisabled = shell.loading || !canOpen;
  const loading = recent.state.kind === 'loading';
  const refreshDisabled = loading || recent.pinBusy;
  const searchDisabled = recent.state.kind !== 'supported';
  const openRefusal = t(
    unavailableReasonKey('OPEN', { status: shell.status, pending: shell.pending }),
    { command: t('file.open') },
  );
  const openRecent = (entry: RecentFileEntry) => {
    if (!openDisabled) recent.open(entry);
  };
  const sortedEntries = recent.state.kind === 'supported'
    ? sortRecentEntries(recent.state.entries).slice(0, MAX_RECENT_ENTRIES)
    : [];
  const matchedEntries = recent.state.kind === 'supported'
    ? filterRecentEntries(sortedEntries, query)
    : [];
  const entries = pinnedOnly
    ? matchedEntries.filter(entry => entry.pinned === true)
    : matchedEntries;
  const hasPinnedEntries = sortedEntries.some(entry => entry.pinned === true);
  return (
    <section className="sw-taskpane__recent" aria-label={t('mechanical.taskpane.recent')}>
      <div className="sw-taskpane__recent-head">
        <div className="sw-taskpane__recent-search">
          <Icon name="search" size={14} />
          <input
            type="search"
            className="sw-taskpane__recent-search-input"
            value={query}
            placeholder={t('start.recent_search')}
            aria-label={t('start.recent_search')}
            disabled={searchDisabled}
            onChange={event => onQueryChange(event.target.value)}
          />
          {query !== '' ? (
            <button
              type="button"
              className="sw-taskpane__recent-clear"
              title={t('mechanical.taskpane.recent_clear_search')}
              aria-label={t('mechanical.taskpane.recent_clear_search')}
              disabled={searchDisabled}
              onClick={() => onQueryChange('')}
            >
              <Icon name="close" size={12} />
            </button>
          ) : null}
        </div>
        <button
          type="button"
          className="sw-taskpane__recent-refresh"
          title={t('mechanical.taskpane.recent_refresh')}
          aria-label={t('mechanical.taskpane.recent_refresh')}
          disabled={refreshDisabled}
          onClick={onRefresh}
        >
          <Icon name="refresh" size={14} />
        </button>
        <button
          type="button"
          className={pinnedOnly
            ? 'sw-taskpane__recent-pinned-only is-active'
            : 'sw-taskpane__recent-pinned-only'}
          title={t('mechanical.taskpane.recent_pinned_only')}
          aria-label={t('mechanical.taskpane.recent_pinned_only')}
          aria-pressed={pinnedOnly}
          disabled={searchDisabled}
          onClick={() => onPinnedOnlyChange(!pinnedOnly)}
        >
          <Icon name="pin" size={14} />
          <span>{t('mechanical.taskpane.recent_pinned_only')}</span>
        </button>
        {query !== '' || pinnedOnly ? (
          <button
            type="button"
            className="sw-taskpane__recent-clear-filters"
            title={t('mechanical.taskpane.recent_clear_filters')}
            aria-label={t('mechanical.taskpane.recent_clear_filters')}
            disabled={searchDisabled}
            onClick={() => {
              onQueryChange('');
              onPinnedOnlyChange(false);
            }}
          >
            <Icon name="close" size={14} />
          </button>
        ) : null}
      </div>
      {recent.openError ? (
        <p className="sw-taskpane__recent-error" role="alert">
          {t('start.recent_failed', { name: recent.openError.name, reason: recent.openError.reason })}
        </p>
      ) : null}
      {recent.pinError ? (
        <p className="sw-taskpane__recent-error" role="alert">
          {t('start.recent_pin_failed', { name: recent.pinError.name, reason: recent.pinError.reason })}
        </p>
      ) : null}
      {recent.state.kind === 'loading' ? (
        <div className="sw-taskpane__recent-state sw-taskpane__recent-state--loading" role="status" aria-busy="true">
          <Icon name="spinner" size={16} className="spin" />
          <span className="sr-only">{t('start.recent')}</span>
        </div>
      ) : recent.state.kind === 'unsupported' ? (
        <div className="sw-taskpane__recent-state">
          <Icon name="info" size={16} />
          <p>{t('start.recent_unavailable')}</p>
        </div>
      ) : recent.state.kind === 'failed' ? (
        <div className="sw-taskpane__recent-state sw-taskpane__recent-state--error" role="alert">
          <Icon name="alert" size={16} />
          <p>{t('start.recent_failed', { name: t('start.recent'), reason: recent.state.reason })}</p>
        </div>
      ) : sortedEntries.length === 0 ? (
        <div className="sw-taskpane__recent-state">
          <Icon name="drawing" size={20} />
          <p>{t('start.recent_empty')}</p>
        </div>
      ) : pinnedOnly && !hasPinnedEntries ? (
        <div className="sw-taskpane__recent-state">
          <Icon name="pin" size={20} />
          <p>{t('mechanical.taskpane.recent_pinned_empty')}</p>
        </div>
      ) : entries.length === 0 ? (
        <div className="sw-taskpane__recent-state">
          <Icon name="search" size={20} />
          <p>{t('start.recent_no_match')}</p>
        </div>
      ) : (
        <ul className="sw-taskpane__recent-list">
          {entries.map((entry, index) => {
            const openLabel = t('start.recent_open', { name: entry.displayName });
            const pinLabel = entry.pinned
              ? t('start.unpin', { name: entry.displayName })
              : t('start.pin', { name: entry.displayName });
            return (
              <li key={`${index}:${entry.opaque}`} className="sw-taskpane__recent-item">
                <button
                  type="button"
                  className="sw-taskpane__recent-row"
                  disabled={openDisabled}
                  aria-label={openLabel}
                  title={openDisabled ? openRefusal : openLabel}
                  onClick={() => openRecent(entry)}
                >
                  <span className="sw-taskpane__recent-icon" aria-hidden="true">
                    <Icon name="drawing" size={16} />
                  </span>
                  <span className="sw-taskpane__recent-text">
                    <span
                      className="sw-taskpane__recent-name"
                      title={entry.location ?? entry.displayName}
                    >
                      {entry.displayName}
                    </span>
                    {entry.location !== null ? (
                      <span className="sw-taskpane__recent-path" title={entry.location}>
                        {entry.location}
                      </span>
                    ) : null}
                    <span className="sw-taskpane__recent-meta">
                      <span className="sw-taskpane__recent-type">{recentFileType(entry)}</span>
                      <span className="sw-taskpane__recent-opened">{recentLastOpened(entry.openedAtMs)}</span>
                    </span>
                  </span>
                </button>
                <button
                  type="button"
                  className={entry.pinned
                    ? 'sw-taskpane__recent-pin is-pinned'
                    : 'sw-taskpane__recent-pin'}
                  aria-label={pinLabel}
                  aria-pressed={entry.pinned}
                  title={pinLabel}
                  disabled={recent.pinBusy}
                  onClick={() => recent.pin(entry, !entry.pinned)}
                >
                  <Icon name="pin" size={14} />
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}
