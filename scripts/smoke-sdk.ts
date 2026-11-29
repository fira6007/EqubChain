import { Connection, Keypair, Transaction, VersionedTransaction } from '@solana/web3.js';
import { ChainEqubClient } from '../app/src/lib/equb/chain-client.js';
import { verifyRound } from '../app/src/lib/equb/draw.js';

const secret = process.env.KEEPER_SECRET_KEY;
if (!secret) throw new Error('KEEPER_SECRET_KEY is required');
const payer = Keypair.fromSecretKey(Uint8Array.from(JSON.parse(secret) as number[]));
const signer = { publicKey: payer.publicKey, signTransaction: async <T extends Transaction | VersionedTransaction>(tx: T) => { if (tx instanceof VersionedTransaction) tx.sign([payer]); else tx.partialSign(payer); return tx; } };
const client = new ChainEqubClient(new Connection(process.env.NEXT_PUBLIC_RPC_URL ?? 'https://api.devnet.solana.com', 'confirmed'));
console.log(`SDK connection ready for ${signer.publicKey.toBase58()}`);
console.log(`Current slot: ${await client.getSlot()}`);
console.log('Smoke setup complete; set NEXT_PUBLIC_PROGRAM_ID and NEXT_PUBLIC_USDC_MINT before lifecycle execution.');
void verifyRound;

