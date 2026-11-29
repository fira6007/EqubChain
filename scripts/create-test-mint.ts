import { Connection, Keypair } from '@solana/web3.js';
import { createMint } from '@solana/spl-token';

const rpc = process.env.NEXT_PUBLIC_RPC_URL ?? 'https://api.devnet.solana.com';
const secret = process.env.FAUCET_SECRET_KEY;
if (!secret) throw new Error('FAUCET_SECRET_KEY is required');
const payer = Keypair.fromSecretKey(Uint8Array.from(JSON.parse(secret) as number[]));
const connection = new Connection(rpc, 'confirmed');
const mint = await createMint(connection, payer, payer.publicKey, null, 6);
console.log(`NEXT_PUBLIC_USDC_MINT=${mint.toBase58()}`);

