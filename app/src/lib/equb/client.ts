// SHARED CONTRACT — the single seam between the UI and everything below it.
//
//   UI (Member 2) ──calls──▶ EqubClient ◀──implements── MockEqubClient  (Member 2, in-memory)
//                                       ◀──implements── ChainEqubClient (Member 3, SDK + RPC + API routes)
//
// The UI never imports ix/bundles/accounts/pda or calls fetch('/api/…') directly (API_SPEC rule).
// Select the implementation with NEXT_PUBLIC_EQUB_CLIENT=mock|chain (see ./index.ts).
// Changing this file requires agreement of Members 2 and 3 (docs/TEAM_PLAN.md §4).
import type { PublicKey, Transaction, VersionedTransaction } from '@solana/web3.js';
import type { FaucetResponse, VoiceRequest, VoiceResponse, InviteLinkResponse } from '../api-types';
import type {
  ActivityItem, CircleMeta, NotificationItem, CircleSummary, CircleView, DrawMode, JoinMode, MemberView, RoundView, VerifyResult,
} from './types';

/** Minimal wallet surface; satisfied by wallet-adapter's `useWallet()` and by Demo Wallets. */
export interface EqubSigner {
  publicKey: PublicKey;
  signTransaction<T extends Transaction | VersionedTransaction>(tx: T): Promise<T>;
  signMessage?(message: Uint8Array): Promise<Uint8Array>;
}

/** Progress of one user action; drives the `useTx` hook / TxButton (UI_UX_SPEC §7). */
export type TxStatus = 'building' | 'signing' | 'sending' | 'confirming' | 'done';
export interface TxOptions { onStatus?: (s: TxStatus) => void }
export interface TxResult { signature: string }

export interface CreateCircleInput {
  name: string; // 1..40, stored off-chain, hashed on-chain
  description: string; // 0..280
  maxMembers: number;
  contribution: bigint; // base units
  bond: bigint; // base units
  periodSecs: number;
  graceSecs: number;
  drawMode: DrawMode;
  joinMode: JoinMode;
  /** Organizer also takes seat 0 (bundle B1). Default true. */
  joinAsMember?: boolean;
}

/** What the draw ceremony needs while waiting between request_draw and settle_draw. */
export interface DrawProgress { currentSlot: bigint; commitSlot: bigint; windowEndsSlot: bigint }

export interface EqubClient {
  readonly mode: 'mock' | 'chain';

  // ---------- reads (chain is the source of truth; lists may come from Supabase) ----------
  getCircle(circle: PublicKey): Promise<CircleView | null>;
  getCircleMeta(circle: PublicKey): Promise<CircleMeta | null>;
  getMembers(circle: PublicKey): Promise<MemberView[]>; // sorted by index
  getRound(circle: PublicKey, roundNumber: number): Promise<RoundView | null>;
  getRounds(circle: PublicKey): Promise<RoundView[]>; // sorted by number
  getMyCircles(wallet: PublicKey): Promise<CircleSummary[]>;
  getOpenCircles(): Promise<CircleSummary[]>; // Forming + Open, newest first, ≤ 20
  getActivity(circle: PublicKey): Promise<ActivityItem[]>; // newest first, ≤ 30
  getNotifications(wallet: PublicKey): Promise<NotificationItem[]>; // inbox, newest first, ≤ 50 (P1)
  markNotificationRead(id: string): Promise<void>;
  getTokenBalance(wallet: PublicKey): Promise<bigint>; // settlement-mint balance, base units
  getSlot(): Promise<bigint>;
  /** Calls `onChange` whenever the circle or its current round changes. Returns unsubscribe. */
  subscribeCircle(circle: PublicKey, onChange: () => void): () => void;

  // ---------- writes (one call = one signed transaction / bundle) ----------
  createCircle(signer: EqubSigner, input: CreateCircleInput, opts?: TxOptions): Promise<TxResult & { circle: PublicKey }>;
  createInvite(signer: EqubSigner, circle: PublicKey, invitee: PublicKey, opts?: TxOptions): Promise<TxResult>;
  /** B2: also activates the circle when this join fills the last seat. */
  joinCircle(signer: EqubSigner, circle: PublicKey, opts?: TxOptions): Promise<TxResult>;
  leaveCircle(signer: EqubSigner, circle: PublicKey, opts?: TxOptions): Promise<TxResult>;
  cancelCircle(signer: EqubSigner, circle: PublicKey, opts?: TxOptions): Promise<TxResult>;
  activateCircle(signer: EqubSigner, circle: PublicKey, opts?: TxOptions): Promise<TxResult>;
  contribute(signer: EqubSigner, circle: PublicKey, opts?: TxOptions): Promise<TxResult>;
  coverMissed(signer: EqubSigner, circle: PublicKey, targetWallet: PublicKey, opts?: TxOptions): Promise<TxResult>;
  /** Lottery: commits to a future slot. Rotation/Sole/Fallback: request + payout in one go (B4). */
  requestDraw(signer: EqubSigner, circle: PublicKey, opts?: TxOptions): Promise<TxResult>;
  getDrawProgress(circle: PublicKey): Promise<DrawProgress | null>;
  /** B3: settle_draw + payout (+ open_next_round when due). Returns the winner's seat. */
  settleAndPayout(signer: EqubSigner, circle: PublicKey, opts?: TxOptions): Promise<TxResult & { winnerIndex: number }>;
  payout(signer: EqubSigner, circle: PublicKey, opts?: TxOptions): Promise<TxResult>;
  openNextRound(signer: EqubSigner, circle: PublicKey, opts?: TxOptions): Promise<TxResult>;
  claimBond(signer: EqubSigner, circle: PublicKey, opts?: TxOptions): Promise<TxResult>;

  // ---------- verification (chain-only, no wallet) ----------
  verifyRound(circle: PublicKey, roundNumber: number): Promise<VerifyResult>;

  // ---------- server helpers (wrap /api/* routes) ----------
  faucet(wallet: PublicKey): Promise<FaucetResponse>;
  voice(req: VoiceRequest): Promise<VoiceResponse>;
  createInviteLink(signer: EqubSigner, circle: PublicKey): Promise<InviteLinkResponse>;
  resolveInviteCode(code: string): Promise<PublicKey | null>;
}

/** Thrown by every client for user-facing failures; `i18nKey` is an `errors.*` key (UI_UX_SPEC §8). */
export class EqubClientError extends Error {
  constructor(public readonly i18nKey: string, message?: string, public readonly code?: number) {
    super(message ?? i18nKey);
    this.name = 'EqubClientError';
  }
}
