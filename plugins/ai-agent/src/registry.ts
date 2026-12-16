// Domain registry and progressive-disclosure assembly.
//
// The prompt contains only domain guidance plus the runtime-generated index of
// packs/skills. Concrete tool schemas are produced from pack definitions and are
// passed to pi-ai as the active `tools` list for each request. Loading a pack
// adds its tools to the next request; loading a skill returns its playbook text.
// Adding a pack/tool/skill (or a host command for the generated command pack)
// never requires editing a prompt string.

import { createCommandPack } from './domains/commands-pack.ts';
import { CAD2D_DOMAIN } from './domains/cad2d.ts';
import { CONCEPT_DOMAIN } from './domains/concept.ts';
import { CORE_PACK } from './universal-tools.ts';
import type {
  AgentDomainDefinition,
  AgentDomainId,
  AgentHostCapabilities,
  AgentSkill,
  AgentToolContext,
  AgentToolPack,
  AgentToolResult,
  AgentToolSpec,
  AgentToolState,
} from './types.ts';
import {
  argsObject,
  objectSchema,
  pretty,
  requireString,
  stringSchema,
} from './domains/schema.ts';

export interface AgentRegistry {
  readonly domain: AgentDomainDefinition;
  readonly packs: readonly AgentToolPack[];
  readonly skills: readonly AgentSkill[];
  readonly state: AgentToolState;
  readonly corePack: AgentToolPack;
  /** The current system prompt assembled from the registry and loaded state. */
  buildSystemPrompt(): string;
  /** Meta disclosure tools + every tool in the active packs. */
  activeTools(): readonly AgentToolSpec[];
  /** Execute one tool by name against its handler (meta tools included). */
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

function commandSet(capabilities: AgentHostCapabilities): ReadonlySet<string> | null {
  return capabilities.commands === null ? null : new Set(capabilities.commands);
}

function toolAvailable(tool: AgentToolSpec, commands: ReadonlySet<string> | null): boolean {
  if (commands === null || tool.requiresCommands === undefined) return true;
  return tool.requiresCommands.every(command => commands.has(command));
}

function packAvailable(pack: AgentToolPack, commands: ReadonlySet<string> | null): boolean {
  if (commands === null || pack.requiresCommands === undefined) return true;
  return pack.requiresCommands.every(command => commands.has(command));
}

function skillAvailable(skill: AgentSkill, commands: ReadonlySet<string> | null): boolean {
  if (commands === null || skill.requiresCommands === undefined) return true;
  return skill.requiresCommands.every(command => commands.has(command));
}

function filterPack(pack: AgentToolPack, commands: ReadonlySet<string> | null): AgentToolPack {
  if (pack.id === 'core' || commands === null) return pack;
  const tools = pack.tools.filter(tool => toolAvailable(tool, commands));
  return { ...pack, tools };
}

/** Create a fresh progressive-disclosure state with only the core pack loaded. */
export function createAgentToolState(): AgentToolState {
  return {
    loadedPacks: new Set(['core']),
    loadedSkills: new Set<string>(),
  };
}

/**
 * Build the registry for one application domain.
 *
 * `capabilities.commands` is used to filter packs/tools and to generate the
 * optional `commands` pack; `null` means the host vocabulary was unavailable and
 * static packs remain visible (the host still refuses unsupported commands).
 */
export function createAgentRegistry(
  domainId: AgentDomainId,
  capabilities: AgentHostCapabilities = { commands: null, apiOperations: null },
): AgentRegistry {
  const domain = agentDomainDefinition(domainId);
  const commands = commandSet(capabilities);
  const corePack = filterPack(CORE_PACK, commands);

  const packs: AgentToolPack[] = [corePack];
  const pushPack = (pack: AgentToolPack): void => {
    if (!packAvailable(pack, commands)) return;
    const filtered = filterPack(pack, commands);
    if (filtered.id !== 'core' && filtered.tools.length === 0) return;
    if (packs.some(entry => entry.id === filtered.id)) return;
    packs.push(filtered);
  };
  for (const pack of domain.packs) pushPack(pack);
  const generated = createCommandPack(domainId, capabilities.commands, capabilities.aliases);
  if (generated !== null) pushPack(generated);

  const skills = domain.skills.filter(skill => skillAvailable(skill, commands));
  const state = createAgentToolState();

  const packById = (id: string): AgentToolPack | null =>
    packs.find(pack => pack.id === id) ?? null;
  const skillByName = (name: string): AgentSkill | null =>
    skills.find(skill => skill.name === name) ?? null;

  const loadedPacks = (): readonly AgentToolPack[] =>
    packs.filter(pack => pack.id === 'core' || state.loadedPacks.has(pack.id));

  const metaTools: readonly AgentToolSpec[] = [
    {
      name: 'list_tool_packs',
      description:
        'List the capability packs and skills available in this application domain, with their '
        + 'one-line summaries and whether each is already loaded. Cheap discovery call; does '
        + 'not load anything.',
      parameters: objectSchema({}),
      handler: async () => ({
        text: pretty({
          domain: { id: domain.id, title: domain.title },
          loadedPacks: [...state.loadedPacks],
          loadedSkills: [...state.loadedSkills],
          packs: packs.map(pack => ({
            id: pack.id,
            title: pack.title,
            summary: pack.summary,
            loaded: pack.id === 'core' || state.loadedPacks.has(pack.id),
            toolNames: pack.tools.map(tool => tool.name),
          })),
          skills: skills.map(skill => ({
            name: skill.name,
            title: skill.title,
            summary: skill.summary,
            loaded: state.loadedSkills.has(skill.name),
          })),
        }),
      }),
    },
    {
      name: 'load_tool_pack',
      description:
        'Activate one capability pack by id for the next model requests. The pack\'s tool '
        + 'schemas become available immediately in the following request; call '
        + 'list_tool_packs first if you do not know the pack id.',
      parameters: objectSchema({
        pack: stringSchema('Pack id from list_tool_packs (e.g. draw, edit, massing).', { minLength: 1 }),
      }, ['pack']),
      handler: async (rawArgs) => {
        const args = argsObject(rawArgs);
        const id = requireString(args, 'pack').trim();
        const pack = packById(id);
        if (pack === null) {
          throw new Error(
            `agent.unknown_pack: ${id}; available packs: ${packs.map(entry => entry.id).join(', ')}`,
          );
        }
        const already = pack.id === 'core' || state.loadedPacks.has(pack.id);
        state.loadedPacks.add(pack.id);
        return {
          text: pretty({
            loaded: pack.id,
            title: pack.title,
            alreadyLoaded: already,
            newlyAvailableTools: pack.tools.map(tool => ({
              name: tool.name,
              description: tool.description,
            })),
            ...(pack.instructions ? { instructions: pack.instructions } : {}),
            note: 'The tool schemas are active in the next model request.',
          }),
        };
      },
    },
    {
      name: 'load_skill',
      description:
        'Read one skill playbook by name. Skills are disclosed progressively: summaries are in '
        + 'the system prompt and the full step-by-step guidance is returned by this tool.',
      parameters: objectSchema({
        name: stringSchema('Skill name from the system prompt/list_tool_packs.', { minLength: 1 }),
      }, ['name']),
      handler: async (rawArgs) => {
        const args = argsObject(rawArgs);
        const name = requireString(args, 'name').trim();
        const skill = skillByName(name);
        if (skill === null) {
          throw new Error(
            `agent.unknown_skill: ${name}; available skills: ${skills.map(entry => entry.name).join(', ')}`,
          );
        }
        state.loadedSkills.add(skill.name);
        return {
          text: `Skill loaded: ${skill.name} — ${skill.title}\n\n${skill.body}`,
        };
      },
    },
  ];

  const activeTools = (): readonly AgentToolSpec[] => {
    const seen = new Set<string>();
    const tools: AgentToolSpec[] = [];
    const add = (tool: AgentToolSpec): void => {
      if (seen.has(tool.name)) return;
      seen.add(tool.name);
      tools.push(tool);
    };
    for (const tool of metaTools) add(tool);
    for (const pack of loadedPacks()) {
      for (const tool of pack.tools) add(tool);
    }
    return tools;
  };

  const buildSystemPrompt = (): string => {
    const lines: string[] = [
      'You are an AI CAD agent embedded in the Yacr application.',
      `Active application domain: ${domain.title} (${domain.id}).`,
      domain.instructions,
      '',
      '## Progressive tool and skill disclosure',
      'Only the tools declared in this request are active. Tool schemas are provided by the runtime, not listed in this prompt.',
      'Use `list_tool_packs` to inspect capability packs and skills, `load_tool_pack` to activate a pack for the next request, and `load_skill` to read a specialized playbook before non-trivial work.',
      '',
      '### Available tool packs',
      ...packs.map(pack => {
        const loaded = pack.id === 'core' || state.loadedPacks.has(pack.id);
        return `- ${pack.id}${loaded ? ' [loaded]' : ''} — ${pack.title}: ${pack.summary}`;
      }),
      '',
      '### Available skills',
      ...(skills.length === 0
        ? ['- (none)']
        : skills.map(skill =>
          `- ${skill.name}${state.loadedSkills.has(skill.name) ? ' [loaded]' : ''} — ${skill.title}: ${skill.summary}`)),
      '',
      '### Active pack guidance',
      ...loadedPacks().flatMap(pack => pack.instructions
        ? [`- ${pack.id}: ${pack.instructions}`]
        : []),
      '',
      '## Working rules',
      '- Work in the active application domain only; do not assume commands from other domains exist.',
      '- After geometry or camera changes, call `capture_view` and inspect the screenshot before claiming success.',
      '- Inspect tool results and host refusals; never claim an operation succeeded when a tool returned an error.',
      '- Prefer explicit, verifiable steps over large blind command sequences. Undo or erase trial geometry instead of leaving duplicates.',
      '- Keep final answers concise and answer in the user\'s language. State assumptions and approximations honestly.',
    ];
    return lines.join('\n');
  };

  const dispatch = async (
    name: string,
    args: Readonly<Record<string, unknown>>,
    context: AgentToolContext,
  ): Promise<AgentToolResult> => {
    const tool = activeTools().find(entry => entry.name === name);
    if (tool === undefined) {
      throw new Error(
        `agent.tool_inactive: ${name} is not active; call list_tool_packs/load_tool_pack first`,
      );
    }
    return tool.handler({ ...args }, context);
  };

  return {
    domain,
    packs,
    skills,
    state,
    corePack,
    buildSystemPrompt,
    activeTools,
    dispatch,
  };
}
