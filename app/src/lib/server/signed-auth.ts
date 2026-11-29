import 'server-only';
import { createHash, verify } from 'node:crypto';
import { PublicKey } from '@solana/web3.js';
import { z } from 'zod';

const signed = z.object({ wallet: z.string(), message: z.string(), signature: z.string() }).strict();
const spkiPrefix = Buffer.from('302a300506032b6570032100', 'hex');
const canonical = (value: Record<string, unknown>) => JSON.stringify(Object.keys(value).filter((key) => key !== 'message' && key !== 'signature').sort().reduce<Record<string, unknown>>((out, key) => { out[key] = value[key]; return out; }, {}));
export function verifySignedRequest(value: unknown, action: string): { wallet: PublicKey; body: Record<string, unknown> } {
  const body = signed.parse(value) as Record<string, unknown> & { wallet: string; message: string; signature: string }; const wallet = new PublicKey(body.wallet); const lines = body.message.split('\n'); if (lines.length !== 5 || lines[0] !== 'EQUBCHAIN-AUTH-V1' || lines[1] !== action || lines[2] !== wallet.toBase58()) throw new Error('Invalid signed message'); const timestamp = Number(lines[3]); if (!Number.isSafeInteger(timestamp) || Math.abs(Date.now() - timestamp) > 300_000) throw new Error('Signed message expired'); const digest = createHash('sha256').update(canonical(body)).digest('hex'); if (lines[4] !== digest) throw new Error('Invalid signed message'); const publicKey = Buffer.concat([spkiPrefix, wallet.toBytes()]); const valid = verify(null, Buffer.from(body.message), { key: publicKey, format: 'der', type: 'spki' }, Buffer.from(body.signature, 'base64')); if (!valid) throw new Error('Invalid wallet signature'); return { wallet, body };
}

