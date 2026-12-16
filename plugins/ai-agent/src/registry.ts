// Tool registry for one application domain.
//
// The model-facing tool surface is deliberately small: camera/view screenshot
// tools, the dedicated `sql_query` tool, and one `run_js_script` code-execution
// tool. Every other CAD operation is an async method on the script `cad` object
// (see `script-api.ts`); no per-operation LLM tool schemas are registered.

import { CAD2D_DOMAIN } from './domains/cad2d.ts';
import { CONCEPT_DOMAIN } from './domains/concept.ts';
import { describeAgentScriptApi, agentScriptMethodNames } from './script-api.ts';
import { createRunScriptTool } from './script-tool.ts';
import { createSqlQueryTool } from './sql-tool.ts';
import { CORE_PACK } from './universal-tools.ts';
import type {
  AgentDomainDefinition,
  AgentDomainId,
  AgentHostCapabilities,
  AgentToolContext,
  AgentToolResult,
  AgentToolSpec,
  AgentToolState,
} from './types.ts';

export interface AgentRegistry {
  readonly domain: AgentDomainDefinition;
  readonly state: AgentToolState;
  /** The current system prompt assembled from the domain and script API. */
  buildSystemPrompt(): string;
  /** Active model-callable tools (camera/screenshot, SQL, JS script runner). */
  activeTools(): readonly AgentToolSpec[];
  /** Execute one active tool by name. */
  dispatch(
    name: string,
    args: Readonly<Record<string, unknown>>,
    context: AgentToolContext,
  ): Promise<AgentToolResult>;
}

/** The static domain profile for an id. */
export function agentDomainDefinition(id: AgentDomainId): AgentDomainDefinition {
  return id === 'cad2d' ? CAD2D_DOMAIN : CONCEPT_DOMAIN;
}

/** Every supported domain, in the order the UI/registry exposes them. */
export const AGENT_DOMAINS: readonly AgentDomainDefinition[] = Object.freeze([
  CAD2D_DOMAIN,
  CONCEPT_DOMAIN,
]);

/** Whether this build has an agent profile for `domain`. */
export function isAgentDomain(domain: unknown): domain is AgentDomainId {
  return domain === 'cad2d' || domain === 'concept';
}

/** Fresh session state (kept for UI snapshot compatibility). */
export function createAgentToolState(): AgentToolState {
  return {
    loadedPacks: new Set(['script']),
    loadedSkills: new Set<string>(),
  };
}

const CAMERA_TOOL_NAMES: readonly string[] = Object.freeze([
  'get_camera',
  'set_camera',
  'standard_view',
  'capture_view',
]);

function cameraTools(): readonly AgentToolSpec[] {
  return CORE_PACK.tools.filter(tool => CAMERA_TOOL_NAMES.includes(tool.name));
}

/**
 * Build the registry for one application domain.
 *
 * The script API is domain-aware: `cad2d` exposes draw/edit/layer methods,
 * `concept` additionally exposes massing/presentation methods. `cad.command`
 * enforces the same host-vocabulary/domain ownership as the old generated
 * command pack.
 */
export function createAgentRegistry(
  domainId: AgentDomainId,
  capabilities: AgentHostCapabilities = { commands: null, apiOperations: null },
): AgentRegistry {
  const domain = agentDomainDefinition(domainId);
  const state = createAgentToolState();
  const tools: readonly AgentToolSpec[] = Object.freeze([
    ...cameraTools(),
    createSqlQueryTool(),
    createRunScriptTool(domain, capabilities),
  ]);

  const activeTools = (): readonly AgentToolSpec[] => tools;

  const buildSystemPrompt = (): string => {
    const lines: string[] = [
      'You are an AI CAD agent embedded in the Yacr application.',
      `Active application domain: ${domain.title} (${domain.id}).`,
      domain.instructions,
      '',
      '## Available tools',
      'Only the tools declared in this request are callable. Camera/view screenshot tools:',
      '- `get_camera` / `set_camera` / `standard_view` / `capture_view`: inspect and place the camera and view the drawing as PNG screenshots.',
      '- `sql_query`: run `yacr-sql/1` SQL (SELECT, catalog discovery, and staged writes; COMMIT is a drawing commit/undo step, not file save).',
      '- `run_js_script`: write and run JavaScript for every other CAD operation (drawing, editing, layers, concept massing/presentation, one-shot commands).',
      '',
      '## `cad` script API',
      'Code passed to `run_js_script` runs as the body of an async function with `cad` and `console`; use `return` to return JSON-serializable data. Every `cad.*` method returns a Promise; object arguments are shown below (`key?` = optional).',
      describeAgentScriptApi(domain),
      '',
      'Example:',
      '```js',
      'const rect = await cad.drawRectangle({ origin: [0, 0], width: 10, height: 5 });',
      'const snap = await cad.status();',
      'return { rect, entityCount: snap.entityCount };',
      '```',
      '',
      '## Working rules',
      '- Work in the active application domain only; `cad` exposes only methods for this domain and `cad.command` rejects other domains.',
      '- Prefer one coherent script over many tiny calls; `await` each `cad.*` call, catch only expected failures, and return concise structured summaries (plus `console.log` lines when useful).',
      '- Use `sql_query` for SQL reads/writes; bind values with `params`/`namedParams`; discover schema through `sql_tables`/`sql_columns`. Scene inspection can use `cad.inspectScene` or `cad.outliner`/`cad.layers` inside scripts.',
      '- After geometry or camera changes, call `capture_view` and inspect the screenshot before claiming success.',
      '- Inspect tool results and host refusals; never claim an operation succeeded when a tool or script returned an error.',
      '- Undo or erase trial geometry instead of leaving duplicates; keep final answers concise and in the user\'s language, stating assumptions honestly.',
    ];
    return lines.join('\n');
  };

  const dispatch = async (
    name: string,
    args: Readonly<Record<string, unknown>>,
    context: AgentToolContext,
  ): Promise<AgentToolResult> => {
    const tool = tools.find(entry => entry.name === name);
    if (tool === undefined) {
      throw new Error(`agent.unknown_tool: ${name} is not an active tool`);
    }
    return tool.handler({ ...args }, context);
  };

  return {
    domain,
    state,
    buildSystemPrompt,
    activeTools,
    dispatch,
  };
}

/** Script method names exposed for one domain (re-exported for contracts). */
export function agentScriptMethodsFor(domain: AgentDomainDefinition): readonly string[] {
  return agentScriptMethodNames(domain);
}
