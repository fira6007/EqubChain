// OWNER: Member 3 (SDK & Backend). Real implementation of EqubClient on top of
// pda/accounts/ix/bundles/draw + the /api/* routes. Task S-09 in docs/team/MEMBER_3_SDK_BACKEND.md.
import { Connection, PublicKey, Transaction, TransactionInstruction } from '@solana/web3.js';
import type { EqubClient, EqubSigner, CreateCircleInput, DrawProgress, TxOptions } from './client';
import { EqubClientError } from './client';
import { PROGRAM_ID, USDC_MINT } from './constants';
import { fetchAllCircles, fetchCircle, fetchMembers, fetchMembershipsByWallet, fetchRound, fetchRounds, subscribeCircle } from './accounts';
import { createConnection } from './program';
import { findCirclePda } from './pda';
import { activateCircleIx, cancelCircleIx, claimBondIx, contributeIx, coverMissedIx, createCircleIx, createInviteIx, joinCircleIx, leaveCircleIx, openNextRoundIx, payoutIx, requestDrawIx, settleDrawIx } from './ix';
import { verifyRound } from './draw';
import { metadataHash } from './format';
import { createInvite as createInviteLink, faucet, ingest, voice } from '../api';
import type { ActivityItem, CircleSummary, NotificationItem, VerifyResult } from './types';
import type { FaucetResponse, InviteLinkResponse, VoiceRequest, VoiceResponse } from '../api-types';
import { createBrowserSupabase } from '../supabase/browser';

export class ChainEqubClient implements EqubClient {
  readonly mode = 'chain' as const;
  constructor(readonly connection: Connection = createConnection(), readonly programId: PublicKey = PROGRAM_ID ?? (() => { throw new EqubClientError('errors.notConfigured'); })()) {}
  private async send(signer: EqubSigner, ix: TransactionInstruction, opts?: TxOptions) { opts?.onStatus?.('signing'); const tx = new Transaction().add(ix); tx.feePayer = signer.publicKey; tx.recentBlockhash = (await this.connection.getLatestBlockhash('confirmed')).blockhash; const signed = await signer.signTransaction(tx); opts?.onStatus?.('sending'); const signature = await this.connection.sendRawTransaction(signed.serialize()); opts?.onStatus?.('confirming'); await this.connection.confirmTransaction(signature, 'confirmed'); opts?.onStatus?.('done'); void ingest(signature).catch(() => undefined); return { signature }; }
  getCircle(c: PublicKey) { return fetchCircle(this.connection, c); }
  getCircleMeta() { return Promise.resolve(null); }
  getMembers(c: PublicKey) { return fetchMembers(this.connection, c, this.programId); }
  async getRound(c: PublicKey, n: number) { const circle = await this.getCircle(c); return circle ? fetchRound(this.connection, circle, n, this.programId) : null; }
  getRounds(c: PublicKey) { return fetchRounds(this.connection, c, this.programId); }
  async getMyCircles(wallet: PublicKey): Promise<CircleSummary[]> { const memberships = await fetchMembershipsByWallet(this.connection, wallet, this.programId); const circles = await Promise.all(memberships.map((member) => this.getCircle(member.circle))); return circles.filter((circle): circle is NonNullable<typeof circle> => circle !== null).map((circle) => ({ circle, meta: null })); }
  async getOpenCircles(): Promise<CircleSummary[]> { const circles = await fetchAllCircles(this.connection, this.programId); return circles.filter((circle) => circle.status === 'Forming' || circle.status === 'Active').sort((a, b) => b.createdAt - a.createdAt).slice(0, 20).map((circle) => ({ circle, meta: null })); }
  async getActivity(circle: PublicKey): Promise<ActivityItem[]> {
    const supabase = createBrowserSupabase();
    if (!supabase) return [];
    const result = await supabase.from('activity').select('*').eq('circle_pda', circle.toBase58()).order('block_time', { ascending: false }).order('id', { ascending: false }).limit(30);
    if (result.error) throw new EqubClientError('errors.internal', result.error.message);
    return (result.data as unknown as Array<Record<string, unknown>>).map((row) => ({
      signature: String(row.signature), eventIndex: Number(row.event_index), kind: String(row.kind),
      roundNumber: row.round_number == null ? null : Number(row.round_number), wallet: row.actor ? new PublicKey(String(row.actor)) : null,
      amount: row.amount == null ? null : BigInt(String(row.amount)), blockTime: Math.floor(new Date(String(row.block_time)).getTime() / 1000),
    }));
  }
  async getNotifications(wallet: PublicKey): Promise<NotificationItem[]> {
    const supabase = createBrowserSupabase();
    if (!supabase) return [];
    const result = await supabase.from('notifications').select('*').eq('wallet', wallet.toBase58()).order('created_at', { ascending: false }).limit(50);
    if (result.error) throw new EqubClientError('errors.internal', result.error.message);
    return (result.data as unknown as Array<Record<string, unknown>>).map((row) => ({
      id: String(row.id), circle: new PublicKey(String(row.circle_pda)), kind: String(row.kind),
      roundNumber: row.round_number == null ? null : Number(row.round_number), createdAt: Math.floor(new Date(String(row.created_at)).getTime() / 1000),
      readAt: row.read_at == null ? null : Math.floor(new Date(String(row.read_at)).getTime() / 1000),
    }));
  }
  async markNotificationRead(id: string): Promise<void> {
    const supabase = createBrowserSupabase();
    if (!supabase) return;
    const result = await supabase.from('notifications').update({ read_at: new Date().toISOString() }).eq('id', id);
    if (result.error) throw new EqubClientError('errors.internal', result.error.message);
  }
  async getTokenBalance(wallet: PublicKey) { if (!USDC_MINT) throw new EqubClientError('errors.notConfigured'); const { getAssociatedTokenAddressSync } = await import('@solana/spl-token'); const ata = getAssociatedTokenAddressSync(USDC_MINT, wallet); return BigInt((await this.connection.getTokenAccountBalance(ata)).value.amount); }
  getSlot() { return this.connection.getSlot('confirmed').then(BigInt); }
  subscribeCircle(c: PublicKey, cb: () => void) { return subscribeCircle(this.connection, c, cb); }
  async createCircle(s: EqubSigner, input: CreateCircleInput, o?: TxOptions) { if (!USDC_MINT) throw new EqubClientError('errors.notConfigured'); const circleId = BigInt(Date.now()); const [circle] = findCirclePda(s.publicKey, circleId, this.programId); const result = await this.send(s, createCircleIx({ ...input, organizer: s.publicKey, circleId, mint: USDC_MINT, metadataHash: metadataHash(input.name, input.description) }, this.programId), o); return { ...result, circle }; }
  createInvite(s: EqubSigner, c: PublicKey, i: PublicKey, o?: TxOptions) { return this.send(s, createInviteIx({ organizer: s.publicKey, circle: c, invitee: i }, this.programId), o); }
  async joinCircle(s: EqubSigner, c: PublicKey, o?: TxOptions) { const circle = await this.must(c); return this.send(s, joinCircleIx({ wallet: s.publicKey, circle, useInvite: circle.joinMode === 'InviteOnly' }, this.programId), o); }
  async leaveCircle(s: EqubSigner, c: PublicKey, o?: TxOptions) { return this.send(s, leaveCircleIx({ wallet: s.publicKey, circle: await this.must(c) }, this.programId), o); }
  cancelCircle(s: EqubSigner, c: PublicKey, o?: TxOptions) { return this.send(s, cancelCircleIx({ organizer: s.publicKey, circle: c }, this.programId), o); }
  async activateCircle(s: EqubSigner, c: PublicKey, o?: TxOptions) { return this.send(s, activateCircleIx({ payer: s.publicKey, circle: await this.must(c) }, this.programId), o); }
  async contribute(s: EqubSigner, c: PublicKey, o?: TxOptions) { return this.send(s, contributeIx({ wallet: s.publicKey, circle: await this.must(c) }, this.programId), o); }
  async coverMissed(s: EqubSigner, c: PublicKey, targetWallet: PublicKey, o?: TxOptions) { return this.send(s, coverMissedIx({ caller: s.publicKey, circle: await this.must(c), targetWallet }, this.programId), o); }
  async requestDraw(s: EqubSigner, c: PublicKey, o?: TxOptions) { return this.send(s, requestDrawIx({ caller: s.publicKey, circle: await this.must(c) }, this.programId), o); }
  async getDrawProgress(c: PublicKey): Promise<DrawProgress | null> { const circle = await this.must(c); const round = await this.getRound(c, circle.currentRound); return round ? { currentSlot: await this.getSlot(), commitSlot: round.commitSlot, windowEndsSlot: round.commitSlot + 150n } : null; }
  async settleAndPayout(s: EqubSigner, c: PublicKey, o?: TxOptions) { const circle = await this.must(c); const round = await this.getRound(c, circle.currentRound); if (!round || round.winnerIndex === null) throw new EqubClientError('errors.roundNotDrawn'); const member = (await this.getMembers(c)).find((m) => m.index === round.winnerIndex); if (!member) throw new EqubClientError('errors.noEligibleMembers'); const result = await this.send(s, settleDrawIx({ caller: s.publicKey, circle }, this.programId), o); return { ...result, winnerIndex: member.index }; }
  async payout(s: EqubSigner, c: PublicKey, o?: TxOptions) { const circle = await this.must(c); const round = await this.getRound(c, circle.currentRound); const member = (await this.getMembers(c)).find((m) => m.index === round?.winnerIndex); if (!member) throw new EqubClientError('errors.roundNotDrawn'); return this.send(s, payoutIx({ caller: s.publicKey, circle, winnerWallet: member.wallet }, this.programId), o); }
  async openNextRound(s: EqubSigner, c: PublicKey, o?: TxOptions) { return this.send(s, openNextRoundIx({ payer: s.publicKey, circle: await this.must(c) }, this.programId), o); }
  async claimBond(s: EqubSigner, c: PublicKey, o?: TxOptions) { return this.send(s, claimBondIx({ wallet: s.publicKey, circle: await this.must(c) }, this.programId), o); }
  async verifyRound(c: PublicKey, n: number): Promise<VerifyResult> { const circle = await this.must(c); const round = await this.getRound(c, n); if (!round) throw new EqubClientError('errors.notFound'); return verifyRound(circle, round); }
  faucet(w: PublicKey): Promise<FaucetResponse> { return faucet(w); }
  voice(r: VoiceRequest): Promise<VoiceResponse> { return voice(r); }
  createInviteLink(signer: EqubSigner, circle: PublicKey): Promise<InviteLinkResponse> { return createInviteLink(signer, circle); }
  async resolveInviteCode(code: string): Promise<PublicKey | null> {
    if (!/^[A-Za-z0-9]{8}$/.test(code)) return null;
    const response = await fetch(`/api/invites/${encodeURIComponent(code)}`);
    if (response.status === 404) return null;
    if (!response.ok) throw new EqubClientError('errors.internal', `Invite lookup failed (${response.status}).`);
    const body = await response.json() as { circle?: string };
    return body.circle ? new PublicKey(body.circle) : null;
  }
  private async must(c: PublicKey) { const circle = await this.getCircle(c); if (!circle) throw new EqubClientError('errors.notFound'); return circle; }
}
export function createChainEqubClient(): EqubClient { return new ChainEqubClient(); }
