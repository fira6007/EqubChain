// SHARED CONTRACT — formatting helpers (API_SPEC §1.7).
import { sha256 } from '@noble/hashes/sha256';
import type { PublicKey } from '@solana/web3.js';
import { METADATA_DOMAIN } from './constants';

export function formatAmount(base: bigint, decimals: number, opts: { maxFraction?: number } = {}): string {
  const neg = base < 0n;
  const abs = neg ? -base : base;
  const scale = 10n ** BigInt(decimals);
  const whole = abs / scale;
  let frac = (abs % scale).toString().padStart(decimals, '0');
  if (opts.maxFraction !== undefined) frac = frac.slice(0, opts.maxFraction);
  frac = frac.replace(/0+$/, '');
  return `${neg ? '-' : ''}${whole}${frac ? '.' + frac : ''}`;
}

/** Parses a decimal string ("20.5") into base units. Throws on invalid input or too many decimals. */
export function parseAmount(text: string, decimals: number): bigint {
  const m = /^(\d+)(?:\.(\d*))?$/.exec(text.trim());
  if (!m?.[1]) throw new RangeError(`invalid amount: ${text}`);
  const frac = m[2] ?? '';
  if (frac.length > decimals) throw new RangeError(`too many decimals: ${text}`);
  return BigInt(m[1]) * 10n ** BigInt(decimals) + BigInt(frac.padEnd(decimals, '0') || '0');
}

const pad2 = (n: number) => String(n).padStart(2, '0');

/** ≥ 1 day → "2d 03h"; ≥ 1 hour → "4h 12m"; else "MM:SS" ("04:12", "00:09"). Negative → "00:00". */
export function formatCountdown(seconds: number): string {
  const s = Math.max(0, Math.floor(seconds));
  const d = Math.floor(s / 86_400);
  const h = Math.floor((s % 86_400) / 3_600);
  const m = Math.floor((s % 3_600) / 60);
  if (d > 0) return `${d}d ${pad2(h)}h`;
  if (h > 0) return `${h}h ${pad2(m)}m`;
  return `${pad2(m)}:${pad2(s % 60)}`;
}

export function shortAddress(pk: PublicKey | string): string {
  const s = typeof pk === 'string' ? pk : pk.toBase58();
  return s.length <= 9 ? s : `${s.slice(0, 4)}…${s.slice(-4)}`;
}

export function explorerUrl(kind: 'tx' | 'address', id: string, cluster: string): string {
  const q = cluster === 'mainnet-beta' ? '' : `?cluster=${cluster}`;
  return `https://explorer.solana.com/${kind}/${id}${q}`;
}

export function metadataHash(name: string, description: string): Uint8Array {
  return sha256(new TextEncoder().encode(`${METADATA_DOMAIN}\n${name}\n${description}`));
}

export const toHex = (b: Uint8Array): string => Array.from(b, (x) => x.toString(16).padStart(2, '0')).join('');
