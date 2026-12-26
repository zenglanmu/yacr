// The mechanical DisplayManager.
//
// One left-strip manager with seven pages: Appearances renders the shipped
// Materials body, Decals renders the explicit not-yet-available empty state,
// Lights renders the document's real directional light and camera headlight,
// Cameras renders the document's saved named views, Scenes renders the shipped
// Scenes body and Shadows/Fog render the shipped concept display bodies. This
// component only binds the tablist
// semantics to the page store; the store owns the single versioned browser
// storage entry (`yacr.mechanical.displayPage`) and hydrates it at module load,
// so hiding the manager, switching the domain or having no document never
// clears the selected page. Every read, write and command stays inside the
// reused bodies (no command, IPC call or document write is added here). The
// default page is Appearances.
import React, { useRef, useSyncExternalStore } from 'react';
import { useI18n } from '../../context.ts';
import { MaterialsBody } from '../concept/MaterialsPanel.tsx';
import { ScenesBody } from '../concept/ConceptScenesPanel.tsx';
import { DisplayBody } from '../ui/tray-display-bodies.tsx';
import { DisplayCamerasBody } from './DisplayCamerasBody.tsx';
import { DisplayDecalsBody } from './DisplayDecalsBody.tsx';
import { DisplayLightsBody } from './DisplayLightsBody.tsx';
import {
  DISPLAY_MANAGER_TABS,
  nextDisplayManagerTab,
} from './display-manager.ts';
import {
  displayManagerTabSnapshot,
  setDisplayManagerTab,
  subscribeDisplayManagerTab,
} from './display-manager-store.ts';
import type { DisplayManagerTab } from './display-manager.ts';
import './mechanical-display.css';

export function MechanicalDisplayManager() {
  const { t } = useI18n();
  const tab = useSyncExternalStore(
    subscribeDisplayManagerTab,
    () => displayManagerTabSnapshot().tab,
    () => displayManagerTabSnapshot().tab,
  );
  const tabRefs = useRef<Partial<Record<DisplayManagerTab, HTMLButtonElement | null>>>({});
  const onTabListKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    const next = nextDisplayManagerTab(tab, event.key);
    if (next === null) return;
    event.preventDefault();
    setDisplayManagerTab(next);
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
            onClick={() => setDisplayManagerTab(entry.id)}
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
        ) : tab === 'lights' ? (
          // The Lights body uses the shared concept-displaypanels styles; the
          // same ancestors as Materials/Shadows/Fog provide their scope.
          <div className="concept-tray--default sw-display-manager__lights">
            <div className="concept-tray__body">
              <DisplayLightsBody />
            </div>
          </div>
        ) : tab === 'decals' ? (
          <DisplayDecalsBody />
        ) : tab === 'cameras' ? (
          <DisplayCamerasBody />
        ) : tab === 'scenes' ? (
          <ScenesBody />
        ) : (
          // The shipped Shadows/Fog bodies share the same concept-tray style
          // scope as Materials; they stay untouched and keep their own CSS.
          <div className="concept-tray--default sw-display-manager__display">
            <div className="concept-tray__body">
              {tab === 'shadows' ? <DisplayBody part="shadows" /> : <DisplayBody part="fog" />}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
