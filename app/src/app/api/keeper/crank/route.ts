import { NextResponse } from 'next/server';
import { z } from 'zod';
import { PublicKey } from '@solana/web3.js';
import { ChainEqubClient } from '@/lib/equb/chain-client';
import { keeperSigner, nextKeeperAction } from '@/lib/server/keeper';
import { jsonError } from '@/lib/server/json';

const schema = z.object({ circle: z.string().min(32).max(44) }).strict();
export const runtime = 'nodejs';
export async function POST(request: Request) { try { const { circle } = schema.parse(await request.json()); const key = new PublicKey(circle); const result = await nextKeeperAction(new ChainEqubClient(), keeperSigner(), key); return NextResponse.json(result); } catch (error) { return jsonError('BAD_REQUEST', error instanceof Error ? error.message : 'Invalid crank request.', 400); } }

