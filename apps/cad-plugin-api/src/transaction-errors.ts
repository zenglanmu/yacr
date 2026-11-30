// Transaction failure shapes: the stable client-side refusal codes and the
// re-shaping of a host `revision-conflict`.
//
// Kept beside `./transaction.ts` rather than on the public class: nothing here is
// plugin surface, and the class keeps only the ordering rules.

import type { ObjectId } from './database-objects.ts';
import { objectId } from './database-objects.ts';
import { CadApiError, invalidArgument } from './errors.ts';
import { errorFromBridgeFailure } from './internal/capability.ts';

/** A transaction that already closed refuses a second commit/abort by name. */
export function closedError(id: string): CadApiError {
  return new CadApiError('api.transaction.closed', `transaction ${id} is already closed`, {
    operation: 'DatabaseServices.transaction',
  });
}

/** Only the innermost open transaction may close. */
export function nestingOrderError(id: string): CadApiError {
  return new CadApiError(
    'api.transaction.nesting_order',
    `transaction ${id} is not the innermost open transaction`,
    { operation: 'DatabaseServices.transaction' },
  );
}

/**
 * Re-shape a `revision-conflict` rejection so the plugin sees the stable code and
 * whatever `actualRevision` the host supplied. Every other failure passes
 * through untouched.
 *
 * The Rust contract answers a stale commit with `CadError::StaleResult`, which
 * carries no actual revision: `details` is then simply absent, and M3 decides how
 * a revision is obtained.
 */
export function mapCommitFailure(failure: unknown): CadApiError {
  const error = errorFromBridgeFailure(failure);
  if (error.code !== 'api.revision-conflict') return error;
  return new CadApiError('api.revision-conflict', error.message, {
    operation: 'DatabaseServices.transaction.commit',
    details: error.details,
    cause: error,
  });
}

/** The host's `created` list: non-empty id strings, in host order. */
export function decodeCreated(value: unknown): readonly ObjectId[] {
  if (!Array.isArray(value)) throw invalidArgument('bridge.answer.created');
  return value.map((entry) => {
    if (typeof entry !== 'string' || entry.trim().length === 0) {
      throw invalidArgument('bridge.answer.created');
    }
    return objectId(entry);
  });
}
