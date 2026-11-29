import { NextResponse } from 'next/server';
import { z } from 'zod';
import { Connection, Keypair, PublicKey, SystemProgram, Transaction } from '@solana/web3.js';
import { createAssociatedTokenAccountInstruction, createMintToInstruction, getAssociatedTokenAddressSync, TOKEN_PROGRAM_ID } from '@solana/spl-token';
import { env } from '@/lib/server/env';
import { jsonError } from '@/lib/server/json';

const schema = z.object({ wallet: z.string().min(32), kind: z.enum(['all','tokens','sol']).default('all') }).strict();
const keypair = (raw: string): Keypair => Keypair.fromSecretKey(Uint8Array.from(JSON.parse(raw) as number[]));
export const runtime = 'nodejs';
export async function POST(request: Request) {
  if (env.NEXT_PUBLIC_CLUSTER !== 'devnet') return jsonError('FORBIDDEN', 'The faucet is available on devnet only.', 403);
  try {
    const input = schema.parse(await request.json()); const wallet = new PublicKey(input.wallet); const faucet = env.FAUCET_SECRET_KEY ? keypair(env.FAUCET_SECRET_KEY) : null; if (!faucet || !env.NEXT_PUBLIC_USDC_MINT) return jsonError('INTERNAL', 'Faucet is not configured.', 500);
    const mint = new PublicKey(env.NEXT_PUBLIC_USDC_MINT); const connection = new Connection(env.NEXT_PUBLIC_RPC_URL, 'confirmed'); const ata = getAssociatedTokenAddressSync(mint, wallet); const tx = new Transaction();
    if (input.kind === 'all' || input.kind === 'tokens') { const info = await connection.getAccountInfo(ata); if (!info) tx.add(createAssociatedTokenAccountInstruction(faucet.publicKey, ata, wallet, mint)); tx.add(createMintToInstruction(mint, ata, faucet.publicKey, 100_000_000n, [], TOKEN_PROGRAM_ID)); }
    if (input.kind === 'all' || input.kind === 'sol') { const balance = await connection.getBalance(wallet); if (balance < 50_000_000) tx.add(SystemProgram.transfer({ fromPubkey: faucet.publicKey, toPubkey: wallet, lamports: 100_000_000 })); }
    if (!tx.instructions.length) return NextResponse.json({ signature: '', tokens: '0', lamports: '0' });
    tx.feePayer = faucet.publicKey; tx.recentBlockhash = (await connection.getLatestBlockhash('confirmed')).blockhash; tx.sign(faucet); const signature = await connection.sendRawTransaction(tx.serialize()); await connection.confirmTransaction(signature, 'confirmed'); return NextResponse.json({ signature, tokens: input.kind === 'sol' ? '0' : '100000000', lamports: input.kind === 'tokens' ? '0' : '100000000' });
  } catch (error) { return jsonError('BAD_REQUEST', error instanceof Error ? error.message : 'Invalid request.', 400); }
}

