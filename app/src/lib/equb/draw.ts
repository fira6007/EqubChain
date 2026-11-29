import { sha256 } from '@noble/hashes/sha256';
import type { PublicKey } from '@solana/web3.js';
import { COMMIT_DELAY_SLOTS, DRAW_DOMAIN } from './constants';
import { hasBit, lowestSetBit, popcount } from './masks';
import type { CircleView, RoundView, VerifyResult } from './types';

const u64le = (value: bigint): Uint8Array => {
  const out = new Uint8Array(8);
  let n = value;
  for (let i = 0; i < 8; i += 1) { out[i] = Number(n & 0xffn); n >>= 8n; }
  return out;
};

const bytes = (value: Uint8Array | string): Uint8Array =>
  typeof value === 'string' ? new TextEncoder().encode(value) : value;

export function deriveRandomness(entropy: Uint8Array, circle: PublicKey, roundNumber: number, eligibleMask: bigint): Uint8Array {
  if (entropy.length !== 32) throw new RangeError('entropy must be 32 bytes');
  return sha256(new Uint8Array([
    ...bytes(DRAW_DOMAIN), ...entropy, ...circle.toBytes(),
    roundNumber & 0xff, ...u64le(eligibleMask),
  ]));
}

export function nthSetBit(mask: bigint, k: number): number {
  if (!Number.isInteger(k) || k < 0) throw new RangeError('k must be a non-negative integer');
  let remaining = k;
  for (let i = 0; i < 64; i += 1) if (hasBit(mask, i) && remaining-- === 0) return i;
  throw new RangeError('k is outside the set bits');
}

export function selectWinner(eligibleMask: bigint, randomness: Uint8Array): { winnerIndex: number; k: number; n: number } {
  const n = popcount(eligibleMask);
  if (n === 0) throw new RangeError('eligible mask is empty');
  if (randomness.length < 8) throw new RangeError('randomness must contain at least 8 bytes');
  let seed = 0n;
  for (let i = 0; i < 8; i += 1) seed |= BigInt(randomness[i]!) << BigInt(i * 8);
  const k = Number(seed % BigInt(n));
  return { winnerIndex: nthSetBit(eligibleMask, k), k, n };
}

const check = (id: VerifyResult['checks'][number]['id'], label: string, pass: boolean, detail?: string) => ({ id, label, pass, ...(detail ? { detail } : {}) });

export function verifyRound(circle: CircleView, round: RoundView): VerifyResult {
  const winner = round.winnerIndex;
  const checks: VerifyResult['checks'] = [
    check('winner-set', 'A winner is recorded', winner !== null),
    check('in-eligible', 'Winner was eligible', winner !== null && hasBit(round.eligibleMask, winner)),
    check('won-mask', 'Winner is marked as won', winner !== null && hasBit(circle.wonMask, winner)),
  ];
  let recomputed: VerifyResult['recomputed'];
  if (winner !== null && round.drawMethod === 'Lottery') {
    try {
      const result = selectWinner(round.eligibleMask, Uint8Array.from(round.entropy.match(/../g)?.map((x) => Number.parseInt(x, 16)) ?? []));
      recomputed = { randomnessHex: Array.from(deriveRandomness(Uint8Array.from(round.entropy.match(/../g)?.map((x) => Number.parseInt(x, 16)) ?? []), circle.pda, round.number, round.eligibleMask), (x) => x.toString(16).padStart(2, '0')).join(''), ...result };
      checks.push(check('recompute', 'Winner matches the draw formula', result.winnerIndex === winner));
    } catch { checks.push(check('recompute', 'Winner matches the draw formula', false)); }
    const commitOrder = round.requestSlot < round.commitSlot && round.commitSlot <= round.entropySlot && round.commitSlot - round.requestSlot === COMMIT_DELAY_SLOTS;
    checks.push(check('commit-order', 'Commitment happened before entropy', commitOrder));
  } else {
    checks.push(check('deterministic-rule', 'Winner follows deterministic order', winner !== null && winner === lowestSetBit(round.eligibleMask)));
  }
  return { ok: checks.every((item) => item.pass), method: round.drawMethod, ...(recomputed ? { recomputed } : {}), checks };
}

