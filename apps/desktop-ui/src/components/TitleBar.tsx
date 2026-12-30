// Title / Quick Access Toolbar row: the application mark, the QAT, the brand
// label, the InfoCenter command search and the utilities cluster.
import { useState, useSyncExternalStore } from 'react';
import { IconButton } from './primitives.tsx';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { ThemeToggle } from './ThemeToggle.tsx';
import { InfoCenter } from './InfoCenter.tsx';
import { QuickAccessToolbar } from './QuickAccessToolbar.tsx';
import { useChromeSurfaceState, useWorkspaceSnapshot } from '../chrome/use-chrome-store.ts';
import { workspaceName, workspacePreset } from '../chrome/workspaces.ts';
import { useI18n, useShell } from '../context.ts';
import { useRenderedDomain } from '../domains/ui/use-domain.ts';
import {
  qatLocationSnapshot,
  qatShownInCommandManager,
  subscribeQatLocation,
} from '../domains/ui/qat-location-store.ts';
import { ribbonDisplaySnapshot, subscribeRibbonDisplay } from '../domains/ui/ribbon-display-store.ts';
import type { Locale } from '../i18n.ts';
import { toggleSidebar, useActiveSidebarId, useSidebarContributions } from '../plugins/ui-plugins.ts';

export function TitleBar() {
  const { t, locale, setLocale, locales } = useI18n();
  const shell = useShell();
  const domain = useRenderedDomain(shell.status);
  const mechanical = domain === 'mechanical';
  // Only the drafting profile's File surface is the `shell.ribbonTab` page the
  // app mark toggles. BIM owns its File backstage in the band's File tab and the
  // concept profile owns its File panel in its menubar, so the mark stays a
  // decorative application icon there instead of a dead toggle claiming a
  // pressed/expanded state.
  const ownFileMark = domain === 'cad2d';
  const brand = t('app.title').split(' — ')[0];
  const viewer = shell.viewerMode;
  const sidebars = useSidebarContributions();
  const activeSidebar = useActiveSidebarId();
  const [infoCenterOpen, setInfoCenterOpen] = useState(false);
  const workspaceSnapshot = useWorkspaceSnapshot();
  const chromeSurfaces = useChromeSurfaceState();
  const qatLocation = useSyncExternalStore(subscribeQatLocation, qatLocationSnapshot, qatLocationSnapshot);
  const ribbonDisplay = useSyncExternalStore(subscribeRibbonDisplay, ribbonDisplaySnapshot, ribbonDisplaySnapshot);
  // The one QAT can live in the title row or in the mechanical CommandManager.
  // The shared predicate falls back to the title row whenever that band is
  // absent (other profiles, a disabled CommandManager, the read-only viewer).
  const qatInCommandManager = qatShownInCommandManager({
    location: qatLocation.location,
    mechanical,
    ribbonVisible: shell.chromeVisibility.ribbon,
    commandManagerEnabled: ribbonDisplay.enabled,
    viewer,
  });
  const currentWorkspace = workspacePreset(workspaceSnapshot.currentId) ?? workspaceSnapshot.presets[0] ?? null;
  const workspaceLabel = currentWorkspace === null ? t('status.workspace') : workspaceName(currentWorkspace, t);
  const titlebarClass = [
    'region',
    'region--title',
    'titlebar',
    'app-region',
    infoCenterOpen ? 'is-menu-open' : '',
  ].filter(Boolean).join(' ');

  return (
    <div className={titlebarClass} role="banner">
      {viewer ? null : ownFileMark ? (
        <button
          type="button"
          className={['app-mark', shell.ribbonTab === 'file' ? 'is-active' : ''].filter(Boolean).join(' ')}
          aria-label={t('app.menu')}
          title={t('app.menu')}
          aria-pressed={shell.ribbonTab === 'file'}
          onClick={() => shell.setRibbonTab(shell.ribbonTab === 'file' ? 'home' : 'file')}
        >
          <Icon name="app" size={20} />
        </button>
      ) : (
        <span className="app-mark" aria-hidden="true">
          <Icon name="app" size={20} />
        </span>
      )}

      {qatInCommandManager ? null : <QuickAccessToolbar />}

      {viewer || shell.mobile ? null : (
        <button
          type="button"
          className="titlebar__workspace"
          aria-label={`${t('status.workspace')}: ${workspaceLabel}`}
          aria-haspopup="dialog"
          aria-expanded={chromeSurfaces.workspaceSelector}
          title={`${t('status.workspace')}: ${workspaceLabel}`}
          onClick={() => shell.runCommand('WORKSPACE')}
        >
          <span className="titlebar__workspace-label">{workspaceLabel}</span>
          <Icon name="chevronDown" size={12} />
        </button>
      )}

      <span className="titlebar__brand">{brand}</span>

      <div className="titlebar__spacer" />

      {shell.mobile ? null : <InfoCenter onOpenChange={setInfoCenterOpen} />}

      <div className="titlebar__utilities">
        {viewer ? null : sidebars.map(sidebar => {
          const label = t(sidebar.labelKey);
          return (
            <IconButton
              key={sidebar.id}
              icon={sidebar.icon as IconName}
              label={label}
              title={label}
              size="sm"
              pressed={activeSidebar === sidebar.id}
              onClick={() => toggleSidebar(sidebar.id)}
            />
          );
        })}

        <ThemeToggle />

        <label className="field-inline titlebar__language">
          <Icon name="language" size={14} />
          <span className="field-inline__label">{t('host.language_label')}</span>
          <select
            className="select"
            aria-label={t('host.language_label')}
            value={locale}
            onChange={event => setLocale(event.target.value as Locale)}
          >
            {locales.map(code => <option key={code} value={code}>{code}</option>)}
          </select>
        </label>
      </div>
    </div>
  );
}
