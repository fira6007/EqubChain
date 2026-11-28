// Guards the SHARED CONTRACT files against the normative docs/golden data. Must stay green for everyone.
import { describe, expect, it } from 'vitest';
import golden from '@golden/golden-vectors.json';
import { ACCOUNT_SIZES, DRAW_DOMAIN, EVENTS, INSTRUCTIONS } from './constants';
import { EQUB_ERRORS, parseEqubError } from './errors';
import { formatAmount, formatCountdown, metadataHash, parseAmount, shortAddress, toHex } from './format';
import { bit, fullMask, hasBit, lowestSetBit, popcount, seatsOf } from './masks';
import { safetyProfile } from './safety';

describe('constants', () => {
  it('match SRS §1 and golden data', () => {
    expect(INSTRUCTIONS).toHaveLength(13);
    expect(EVENTS).toHaveLength(15);
    expect(DRAW_DOMAIN).toBe(golden.drawDomain);
    expect(ACCOUNT_SIZES).toEqual(golden.accountSizes);
  });
});

describe('errors (UT-06 subset)', () => {
  it('has 30 codes 6000..6029 in SRS order', () => {
    expect(EQUB_ERRORS).toHaveLength(30);
    expect(parseEqubError({ error: { errorCode: { number: 6000 } } })?.name).toBe('InvalidMemberCount');
    expect(parseEqubError('Program failed: custom program error: 0x1771')?.i18nKey).toBe('errors.invalidContribution');
    expect(parseEqubError({ logs: ['x', 'custom program error: 0x178d'] })?.name).toBe('CoverOutOfOrder');
    expect(parseEqubError('custom program error: 0x1')).toBeNull();
  });
});

describe('masks (UT-05)', () => {
  it('works beyond 2^31', () => {
    expect(fullMask(32)).toBe(0xffffffffn);
    expect(bit(31)).toBe(2147483648n);
    expect(hasBit(fullMask(32), 31)).toBe(true);
    expect(popcount(fullMask(32))).toBe(32);
    expect(seatsOf(0b10110110n)).toEqual(golden.nthSetBit[0]!.results);
    expect(lowestSetBit(0b1000n)).toBe(3);
    expect(lowestSetBit(0n)).toBe(-1);
  });
});

describe('safetyProfile (UT-04)', () => {
  const rows: [number, number, number, number, number, number, number, string][] = [
    [10, 20, 0, 200, 180, 0.0, 0, 'None'], [10, 20, 10, 200, 180, 5.5, 0, 'Light'],
    [10, 20, 40, 200, 180, 22.2, 2, 'Moderate'], [10, 20, 90, 200, 180, 50.0, 4, 'Strong'],
    [3, 10, 10, 30, 20, 50.0, 1, 'Strong'], [5, 20, 20, 100, 80, 25.0, 1, 'Moderate'],
    [2, 5, 5, 10, 5, 100.0, 1, 'Strong'], [11, 10, 19, 110, 100, 19.0, 1, 'Light'],
    [11, 10, 20, 110, 100, 20.0, 2, 'Moderate'], [11, 10, 49, 110, 100, 49.0, 4, 'Moderate'],
    [11, 10, 50, 110, 100, 50.0, 5, 'Strong'], [32, 100, 3100, 3200, 3100, 100.0, 31, 'Strong'],
  ];
  const u = (x: number) => BigInt(x) * 1_000_000n;
  it.each(rows)('N=%i C=%i B=%i', (n, c, b, pot, maxE, pct, missed, tier) => {
    const p = safetyProfile(n, u(c), u(b));
    expect([p.pot, p.maxExposure, p.coveragePct, p.missedCovered, p.tier]).toEqual([u(pot), u(maxE), pct, missed, tier]);
  });
  it('matches golden exposure table', () => {
    const g = golden.safety[0]!;
    expect(safetyProfile(g.n, BigInt(g.contribution), BigInt(g.bond)).exposureByRound.map(String)).toEqual(g.exposureByRound);
  });
});

describe('format (UT-10, UT-08)', () => {
  it('formats amounts, countdowns, addresses', () => {
    expect(formatAmount(20_000_000n, 6)).toBe('20');
    expect(formatAmount(20_500_000n, 6)).toBe('20.5');
    expect(parseAmount('20.5', 6)).toBe(20_500_000n);
    expect(formatCountdown(2 * 86_400 + 3 * 3_600)).toBe('2d 03h');
    expect(formatCountdown(252)).toBe('04:12');
    expect(formatCountdown(9)).toBe('00:09');
    expect(shortAddress('7xKXabcdefghijklmnop9fQ2')).toBe('7xKX…9fQ2');
  });
  it('hashes metadata incl. Amharic', () => {
    expect(toHex(metadataHash('ሰላም እቁብ', ''))).toMatch(/^[0-9a-f]{64}$/);
    expect(toHex(metadataHash('a', 'b'))).not.toBe(toHex(metadataHash('a\nb', '')));
  });
});
