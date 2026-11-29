import type { CrankRequest, CrankResponse, FaucetResponse, InviteLinkResponse, VoiceRequest, VoiceResponse } from './api-types';
import type { EqubSigner } from './equb/client';
import { EqubClientError } from './equb/client';
import type { PublicKey } from '@solana/web3.js';
import { sha256 } from '@noble/hashes/sha256';

const hex = (bytes: Uint8Array) => Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('');
const base64 = (bytes: Uint8Array) => btoa(String.fromCharCode(...bytes));
const canonical = (value: Record<string, unknown>) => JSON.stringify(Object.keys(value).sort().reduce<Record<string, unknown>>((out, key) => { out[key] = value[key]; return out; }, {}));

async function request<T>(path: string, init: RequestInit): Promise<T> {
  const response = await fetch(path, { ...init, headers: { 'content-type': 'application/json', ...(init.headers ?? {}) } });
  const body = await response.json() as T | { error?: { message?: string; code?: number } };
  if (!response.ok) { const error = body as { error?: { message?: string; code?: number } }; throw new EqubClientError(`errors.${String(error.error?.code ?? 'internal')}`, error.error?.message); }
  return body as T;
}
export const ingest = (signature: string, meta?: { name: string; description?: string }) => request<{ ok: true; circles: string[]; events: number }>('/api/ingest', { method: 'POST', body: JSON.stringify({ signature, ...(meta ? { meta } : {}) }) });
export const faucet = (wallet: PublicKey) => request<FaucetResponse>('/api/faucet', { method: 'POST', body: JSON.stringify({ wallet: wallet.toBase58(), kind: 'all' }) });
export const voice = (body: VoiceRequest) => request<VoiceResponse>('/api/voice', { method: 'POST', body: JSON.stringify(body) });
export const crank = (body: CrankRequest) => request<CrankResponse>('/api/keeper/crank', { method: 'POST', body: JSON.stringify(body) });
export async function createInvite(signer: EqubSigner, circle: PublicKey): Promise<InviteLinkResponse> {
  if (!signer.signMessage) throw new EqubClientError('errors.walletDoesNotSupportMessages');
  const wallet = signer.publicKey.toBase58();
  const body = { circle: circle.toBase58(), wallet };
  const timestamp = Date.now();
  const message = `EQUBCHAIN-AUTH-V1\ninvite.create\n${wallet}\n${timestamp}\n${hex(sha256(canonical(body)))}`;
  const signature = await signer.signMessage(new TextEncoder().encode(message));
  return request('/api/invites', { method: 'POST', body: JSON.stringify({ ...body, message, signature: base64(signature) }) });
}

