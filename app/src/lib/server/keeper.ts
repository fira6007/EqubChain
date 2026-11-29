import 'server-only';
import { Keypair, PublicKey, Transaction, VersionedTransaction } from '@solana/web3.js';
import type { EqubSigner } from '../equb/client';
import { ChainEqubClient } from '../equb/chain-client';
import { fullMask, isReady, unresolvedSeats } from '../equb/masks';
import { env } from './env';

const keypair = (raw: string) => Keypair.fromSecretKey(Uint8Array.from(JSON.parse(raw) as number[]));
export function keeperSigner(): EqubSigner { if (!env.KEEPER_SECRET_KEY) throw new Error('Keeper is not configured'); const payer = keypair(env.KEEPER_SECRET_KEY); return { publicKey: payer.publicKey, signTransaction: async <T extends Transaction | VersionedTransaction>(transaction: T) => { if (transaction instanceof VersionedTransaction) transaction.sign([payer]); else transaction.partialSign(payer); return transaction; } }; }
export async function nextKeeperAction(client: ChainEqubClient, signer: EqubSigner, circleKey: PublicKey): Promise<{ action: string; signature?: string }> {
  const circle = await client.getCircle(circleKey); if (!circle) return { action: 'none' }; const round = circle.currentRound ? await client.getRound(circleKey, circle.currentRound) : null; const members = await client.getMembers(circleKey); const slot = await client.getSlot();
  if (circle.status === 'Forming' && circle.joinedMask === fullMask(circle.maxMembers)) return { action: 'activate_circle', signature: (await client.activateCircle(signer, circleKey)).signature };
  if (!round) return { action: 'none' };
  if (round.status === 'Collecting' && isReady(circle, round)) return { action: 'request_draw', signature: (await client.requestDraw(signer, circleKey)).signature };
  if (round.status === 'Collecting' && Number(Date.now() / 1000) > round.deadline + circle.graceSecs) { const seat = unresolvedSeats(circle, round)[0]; const member = members.find((item) => item.index === seat); if (member) return { action: 'cover_missed', signature: (await client.coverMissed(signer, circleKey, member.wallet)).signature }; }
  if (round.status === 'DrawRequested' && slot > round.commitSlot && slot <= round.commitSlot + 150n) return { action: 'settle_draw+payout', signature: (await client.settleAndPayout(signer, circleKey)).signature };
  if (round.status === 'Drawn') return { action: 'payout', signature: (await client.payout(signer, circleKey)).signature };
  if (round.status === 'PaidOut' && Number(Date.now() / 1000) >= round.deadline && circle.status === 'Active') return { action: 'open_next_round', signature: (await client.openNextRound(signer, circleKey)).signature };
  return { action: 'none' };
}

