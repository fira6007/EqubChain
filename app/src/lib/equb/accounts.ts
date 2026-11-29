import type { AccountInfo, Connection, PublicKey } from '@solana/web3.js';
import { BorshAccountsCoder } from '@anchor-lang/core';
import idl from '../../idl/equbchain.json';
import { NO_WINNER, OFFSET_CIRCLE_ORGANIZER, OFFSET_MEMBER_CIRCLE, OFFSET_MEMBER_WALLET, OFFSET_ROUND_CIRCLE, PROGRAM_ID } from './constants';
import { findRoundPda } from './pda';
import type { CircleView, MemberView, RoundView } from './types';

type Raw = Record<string, unknown>;
const coder = new BorshAccountsCoder(idl as never);
const pk = (value: unknown): PublicKey => value as PublicKey;
const u = (value: unknown): bigint => typeof value === 'bigint' ? value : BigInt(String(value));
const n = (value: unknown): number => Number(value);
const field = (raw: Raw, camel: string, snake: string = camel.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`)): unknown => raw[camel] ?? raw[snake];
const enumName = <T extends string>(value: unknown, names: readonly T[]): T => {
  if (typeof value === 'string') return value as T;
  if (typeof value === 'object' && value !== null) { const key = Object.keys(value)[0]; if (key) return key as T; }
  return names[n(value)]!;
};
const hex = (value: unknown): string => Array.from(value as Uint8Array, (x) => Number(x).toString(16).padStart(2, '0')).join('');
const accountData = (info: AccountInfo<Buffer>, name: 'Circle' | 'Member' | 'Round'): Raw => info.data.length >= 8 ? coder.decode(name, (info as { data: Buffer }).data) as Raw : {};

export function decodeCircle(pda: PublicKey, raw: Raw): CircleView {
  return { pda, organizer: pk(field(raw, 'organizer')), circleId: u(field(raw, 'circleId')), mint: pk(field(raw, 'mint')), vault: pk(field(raw, 'vault')), metadataHash: hex(field(raw, 'metadataHash')), maxMembers: n(field(raw, 'maxMembers')), contribution: u(field(raw, 'contribution')), bond: u(field(raw, 'bond')), periodSecs: n(field(raw, 'periodSecs')), graceSecs: n(field(raw, 'graceSecs')), drawMode: enumName(field(raw, 'drawMode'), ['Lottery','Rotation']), joinMode: enumName(field(raw, 'joinMode'), ['Open','InviteOnly']), status: enumName(field(raw, 'status'), ['Forming','Active','Completed','Cancelled']), currentRound: n(field(raw, 'currentRound')), joinedMask: u(field(raw, 'joinedMask')), wonMask: u(field(raw, 'wonMask')), defaultedMask: u(field(raw, 'defaultedMask')), bondsHeld: u(field(raw, 'bondsHeld')), potHeld: u(field(raw, 'potHeld')), createdAt: n(field(raw, 'createdAt')), activatedAt: n(field(raw, 'activatedAt')) };
}
export function decodeMember(pda: PublicKey, raw: Raw): MemberView { return { pda, circle: pk(field(raw, 'circle')), wallet: pk(field(raw, 'wallet')), index: n(field(raw, 'index')), status: enumName(field(raw, 'status'), ['Active','Defaulted']), bondRemaining: u(field(raw, 'bondRemaining')), contributionsPaid: n(field(raw, 'contributionsPaid')), coveredCount: n(field(raw, 'coveredCount')), lateCount: n(field(raw, 'lateCount')), wonRound: n(field(raw, 'wonRound')), joinedAt: n(field(raw, 'joinedAt')) }; }
export function decodeRound(pda: PublicKey, raw: Raw): RoundView { const winnerIndex = n(field(raw, 'winnerIndex')); const drawMethod = field(raw, 'drawMethod'); return { pda, circle: pk(field(raw, 'circle')), number: n(field(raw, 'number')), status: enumName(field(raw, 'status'), ['Collecting','DrawRequested','Drawn','PaidOut']), opensAt: n(field(raw, 'opensAt')), deadline: n(field(raw, 'deadline')), expectedMask: u(field(raw, 'expectedMask')), paidMask: u(field(raw, 'paidMask')), coveredMask: u(field(raw, 'coveredMask')), collected: u(field(raw, 'collected')), eligibleMask: u(field(raw, 'eligibleMask')), drawMethod: drawMethod == null ? null : enumName(drawMethod, ['Lottery','Rotation','Sole','Fallback'] as const), drawAttempts: n(field(raw, 'drawAttempts')), requestSlot: u(field(raw, 'requestSlot')), commitSlot: u(field(raw, 'commitSlot')), entropySlot: u(field(raw, 'entropySlot')), entropy: hex(field(raw, 'entropy')), winnerIndex: winnerIndex === NO_WINNER ? null : winnerIndex, pot: u(field(raw, 'pot')), settledAt: n(field(raw, 'settledAt')), paidAt: n(field(raw, 'paidAt')) }; }

const memcmp = (offset: number, bytes: PublicKey) => ({ memcmp: { offset, bytes: bytes.toBase58() } });
export async function fetchCircle(connection: Connection, pda: PublicKey): Promise<CircleView | null> { const info = await connection.getAccountInfo(pda, 'confirmed'); return info ? decodeCircle(pda, accountData(info, 'Circle')) : null; }
export async function fetchRound(connection: Connection, circle: CircleView, number: number, programId = PROGRAM_ID!): Promise<RoundView | null> { const [pda] = findRoundPda(circle.pda, number, programId); const info = await connection.getAccountInfo(pda, 'confirmed'); return info ? decodeRound(pda, accountData(info, 'Round')) : null; }
export async function fetchMembers(connection: Connection, circle: PublicKey, programId = PROGRAM_ID!): Promise<MemberView[]> { const rows = await connection.getProgramAccounts(programId, { commitment: 'confirmed', filters: [memcmp(OFFSET_MEMBER_CIRCLE, circle)] }); return rows.map(({ pubkey, account }) => decodeMember(pubkey, accountData(account, 'Member'))).sort((a, b) => a.index - b.index); }
export async function fetchRounds(connection: Connection, circle: PublicKey, programId = PROGRAM_ID!): Promise<RoundView[]> { const rows = await connection.getProgramAccounts(programId, { commitment: 'confirmed', filters: [memcmp(OFFSET_ROUND_CIRCLE, circle)] }); return rows.map(({ pubkey, account }) => decodeRound(pubkey, accountData(account, 'Round'))).sort((a, b) => a.number - b.number); }
export async function fetchCirclesByOrganizer(connection: Connection, organizer: PublicKey, programId = PROGRAM_ID!): Promise<CircleView[]> { const rows = await connection.getProgramAccounts(programId, { commitment: 'confirmed', filters: [memcmp(OFFSET_CIRCLE_ORGANIZER, organizer)] }); return rows.map(({ pubkey, account }) => decodeCircle(pubkey, accountData(account, 'Circle'))); }
export async function fetchAllCircles(connection: Connection, programId = PROGRAM_ID!): Promise<CircleView[]> { const discriminator = Uint8Array.from([27, 59, 8, 117, 62, 199, 222, 252]); const rows = await connection.getProgramAccounts(programId, { commitment: 'confirmed' }); return rows.filter(({ account }) => account.data.length >= 8 && discriminator.every((byte, index) => account.data[index] === byte)).map(({ pubkey, account }) => decodeCircle(pubkey, accountData(account, 'Circle'))); }
export async function fetchMembershipsByWallet(connection: Connection, wallet: PublicKey, programId = PROGRAM_ID!): Promise<MemberView[]> { const rows = await connection.getProgramAccounts(programId, { commitment: 'confirmed', filters: [memcmp(OFFSET_MEMBER_WALLET, wallet)] }); return rows.map(({ pubkey, account }) => decodeMember(pubkey, accountData(account, 'Member'))); }
export function subscribeCircle(connection: Connection, circle: PublicKey, onChange: () => void): () => void { const ids: number[] = [connection.onAccountChange(circle, onChange, 'confirmed')]; return () => { for (const id of ids) void connection.removeAccountChangeListener(id); }; }

