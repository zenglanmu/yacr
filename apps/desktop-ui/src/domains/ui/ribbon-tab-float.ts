// CommandManager float/dock menu row.
//
// The mechanical CommandManager's tab shortcut menu offers one state-driven
// row: when the band is docked it says "Float CommandManager" and floats it;
// when the band is floating it says "Dock CommandManager" and docks it. The
// row is an action (not a checkable state), carries no CAD command and touches
// no storage, DOM or IPC. While the CommandManager is locked the row keeps its
// label, glyph and shape but is disabled. Kept framework-free so the Node
// contract tests can import it directly.
import type { ContextMenuItem, ContextMenuSection } from '../../commands/context-menu.ts';
import type { IconName } from '../../icons.tsx';

/** Stable menu row id for the float/dock action. */
export const RIBBON_FLOAT_ITEM_ID = 'ribbon-float-commandmanager';

/** Catalog key shown while the band is docked (the action is to float). */
export const RIBBON_FLOAT_COMMANDMANAGER_KEY = 'ribbon.float_commandmanager';

/** Catalog key shown while the band is floating (the action is to dock). */
export const RIBBON_DOCK_COMMANDMANAGER_KEY = 'ribbon.dock_commandmanager';

/** The section the float row joins; the menu keeps its six existing sections. */
export const RIBBON_COMMANDMANAGER_SECTION_ID = 'ribbon-commandmanager';

/** One menu row of the CommandManager section; structural match for ContextMenuItem. */
export interface RibbonFloatItem {
  readonly id: string;
  readonly key: string;
  readonly command: null;
  readonly enabled: boolean;
  readonly checked: false;
  readonly icon: IconName;
}

/**
 * The single state-driven float/dock row. The label and glyph describe the
 * action that running the row performs: a docked band offers "Float" with the
 * move glyph, and a floating band offers "Dock" with the dock glyph.
 */
export function ribbonFloatItem(floating: boolean, locked = false): RibbonFloatItem {
  return {
    id: RIBBON_FLOAT_ITEM_ID,
    key: floating ? RIBBON_DOCK_COMMANDMANAGER_KEY : RIBBON_FLOAT_COMMANDMANAGER_KEY,
    command: null,
    enabled: !locked,
    checked: false,
    icon: floating ? 'dock' : 'move',
  };
}

/**
 * Append the float/dock row to the existing CommandManager section.
 *
 * The six existing menu sections and their row order stay exactly as they
 * were; only the CommandManager section gains one trailing row. The input
 * sections are not mutated, so a caller can keep the original model.
 */
export function withRibbonFloatItem(
  sections: readonly { readonly id: string; readonly items: readonly ContextMenuItem[] }[],
  floating: boolean,
  locked = false,
): ContextMenuSection[] {
  return sections.map(section => (
    section.id === RIBBON_COMMANDMANAGER_SECTION_ID
      ? { id: section.id, items: [...section.items, ribbonFloatItem(floating, locked)] }
      : { id: section.id, items: [...section.items] }
  ));
}
