import { describe, expect, it } from 'vitest';
import { PublicKey } from '@solana/web3.js';
import golden from '@golden/golden-vectors.json';
import { deriveRandomness, nthSetBit, selectWinner } from './draw';

const fromHex = (v: string) => Uint8Array.from(v.match(/../g) ?? [], (x) => Number.parseInt(x, 16));
describe('draw verifier', () => {
  it.each(golden.draw)('$id matches the cross-language vector', (v) => {
    const randomness = deriveRandomness(fromHex(v.entropyHex), new PublicKey(fromHex(v.circleHex)), v.roundNumber, BigInt(v.eligibleMask));
    expect(Buffer.from(randomness).toString('hex')).toBe(v.randomnessHex);
    expect(selectWinner(BigInt(v.eligibleMask), randomness)).toMatchObject({ winnerIndex: v.winnerIndex, k: v.k, n: v.n });
  });
  it('selects sparse bits and rejects an out-of-range k', () => { expect(nthSetBit(0b10110110n, 4)).toBe(7); expect(() => nthSetBit(1n, 1)).toThrow(RangeError); });
});

