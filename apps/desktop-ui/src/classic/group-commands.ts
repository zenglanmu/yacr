// Pure command/selection helpers for the classic group panel (`CLASSICGROUP`).
//
// Groups are **document data**: `cad_status.groups` is the authoritative
// `tables/groups.json` table (`.ymodel` minor 17), imported/exported as
// `AcDbGroup`. The panel never keeps a second list; it sends the real typed
// commands (`GROUP`, `GROUPEDIT`, `GROUP DELETE`) through `shell.runCommand` and
// reconstructs member selection ids for the host's `cad_select_entities` seam.
//
// Everything here is pure so the command grammar (one double-quoted argument,
// no embedded quote) and the id-safety rules can be tested without React:
//
// * group names are trimmed, non-empty and must not contain `"` (the typed
//   grammar's one quoting rule; see `crates/cad-app/src/command_id/annot_batch.rs`);
// * a persisted member is a top-level entity handle, so a non-empty
//   `instancePath` cannot be addressed by `cad_select_entities` and is refused;
// * the wire carries JS numbers, so a decimal id that is not a safe integer is
//   refused rather than silently truncated.
import type { CadGroupMember } from '../cad/cad-status.ts';

/** Why a proposed group name cannot be sent. */
export type GroupNameError =
  | 'classicgroup.invalid.empty_name'
  | 'classicgroup.invalid.quote';

/** The stable reason a member selection cannot be sent. */
export type GroupSelectionRefusal =
  | 'classicgroup.refusal.no_members'
  | 'classicgroup.refusal.instance_path'
  | 'classicgroup.refusal.unsafe_id';

/** The result of turning a group's persisted members into a selection request. */
export type GroupMemberSelection =
  | { readonly ok: true; readonly entityIds: readonly number[] }
  | { readonly ok: false; readonly reasonKey: GroupSelectionRefusal; readonly params?: Readonly<Record<string, string>> };

/** The result of asking the host to select a group's members. */
export type GroupSelectResult =
  | { readonly ok: true }
  | {
    readonly ok: false;
    readonly reasonKey: GroupSelectionRefusal | 'classicgroup.select_failed';
    readonly params?: Readonly<Record<string, string>>;
  };

/** The invoke shape this module needs (satisfied by `host/invoke.ts`). */
export type GroupSelectInvoke = (command: string, args: { entityIds: number[] }) => Promise<unknown>;

/** `null` when the name can be sent, otherwise the validation key to show. */
export function groupNameError(name: string): GroupNameError | null {
  const trimmed = name.trim();
  if (trimmed === '') return 'classicgroup.invalid.empty_name';
  if (trimmed.includes('"')) return 'classicgroup.invalid.quote';
  return null;
}

/** Quote one group name for the typed grammar (names cannot contain a quote). */
export function quoteGroupName(name: string): string {
  return `"${name.trim()}"`;
}

/** `GROUP CREATE "<name>"` — captures the current selection, which stays intact. */
export function createGroupCommand(name: string): string {
  return `GROUP CREATE ${quoteGroupName(name)}`;
}

/** `GROUPEDIT "<name>" RENAME "<new>"` — membership is unchanged. */
export function renameGroupCommand(name: string, newName: string): string {
  return `GROUPEDIT ${quoteGroupName(name)} RENAME ${quoteGroupName(newName)}`;
}

/**
 * `GROUP DELETE "<name>"`.
 *
 * Both `GROUP DELETE <name>` and `UNGROUP <name>` remove only the
 * `tables/groups.json` row and keep every entity
 * (`crates/cad-app/src/app_drawing/annot_batch/group/`); `GROUP DELETE` is the
 * canonical spelling of that document write.
 */
export function deleteGroupCommand(name: string): string {
  return `GROUP DELETE ${quoteGroupName(name)}`;
}

/** `GROUPEDIT "<name>" REMOVE <entityId>` for exactly one member handle. */
export function removeGroupMemberCommand(name: string, entityId: string): string {
  return `GROUPEDIT ${quoteGroupName(name)} REMOVE ${entityId}`;
}

/** A decimal entity id that is a positive, safe JS integer. */
function isSafeEntityId(decimal: string): boolean {
  if (!/^\d+$/.test(decimal)) return false;
  const value = Number(decimal);
  return Number.isSafeInteger(value) && value > 0;
}

/**
 * Convert one group's persisted members into a `cad_select_entities` payload.
 *
 * Refuses honestly instead of dropping ids: zero members, any nested
 * (non-empty `instancePath`) member, or any decimal id that is not a safe JS
 * integer leaves the selection untouched.
 */
export function groupMemberSelection(members: readonly CadGroupMember[]): GroupMemberSelection {
  if (members.length === 0) return { ok: false, reasonKey: 'classicgroup.refusal.no_members' };
  const entityIds: number[] = [];
  for (const member of members) {
    if (member.instancePath.length > 0) {
      return { ok: false, reasonKey: 'classicgroup.refusal.instance_path' };
    }
    if (!isSafeEntityId(member.entityId)) {
      return {
        ok: false,
        reasonKey: 'classicgroup.refusal.unsafe_id',
        params: { entityId: member.entityId },
      };
    }
    entityIds.push(Number(member.entityId));
  }
  return { ok: true, entityIds };
}

/**
 * Replace the CAD selection with one group's members through the host seam.
 *
 * A resolved ack that is not `accepted: true` (including an explicit
 * `accepted: false` with a host `error`) and a thrown refusal both return the
 * host's own words; the caller shows them instead of claiming success.
 */
export async function selectGroupMembers(
  invoke: GroupSelectInvoke,
  members: readonly CadGroupMember[],
): Promise<GroupSelectResult> {
  const selection = groupMemberSelection(members);
  if (!selection.ok) return selection;
  try {
    const answer = await invoke('cad_select_entities', { entityIds: [...selection.entityIds] });
    const record = answer !== null && typeof answer === 'object'
      ? answer as Record<string, unknown>
      : null;
    if (record?.accepted !== true) {
      const reason = typeof record?.error === 'string' && record.error.length > 0
        ? record.error
        : 'CAD_COMMAND_NOT_ACCEPTED';
      return { ok: false, reasonKey: 'classicgroup.select_failed', params: { reason } };
    }
    return { ok: true };
  } catch (reason: unknown) {
    return {
      ok: false,
      reasonKey: 'classicgroup.select_failed',
      params: { reason: reason instanceof Error ? reason.message : String(reason) },
    };
  }
}
