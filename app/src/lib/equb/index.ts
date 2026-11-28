// SHARED CONTRACT — picks the EqubClient implementation. UI code imports `getEqubClient` only.
import type { EqubClient } from './client';
import { createChainEqubClient } from './chain-client';
import { createMockEqubClient } from './mock-client';

let instance: EqubClient | null = null;

export function getEqubClient(): EqubClient {
  if (!instance) {
    instance = process.env.NEXT_PUBLIC_EQUB_CLIENT === 'chain' ? createChainEqubClient() : createMockEqubClient();
  }
  return instance;
}

export type * from './client';
export type * from './types';
