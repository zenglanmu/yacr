// Model / layout tabs, left-aligned at the lower edge of the drawing area.
//
// The list is the host's own `cad_status.layouts` plus the always-present model
// space (`layout/layout-tabs.ts` is the single projection). A layout this build
// cannot draw stays visible but disabled, and its title says so with the
// catalog's `unsupported` marker plus the host's stable reason code — never an
// invented sentence. A click on a supported tab is one `cad_command`
// (`SPACE #<id>`, or `SPACE MODEL` back to model space) through the shared
// command funnel; it is queue admission, not a claimed switch, so the active
// state still comes from `activeSpace`.
import React, { useEffect, useRef, useState } from 'react';
import { Icon } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { ContextMenu } from './ContextMenu.tsx';
import {
  LAYOUT_MENU_IDS,
  LAYOUT_SWITCH_PREFIX,
  layoutDeleteConfirmMenu,
  layoutHamburgerMenu,
  layoutPublishPreselection,
  layoutSwitchItemId,
  layoutTabMenu,
} from '../layout/layout-menu.ts';
import type { ContextMenuItem } from '../commands/context-menu.ts';
import { openPageSetup, openPublish } from '../chrome/surfaces.ts';
import { useI18n, useShell } from '../context.ts';
import { layoutCopyCommand, layoutDeleteCommand, layoutNewCommand, layoutRenameCommand, layoutTabsView, layoutUnsupportedTitle } from '../layout/layout-tabs.ts';
import type { LayoutTabView } from '../layout/layout-tabs.ts';
import type { Translator } from '../i18n.ts';

function tabLabel(t: Translator, tab: LayoutTabView): string {
  if (tab.id === null) return t('layout.tab.model');
  const name = tab.name?.trim() ?? '';
  return name.length > 0 ? name : t('layout.tab.unnamed');
}

type LayoutMenuState =
  | {
    readonly kind: 'tab';
    readonly tab: LayoutTabView;
    readonly x: number;
    readonly y: number;
    readonly phase: 'main' | 'confirmDelete';
  }
  | {
    readonly kind: 'hamburger';
    readonly x: number;
    readonly y: number;
  };

export function LayoutTabs() {
  const { t } = useI18n();
  const shell = useShell();
  const tabs = layoutTabsView(shell.status);
  const [creating, setCreating] = useState(false);
  const [draft, setDraft] = useState('');
  const [menu, setMenu] = useState<LayoutMenuState | null>(null);
  const [renaming, setRenaming] = useState<{ readonly id: number; readonly draft: string } | null>(null);
  const [copying, setCopying] = useState<{ readonly id: number; readonly draft: string } | null>(null);
  const addRef = useRef<HTMLButtonElement | null>(null);
  const inputRef = useRef<HTMLInputElement | null>(null);
  const renameRef = useRef<HTMLInputElement | null>(null);
  const copyRef = useRef<HTMLInputElement | null>(null);
  // "Activate Previous Layout" is local chrome state: the host owns the active
  // space (`activeSpace`), so the strip remembers the tab that was active
  // before the current one and swaps that memory on every real switch.
  const activeTab = tabs.find(tab => tab.active) ?? null;
  const activeTabKey = activeTab === null ? null : layoutSwitchItemId(activeTab);
  const activeTabKeyRef = useRef<string | null>(activeTabKey);
  const [previousKey, setPreviousKey] = useState<string | null>(null);
  useEffect(() => {
    if (activeTabKeyRef.current === activeTabKey) return;
    const prior = activeTabKeyRef.current;
    activeTabKeyRef.current = activeTabKey;
    if (prior !== null) setPreviousKey(prior);
  }, [activeTabKey]);
  useEffect(() => {
    if (creating) inputRef.current?.focus?.({ preventScroll: true });
  }, [creating]);
  useEffect(() => {
    if (renaming) {
      renameRef.current?.focus?.({ preventScroll: true });
      renameRef.current?.select?.();
    }
  }, [renaming]);
  useEffect(() => {
    if (copying) {
      copyRef.current?.focus?.({ preventScroll: true });
      copyRef.current?.select?.();
    }
  }, [copying]);
  if (shell.viewerMode) return null;
  const canCreate = shell.canCommand('LAYOUT NEW Layout1');
  const previousTab = previousKey === null
    ? null
    : tabs.find(tab => layoutSwitchItemId(tab) === previousKey) ?? null;
  function cancelCreate() {
    setCreating(false);
    setDraft('');
    addRef.current?.focus?.({ preventScroll: true });
  }
  function submitCreate(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const line = layoutNewCommand(draft);
    if (line === null) return;
    setCreating(false);
    setDraft('');
    void shell.submitCommand(line);
    addRef.current?.focus?.({ preventScroll: true });
  }
  function submitRename(event: React.FormEvent<HTMLFormElement>, tab: LayoutTabView) {
    event.preventDefault();
    if (!renaming || renaming.id !== tab.id) return;
    const line = layoutRenameCommand(tab.name ?? '', renaming.draft);
    if (line === null) {
      if ((tab.name ?? '').trim().toLowerCase() === renaming.draft.trim().toLowerCase()) setRenaming(null);
      return;
    }
    setRenaming(null);
    void shell.submitCommand(line);
  }
  function submitCopy(event: React.FormEvent<HTMLFormElement>, tab: LayoutTabView) {
    event.preventDefault();
    if (!copying || copying.id !== tab.id) return;
    const line = layoutCopyCommand(tab.name ?? '', copying.draft);
    if (line === null) return;
    setCopying(null);
    void shell.submitCommand(line);
  }
  function openHamburger(event: React.MouseEvent<HTMLElement>): void {
    event.preventDefault();
    const rect = event.currentTarget.getBoundingClientRect();
    setMenu({ kind: 'hamburger', x: rect.left, y: rect.top });
  }
  function runMenu(item: ContextMenuItem): void {
    const current = menu;
    if (!current) return;
    if (current.kind === 'tab' && current.phase === 'confirmDelete') {
      setMenu(null);
      if (item.id === LAYOUT_MENU_IDS.deleteYes) {
        const line = layoutDeleteCommand(current.tab.name ?? '');
        if (line !== null) void shell.submitCommand(line);
      }
      return;
    }
    // The bottom layout list is real data in both menus: a row dispatches the
    // tab's own switch line (`MODEL` / `SPACE #<id>`) through the same funnel
    // as clicking the tab itself.
    if (item.id.startsWith(LAYOUT_SWITCH_PREFIX)) {
      setMenu(null);
      if (item.command !== null) shell.runCommand(item.command);
      return;
    }
    switch (item.id) {
      case LAYOUT_MENU_IDS.activate:
        setMenu(null);
        if (current.kind === 'tab' && current.tab.command !== null) {
          shell.runCommand(current.tab.command);
        }
        break;
      case LAYOUT_MENU_IDS.rename:
        setMenu(null);
        if (current.kind === 'tab' && current.tab.id !== null) {
          setCopying(null);
          setRenaming({ id: current.tab.id, draft: current.tab.name ?? '' });
        }
        break;
      case LAYOUT_MENU_IDS.copy:
        setMenu(null);
        if (current.kind === 'tab' && current.tab.id !== null) {
          setRenaming(null);
          setCopying({ id: current.tab.id, draft: '' });
        }
        break;
      case LAYOUT_MENU_IDS.delete:
        if (current.kind === 'tab') setMenu({ ...current, phase: 'confirmDelete' });
        break;
      case LAYOUT_MENU_IDS.activateModelTab:
      case LAYOUT_MENU_IDS.activatePrevious:
        setMenu(null);
        if (item.command !== null) shell.runCommand(item.command);
        break;
      case LAYOUT_MENU_IDS.pageSetupManager:
        setMenu(null);
        // Same surface the bare PAGESETUP selector opens, so the menu entry
        // and the typed word reach the one Page Setup Manager.
        openPageSetup();
        break;
      case LAYOUT_MENU_IDS.create:
        setMenu(null);
        setDraft('');
        setCreating(true);
        break;
      case LAYOUT_MENU_IDS.plot:
        setMenu(null);
        shell.runCommand('PLOT');
        break;
      case LAYOUT_MENU_IDS.export:
        setMenu(null);
        shell.runCommand('EXPORT');
        break;
      case LAYOUT_MENU_IDS.publishSelected:
        setMenu(null);
        // The right-clicked tab (or the active tab from the hamburger) is the
        // layout the Publish Sheets dialog preselects; confirming there submits
        // the existing `PUBLISH PDF <path> [layout...]` line.
        openPublish(layoutPublishPreselection(current.kind === 'tab' ? current.tab : activeTab));
        break;
      default:
        setMenu(null);
        break;
    }
  }
  const menuModel = menu === null
    ? null
    : menu.kind === 'hamburger'
      ? layoutHamburgerMenu(tabs, canCreate)
      : menu.phase === 'confirmDelete'
        ? layoutDeleteConfirmMenu()
        : layoutTabMenu(menu.tab, canCreate, {
          plot: shell.canCommand('PLOT'),
          export: shell.canCommand('EXPORT'),
          tabs,
          previous: previousTab,
        });
  return (
    <div className="region region--layouttabs layouttabs app-region" aria-label={t('layout.panel')}>
      <IconButton
        className="layouttabs__menu"
        icon="menu"
        size="xs"
        iconSize={13}
        label={t('layout.menu.label')}
        title={t('layout.menu.label')}
        aria-haspopup="menu"
        aria-expanded={menu?.kind === 'hamburger'}
        onClick={openHamburger}
      />
      <div className="layouttabs__list" role="tablist" aria-label={t('layout.panel')}>
        {tabs.map(tab => {
          const label = tabLabel(t, tab);
          const command = tab.command;
          const unavailable = command !== null && !shell.canCommand(command);
          const disabled = !tab.supported || unavailable;
          const title = !tab.supported
            ? layoutUnsupportedTitle(t, tab)
            : unavailable
              ? t('command.unsupported', { command: 'SPACE' })
              : undefined;
          if (copying !== null && tab.id !== null && copying.id === tab.id) {
            return (
              <form
                key={`layout-${tab.id}`}
                className="layout-tab is-editing"
                onSubmit={event => submitCopy(event, tab)}
              >
                <input
                  ref={copyRef}
                  className="layout-tab__input"
                  type="text"
                  value={copying.draft}
                  aria-label={t('layout.copy_name')}
                  placeholder={t('layout.new_placeholder')}
                  autoComplete="off"
                  spellCheck={false}
                  onChange={event => setCopying({ id: tab.id as number, draft: event.target.value })}
                  onKeyDown={event => {
                    if (event.key === 'Escape') {
                      event.preventDefault();
                      event.stopPropagation();
                      setCopying(null);
                    }
                  }}
                  onBlur={event => {
                    if (event.currentTarget.contains(event.relatedTarget as Node | null)) return;
                    setCopying(null);
                  }}
                />
              </form>
            );
          }
          if (renaming !== null && tab.id !== null && renaming.id === tab.id) {
            return (
              <form
                key={`layout-${tab.id}`}
                className="layout-tab is-editing"
                onSubmit={event => submitRename(event, tab)}
              >
                <input
                  ref={renameRef}
                  className="layout-tab__input"
                  type="text"
                  value={renaming.draft}
                  aria-label={t('layout.rename')}
                  autoComplete="off"
                  spellCheck={false}
                  onChange={event => setRenaming({ id: tab.id as number, draft: event.target.value })}
                  onKeyDown={event => {
                    if (event.key === 'Escape') {
                      event.preventDefault();
                      event.stopPropagation();
                      setRenaming(null);
                    }
                  }}
                  onBlur={event => {
                    if (event.currentTarget.contains(event.relatedTarget as Node | null)) return;
                    setRenaming(null);
                  }}
                />
              </form>
            );
          }
          return (
            <button
              key={tab.id === null ? 'model' : `layout-${tab.id}`}
              type="button"
              role="tab"
              aria-selected={tab.active}
              disabled={disabled}
              title={title}
              className={[
                'layout-tab',
                tab.active ? 'is-active' : '',
                tab.supported ? '' : 'is-unsupported',
                disabled ? 'is-disabled' : '',
              ].filter(Boolean).join(' ')}
              onClick={command === null ? undefined : () => shell.runCommand(command)}
              onContextMenu={event => {
                event.preventDefault();
                setRenaming(null);
                setCopying(null);
                setMenu({ kind: 'tab', tab, x: event.clientX, y: event.clientY, phase: 'main' });
              }}
            >
              {tab.id === null ? null : <Icon name="layers" size={13} />}
              <span className="layout-tab__label">{label}</span>
              {tab.supported || tab.reasonCode === null ? null : (
                <span className="layout-tab__reason">{tab.reasonCode}</span>
              )}
            </button>
          );
        })}
      </div>
      {creating ? (
        <form className="layouttabs__new" onSubmit={submitCreate}>
          <input
            ref={inputRef}
            className="layout-tab__input"
            type="text"
            value={draft}
            aria-label={t('layout.new')}
            placeholder={t('layout.new_placeholder')}
            autoComplete="off"
            spellCheck={false}
            onChange={event => setDraft(event.target.value)}
            onKeyDown={event => {
              if (event.key === 'Escape') {
                event.preventDefault();
                event.stopPropagation();
                cancelCreate();
              }
            }}
            onBlur={event => {
              if (event.currentTarget.contains(event.relatedTarget as Node | null)) return;
              cancelCreate();
            }}
          />
        </form>
      ) : (
        <IconButton
          ref={addRef}
          icon="plus"
          size="xs"
          className="layout-tab-add"
          label={t('layout.new')}
          title={canCreate ? t('layout.new') : t('command.unsupported', { command: 'LAYOUT' })}
          disabled={!canCreate}
          onClick={() => { setDraft(''); setCreating(true); }}
        />
      )}
      {menu && menuModel ? (
        <ContextMenu
          menu={menuModel}
          anchor={{ x: menu.x, y: menu.y }}
          onRun={runMenu}
          onDismiss={() => setMenu(null)}
        />
      ) : null}
    </div>
  );
}
