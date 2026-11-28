// SHARED CONTRACT — bigint bitmap helpers (API_SPEC §1.2, SRS §3.4). Seat index i is 0-based.
import type { CircleView, RoundView } from './types';

export const bit = (i: number): bigint => 1n << BigInt(i);
export const hasBit = (m: bigint, i: number): boolean => (m & bit(i)) !== 0n;
export const fullMask = (n: number): bigint => (n >= 64 ? (1n << 64n) - 1n : (1n << BigInt(n)) - 1n);

export function popcount(m: bigint): number {
  let c = 0;
  for (let x = m; x > 0n; x &= x - 1n) c++;
  return c;
}

export function seatsOf(m: bigint): number[] {
  const out: number[] = [];
  for (let i = 0; i < 64; i++) if (hasBit(m, i)) out.push(i);
  return out;
}

/** Lowest set bit index, or -1 for an empty mask. */
export function lowestSetBit(m: bigint): number {
  if (m === 0n) return -1;
  let i = 0;
  while (!hasBit(m, i)) i++;
  return i;
}

const unresolvedMask = (c: CircleView, r: RoundView): bigint =>
  r.expectedMask & ~(r.paidMask | r.coveredMask | c.defaultedMask);

export const isReady = (c: CircleView, r: RoundView): boolean => unresolvedMask(c, r) === 0n;
export const unresolvedSeats = (c: CircleView, r: RoundView): number[] => seatsOf(unresolvedMask(c, r));
