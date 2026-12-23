// The concept default tray's panel list, split out of `ConceptTray.tsx`.
//
// Display-only: it draws the `.concept-tray__panels` container and wires each
// visible panel section to the collapse, menu, close, drag/drop and keyboard
// callbacks it receives. The tray body still owns the visible panel selection,
// the open set, the drop target and every store/drag dispatch.
import type { DragEvent, KeyboardEvent, MouseEvent } from 'react';
import type { TrayPanel } from '../ui/slots.ts';
import { ConceptTrayPanel } from './ConceptTrayPanel.tsx';
import type { ConceptTrayDropPosition } from './tray-layout.ts';

export interface DefaultTrayPanelListProps {
  readonly panels: readonly TrayPanel[];
  readonly openIds: readonly string[];
  readonly order: readonly string[];
  readonly dragId: string | null;
  readonly dropTarget: { readonly id: string; readonly position: ConceptTrayDropPosition } | null;
  readonly register: (id: string, node: HTMLElement | null) => void;
  readonly onToggle: (id: string) => void;
  readonly onOpenMenu: (event: MouseEvent<HTMLElement>) => void;
  readonly onClosePanel: (id: string) => void;
  readonly onDragStart: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDragOver: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDrop: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDragEnd: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDrag: (event: DragEvent<HTMLElement>) => void;
  readonly onMoveKey: (event: KeyboardEvent<HTMLElement>, id: string) => void;
  readonly onListDragOver: (event: DragEvent<HTMLDivElement>) => void;
  readonly onListDrop: (event: DragEvent<HTMLDivElement>) => void;
}

/** The visible panel sections of the default tray in session order. */
export function DefaultTrayPanelList({
  panels,
  openIds,
  order,
  dragId,
  dropTarget,
  register,
  onToggle,
  onOpenMenu,
  onClosePanel,
  onDragStart,
  onDragOver,
  onDrop,
  onDragEnd,
  onDrag,
  onMoveKey,
  onListDragOver,
  onListDrop,
}: DefaultTrayPanelListProps) {
  return (
    <div
      className="concept-tray__panels"
      onDragOver={onListDragOver}
      onDrop={onListDrop}
    >
      {panels.map(panel => (
        <ConceptTrayPanel
          key={panel.id}
          panel={panel}
          open={openIds.includes(panel.id)}
          register={register}
          onToggle={onToggle}
          onOpenMenu={onOpenMenu}
          onClosePanel={onClosePanel}
          draggable={order.includes(panel.id)}
          dragging={dragId === panel.id}
          dropPosition={dropTarget !== null && dropTarget.id === panel.id && dragId !== panel.id
            ? dropTarget.position
            : null}
          onDragStart={onDragStart}
          onDragOver={onDragOver}
          onDrop={onDrop}
          onDragEnd={onDragEnd}
          onDrag={onDrag}
          onMoveKey={onMoveKey}
        />
      ))}
    </div>
  );
}
