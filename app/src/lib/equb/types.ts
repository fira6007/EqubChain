// SHARED CONTRACT — view types from API_SPEC §1.1, §1.5, §1.6.
// Used by the UI (Member 2), the SDK/backend (Member 3) and the mock client.
import type { PublicKey } from '@solana/web3.js';
import type {
  CIRCLE_STATUS, DRAW_METHOD, DRAW_MODE, JOIN_MODE, MEMBER_STATUS, ROUND_STATUS,
} from './constants';

export type CircleStatus = (typeof CIRCLE_STATUS)[number];
export type RoundStatus = (typeof ROUND_STATUS)[number];
export type MemberStatus = (typeof MEMBER_STATUS)[number];
export type DrawMode = (typeof DRAW_MODE)[number];
export type JoinMode = (typeof JOIN_MODE)[number];
export type DrawMethod = (typeof DRAW_METHOD)[number];

export interface CircleView {
  pda: PublicKey; organizer: PublicKey; circleId: bigint; mint: PublicKey; vault: PublicKey;
  metadataHash: string; // lower-case hex
  maxMembers: number; contribution: bigint; bond: bigint; periodSecs: number; graceSecs: number;
  drawMode: DrawMode; joinMode: JoinMode; status: CircleStatus; currentRound: number;
  joinedMask: bigint; wonMask: bigint; defaultedMask: bigint; bondsHeld: bigint; potHeld: bigint;
  createdAt: number; activatedAt: number;
}

export interface MemberView {
  pda: PublicKey; circle: PublicKey; wallet: PublicKey; index: number; status: MemberStatus;
  bondRemaining: bigint; contributionsPaid: number; coveredCount: number; lateCount: number;
  wonRound: number; joinedAt: number;
}

export interface RoundView {
  pda: PublicKey; circle: PublicKey; number: number; status: RoundStatus; opensAt: number; deadline: number;
  expectedMask: bigint; paidMask: bigint; coveredMask: bigint; collected: bigint; eligibleMask: bigint;
  drawMethod: DrawMethod | null; drawAttempts: number;
  requestSlot: bigint; commitSlot: bigint; entropySlot: bigint; entropy: string; // hex ('' before settle)
  winnerIndex: number | null; // null while NO_WINNER
  pot: bigint; settledAt: number; paidAt: number;
}

export type VerifyCheckId =
  | 'winner-set' | 'in-eligible' | 'recompute' | 'commit-order' | 'deterministic-rule' | 'won-mask';

export interface VerifyResult {
  ok: boolean;
  method: DrawMethod | null;
  recomputed?: { randomnessHex: string; k: number; n: number; winnerIndex: number };
  checks: { id: VerifyCheckId; label: string; pass: boolean; detail?: string }[];
}

export type SafetyTier = 'None' | 'Light' | 'Moderate' | 'Strong';

export interface SafetyProfile {
  n: number;
  pot: bigint; // N*C
  maxExposure: bigint; // (N-1)*C
  exposureByRound: bigint[]; // index r-1 = (N-r)*C
  coveragePct: number; // floor(1000*B/maxExposure)/10
  missedCovered: number; // floor(B/C)
  tier: SafetyTier;
}

/** Display metadata that lives off-chain (Supabase), verified against Circle.metadataHash. */
export interface CircleMeta { name: string; description: string }

/** A circle plus optional verified metadata, for list screens. */
export interface CircleSummary { circle: CircleView; meta: CircleMeta | null }

/** One feed entry, decoded from a program event (DATABASE_DESIGN `activity`). */
export interface ActivityItem {
  signature: string; eventIndex: number; kind: string; // one of EVENTS
  roundNumber: number | null; wallet: PublicKey | null; amount: bigint | null; blockTime: number;
}

/** Inbox entry (DATABASE_DESIGN `notifications`). */
export interface NotificationItem {
  id: string; circle: PublicKey; kind: string; roundNumber: number | null;
  createdAt: number; readAt: number | null;
}
