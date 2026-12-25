// The mechanical Help Center: a searchable reference over the real ribbon and
// menu commands/actions. The rows come from `mechanical-help.ts`; the window
// itself adds no command, IPC, storage or shell action. Run dispatches through
// the shared shell (`runCommand` behind `canCommand`, `runAction` for
// chrome-local actions) and closes the window, so it never invents a second
// dispatch path. Focus starts in the search field, Tab stays inside the dialog,
// Escape/backdrop/close dismiss it, and the opener regains focus on unmount.
//
// The outer component owns the session-store read and the profile/carrier
// gate; the inner window mounts only while open in the mechanical desktop
// profile, so reopening always starts from a clean search and category.
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { useI18n, useShell } from '../../context.ts';
import { isTextEntryTarget } from '../../defaults.ts';
import { Icon } from '../../icons.tsx';
import { renderedDomain } from '../store.ts';
import {
  MECHANICAL_HELP_ALL,
  MECHANICAL_HELP_CATEGORIES,
  MECHANICAL_HELP_ENTRIES,
  filterMechanicalHelpEntries,
  mechanicalHelpCategoryGroups,
  mechanicalHelpEntryEnabled,
  mechanicalHelpHintText,
} from './mechanical-help.ts';
import type { MechanicalHelpEntry } from './mechanical-help.ts';
import {
  closeHelpCenter,
  helpCenterSnapshot,
  openHelpCenter,
  subscribeHelpCenter,
} from './help-center-store.ts';
import { mechanicalHelpShortcut } from './help-shortcut.ts';
import './mechanical-help-center.css';

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

function typingTarget(target: EventTarget | null): boolean {
  return isTextEntryTarget(target)
    || (target instanceof HTMLElement && target.tagName === 'SELECT');
}

function dispatchToken(entry: MechanicalHelpEntry): string {
  return entry.kind === 'command' ? entry.command : entry.action;
}

function MechanicalHelpCenterWindow() {
  const { t } = useI18n();
  const shell = useShell();
  const [query, setQuery] = useState('');
  const [category, setCategory] = useState<string>(MECHANICAL_HELP_ALL);
  const searchRef = useRef<HTMLInputElement>(null);
  const dialogRef = useRef<HTMLDivElement>(null);
  const categories = mechanicalHelpCategoryGroups(MECHANICAL_HELP_CATEGORIES, t);
  const rows = filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, category, query, t);

  useEffect(() => {
    const previous = document.activeElement;
    searchRef.current?.focus({ preventScroll: true });
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Escape') {
        if (event.defaultPrevented) return;
        event.preventDefault();
        event.stopPropagation();
        closeHelpCenter();
        return;
      }
      if (event.key !== 'Tab') return;
      const node = dialogRef.current;
      if (node === null) return;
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
    return () => {
      window.removeEventListener('keydown', onKeyDown, true);
      if (previous instanceof HTMLElement && previous.isConnected) {
        previous.focus({ preventScroll: true });
      }
    };
  }, []);

  function runEntry(entry: MechanicalHelpEntry): void {
    if (!mechanicalHelpEntryEnabled(entry, shell.canCommand)) return;
    if (entry.kind === 'command') shell.runCommand(entry.command);
    else shell.runAction(entry.action);
    closeHelpCenter();
  }

  return createPortal(
    <div
      className="sw-help-center__backdrop"
      onPointerDown={event => {
        if (event.target === event.currentTarget) closeHelpCenter();
      }}
    >
      <div
        ref={dialogRef}
        className="sw-help-center"
        role="dialog"
        aria-modal="true"
        aria-labelledby="mechanical-help-title"
        tabIndex={-1}
      >
        <header className="sw-help-center__titlebar">
          <span className="sw-help-center__title-icon" aria-hidden="true">
            <Icon name="info" size={16} />
          </span>
          <h2 id="mechanical-help-title" className="sw-help-center__title">
            {t('mechanical.help.title')}
          </h2>
          <button
            type="button"
            className="sw-help-center__close"
            aria-label={t('layers.close')}
            title={t('layers.close')}
            onClick={closeHelpCenter}
          >
            <Icon name="close" size={14} />
          </button>
        </header>
        <div className="sw-help-center__body">
          <nav className="sw-help-center__categories" aria-label={t('mechanical.help.categories')}>
            {categories.map(entry => {
              const active = entry.id === category;
              return (
                <button
                  key={entry.id}
                  type="button"
                  className={`sw-help-center__category${active ? ' is-active' : ''}`}
                  aria-current={active ? 'page' : undefined}
                  onClick={() => setCategory(entry.id)}
                >
                  {t(entry.labelKey)}
                </button>
              );
            })}
          </nav>
          <div className="sw-help-center__main">
            <div className="sw-help-center__search">
              <span className="sw-help-center__search-icon" aria-hidden="true">
                <Icon name="search" size={13} />
              </span>
              <input
                ref={searchRef}
                type="search"
                className="sw-help-center__search-input"
                aria-label={t('mechanical.help.search')}
                placeholder={t('mechanical.help.search_placeholder')}
                value={query}
                onChange={event => setQuery(event.target.value)}
              />
            </div>
            <ul className="sw-help-center__list" aria-label={t('mechanical.help.results')}>
              {rows.length === 0 ? (
                <li className="sw-help-center__empty" role="status">
                  {t('mechanical.help.empty')}
                </li>
              ) : rows.map(entry => {
                const enabled = mechanicalHelpEntryEnabled(entry, shell.canCommand);
                const token = dispatchToken(entry);
                const hint = mechanicalHelpHintText(t, entry);
                return (
                  <li key={`${entry.kind}:${token}`} className="sw-help-center__item">
                    <span className="sw-help-center__row-icon" aria-hidden="true">
                      <Icon name={entry.icon} size={15} />
                    </span>
                    <span className="sw-help-center__row-text">
                      <span className="sw-help-center__row-label">{t(entry.labelKey)}</span>
                      {hint === null ? null : (
                        <span className="sw-help-center__row-hint" title={hint}>
                          {hint}
                        </span>
                      )}
                    </span>
                    <code className="sw-help-center__row-token">{token}</code>
                    <button
                      type="button"
                      className="sw-help-center__run"
                      disabled={!enabled}
                      onClick={() => runEntry(entry)}
                    >
                      {t('mechanical.help.run')}
                    </button>
                  </li>
                );
              })}
            </ul>
          </div>
        </div>
      </div>
    </div>,
    document.body,
  );
}

/** The mechanical Help Center window; mounted once by the Workspace. */
export function MechanicalHelpCenter() {
  const shell = useShell();
  const open = useSyncExternalStore(
    subscribeHelpCenter,
    helpCenterSnapshot,
    helpCenterSnapshot,
  ).open;
  const enabled = renderedDomain(shell.status) === 'mechanical'
    && !shell.viewerMode
    && !shell.mobile;
  // The poll replaces `shell` frequently; keep the listener installed once per
  // enabled profile and read the live state from the ref. The listener is
  // removed on unmount and on leaving the mechanical desktop profile.
  const latest = useRef(shell);
  latest.current = shell;
  useEffect(() => {
    if (!enabled) return undefined;
    const onHelpKeyDown = (event: KeyboardEvent) => {
      const current = latest.current;
      const outcome = mechanicalHelpShortcut(event, {
        domain: renderedDomain(current.status),
        viewer: current.viewerMode,
        mobile: current.mobile,
        typing: typingTarget(event.target)
          || (typeof document !== 'undefined' && typingTarget(document.activeElement)),
        popupOpen: current.popupOpen,
        modalOpen: typeof document !== 'undefined'
          && document.querySelector('[aria-modal="true"]') !== null,
        helpCenterOpen: helpCenterSnapshot().open,
      });
      if (outcome.kind === 'none') return;
      event.preventDefault();
      event.stopPropagation();
      if (outcome.kind === 'open') openHelpCenter();
    };
    window.addEventListener('keydown', onHelpKeyDown, true);
    return () => {
      window.removeEventListener('keydown', onHelpKeyDown, true);
    };
  }, [enabled]);
  if (
    !open
    || renderedDomain(shell.status) !== 'mechanical'
    || shell.viewerMode
    || shell.mobile
  ) {
    return null;
  }
  return <MechanicalHelpCenterWindow />;
}
