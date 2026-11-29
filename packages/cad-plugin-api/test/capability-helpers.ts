// Shared fixtures for the capability suites: a bridge that records both lanes,
// the descriptor helpers, and the refusal assertions.
//
// The helpers live beside the suites instead of inside a `*.test.ts`, so the
// Node test glob runs every test exactly once while both parts share one spy
// contract (a refusal that still sends a request must fail in both).

import assert from 'node:assert/strict';

import { CadApiError } from '../src/index.ts';
import type {
  CadApiHostInfo,
  CadApiOperation,
  CadApiRequest,
  CadHostBridge,
} from '../src/index.ts';

export interface SpyBridge {
  readonly bridge: CadHostBridge;
  /** Read-lane requests, in order. */
  readonly calls: CadApiRequest[];
  /** Mutating-lane requests, in order. */
  readonly mutations: CadApiRequest[];
}

export function hostInfo(
  operations: readonly CadApiOperation[],
  options: {
    readonly apiVersion?: number;
    readonly documentOwner?: CadApiHostInfo['documentOwner'];
  } = {},
): CadApiHostInfo {
  return {
    apiVersion: options.apiVersion ?? 1,
    carrier: 'native-below',
    documentOwner: options.documentOwner ?? 'native',
    operations,
  };
}

export function spyBridge(
  operations: readonly CadApiOperation[],
  answer: (request: CadApiRequest) => unknown = () => {
    throw new Error('the bridge must not be called for a refused operation');
  },
  options: {
    readonly apiVersion?: number;
    readonly documentOwner?: CadApiHostInfo['documentOwner'];
  } = {},
): SpyBridge {
  const calls: CadApiRequest[] = [];
  const mutations: CadApiRequest[] = [];
  const bridge: CadHostBridge = {
    async hostInfo(): Promise<CadApiHostInfo> {
      return hostInfo(operations, options);
    },
    async request<Result>(request: CadApiRequest): Promise<Result> {
      calls.push(request);
      return answer(request) as Result;
    },
    async mutate<Result>(request: CadApiRequest): Promise<Result> {
      mutations.push(request);
      return answer(request) as Result;
    },
  };
  return { bridge, calls, mutations };
}

export function supported(operations: readonly CadApiOperation[]): readonly CadApiOperation[] {
  return operations.map((row) => ({
    namespace: row.namespace,
    operation: row.operation,
    status: 'supported' as const,
  }));
}

export function withStatus(
  operations: readonly CadApiOperation[],
  operation: string,
  status: CadApiOperation['status'],
): readonly CadApiOperation[] {
  return operations.map((row) =>
    row.operation === operation
      ? {
          namespace: row.namespace,
          operation: row.operation,
          status,
          ...(status === 'supported' ? {} : { reason: `${status}: test row` }),
        }
      : row,
  );
}

export function renderError(error: unknown): string {
  if (error instanceof CadApiError) return `${error.name}(${error.code}): ${error.message}`;
  if (error instanceof Error) return `${error.name}: ${error.message}`;
  return String(error);
}

export function expectSyncCode(run: () => unknown, code: string): CadApiError {
  let caught: unknown;
  try {
    run();
  } catch (error) {
    caught = error;
  }
  if (!(caught instanceof CadApiError)) {
    throw new Error(`expected CadApiError(${code}), got ${renderError(caught)}`);
  }
  assert.equal(caught.code, code);
  return caught;
}

export async function expectRejectCode(run: () => Promise<unknown>, code: string): Promise<CadApiError> {
  let caught: unknown;
  try {
    await run();
  } catch (error) {
    caught = error;
  }
  if (!(caught instanceof CadApiError)) {
    throw new Error(`expected CadApiError(${code}), got ${renderError(caught)}`);
  }
  assert.equal(caught.code, code);
  return caught;
}
