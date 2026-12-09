// The SQL console's wire client.
//
// The host serves SQL on the plugin-API submit lane
// (`DatabaseServices.database.sql`), exactly like a plugin commit: the request
// is acknowledged, then `cad_api_poll` is drained until the outcome carrying our
// correlation id arrives. Reusing that lane keeps one transaction/queue
// discipline and one capability table; this module is only the UI's small
// poller.

import { invoke } from '../host/invoke.ts';

/** One scalar in a result row. */
export type SqlScalar = string | number | boolean | null;

export type SqlStatus = 'read' | 'staged' | 'committed' | 'rolled_back' | 'begun';

/** One statement's answer (the host's frozen JSON shape). */
export interface SqlStatementResult {
  readonly sql: string;
  readonly status: SqlStatus;
  readonly columns: readonly string[];
  readonly rows: readonly (readonly SqlScalar[])[];
  readonly rowCount: number;
  readonly rowsAffected: number;
  readonly affectedIds: readonly number[];
  readonly revision: number | null;
  readonly message: string;
}

export type SqlParameters =
  | readonly SqlScalar[]
  | Readonly<Record<string, SqlScalar>>;

export interface SqlResponse {
  readonly results: readonly SqlStatementResult[];
}

let counter = 0;

function nextRequestId(): string {
  counter += 1;
  const random = Math.floor(Math.random() * 0x1_0000_0000).toString(36);
  return `sql-${counter.toString(36)}-${random}`;
}

function isRecord(value: unknown): value is Readonly<Record<string, unknown>> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function sleep(ms: number): Promise<void> {
  return new Promise(resolve => {
    setTimeout(resolve, ms);
  });
}

function decodeScalar(value: unknown): SqlScalar {
  if (value === null || typeof value === 'string' || typeof value === 'boolean') return value;
  if (typeof value === 'number' && Number.isFinite(value)) return value;
  throw new Error('sql.invalid_answer: row value');
}

function decodeResult(value: unknown): SqlStatementResult {
  if (!isRecord(value)) throw new Error('sql.invalid_answer: result');
  const string = (key: string): string => {
    const field = value[key];
    if (typeof field !== 'string') throw new Error(`sql.invalid_answer: ${key}`);
    return field;
  };
  const integer = (key: string): number => {
    const field = value[key];
    if (typeof field !== 'number' || !Number.isInteger(field) || field < 0) {
      throw new Error(`sql.invalid_answer: ${key}`);
    }
    return field;
  };
  const status = string('status');
  if (!['read', 'staged', 'committed', 'rolled_back', 'begun'].includes(status)) {
    throw new Error('sql.invalid_answer: status');
  }
  const columns = value['columns'];
  if (!Array.isArray(columns) || columns.some(column => typeof column !== 'string')) {
    throw new Error('sql.invalid_answer: columns');
  }
  const rows = value['rows'];
  if (!Array.isArray(rows)) throw new Error('sql.invalid_answer: rows');
  const decodedRows = rows.map(row => {
    if (!Array.isArray(row)) throw new Error('sql.invalid_answer: rows[]');
    return row.map(decodeScalar);
  });
  const affectedIds = value['affectedIds'];
  if (!Array.isArray(affectedIds) || affectedIds.some(id => typeof id !== 'number')) {
    throw new Error('sql.invalid_answer: affectedIds');
  }
  const revision = value['revision'];
  if (revision !== null && (typeof revision !== 'number' || !Number.isInteger(revision))) {
    throw new Error('sql.invalid_answer: revision');
  }
  const rowCount = integer('rowCount');
  if (rowCount !== decodedRows.length) throw new Error('sql.invalid_answer: rowCount');
  return {
    sql: string('sql'),
    status: status as SqlStatus,
    columns: columns as readonly string[],
    rows: decodedRows,
    rowCount,
    rowsAffected: integer('rowsAffected'),
    affectedIds: affectedIds as readonly number[],
    revision: revision as number | null,
    message: string('message'),
  };
}

/**
 * One lane for every console request.
 *
 * `cad_api_poll` drains **all** completed outcomes, so two concurrent pollers
 * would race and one would silently lose the other's answer. The console can
 * have a schema read in flight while the user runs a statement, so requests
 * are serialized here; a failure releases the lane for the next request.
 */
let lane: Promise<unknown> = Promise.resolve();

/** Run one SQL script; resolves only after the host reported its outcome. */
export function runSql(sql: string, params?: SqlParameters): Promise<SqlResponse> {
  if (typeof sql !== 'string' || sql.trim().length === 0) {
    return Promise.reject(new Error('sql.syntax: empty statement'));
  }
  const task = lane.then(() => runSqlNow(sql, params));
  lane = task.then(
    () => undefined,
    () => undefined,
  );
  return task;
}

async function runSqlNow(sql: string, params?: SqlParameters): Promise<SqlResponse> {
  const requestId = nextRequestId();
  await invoke('cad_api_submit', {
    requestId,
    namespace: 'DatabaseServices',
    operation: 'database.sql',
    parameters: { sql, params },
  });
  const deadline = Date.now() + 5_000;
  let delay = 8;
  for (let poll = 0; poll < 160; poll += 1) {
    const answer = await invoke<unknown>('cad_api_poll');
    if (!isRecord(answer) || !Array.isArray(answer['results'])) {
      throw new Error('sql.invalid_answer: poll');
    }
    for (const entry of answer['results']) {
      if (!isRecord(entry) || entry['requestId'] !== requestId) continue;
      if (entry['ok'] === false) {
        const error = entry['error'];
        throw new Error(typeof error === 'string' ? error : 'sql.invalid_answer: error');
      }
      if (entry['ok'] !== true || !isRecord(entry['value'])) {
        throw new Error('sql.invalid_answer: outcome');
      }
      const results = entry['value']['results'];
      if (!Array.isArray(results)) throw new Error('sql.invalid_answer: results');
      return { results: results.map(decodeResult) };
    }
    if (poll > 0 && Date.now() >= deadline) break;
    await sleep(delay);
    delay = Math.min(delay * 2, 32);
  }
  throw new Error(`sql.timeout: ${requestId}`);
}

/** The text a result table shows for one null/number/boolean cell. */
export function cellText(value: SqlScalar): string {
  if (value === null) return 'NULL';
  return String(value);
}
