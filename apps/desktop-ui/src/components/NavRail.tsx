// Navigation rail: the icon column under the dock's head.
//
// Presentational only. Whether the rail is open is owned by
// `layout/nav-rail-state.ts` (host `NAVBAR` truth on the desktop, local state on
// the compact layout) and the one collapse/expand control lives in the dock's
// head — so this component takes `open` as a prop
// and renders nothing at all when it is closed. That is deliberate: a closed
// rail is not an empty toolbar, it is absent, which is what lets the compact dock
// shrink to the theme switch plus one icon instead of showing a full-height empty
// strip. The orientation ball is a separate overlay over the drawing, not a rail
// item.
//
// Inside the rail: the five view commands, then the palette toggles behind the
// one carrier gate (`palettesOffered`) — the layers, file-info, diagnostics and
// references toggles stand or fall together, so no button here can toggle a panel
// that is never rendered. Command ids and gates are unchanged from the rail this
// replaces; only the chevron moved out.
//
// The rail is a scroller, and it is the dock's labelled navigation toolbar — so it
// holds its tools and palette toggles only. Chrome appearance (the compact theme
// switch) lives in the dock's fixed head instead (`NavigationDock.tsx`): a switch
// that must be reachable without scrolling cannot be an item in a column that caps
// and scrolls, and a theme toggle is not a navigation tool. Nothing in this file
// owns or mounts that switch.
import React from 'react';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import { commandById, unavailableReasonKey } from '../commands/commands.ts';
import { palettesOffered } from '../cad/surface.ts';
import { useRenderedDomain } from '../domains/ui/use-domain.ts';
import { toggleSidebar, useActiveSidebarId, useSidebarContributions } from '../plugins/ui-plugins.ts';

const NAV_ITEMS = ['FIT', 'ZOOMIN', 'ZOOMOUT', 'PAN', 'ORBIT'];

/**
 * Arrow-key roving inside the vertical toolbar: Up/Down cycle the enabled
 * buttons and Home/End jump to the ends. The key is claimed here so the
 * document accelerator for Home (`FIT`) does not also fire from inside the
 * rail.
 */
function moveRailFocus(event: React.KeyboardEvent<HTMLDivElement>) {
  const { key } = event;
  if (key !== 'ArrowDown' && key !== 'ArrowUp' && key !== 'Home' && key !== 'End') return;
  const buttons = Array.from(
    event.currentTarget.querySelectorAll<HTMLButtonElement>('.navrail__button:not(:disabled)'),
  );
  if (buttons.length === 0) return;
  const current = buttons.indexOf(document.activeElement as HTMLButtonElement);
  if (current < 0) return;
  event.preventDefault();
  event.stopPropagation();
  const next = key === 'Home'
    ? 0
    : key === 'End'
      ? buttons.length - 1
      : (current + (key === 'ArrowDown' ? 1 : -1) + buttons.length) % buttons.length;
  buttons[next]?.focus();
}

/** The rail is a pure projection of the dock's open state. */
export interface NavRailProps {
  /** Whether the rail's items are shown; `false` renders nothing. */
  readonly open: boolean;
}

export function NavRail({ open }: NavRailProps) {
  const { t } = useI18n();
  const shell = useShell();
  // Every hook runs unconditionally, before the closed-rail early return: the
  // compact layout starts with the rail closed (`open === false`), so returning
  // above the subscriptions would change the hook order when the user expands
  // the rail and React would unmount the tree with a hooks error.
  const domain = useRenderedDomain(shell.status);
  const sidebars = useSidebarContributions();
  const activeSidebar = useActiveSidebarId();
  if (!open) return null;
  const palettes = palettesOffered(shell);
  const viewer = shell.viewerMode;
  const navItems = viewer ? ['FIT', 'ZOOMIN', 'ZOOMOUT'] : NAV_ITEMS;
  return (
    <div
      id="navrail"
      className="navrail"
      role="toolbar"
      aria-orientation="vertical"
      aria-label={t('shell.nav')}
      onKeyDown={moveRailFocus}
    >
      {navItems.map(id => {
        const command = commandById(id)!;
        const enabled = shell.canCommand(id);
        const label = t(command.labelKey);
        const reason = enabled
          ? null
          : t(unavailableReasonKey(id, { status: shell.status, pending: shell.pending, domain }), { command: label });
        return (
          <button
            key={id}
            type="button"
            className="navrail__button"
            disabled={!enabled}
            title={reason ?? label}
            aria-label={label}
            onClick={() => shell.runCommand(id)}
          >
            <Icon name={command.icon as IconName} size={18} />
          </button>
        );
      })}
      {!viewer ? sidebars.map(sidebar => {
        const label = t(sidebar.labelKey);
        const open = activeSidebar === sidebar.id;
        return (
          <button
            key={sidebar.id}
            type="button"
            className={['navrail__button', open ? 'is-on' : ''].filter(Boolean).join(' ')}
            aria-label={label}
            title={label}
            aria-pressed={open}
            onClick={() => toggleSidebar(sidebar.id)}
          >
            <Icon name={sidebar.icon as IconName} size={18} />
          </button>
        );
      }) : null}
      {palettes ? (
        <>
          <div className="navrail__rule" aria-hidden="true" />
          {viewer ? (
            <button
              type="button"
              className={['navrail__button', shell.propertiesOpen ? 'is-on' : ''].filter(Boolean).join(' ')}
              aria-pressed={Boolean(shell.propertiesOpen)}
              title={t('properties.panel')}
              aria-label={t('properties.panel')}
              onClick={() => shell.setPropertiesOpen(!shell.propertiesOpen)}
            >
              <Icon name="properties" size={18} />
            </button>
          ) : (
            <>
              <button
                type="button"
                className={['navrail__button', shell.layersOpen ? 'is-on' : ''].filter(Boolean).join(' ')}
                aria-pressed={Boolean(shell.layersOpen)}
                title={t('layers.panel')}
                aria-label={t('layers.panel')}
                onClick={() => shell.toggleLayers()}
              >
                <Icon name="layers" size={18} />
              </button>
              <button
                type="button"
                className={['navrail__button', shell.fileInfoOpen ? 'is-on' : ''].filter(Boolean).join(' ')}
                aria-pressed={Boolean(shell.fileInfoOpen)}
                title={t('fileinfo.title')}
                aria-label={t('fileinfo.title')}
                onClick={() => shell.setFileInfoOpen(!shell.fileInfoOpen)}
              >
                <Icon name="info" size={18} />
              </button>
              <button
                type="button"
                className={['navrail__button', shell.diagnosticsOpen ? 'is-on' : ''].filter(Boolean).join(' ')}
                aria-pressed={Boolean(shell.diagnosticsOpen)}
                title={t('diagnostics.title')}
                aria-label={t('diagnostics.title')}
                onClick={() => shell.setDiagnosticsOpen(!shell.diagnosticsOpen)}
              >
                <Icon name="diagnostics" size={18} />
              </button>
              <button
                type="button"
                className={['navrail__button', shell.referencesOpen ? 'is-on' : ''].filter(Boolean).join(' ')}
                aria-pressed={Boolean(shell.referencesOpen)}
                title={t('resources.references')}
                aria-label={t('resources.references')}
                onClick={() => shell.setReferencesOpen(!shell.referencesOpen)}
              >
                <Icon name="reference" size={18} />
              </button>
            </>
          )}
        </>
      ) : null}
    </div>
  );
}
