// SHARED CONTRACT — request/response bodies of the HTTP routes (API_SPEC §2).
// Member 3 implements the routes; Member 2's mock client returns the same shapes.

export type ApiErrorCode =
  | 'BAD_REQUEST' | 'UNAUTHORIZED' | 'FORBIDDEN' | 'NOT_FOUND' | 'TX_NOT_FOUND' | 'TX_FAILED'
  | 'WRONG_PROGRAM' | 'META_HASH_MISMATCH' | 'RATE_LIMITED' | 'UPSTREAM_ERROR' | 'INTERNAL';

export interface ApiError { error: { code: ApiErrorCode; message: string; retryAfterSec?: number } }

export interface IngestRequest { signature: string; meta?: { name: string; description?: string } }
export interface IngestResponse { ok: true; circles: string[]; events: number }

export interface FaucetRequest { wallet: string; kind?: 'all' | 'tokens' | 'sol' }
export interface FaucetResponse { signature: string; tokens: string; lamports: string; hint?: string }

export type CrankAction =
  | 'settle_draw+payout' | 'request_draw' | 'payout' | 'open_next_round' | 'cover_missed' | 'activate_circle' | 'none';
export interface CrankRequest { circle: string }
export interface CrankResponse { action: CrankAction; signature?: string }

export interface KeeperTickResponse {
  circles: number;
  txs: { circle: string; action: CrankAction; signature: string }[];
  notifications: number;
  errors: string[];
}

export type VoiceTemplate =
  | 'round_open' | 'payment_due' | 'draw_result' | 'payout_sent' | 'circle_complete' | 'bond_covered';
export interface VoiceRequest {
  template: VoiceTemplate;
  locale: 'en' | 'am';
  vars: { name?: string; amount?: string; circle?: string; round?: number; hours?: number };
}
export interface VoiceResponse { url: string; cached: boolean; text: string }

export interface SignedRequest { wallet: string; message: string; signature: string } // API_SPEC §4
export interface InviteCreateRequest extends SignedRequest { circle: string }
export interface InviteLinkResponse { code: string; url: string }
export interface InviteResolveResponse { circle: string }

export interface ProfileRequest extends SignedRequest {
  displayName?: string; avatar?: string; locale?: 'en' | 'am';
}
export interface ProfileResponse { ok: true }
