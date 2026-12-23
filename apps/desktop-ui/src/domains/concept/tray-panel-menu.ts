// Pure helpers for the Concept Default Tray panel header keyboard menu.
//
// Shift+F10 and the dedicated ContextMenu key on a focused panel header or its
// collapse toggle open the same panel visibility menu as a right-click, anchored
// at that header/toggle's real painted box. The module carries no React, DOM or
// host dependency so the Node contract tests can drive the exact key mapping and
// anchor math without a renderer.

/** One panel header keyboard gesture that opens the panel visibility menu. */
export type TrayPanelMenuKey = 'shift-f10' | 'context-menu';

/** The modifier state of a panel header key event. */
export interface TrayPanelMenuKeyModifiers {
  readonly ctrl: boolean;
  readonly alt: boolean;
  readonly meta: boolean;
  readonly shift: boolean;
}

/** What is already open when a panel header menu key arrives. */
export interface TrayPanelMenuKeyGuards {
  readonly menuOpen: boolean;
}

/**
 * Map a panel header/toggle keystroke to the panel visibility menu gesture,
 * or `null`.
 *
 * Shift+F10 (never with Ctrl/Alt/Meta) and the dedicated ContextMenu key
 * (with no modifier at all) open the same panel list a right-click opens.
 * IME composition, an already open panel menu, plain F10 and every other key
 * return `null`, so the caller leaves them to their existing owners.
 */
export function trayPanelMenuKey(
  key: string,
  composing: boolean,
  modifiers: TrayPanelMenuKeyModifiers,
  guards: TrayPanelMenuKeyGuards,
): TrayPanelMenuKey | null {
  if (composing || guards.menuOpen) return null;
  if (modifiers.ctrl || modifiers.alt || modifiers.meta) return null;
  if (key === 'ContextMenu') return modifiers.shift ? null : 'context-menu';
  if (key !== 'F10' || !modifiers.shift) return null;
  return 'shift-f10';
}

/**
 * Whether a recognized panel header gesture may open its menu. The caller
 * consumes the gesture before this gate, so a repeated Shift+F10 or
 * ContextMenu while the menu is already open never stacks a second menu.
 */
export function trayPanelMenuAllowed(guards: TrayPanelMenuKeyGuards): boolean {
  return !guards.menuOpen;
}

/** The panel header/toggle box that anchors a keyboard-opened menu. */
export interface TrayPanelMenuAnchorRect {
  readonly left: number;
  readonly bottom: number;
}

/** The menu anchor point from the real painted panel header/toggle box. */
export function trayPanelMenuAnchor(
  rect: TrayPanelMenuAnchorRect,
): { readonly x: number; readonly y: number } {
  return { x: rect.left, y: rect.bottom };
}
