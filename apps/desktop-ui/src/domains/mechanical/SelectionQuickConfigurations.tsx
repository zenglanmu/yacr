// The selection context toolbar's Quick Configurations control.
//
// It is a read-only view of the host's existing `cad_param_list` answer plus a
// launcher for the existing `-PARAMETERS CONFIG <name>` line: the rows, their
// order and the active check come from the host, and picking one calls the
// shared `shell.runCommand` path. There is no second command, IPC channel,
// storage key, local active mirror or optimistic "switched" state here.
//
// Reads follow the live document and command log: once when the control
// appears, again when the document label changes and again when the host's
// command log grows (never on a timer). A document without a label clears the
// rows; a failed read clears them and shows the host's reason, so the control
// reports unavailability instead of fabricating a list or a success. Late
// answers from an older document are discarded.
//
// The control honors the `Show quick configurations` persisted preference from
// the shared context toolbar store: while it is false the component renders no
// button or menu and the data effect issues no host read. Hooks still run in a
// stable order before the early return. Hiding only this control leaves the
// rest of the selection toolbar untouched.
//
// The menu uses the shared context-menu surface classes and placement helper.
// Configuration names are literal host data, so they render directly instead of
// going through the translation catalog — a configuration literally named like
// a catalog key must still read as that name. Each row asks the shared
// `shell.canCommand` about its real activation line, and a disabled row never
// dispatches.
import { useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { placeContextMenu } from '../../commands/context-menu.ts';
import { PARAM_LIST_COMMAND, parseParamListAnswer } from '../../params/params.ts';
import type { ParamConfigRow } from '../../params/params.ts';
import {
  QUICK_CONFIGURATIONS_LABEL_KEY,
  quickConfigurationCommandFor,
  quickConfigurationItems,
  quickConfigurationsAvailable,
} from './selection-quick-configurations.ts';
import {
  contextToolbarSnapshot,
  subscribeContextToolbar,
} from './context-toolbar-store.ts';
import './mechanical-selection-quick-configurations.css';

interface MenuAnchor {
  readonly x: number;
  readonly y: number;
}

interface PlacedMenu {
  readonly left: number;
  readonly top: number;
}

export function SelectionQuickConfigurations() {
  const { t } = useI18n();
  const shell = useShell();
  const { showQuickConfigurations } = useSyncExternalStore(
    subscribeContextToolbar,
    contextToolbarSnapshot,
    contextToolbarSnapshot,
  );
  const documentLabel = shell.status?.documentLabel ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [configs, setConfigs] = useState<readonly ParamConfigRow[]>([]);
  const [active, setActive] = useState<string | null>(null);
  const [error, setError] = useState('');
  const [anchor, setAnchor] = useState<MenuAnchor | null>(null);
  const [placed, setPlaced] = useState<PlacedMenu | null>(null);
  const rootRef = useRef<HTMLSpanElement | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (!showQuickConfigurations) {
      setConfigs([]);
      setActive(null);
      setError('');
      setAnchor(null);
      setPlaced(null);
      return undefined;
    }
    if (documentLabel === null) {
      setConfigs([]);
      setActive(null);
      setError('');
      setAnchor(null);
      setPlaced(null);
      return undefined;
    }
    let live = true;
    invoke(PARAM_LIST_COMMAND)
      .then(answer => {
        if (!live) return;
        const parsed = parseParamListAnswer(answer);
        setConfigs(parsed.configurations);
        setActive(parsed.active);
        setError('');
      })
      .catch((reason: unknown) => {
        if (!live) return;
        setConfigs([]);
        setActive(null);
        setError(reason instanceof Error ? reason.message : String(reason));
      });
    return () => { live = false; };
  }, [documentLabel, commandCount, showQuickConfigurations]);

  // A document switch must never leave a menu addressing the previous
  // document's list open. This runs unconditionally (the component is only
  // mounted by the active selection toolbar).
  useEffect(() => {
    setAnchor(null);
    setPlaced(null);
  }, [documentLabel]);

  const items = quickConfigurationItems(configs, active);
  const available = quickConfigurationsAvailable(configs, documentLabel, error);
  const label = t(QUICK_CONFIGURATIONS_LABEL_KEY);

  useLayoutEffect(() => {
    if (anchor === null) {
      setPlaced(null);
      return;
    }
    if (typeof window === 'undefined') return;
    const node = menuRef.current;
    if (!node) return;
    const rect = node.getBoundingClientRect();
    setPlaced(placeContextMenu({
      anchor,
      size: { width: rect.width, height: rect.height },
      viewport: { width: window.innerWidth, height: window.innerHeight },
    }));
  }, [anchor, configs, active, t]);

  useEffect(() => {
    if (anchor === null) return undefined;
    if (typeof document === 'undefined' || typeof window === 'undefined') return undefined;
    const dismissOutside = (event: PointerEvent) => {
      const target = event.target;
      const root = rootRef.current;
      const menu = menuRef.current;
      if (target instanceof Node
        && ((root !== null && root.contains(target)) || (menu !== null && menu.contains(target)))) {
        return;
      }
      setAnchor(null);
      setPlaced(null);
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      setAnchor(null);
      setPlaced(null);
    };
    document.addEventListener('pointerdown', dismissOutside, true);
    window.addEventListener('keydown', onKeyDown, true);
    return () => {
      document.removeEventListener('pointerdown', dismissOutside, true);
      window.removeEventListener('keydown', onKeyDown, true);
    };
  }, [anchor]);

  const closeMenu = () => {
    setAnchor(null);
    setPlaced(null);
  };

  // Every hook above runs before this bailout, so toggling the preference never
  // changes the hook order. While hidden this renders no button, error or menu
  // and the data effect above skips the host read.
  if (!showQuickConfigurations) return null;

  return (
    <span ref={rootRef} className="sw-breadcrumbs__quick-configurations">
      <button
        type="button"
        className="sw-breadcrumbs__tool"
        data-selection-quick-configurations=""
        title={error !== '' ? error : label}
        aria-label={error !== '' ? error : label}
        aria-haspopup="menu"
        aria-expanded={anchor !== null}
        disabled={!available}
        onClick={event => {
          if (!available) return;
          if (anchor !== null) {
            closeMenu();
            return;
          }
          const rect = event.currentTarget.getBoundingClientRect();
          setPlaced(null);
          setAnchor({ x: rect.left, y: rect.bottom });
        }}
      >
        <Icon name="settings" size={16} />
      </button>
      {error !== '' ? (
        <span className="sw-breadcrumbs__quick-configurations-error" role="alert" title={error}>
          {error}
        </span>
      ) : null}
      {anchor !== null && typeof document !== 'undefined' ? createPortal(
        <div
          ref={menuRef}
          className={`context-menu${placed === null ? ' is-unplaced' : ''}`}
          role="menu"
          aria-label={label}
          style={{ left: `${placed?.left ?? 0}px`, top: `${placed?.top ?? 0}px` }}
          data-selection-quick-configurations-menu=""
          data-context-menu-child=""
        >
          {items.map(item => {
            const enabled = shell.canCommand(item.command);
            return (
              <button
                key={item.id}
                type="button"
                role="menuitemcheckbox"
                aria-checked={item.active}
                aria-disabled={enabled ? undefined : 'true'}
                className="context-menu__item"
                data-quick-configuration={item.name}
                onClick={() => {
                  if (!enabled) return;
                  const command = quickConfigurationCommandFor(item.id, configs, active);
                  closeMenu();
                  if (command !== null) shell.runCommand(command);
                }}
              >
                <span className="context-menu__check" aria-hidden="true">{item.active ? '✓' : ''}</span>
                <span className="context-menu__label">{item.name}</span>
              </button>
            );
          })}
        </div>,
        document.body,
      ) : null}
    </span>
  );
}
