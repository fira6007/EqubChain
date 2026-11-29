import { Connection, PublicKey } from '@solana/web3.js';
import { Program } from '@anchor-lang/core';
import idl from '../../idl/equbchain.json';
import type { Equbchain } from '../../idl/equbchain';
import { PROGRAM_ID, RPC_URL } from './constants';

export function createConnection(): Connection { return new Connection(RPC_URL, 'confirmed'); }
export function createProgram(connection = createConnection(), programId = PROGRAM_ID): Program<Equbchain> {
  if (!programId) throw new Error('NEXT_PUBLIC_PROGRAM_ID is required for chain mode');
  return new Program<Equbchain>(idl as Equbchain, { connection, publicKey: programId } as never);
}
export const requireProgramId = (): PublicKey => PROGRAM_ID ?? (() => { throw new Error('NEXT_PUBLIC_PROGRAM_ID is required for chain mode'); })();

