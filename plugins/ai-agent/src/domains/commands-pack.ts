// Runtime-generated "commands" tool pack.
//
// The other packs wrap multi-step captures; this pack exposes the host's own
// admitted command vocabulary for the active domain as one `run_command` tool.
// Its JSON schema enum is assembled from `cad_commands` filtered by the shared
// domain-ownership table, so adding a command to the host (or changing which
// domain owns it) updates the agent's tool interface without touching a prompt.

import { commandAllowedInDomain, type CommandAliasMap } from './command-ownership.ts';
import type { AgentDomainId, AgentToolContext, AgentToolPack, AgentToolSpec } from '../types.ts';
import type { CadStatusSnapshot } from '../cad-driver.ts';
import { driverFor } from './primitives.ts';
import { argsObject, objectSchema, pretty, requireString, stringSchema } from './schema.ts';

function statusDelta(before: CadStatusSnapshot, after: CadStatusSnapshot): Record<string, unknown> {
  return {
    before: { entityCount: before.entityCount, selectionCount: before.selectionCount },
    after: { entityCount: after.entityCount, selectionCount: after.selectionCount },
    error: after.error,
  };
}

export function createCommandPack(
  domain: AgentDomainId,
  vocabulary: readonly string[] | null,
  aliases?: CommandAliasMap,
): AgentToolPack | null {
  if (vocabulary === null || vocabulary.length === 0) return null;
  const allowed = [...new Set(vocabulary)]
    .filter(name => commandAllowedInDomain(name, domain, aliases))
    .sort();
  if (allowed.length === 0) return null;
  const tool: AgentToolSpec = {
    name: 'run_command',
    description:
      'Run one admitted CAD command-line selector that completes as a direct command '
      + '(for example layer, display, view-setting or other one-shot commands). '
      + 'The enum is generated from this host\'s cad_commands vocabulary filtered for '
      + `the ${domain} domain. Do not use this for interactive capture tools (LINE, `
      + 'RECTANG, CIRCLE, MOVE, ROTATE, EXTRUDE, ...) — use the dedicated tools in '
      + 'loaded packs, which drive the capture steps safely. Returns the command-log '
      + 'acknowledgement and the observable status delta.',
    parameters: objectSchema({
      command: stringSchema('Exact command-line selector from the generated enum.', {
        enum: allowed,
      }),
    }, ['command']),
    handler: async (rawArgs, context: AgentToolContext) => {
      const args = argsObject(rawArgs);
      const command = requireString(args, 'command').trim();
      if (!allowed.includes(command)) {
        throw new Error(`agent.invalid_args: command is not in this domain's generated vocabulary: ${command}`);
      }
      const driver = driverFor(context);
      const before = await driver.status();
      const after = await driver.runCommand(command);
      return { text: pretty({ ok: true, command, status: statusDelta(before, after) }) };
    },
  };
  return {
    id: 'commands',
    title: 'Host command vocabulary',
    summary:
      'Auto-generated from the current host command list for this application domain; '
      + 'one generic tool for direct one-shot command-line selectors.',
    instructions:
      'The `run_command` tool enum is generated at runtime from cad_commands ∩ the active '
      + 'domain. Use it only for direct selectors; prefer the dedicated capture-aware tools '
      + 'for geometry creation and editing.',
    tools: [tool],
  };
}
