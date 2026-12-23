// Display-only panel section inside a named tray window, split out of
// `ConceptCustomTrays.tsx`: the draggable panel header, collapse toggle,
// visibility close button and body slot. The tray window owns the open/drag/
// drop state, the keyboard menu and every store write; this view renders the
// props and callbacks it is handed and keeps only its local pointer-button
// guard.
import { useId, useRef } from 'react';
import type { DragEvent, KeyboardEvent, MouseEvent } from 'react';
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import type { TrayPanel } from '../ui/slots.ts';
import { Body } from '../ui/tray-body.tsx';
import type { ConceptTrayDropPosition } from './tray-layout.ts';

export interface CustomTrayPanelViewProps {
  readonly panel: TrayPanel;
  readonly open: boolean;
  readonly dragging: boolean;
  readonly dropPosition: ConceptTrayDropPosition | null;
  readonly onToggle: () => void;
  readonly onOpenMenu: (event: MouseEvent<HTMLElement>) => void;
  readonly onDragStart: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDragOver: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDrop: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDragEnd: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onMoveKey: (event: KeyboardEvent<HTMLElement>, id: string) => void;
  readonly onClose: () => void;
}

/** One panel section inside a named tray window. */
export function CustomTrayPanelView({
  panel,
  open,
  dragging,
  dropPosition,
  onToggle,
  onOpenMenu,
  onDragStart,
  onDragOver,
  onDrop,
  onDragEnd,
  onMoveKey,
  onClose,
}: CustomTrayPanelViewProps) {
  const { t } = useI18n();
  const bodyId = useId();
  const pointerButton = useRef<number | null>(null);
  const title = panel.title ?? t(panel.titleKey);
  const className = [
    'concept-tray__panel',
    'concept-tray__section',
    'concept-custom-tray__panel',
    dragging ? 'concept-traymanager__drag-source' : '',
    dropPosition === 'before' ? 'concept-traymanager__drop-before' : '',
    dropPosition === 'after' ? 'concept-traymanager__drop-after' : '',
  ].filter(Boolean).join(' ');
  function openPanelMenu(event: MouseEvent<HTMLElement>): void {
    event.preventDefault();
    event.stopPropagation();
    onOpenMenu(event);
  }
  function clearPointerButton(): void {
    pointerButton.current = null;
  }
  return (
    <section
      className={className}
      data-kind={panel.kind}
      data-open={open ? 'true' : undefined}
      data-dragging={dragging ? 'true' : undefined}
      data-drop={dropPosition ?? undefined}
      aria-label={title}
    >
      <div
        className="concept-tray__panel-head"
        tabIndex={-1}
        draggable
        title={t('concept.traywindow.panel_drag_hint')}
        onPointerDown={event => { pointerButton.current = event.button; }}
        onPointerUp={clearPointerButton}
        onPointerCancel={clearPointerButton}
        onContextMenu={openPanelMenu}
        onDragStart={event => {
          if (pointerButton.current !== null && pointerButton.current !== 0) {
            event.preventDefault();
            pointerButton.current = null;
            return;
          }
          onDragStart(event, panel.id);
        }}
        onDragOver={event => onDragOver(event, panel.id)}
        onDrop={event => onDrop(event, panel.id)}
        onDragEnd={event => onDragEnd(event, panel.id)}
        onKeyDown={event => onMoveKey(event, panel.id)}
      >
        <button
          type="button"
          className="concept-tray__toggle"
          aria-expanded={open}
          aria-controls={bodyId}
          aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
          title={t('concept.traywindow.panel_drag_hint')}
          onClick={onToggle}
        >
          <Icon name={open ? 'chevronDown' : 'chevronRight'} size={12} />
          <span className="concept-tray__panel-title">{title}</span>
        </button>
        <button
          type="button"
          className="concept-tray__panel-close"
          aria-label={t('concept.tray.close_panel', { name: title })}
          title={t('concept.tray.close_panel', { name: title })}
          onClick={onClose}
        >
          <Icon name="close" size={11} />
        </button>
      </div>
      {open ? (
        <div id={bodyId} className="concept-tray__body" role="region" aria-label={title}>
          <Body panel={panel} />
        </div>
      ) : null}
    </section>
  );
}
