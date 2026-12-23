// One panel section of the concept default tray, split out of `ConceptTray.tsx`.
//
// Display-only: it draws the panel header (collapse toggle, right-click and
// keyboard menu wiring, drag handles, close control) and the expanded body
// container from explicit props. The tray body still owns every state value,
// the menu and drag/drop dispatch and the panel visibility store.
import { useId } from 'react';
import type { DragEvent, KeyboardEvent, MouseEvent } from 'react';
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import type { TrayPanel } from '../ui/slots.ts';
import { Body } from '../ui/tray-body.tsx';
import type { ConceptTrayDropPosition } from './tray-layout.ts';

interface ConceptTrayPanelProps {
  readonly panel: TrayPanel;
  readonly open: boolean;
  readonly register: (id: string, node: HTMLElement | null) => void;
  readonly onToggle: (id: string) => void;
  readonly onOpenMenu: (event: MouseEvent<HTMLElement>) => void;
  readonly onClosePanel: (id: string) => void;
  readonly draggable: boolean;
  readonly dragging: boolean;
  readonly dropPosition: ConceptTrayDropPosition | null;
  readonly onDragStart: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDragOver: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDrop: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDragEnd: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDrag: (event: DragEvent<HTMLElement>) => void;
  readonly onMoveKey: (event: KeyboardEvent<HTMLElement>, id: string) => void;
}

/** One collapsed-by-default panel section of the default tray. */
export function ConceptTrayPanel({
  panel,
  open,
  register,
  onToggle,
  onOpenMenu,
  onClosePanel,
  draggable,
  dragging,
  dropPosition,
  onDragStart,
  onDragOver,
  onDrop,
  onDragEnd,
  onDrag,
  onMoveKey,
}: ConceptTrayPanelProps) {
  const { t } = useI18n();
  const bodyId = useId();
  const title = panel.title ?? t(panel.titleKey);
  const className = [
    'concept-tray__panel',
    'concept-tray__section',
    dragging ? 'concept-traymanager__drag-source' : '',
    dropPosition === 'before' ? 'concept-traymanager__drop-before' : '',
    dropPosition === 'after' ? 'concept-traymanager__drop-after' : '',
  ].filter(Boolean).join(' ');
  return (
    <section
      ref={node => register(panel.id, node)}
      className={className}
      data-kind={panel.kind}
      data-open={open ? 'true' : undefined}
      data-dragging={dragging ? 'true' : undefined}
      data-drop={dropPosition ?? undefined}
      aria-label={title}
    >
      <div className="concept-tray__panel-head" onContextMenu={onOpenMenu}
        tabIndex={-1}
        draggable={draggable}
        onDragStart={event => onDragStart(event, panel.id)}
        onDragOver={event => onDragOver(event, panel.id)}
        onDrop={event => onDrop(event, panel.id)}
        onDragEnd={event => onDragEnd(event, panel.id)}
        onDrag={onDrag}
        onKeyDown={event => onMoveKey(event, panel.id)}
      >
        <button
          type="button"
          className="concept-tray__toggle"
          aria-expanded={open}
          aria-controls={bodyId}
          aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
          title={t('concept.tray.drag_hint')}
          onClick={() => onToggle(panel.id)}
          onKeyDown={event => onMoveKey(event, panel.id)}
        >
          <Icon name={open ? 'chevronDown' : 'chevronRight'} size={12} />
          <span className="concept-tray__panel-title">{title}</span>
        </button>
        <button
          type="button"
          className="concept-tray__panel-close"
          aria-label={t('concept.tray.close_panel', { name: title })}
          title={t('concept.tray.close_panel', { name: title })}
          onClick={() => onClosePanel(panel.id)}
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
