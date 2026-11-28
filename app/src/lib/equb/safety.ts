// SHARED CONTRACT — Safety Meter math (API_SPEC §1.6, SRS BR-03). Integer math only for tiers.
import type { SafetyProfile, SafetyTier } from './types';

export function safetyProfile(n: number, contribution: bigint, bond: bigint): SafetyProfile {
  const N = BigInt(n);
  const pot = N * contribution;
  const maxExposure = (N - 1n) * contribution;
  const exposureByRound = Array.from({ length: n }, (_, i) => (N - BigInt(i + 1)) * contribution);
  const coveragePct = maxExposure === 0n ? 0 : Number((1000n * bond) / maxExposure) / 10;
  const missedCovered = contribution === 0n ? 0 : Number(bond / contribution);
  let tier: SafetyTier;
  if (bond === 0n) tier = 'None';
  else if (100n * bond >= 50n * maxExposure) tier = 'Strong';
  else if (100n * bond >= 20n * maxExposure) tier = 'Moderate';
  else tier = 'Light';
  return { n, pot, maxExposure, exposureByRound, coveragePct, missedCovered, tier };
}
