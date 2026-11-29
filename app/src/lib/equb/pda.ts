import { PublicKey } from '@solana/web3.js';
import { SEED_CIRCLE, SEED_INVITE, SEED_MEMBER, SEED_ROUND, SEED_VAULT } from './constants';

const u64le = (value: bigint): Buffer => { const b = Buffer.alloc(8); b.writeBigUInt64LE(value); return b; };
const u8 = (value: number): Buffer => Buffer.from([value & 0xff]);

export const findCirclePda = (organizer: PublicKey, circleId: bigint, programId: PublicKey): [PublicKey, number] => PublicKey.findProgramAddressSync([Buffer.from(SEED_CIRCLE), organizer.toBuffer(), u64le(circleId)], programId);
export const findVaultPda = (circle: PublicKey, programId: PublicKey): [PublicKey, number] => PublicKey.findProgramAddressSync([Buffer.from(SEED_VAULT), circle.toBuffer()], programId);
export const findMemberPda = (circle: PublicKey, wallet: PublicKey, programId: PublicKey): [PublicKey, number] => PublicKey.findProgramAddressSync([Buffer.from(SEED_MEMBER), circle.toBuffer(), wallet.toBuffer()], programId);
export const findRoundPda = (circle: PublicKey, number: number, programId: PublicKey): [PublicKey, number] => PublicKey.findProgramAddressSync([Buffer.from(SEED_ROUND), circle.toBuffer(), u8(number)], programId);
export const findInvitePda = (circle: PublicKey, invitee: PublicKey, programId: PublicKey): [PublicKey, number] => PublicKey.findProgramAddressSync([Buffer.from(SEED_INVITE), circle.toBuffer(), invitee.toBuffer()], programId);

