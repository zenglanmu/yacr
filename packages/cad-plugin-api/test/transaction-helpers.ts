// Shared fixtures for the transaction suites: the fake bridge that advertises
// every DatabaseServices row as `supported`, the manager factory, the refusal
// assertions and the host-shaped entity answers.
//
// The fake records requests, so the assertions are about what actually crossed
// the wire — not about internal state.

import assert from 'node:assert/strict';

import { API_OPERATIONS, CadApiError, TransactionManager } from '../src/index.ts';
import type {
  CadApiHostInfo,
  CadApiOperation,
  CadApiRequest,
  CadHostBridge,
} from '../src/index.ts';
import { createWire } from '../src/internal/capability.ts';

export const DOCUMENT = 'doc-1';

export interface FakeBridge {
  readonly bridge: CadHostBridge;
  /** Read-lane requests, in order. */
  readonly calls: CadApiRequest[];
  /** Mutating-lane requests, in order. */
  readonly mutations: CadApiRequest[];
}

export function databaseOperations(): readonly CadApiOperation[] {
  return API_OPERATIONS.filter((row) => row.namespace === 'DatabaseServices').map((row) => ({
    namespace: row.namespace,
    operation: row.operation,
    status: 'supported' as const,
  }));
}

export function hostInfo(
  operations: readonly CadApiOperation[] = databaseOperations(),
): CadApiHostInfo {
  return {
    apiVersion: 1,
    carrier: 'native-below',
    documentOwner: 'native',
    operations,
  };
}

export function fakeBridge(
  answer: (request: CadApiRequest) => unknown = () => ({ revision: 1, created: [] }),
): FakeBridge {
  const calls: CadApiRequest[] = [];
  const mutations: CadApiRequest[] = [];
  const bridge: CadHostBridge = {
    async hostInfo(): Promise<CadApiHostInfo> {
      return hostInfo();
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

export function managerFor(
  fake: FakeBridge,
  operations: readonly CadApiOperation[] = databaseOperations(),
): TransactionManager {
  return new TransactionManager(createWire(hostInfo(operations), fake.bridge), DOCUMENT);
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

export function parametersOf(request: CadApiRequest): Readonly<Record<string, unknown>> {
  return request.parameters;
}

/** A host-shaped `Polyline` answer: tuple points, `closed`, constant `width`. */
export function polylineAnswer(): { object: Record<string, unknown> } {
  return {
    object: {
      typeName: 'Polyline',
      objectId: '31',
      handle: '1A',
      layer: 'WALLS',
      color: { method: 'byAci', aci: 7 },
      linetype: { method: 'named', name: 'Continuous' },
      points: [
        [0, 0, 0],
        [10, 0, 0],
        [10, 5, 0],
      ],
      closed: true,
      width: 0.5,
      length: 20,
    },
  };
}

/** A host-shaped `Line` answer (no `handle`: the entity was created, not imported). */
export function lineAnswer(): unknown {
  return {
    object: {
      typeName: 'Line',
      objectId: '2A',
      handle: null,
      layer: 'WALLS',
      color: { method: 'byLayer' },
      linetype: { method: 'byLayer' },
      startPoint: { x: 0, y: 0, z: 0 },
      endPoint: { x: 10, y: 0, z: 0 },
      length: 10,
    },
  };
}
