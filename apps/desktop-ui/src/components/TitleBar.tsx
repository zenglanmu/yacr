// Title / Quick Access Toolbar row: the application mark, the QAT, the brand
// label, the InfoCenter command search and the utilities cluster.
import React, { useState } from 'react';
import { Button, IconButton } from './primitives.tsx';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { ThemeToggle } from './ThemeToggle.tsx';
import { InfoCenter } from './InfoCenter.tsx';
import { QatCustomizeMenu } from './QatCustomizeMenu.tsx';
import { useChromeSurfaceState, useWorkspaceSnapshot } from '../chrome/use-chrome-store.ts';
import { workspaceName, workspacePreset } from '../chrome/workspaces.ts';
import { unavailableReasonKey } from '../commands/commands.ts';
import { useI18n, useShell } from '../context.ts';
import { useRenderedDomain } from '../domains/ui/use-domain.ts';
import type { Locale } from '../i18n.ts';
import { toggleSidebar, useActiveSidebarId, useSidebarContributions } from '../plugins/ui-plugins.ts';

/** One Quick Access Toolbar entry: a router command with its own label key. */
interface QatItem {
  readonly id: string;
  readonly icon: IconName;
  readonly labelKey: string;
  readonly action: () => void;
  /** Which QAT group the entry belongs to; a rule separates consecutive groups. */
  readonly group: 'file' | 'history';
}

export function TitleBar() {
  const { t, locale, setLocale, locales } = useI18n();
  const shell = useShell();
  const mechanical = useRenderedDomain(shell.status) === 'mechanical';
  const brand = t('app.title').split(' — ')[0];
  const viewer = shell.viewerMode;
  const sidebars = useSidebarContributions();
  const activeSidebar = useActiveSidebarId();
  const [infoCenterOpen, setInfoCenterOpen] = useState(false);
  const workspaceSnapshot = useWorkspaceSnapshot();
  const chromeSurfaces = useChromeSurfaceState();
  const currentWorkspace = workspacePreset(workspaceSnapshot.currentId) ?? workspaceSnapshot.presets[0] ?? null;
  const workspaceLabel = currentWorkspace === null ? t('status.workspace') : workspaceName(currentWorkspace, t);
  const titlebarClass = [
    'region',
    'region--title',
    'titlebar',
    'app-region',
    infoCenterOpen ? 'is-menu-open' : '',
  ].filter(Boolean).join(' ');

  // `NEW`/`SAVE` carry real router actions now, exactly like `OPEN`: their
  // availability is the shared admission (`shell.canCommand` = host vocabulary +
  // `cad_status.canNew`/`canSave`), never a second local check here. A refusal is
  // worded with the same reason key the command line uses. `UNDO`/`REDO` ride the
  // same funnel — they are admitted router commands the command line already runs,
  // so the QAT buttons dispatch `shell.runCommand` and let admission decide; a
  // tokenless entry would be permanently disabled for no reason.
  //
  // The mechanical profile mirrors the reference menu-bar Quick Access row:
  // PLOT sits in the file group between SAVE and the history group. Other
  // profiles keep the drafting row unchanged.
  const qat: readonly QatItem[] = [
    { id: 'NEW', icon: 'new', labelKey: 'qat.new', action: () => shell.runCommand('NEW'), group: 'file' },
    { id: 'OPEN', icon: 'open', labelKey: 'file.open', action: () => shell.runCommand('OPEN'), group: 'file' },
    { id: 'SAVE', icon: 'save', labelKey: 'qat.save', action: () => shell.runCommand('SAVE'), group: 'file' },
    ...(mechanical ? [{ id: 'PLOT', icon: 'printer', labelKey: 'file.plot', action: () => shell.runCommand('PLOT'), group: 'file' } satisfies QatItem] : []),
    { id: 'UNDO', icon: 'undo', labelKey: 'toolbar.undo', action: () => shell.runCommand('UNDO'), group: 'history' },
    { id: 'REDO', icon: 'redo', labelKey: 'toolbar.redo', action: () => shell.runCommand('REDO'), group: 'history' },
  ];

  const visibleQat = viewer ? qat.filter(item => item.id === 'OPEN') : qat;

  const refusal = (item: Pick<QatItem, 'id' | 'labelKey'>) => t(
    unavailableReasonKey(item.id, { status: shell.status, pending: shell.pending }),
    { command: t(item.labelKey) },
  );

  return (
    <div className={titlebarClass} role="banner">
      {viewer ? null : (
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
      )}

      {shell.toolbarVisible ? (
        <div className="qat" role="toolbar" aria-label={t('qat.label')}>
          {visibleQat.map((item, index) => {
            const enabled = Boolean(item.action) && shell.canCommand(item.id);
            // AutoCAD groups the QAT into file actions and history actions.
            const startsGroup = index > 0 && visibleQat[index - 1]?.group !== item.group;
            return (
              <React.Fragment key={item.id}>
                {startsGroup ? <span className="qat__rule" aria-hidden="true" /> : null}
                <IconButton
                  icon={item.icon}
                  label={t(item.labelKey)}
                  size="sm"
                  disabled={!enabled}
                  title={enabled ? t(item.labelKey) : `${t(item.labelKey)} — ${refusal(item)}`}
                  onClick={item.action}
                />
              </React.Fragment>
            );
          })}
          {viewer ? null : (
            <>
              <span className="qat__rule" aria-hidden="true" />
              <QatCustomizeMenu />
            </>
          )}
        </div>
      ) : null}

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
