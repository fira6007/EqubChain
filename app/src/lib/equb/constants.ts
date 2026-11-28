// SHARED CONTRACT — mirrors SRS §1.2 and programs/equbchain/src/constants.rs (AR-7).
// Change only with all three team members agreeing; see docs/TEAM_PLAN.md §4.
import { PublicKey } from '@solana/web3.js';

export const MIN_MEMBERS = 2;
export const MAX_MEMBERS = 32;
export const WEEK_SECS = 604_800;
export const MONTH_SECS = 2_592_000;
export const DEMO_MIN_PERIOD_SECS = 30;
export const COMMIT_DELAY_SLOTS = 3n;
export const SETTLE_WINDOW_SLOTS = 150n;
export const MAX_DRAW_ATTEMPTS = 5;
export const DRAW_DOMAIN = 'EQUBCHAIN:DRAW:V1';
export const METADATA_DOMAIN = 'EQUBCHAIN:META:V1';
export const NO_WINNER = 255;

// PDA seeds (SRS §1.1)
export const SEED_CIRCLE = 'circle';
export const SEED_VAULT = 'vault';
export const SEED_MEMBER = 'member';
export const SEED_ROUND = 'round';
export const SEED_INVITE = 'invite';

// Account sizes incl. 8-byte discriminator (ARCHITECTURE §5.1, golden-vectors.json)
export const ACCOUNT_SIZES = { Circle: 232, Member: 95, Round: 182, Invite: 81, Vault: 165 } as const;

// getProgramAccounts memcmp offsets (API_SPEC §1.2)
export const OFFSET_CIRCLE_ORGANIZER = 11;
export const OFFSET_MEMBER_CIRCLE = 9;
export const OFFSET_MEMBER_WALLET = 41;
export const OFFSET_ROUND_CIRCLE = 9;

export const TOKEN_DECIMALS = 6;

// Enum order is normative (SRS §1.1). Index = on-chain u8 value. Never reorder.
export const CIRCLE_STATUS = ['Forming', 'Active', 'Completed', 'Cancelled'] as const;
export const ROUND_STATUS = ['Collecting', 'DrawRequested', 'Drawn', 'PaidOut'] as const;
export const MEMBER_STATUS = ['Active', 'Defaulted'] as const;
export const DRAW_MODE = ['Lottery', 'Rotation'] as const;
export const JOIN_MODE = ['Open', 'InviteOnly'] as const;
export const DRAW_METHOD = ['Lottery', 'Rotation', 'Sole', 'Fallback'] as const;

export const INSTRUCTIONS = [
  'create_circle', 'create_invite', 'join_circle', 'leave_circle', 'cancel_circle', 'activate_circle',
  'contribute', 'cover_missed', 'request_draw', 'settle_draw', 'payout', 'open_next_round', 'claim_bond',
] as const;

export const EVENTS = [
  'CircleCreated', 'InviteCreated', 'MemberJoined', 'MemberLeft', 'CircleCancelled', 'CircleActivated',
  'RoundOpened', 'ContributionMade', 'MissedCovered', 'MemberDefaulted', 'DrawRequested', 'DrawSettled',
  'PayoutSent', 'CircleCompleted', 'BondClaimed',
] as const;

/** Reads a public env var; returns null when unset so mock mode works without a deployed program. */
function envKey(value: string | undefined): PublicKey | null {
  return value ? new PublicKey(value) : null;
}

export const CLUSTER = process.env.NEXT_PUBLIC_CLUSTER ?? 'devnet';
export const RPC_URL = process.env.NEXT_PUBLIC_RPC_URL ?? 'https://api.devnet.solana.com';
export const PROGRAM_ID = envKey(process.env.NEXT_PUBLIC_PROGRAM_ID);
export const USDC_MINT = envKey(process.env.NEXT_PUBLIC_USDC_MINT);
