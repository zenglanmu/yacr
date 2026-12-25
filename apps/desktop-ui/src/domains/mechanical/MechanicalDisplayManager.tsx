// The mechanical DisplayManager.
//
// One left-strip manager with two real pages: Appearances renders the shipped
// Materials body and Scenes renders the shipped Scenes body. This component only
// owns the page selection and its tablist semantics; every read, write and
// command stays inside the reused bodies (no new command, IPC call, storage or
// document write is added here). The default page is Appearances.
import React, { useRef, useState } from 'react';
import { useI18n } from '../../context.ts';
import { MaterialsBody } from '../concept/MaterialsPanel.tsx';
import { ScenesBody } from '../concept/ConceptScenesPanel.tsx';
import {
  DISPLAY_MANAGER_DEFAULT_TAB,
  DISPLAY_MANAGER_TABS,
  nextDisplayManagerTab,
} from './display-manager.ts';
import type { DisplayManagerTab } from './display-manager.ts';
import './mechanical-display.css';

export function MechanicalDisplayManager() {
  const { t } = useI18n();
  const [tab, setTab] = useState<DisplayManagerTab>(DISPLAY_MANAGER_DEFAULT_TAB);
  const tabRefs = useRef<Partial<Record<DisplayManagerTab, HTMLButtonElement | null>>>({});
  const onTabListKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    const next = nextDisplayManagerTab(tab, event.key);
    if (next === null) return;
    event.preventDefault();
    setTab(next);
    tabRefs.current[next]?.focus();
  };
  return (
    <div className="sw-display-manager">
      <div
        className="sw-display-manager__tabs"
        role="tablist"
        aria-label={t('mechanical.manager.display')}
        onKeyDown={onTabListKeyDown}
      >
        {DISPLAY_MANAGER_TABS.map(entry => (
          <button
            key={entry.id}
            ref={node => { tabRefs.current[entry.id] = node; }}
            id={`sw-display-manager-tab-${entry.id}`}
            type="button"
            role="tab"
            aria-selected={tab === entry.id}
            aria-controls={`sw-display-manager-panel-${entry.id}`}
            tabIndex={tab === entry.id ? 0 : -1}
            className={['sw-display-manager__tab', tab === entry.id ? 'is-active' : '']
              .filter(Boolean)
              .join(' ')}
            onClick={() => setTab(entry.id)}
          >
            {t(entry.labelKey)}
          </button>
        ))}
      </div>
      <div
        className="sw-display-manager__panel"
        role="tabpanel"
        id={`sw-display-manager-panel-${tab}`}
        aria-labelledby={`sw-display-manager-tab-${tab}`}
      >
        {tab === 'appearance' ? (
          // The shipped Materials body styles itself under
          // `.concept-tray--default .concept-tray__body`; supplying those two
          // ancestors reuses its styles without changing any concept rule.
          <div className="concept-tray--default sw-display-manager__appearance">
            <div className="concept-tray__body">
              <MaterialsBody />
            </div>
          </div>
        ) : (
          <ScenesBody />
        )}
      </div>
    </div>
  );
}
