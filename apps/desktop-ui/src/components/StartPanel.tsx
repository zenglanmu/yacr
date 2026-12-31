// Start state: the full-workspace welcome page shown while no drawing is open.
// It follows the start tab's shape: a left rail with the brand, the two real
// creation actions and the Recent/Recovery navigation, and a content column
// that shows the selected view. The host owns both lists and every open request;
// this component only renders their answers and maps the shared admission rules
// (`canOpen`/`canNew`) onto the two action buttons.
import React from 'react';
import { Icon } from '../icons.tsx';
import { Button } from './primitives.tsx';
import { unavailableReasonKey } from '../commands/commands.ts';
import { useI18n, useShell } from '../context.ts';
import { useRecentFiles } from '../files/recent.ts';
import type { RecentFileEntry } from '../files/recent.ts';
import {
  filterRecentEntries,
  recentFileType,
  recentLastOpened,
  recentRowDirectory,
  recentRowName,
  recentRowTitle,
  sortRecentEntries,
} from '../files/recent.ts';
import { recoveryRowName, useRecoveryFiles } from '../files/recovery.ts';
import type { RecoveryFileEntry } from '../files/recovery.ts';
import '../files/recent.css';
import './start-panel.css';

type StartView = 'recent' | 'recovery';

export function StartPanel() {
  const { t } = useI18n();
  const shell = useShell();
  if (!shell.viewerMode) return <FullStartPanel />;
  const brand = t('app.title').split(' \u2014 ')[0];
  const canOpen = shell.canCommand('OPEN');
  const openRefusal = t(unavailableReasonKey('OPEN', { status: shell.status, pending: shell.pending }), {
    command: t('file.open'),
  });
  return (
    <section className="start-panel start-panel--viewer" aria-label={t('start.title')}>
      <h1 className="sr-only">{t('start.title')}</h1>
      <div className="start-panel__body start-panel__body--viewer">
        <div className="start-panel__lead">
          <div className="start-panel__hero">
            <span className="start-panel__mark" aria-hidden="true"><Icon name="app" size={24} /></span>
            <div className="start-panel__identity">
              <p className="start-panel__brand">{brand}</p>
            </div>
          </div>
          <p className="start-panel__note">{t('start.viewer_hint')}</p>
          <div className="start-panel__actions">
            <Button
              className="start-panel__action start-panel__action--open"
              data-start-action="open"
              variant="solid"
              icon="open"
              iconSize={18}
              size="lg"
              disabled={!canOpen}
              title={canOpen ? t('file.open') : openRefusal}
              onClick={() => shell.runCommand('OPEN')}
            >
              {t('file.open')}
            </Button>
          </div>
        </div>
      </div>
    </section>
  );
}

function FullStartPanel() {
  const { t } = useI18n();
  const shell = useShell();
  // `app.title` is `yacr — <tagline>`; the brand is the part before the
  // separator, exactly as the title bar derives it, so both stay one string.
  const brand = t('app.title').split(' \u2014 ')[0];
  // One refusal sentence for both actions: the shared admission reason key, so a
  // blocked New reads exactly like the command line's answer (the busy sentence
  // while a load runs, "not supported yet" when the host cannot create a
  // drawing). Nothing is decided locally here.
  const refusal = (id: string, labelKey: string) => t(
    unavailableReasonKey(id, { status: shell.status, pending: shell.pending }),
    { command: t(labelKey) },
  );
  const canOpen = shell.canCommand('OPEN');
  const canNew = shell.canCommand('NEW');
  const [view, setView] = React.useState<StartView>('recent');
  const [query, setQuery] = React.useState('');
  // Recent drawings: the host lists them; this panel only renders the answer.
  // A row is disabled while a load runs or while OPEN is not admitted, and its
  // title is the same refusal sentence the Open button uses.
  const recent = useRecentFiles();
  const recentDisabled = shell.loading || !canOpen;
  const openRefusal = refusal('OPEN', 'file.open');
  const openRecent = (entry: RecentFileEntry) => {
    if (!recentDisabled) recent.open(entry);
  };
  const recentEntries = recent.state.kind === 'supported' ? recent.state.entries : [];
  // The host's durable array order is untouched (pinned is only a marker); the
  // table renders pinned rows first, then the newest-first remainder.
  const visibleEntries = sortRecentEntries(filterRecentEntries(recentEntries, query));
  const showSearch = recent.state.kind === 'supported' && recentEntries.length > 0;
  // Recovery snapshots (ADR-0037 D12): the same admission rule as a file open —
  // a row is a real open, so it is held while a load runs or OPEN is not admitted.
  const recovery = useRecoveryFiles();
  const recoveryDisabled = shell.loading || !canOpen;
  const openRecovery = (entry: RecoveryFileEntry) => {
    if (!recoveryDisabled) recovery.open(entry);
  };
  return (
    <section className="start-panel" aria-label={t('start.title')} data-start-view={view}>
      <h1 className="sr-only">{t('start.title')}</h1>
      <div className="start-panel__body">
        <div className="start-panel__lead" data-start-section="rail">
          <div className="start-panel__hero">
            <span className="start-panel__mark" aria-hidden="true"><Icon name="app" size={24} /></span>
            <div className="start-panel__identity">
              <p className="start-panel__brand">{brand}</p>
              <p className="start-panel__tagline">{t('start.hint')}</p>
            </div>
          </div>
          <div className="start-panel__quick" data-start-section="actions">
            <div className="start-panel__actions">
              <Button
                className="start-panel__action start-panel__action--open"
                data-start-action="open"
                variant="solid"
                icon="open"
                iconSize={18}
                size="lg"
                disabled={!canOpen}
                title={canOpen ? t('file.open') : refusal('OPEN', 'file.open')}
                onClick={() => shell.runCommand('OPEN')}
              >
                {t('file.open')}
              </Button>
              <Button
                className="start-panel__action start-panel__action--new"
                data-start-action="new"
                variant="ghost"
                icon="new"
                iconSize={18}
                size="lg"
                disabled={!canNew}
                title={canNew ? t('start.new_drawing') : refusal('NEW', 'start.new_drawing')}
                onClick={() => shell.runCommand('NEW')}
              >
                {t('start.new_drawing')}
              </Button>
            </div>
          </div>
          <nav className="start-panel__nav" aria-label={t('start.nav')}>
            <button
              type="button"
              className={view === 'recent' ? 'start-panel__nav-item is-active' : 'start-panel__nav-item'}
              aria-current={view === 'recent' ? 'page' : undefined}
              onClick={() => setView('recent')}
            >
              <Icon name="drawing" size={16} />
              <span>{t('start.recent')}</span>
            </button>
            <button
              type="button"
              className={view === 'recovery' ? 'start-panel__nav-item is-active' : 'start-panel__nav-item'}
              aria-current={view === 'recovery' ? 'page' : undefined}
              onClick={() => setView('recovery')}
            >
              <Icon name="recover" size={16} />
              <span>{t('start.recovery')}</span>
            </button>
          </nav>
        </div>
        <div className="start-panel__content" data-start-section="view">
          {view === 'recovery' ? (
            <section className="recent-files" data-start-section="recovery" aria-labelledby="start-recovery-heading">
              <div className="start-panel__panel-head">
                <h2 id="start-recovery-heading" className="start-panel__title">{t('start.recovery')}</h2>
              </div>
              {recovery.openError ? (
                <p className="recent-files__error" role="alert">
                  {t('start.recovery_open_failed', { name: recovery.openError.name, reason: recovery.openError.reason })}
                </p>
              ) : null}
              {recovery.state.kind === 'loading' ? (
                <div className="recent-files__state recent-files__state--loading" role="status" aria-busy="true">
                  <Icon name="spinner" size={16} className="spin" />
                  <span className="sr-only">{t('fileinfo.row.loading')}</span>
                </div>
              ) : recovery.state.kind === 'unsupported' ? (
                <div className="recent-files__state">
                  <Icon name="info" size={16} />
                  <p>{t('start.recovery_unavailable')}</p>
                </div>
              ) : recovery.state.kind === 'failed' ? (
                <div className="recent-files__state recent-files__state--error" role="alert">
                  <Icon name="alert" size={16} />
                  <p>{t('start.recovery_failed', { reason: recovery.state.reason })}</p>
                </div>
              ) : recovery.state.entries.length === 0 ? (
                <div className="recent-files__state">
                  <Icon name="save" size={20} />
                  <p>{t('start.recovery_empty')}</p>
                </div>
              ) : (
                <ul className="recent-files__list">
                  {recovery.state.entries.map(entry => {
                    const name = recoveryRowName(entry);
                    const openLabel = t('start.recovery_open', { name });
                    const revision = t('start.recovery_revision', { revision: String(entry.revision) });
                    const saved = entry.savedAtMs > 0
                      ? t('start.recovery_saved', { time: new Date(entry.savedAtMs).toLocaleString() })
                      : '';
                    const meta = saved ? `${saved} \u00b7 ${revision}` : revision;
                    return (
                      <li key={entry.key}>
                        <button
                          type="button"
                          className="recent-files__row recent-files__row--recovery"
                          disabled={recoveryDisabled}
                          aria-label={openLabel}
                          title={recoveryDisabled ? openRefusal : openLabel}
                          onClick={() => openRecovery(entry)}
                        >
                          <span className="recent-files__icon" aria-hidden="true">
                            <Icon name="save" size={16} />
                          </span>
                          <span className="recent-files__text">
                            <span className="recent-files__name" title={name}>{name}</span>
                            <span className="recent-files__path" title={meta}>{meta}</span>
                          </span>
                        </button>
                      </li>
                    );
                  })}
                </ul>
              )}
            </section>
          ) : null}
          {view === 'recent' ? (
            <section className="recent-files" data-start-section="recent" aria-labelledby="start-recent-heading">
              <div className="start-panel__panel-head">
                <h2 id="start-recent-heading" className="start-panel__title">{t('start.recent')}</h2>
                {showSearch ? (
                  <div className="start-panel__search">
                    <Icon name="search" size={16} />
                    <input
                      type="search"
                      value={query}
                      placeholder={t('start.recent_search')}
                      aria-label={t('start.recent_search')}
                      onChange={event => setQuery(event.target.value)}
                    />
                  </div>
                ) : null}
              </div>
              {recent.openError ? (
                <p className="recent-files__error" role="alert">
                  {t('start.recent_failed', { name: recent.openError.name, reason: recent.openError.reason })}
                </p>
              ) : null}
              {recent.pinError ? (
                <p className="recent-files__error" role="alert">
                  {t('start.recent_pin_failed', { name: recent.pinError.name, reason: recent.pinError.reason })}
                </p>
              ) : null}
              {recent.state.kind === 'loading' ? (
                <div className="recent-files__state recent-files__state--loading" role="status" aria-busy="true">
                  <Icon name="spinner" size={16} className="spin" />
                  <span className="sr-only">{t('fileinfo.row.loading')}</span>
                </div>
              ) : recent.state.kind === 'unsupported' ? (
                <div className="recent-files__state">
                  <Icon name="info" size={16} />
                  <p>{t('start.recent_unavailable')}</p>
                </div>
              ) : recent.state.kind === 'failed' ? (
                <div className="recent-files__state recent-files__state--error" role="alert">
                  <Icon name="alert" size={16} />
                  <p>{t('start.recent_failed', { name: t('start.recent'), reason: recent.state.reason })}</p>
                </div>
              ) : recent.state.entries.length === 0 ? (
                <div className="recent-files__state">
                  <Icon name="drawing" size={20} />
                  <p>{t('start.recent_empty')}</p>
                </div>
              ) : (
                <>
                  <div className="recent-files__header">
                    <span>{t('start.column_name')}</span>
                    <span>{t('start.column_file_type')}</span>
                    <span>{t('start.column_last_opened')}</span>
                    <span>{t('start.column_pinned')}</span>
                  </div>
                  {visibleEntries.length === 0 ? (
                    <div className="recent-files__state">
                      <Icon name="search" size={16} />
                      <p>{t('start.recent_no_match')}</p>
                    </div>
                  ) : (
                    <ul className="recent-files__list">
                      {visibleEntries.map(entry => {
                        const rowName = recentRowName(entry);
                        const rowDirectory = recentRowDirectory(entry);
                        const rowTitle = recentRowTitle(entry);
                        const openLabel = t('start.recent_open', { name: entry.displayName });
                        const pinLabel = entry.pinned
                          ? t('start.unpin', { name: entry.displayName })
                          : t('start.pin', { name: entry.displayName });
                        return (
                          <li key={entry.opaque} className="recent-files__item">
                            <button
                              type="button"
                              className="recent-files__row"
                              disabled={recentDisabled}
                              aria-label={openLabel}
                              title={recentDisabled ? openRefusal : openLabel}
                              onClick={() => openRecent(entry)}
                            >
                              <span className="recent-files__name-cell">
                                <span className="recent-files__icon" aria-hidden="true">
                                  <Icon name="drawing" size={16} />
                                </span>
                                <span className="recent-files__text">
                                  <span className="recent-files__name" title={rowTitle}>
                                    {rowName}
                                  </span>
                                  {rowDirectory !== '' ? (
                                    <span className="recent-files__path" title={rowDirectory}>
                                      {rowDirectory}
                                    </span>
                                  ) : null}
                                </span>
                              </span>
                              <span className="recent-files__type">{recentFileType(entry)}</span>
                              <span className="recent-files__opened">{recentLastOpened(entry.openedAtMs)}</span>
                            </button>
                            <button
                              type="button"
                              className={entry.pinned ? 'recent-files__pin is-pinned' : 'recent-files__pin'}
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
                </>
              )}
            </section>
          ) : null}
        </div>
      </div>
    </section>
  );
}
