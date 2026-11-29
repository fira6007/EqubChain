import { NextResponse } from 'next/server';
import { z } from 'zod';
import { EventParser, BorshCoder } from '@anchor-lang/core';
import { PublicKey } from '@solana/web3.js';
import idl from '@/idl/equbchain.json';
import { createConnection } from '@/lib/equb/program';
import { PROGRAM_ID } from '@/lib/equb/constants';
import { metadataHash, toHex } from '@/lib/equb/format';
import { createServiceSupabase } from '@/lib/supabase/server';
import { jsonError } from '@/lib/server/json';

const schema = z.object({ signature: z.string().min(32).max(100), meta: z.object({ name: z.string().min(1).max(40), description: z.string().max(280).optional() }).strict().optional() }).strict();
const asString = (value: unknown) => value instanceof PublicKey ? value.toBase58() : String(value);
export const runtime = 'nodejs';

export async function POST(request: Request) {
  try {
    const input = schema.parse(await request.json()); const programId = PROGRAM_ID; if (!programId) return jsonError('INTERNAL', 'Program is not configured.', 500); const connection = createConnection(); const tx = await connection.getTransaction(input.signature, { commitment: 'confirmed', maxSupportedTransactionVersion: 0 }); if (!tx) return jsonError('TX_NOT_FOUND', 'Transaction is not visible yet.', 404); if (tx.meta?.err) return jsonError('TX_FAILED', 'Transaction failed on chain.', 422);
    const invoked = tx.transaction.message.getAccountKeys().staticAccountKeys.some((key) => key.equals(programId)); if (!invoked) return jsonError('WRONG_PROGRAM', 'Transaction did not invoke EqubChain.', 422); const logs = tx.meta?.logMessages ?? []; const parser = new EventParser(programId, new BorshCoder(idl as never)); const events = Array.from(parser.parseLogs(logs)); const circles = [...new Set(events.map((event) => { const value = (event.data as Record<string, unknown>).circle; return value ? asString(value) : null; }).filter((value): value is string => value !== null))];
    const created = events.find((event) => event.name === 'CircleCreated'); if (input.meta && created) { const data = created.data as Record<string, unknown>; const onChainHash = data.metadataHash ?? data.metadata_hash; if (onChainHash && toHex(metadataHash(input.meta.name, input.meta.description ?? '')) !== toHex(onChainHash as Uint8Array)) return jsonError('META_HASH_MISMATCH', 'Circle metadata does not match the chain.', 422); }
    if (process.env.NEXT_PUBLIC_SUPABASE_URL && process.env.SUPABASE_SERVICE_ROLE_KEY) { const supabase = createServiceSupabase(); const slot = tx.slot; for (const [eventIndex, event] of events.entries()) { const data = event.data as Record<string, unknown>; const circle = data.circle ? asString(data.circle) : null; if (!circle) continue; await supabase.from('activity').upsert({ circle_pda: circle, kind: event.name, signature: input.signature, event_index: eventIndex, slot, block_time: new Date((tx.blockTime ?? Math.floor(Date.now() / 1000)) * 1000).toISOString(), actor: data.wallet ? asString(data.wallet) : null, round_number: data.roundNumber ?? data.round_number ?? null, amount: data.amount === undefined ? null : String(data.amount), payload: data }); } }
    return NextResponse.json({ ok: true, circles, events: events.length });
  } catch (error) { return jsonError('BAD_REQUEST', error instanceof Error ? error.message : 'Invalid ingest request.', 400); }
}

