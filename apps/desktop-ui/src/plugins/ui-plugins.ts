// Bundled UI-plugin host: load `plugins/ai-agent.js` and keep its sidebar
// contribution in one external store.
//
// Mirroring the vendor decoder plugin (ADR 0030), a UI plugin is a separately
// built ES module copied from `public/plugins/`. It registers on a stable global
// with ABI v1 and calls `activate(host)`; the host only accepts declarative
// sidebar contributions (`id`, label key, icon, React component) and never
// imports plugin source. A failed load is surfaced as a diagnostic notice, not
// an empty sidebar that looks configured.
//
// The plugin receives the routed `invoke` and the plugin config commands
// (`cad_plugin_config_read`/`write`) through its host prop. Model configuration
// lives in `<config-dir>/plugins/<id>/config.json`, never in this bundle.

import { useSyncExternalStore } from 'react';
import type { ComponentType } from 'react';
import { invoke as hostInvoke } from '../host/invoke.ts';
import type { Invoke } from '../host/invoke.ts';
import type { Translator } from '../i18n.ts';
import { runSql } from '../sql/client.ts';
import type { SqlParameters, SqlResponse } from '../sql/client.ts';
import { showPluginNotice } from './host.ts';
import { exposeHostReactForPlugins } from './shared-react.ts';

export const AI_AGENT_PLUGIN_ID = 'ai-agent';
export const AI_AGENT_PLUGIN_GLOBAL = '__YACR_UI_PLUGIN_AI_AGENT__';
export const AI_AGENT_PLUGIN_SCRIPT = 'plugins/ai-agent.js';
export const AI_AGENT_PLUGIN_STYLE = 'plugins/ai-agent.css';
export const UI_PLUGIN_ABI_VERSION = 1;

const PLUGIN_ID_PATTERN = /^[a-z0-9][a-z0-9_-]{0,63}$/;

export interface PluginHostIconProps {
  readonly name: string;
  readonly size?: number;
  readonly className?: string;
  readonly title?: string;
}

export interface PluginConfigRead {
  readonly content: string | null;
}

export interface PluginConfigWrite {
  readonly bytes: number;
}

/** The host API prop passed to every sidebar plugin component. */
export interface PluginSidebarHost {
  readonly invoke: Invoke;
  readonly t: Translator;
  readonly domain: string;
  readonly domainLabel: string;
  readonly Icon: ComponentType<PluginHostIconProps>;
  readonly sql: (sql: string, params?: SqlParameters) => Promise<SqlResponse>;
  readonly closeSidebar: () => void;
  readonly config: {
    readonly read: () => Promise<PluginConfigRead>;
    readonly write: (content: string) => Promise<PluginConfigWrite>;
  };
}

/** One declared sidebar contribution from a UI plugin. */
export interface SidebarContribution {
  readonly id: string;
  readonly labelKey: string;
  readonly icon: string;
  readonly order: number;
  readonly component: ComponentType<{ readonly host: PluginSidebarHost }>;
}

/** Services available to a plugin at activation (before any sidebar mounts). */
export interface UiPluginActivationServices {
  readonly invoke: Invoke;
  readonly sql: (sql: string, params?: SqlParameters) => Promise<SqlResponse>;
}

/** The activation host passed by the loader to `module.activate`. */
export interface UiPluginActivationHost {
  registerSidebar(contribution: unknown): void;
  readonly invoke?: Invoke;
  readonly sql?: (sql: string, params?: SqlParameters) => Promise<SqlResponse>;
}

/** The module shape a bundled UI plugin registers on its global. */
export interface UiPluginModule {
  readonly abiVersion: number;
  readonly id: string;
  readonly name: string;
  readonly version: string;
  activate(host: UiPluginActivationHost): void | Promise<void>;
  deactivate?(): void | Promise<void>;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** Validate an untrusted sidebar contribution; malformed shapes are refused. */
export function validateSidebarContribution(value: unknown): SidebarContribution {
  if (!isRecord(value)) throw new Error('plugin.contract_invalid');
  const id = value['id'];
  const labelKey = value['labelKey'];
  const icon = value['icon'];
  const component = value['component'];
  const order = value['order'] ?? 100;
  if (typeof id !== 'string' || !PLUGIN_ID_PATTERN.test(id)) {
    throw new Error('plugin.contract_invalid: id');
  }
  if (typeof labelKey !== 'string' || labelKey.trim() === '') {
    throw new Error('plugin.contract_invalid: labelKey');
  }
  if (typeof icon !== 'string' || icon.trim() === '') {
    throw new Error('plugin.contract_invalid: icon');
  }
  if (typeof component !== 'function') {
    throw new Error('plugin.contract_invalid: component');
  }
  if (typeof order !== 'number' || !Number.isFinite(order)) {
    throw new Error('plugin.contract_invalid: order');
  }
  return {
    id,
    labelKey,
    icon,
    order,
    component: component as ComponentType<{ readonly host: PluginSidebarHost }>,
  };
}

/** Validate a UI plugin module global against the expected id and ABI. */
export function validateUiPluginModule(value: unknown, expectedId: string): UiPluginModule {
  if (!isRecord(value)) throw new Error('plugin.contract_invalid');
  if (value['abiVersion'] !== UI_PLUGIN_ABI_VERSION) {
    throw new Error(`plugin.abi_mismatch: ${String(value['abiVersion'] ?? 'missing')}`);
  }
  if (value['id'] !== expectedId) throw new Error('plugin.contract_invalid: id');
  if (typeof value['name'] !== 'string' || typeof value['version'] !== 'string') {
    throw new Error('plugin.contract_invalid: metadata');
  }
  if (typeof value['activate'] !== 'function') throw new Error('plugin.contract_invalid: activate');
  if (value['deactivate'] !== undefined && typeof value['deactivate'] !== 'function') {
    throw new Error('plugin.contract_invalid: deactivate');
  }
  return value as unknown as UiPluginModule;
}

/** Validate `cad_plugin_config_read`: `{ id, content: string | null }`. */
export function parsePluginConfigRead(value: unknown): PluginConfigRead {
  if (!isRecord(value) || !('content' in value)) {
    throw new Error('plugin.config_invalid: read');
  }
  const content = value['content'];
  if (content !== null && typeof content !== 'string') {
    throw new Error('plugin.config_invalid: read');
  }
  return { content };
}

/** Validate `cad_plugin_config_write`: `{ id, bytes }`. */
export function parsePluginConfigWrite(value: unknown): PluginConfigWrite {
  if (!isRecord(value) || typeof value['bytes'] !== 'number' || !Number.isInteger(value['bytes']) || value['bytes'] < 0) {
    throw new Error('plugin.config_invalid: write');
  }
  return { bytes: value['bytes'] };
}

let contributions: readonly SidebarContribution[] = Object.freeze([]);
let activeId: string | null = null;
const listeners = new Set<() => void>();
let loadPromise: Promise<void> | null = null;
let loadError: string | null = null;

function emit(): void {
  for (const listener of [...listeners]) listener();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

/** Register one plugin sidebar contribution (duplicate ids refuse). */
export function registerSidebarContribution(value: unknown): SidebarContribution {
  const contribution = validateSidebarContribution(value);
  if (contributions.some(entry => entry.id === contribution.id)) {
    throw new Error(`plugin.duplicate_id: ${contribution.id}`);
  }
  contributions = Object.freeze([...contributions, contribution].sort((left, right) =>
    left.order - right.order || left.id.localeCompare(right.id)));
  emit();
  return contribution;
}

export function sidebarContributions(): readonly SidebarContribution[] {
  return contributions;
}

export function activeSidebarId(): string | null {
  return activeId;
}

export function setSidebarOpen(id: string, open: boolean): void {
  const next = open && contributions.some(entry => entry.id === id) ? id : null;
  if (activeId === next) return;
  activeId = next;
  emit();
}

export function toggleSidebar(id: string): void {
  setSidebarOpen(id, activeId !== id);
}

export function closeSidebar(id: string): void {
  if (activeId === id) setSidebarOpen(id, false);
}

/** React subscription: all registered sidebar contributions. */
export function useSidebarContributions(): readonly SidebarContribution[] {
  return useSyncExternalStore(subscribe, sidebarContributions, sidebarContributions);
}

/** React subscription: the id of the open sidebar, if any. */
export function useActiveSidebarId(): string | null {
  return useSyncExternalStore(subscribe, activeSidebarId, activeSidebarId);
}

export interface BundledUiPluginDeps {
  readonly baseUri?: string;
  readonly document?: Document | null;
  readonly exposeReact?: () => void;
  readonly readGlobal?: (name: string) => unknown;
  readonly injectStyle?: (url: string) => void;
  readonly injectScript?: (url: string) => Promise<void>;
  readonly registerSidebar?: (value: unknown) => unknown;
  readonly services?: UiPluginActivationServices;
}

/** Inject one `<link rel="stylesheet">` once per document. */
function injectStylesheet(url: string, doc: Document | null): void {
  if (doc === null || doc.head === null) return;
  if (doc.head.querySelector(`link[data-yacr-plugin-style="${AI_AGENT_PLUGIN_ID}"]`) !== null) return;
  const link = doc.createElement('link');
  link.rel = 'stylesheet';
  link.href = url;
  link.setAttribute('data-yacr-plugin-style', AI_AGENT_PLUGIN_ID);
  doc.head.append(link);
}

/** Load one `<script type="module">` from the document root. */
function injectModuleScript(url: string, doc: Document | null): Promise<void> {
  if (doc === null) return Promise.reject(new Error('plugin.document_unavailable'));
  return new Promise<void>((resolve, reject) => {
    const script = doc.createElement('script');
    script.type = 'module';
    script.src = url;
    script.onload = () => resolve();
    script.onerror = () => reject(new Error('plugin.load_failed: ai-agent'));
    doc.head.append(script);
  });
}

/** Resolve the bundled plugin URL against the document base actually used by this load. */
function pluginUrl(relative: string, deps: BundledUiPluginDeps, doc: Document | null): string {
  const base = deps.baseUri ?? doc?.baseURI ?? 'tauri://localhost/';
  return new URL(relative, base).href;
}

/** Load, validate and activate the bundled `ai-agent` UI plugin once. */
export async function loadBundledUiPlugin(deps: BundledUiPluginDeps = {}): Promise<void> {
  const doc = deps.document === undefined ? (typeof document === 'undefined' ? null : document) : deps.document;
  const readGlobal = deps.readGlobal ?? ((name: string) => (globalThis as Record<string, unknown>)[name]);
  const register = deps.registerSidebar ?? registerSidebarContribution;
  const expose = deps.exposeReact ?? exposeHostReactForPlugins;
  const injectStyle = deps.injectStyle ?? ((url: string) => injectStylesheet(url, doc));
  const injectScript = deps.injectScript ?? ((url: string) => injectModuleScript(url, doc));
  const services = deps.services ?? {
    invoke: hostInvoke,
    sql: (sql: string, params?: SqlParameters) => runSql(sql, params),
  };

  if (readGlobal(AI_AGENT_PLUGIN_GLOBAL) === undefined) {
    expose();
    injectStyle(pluginUrl(AI_AGENT_PLUGIN_STYLE, deps, doc));
    await injectScript(pluginUrl(AI_AGENT_PLUGIN_SCRIPT, deps, doc));
  }
  const module = validateUiPluginModule(readGlobal(AI_AGENT_PLUGIN_GLOBAL), AI_AGENT_PLUGIN_ID);
  await module.activate({
    registerSidebar(value: unknown): void { register(value); },
    invoke: services.invoke,
    sql: services.sql,
  });
}

/**
 * Ensure the bundled UI plugin load has been attempted. Failures become one
 * localized diagnostic notice instead of a silently missing sidebar.
 */
export function ensureBundledUiPlugins(): Promise<void> {
  if (loadPromise !== null) return loadPromise;
  loadPromise = loadBundledUiPlugin().catch((error: unknown) => {
    loadError = error instanceof Error ? error.message : String(error);
    console.error('[yacr] UI plugin load failed:', error);
    showPluginNotice('plugin.ai_agent.load_failed');
  });
  return loadPromise;
}

/** Test diagnostics: the last plugin load failure, or `null`. */
export function uiPluginLoadError(): string | null {
  return loadError;
}

/** Test seam: forget the loaded contributions and panel state. */
export function resetUiPluginsForTests(): void {
  contributions = Object.freeze([]);
  activeId = null;
  loadPromise = null;
  loadError = null;
  emit();
}
