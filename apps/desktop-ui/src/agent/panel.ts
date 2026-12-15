// The AI sidebar's open/closed flag: a tiny external store so the title bar's
// toggle and the workspace's sidebar read one value without adding a second
// global shell field. Session-only, exactly like the other chrome-local panels.

import { useSyncExternalStore } from 'react';

let open = false;
const listeners = new Set<() => void>();

function emit(): void {
  for (const listener of [...listeners]) listener();
}

export function agentPanelOpen(): boolean {
  return open;
}

export function setAgentPanelOpen(next: boolean): void {
  if (open === next) return;
  open = next;
  emit();
}

export function toggleAgentPanel(): void {
  setAgentPanelOpen(!open);
}

export function subscribeAgentPanel(listener: () => void): () => void {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

/** React subscription for the sidebar open flag. */
export function useAgentPanelOpen(): boolean {
  return useSyncExternalStore(subscribeAgentPanel, agentPanelOpen, agentPanelOpen);
}
