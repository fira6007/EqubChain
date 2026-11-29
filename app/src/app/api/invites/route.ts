import { randomInt } from 'node:crypto';
import { NextResponse } from 'next/server';
import { z } from 'zod';
import { PublicKey } from '@solana/web3.js';
import { env } from '@/lib/server/env';
import { jsonError } from '@/lib/server/json';
import { verifySignedRequest } from '@/lib/server/signed-auth';
import { createServiceSupabase } from '@/lib/supabase/server';
import { createConnection } from '@/lib/equb/program';
import { fetchCircle, fetchMembers } from '@/lib/equb/accounts';
import { PROGRAM_ID } from '@/lib/equb/constants';

const schema = z.object({ circle: z.string().min(32).max(44), wallet: z.string().min(32).max(44), message: z.string(), signature: z.string() }).strict();
const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789';
const code = () => Array.from({ length: 8 }, () => alphabet[randomInt(alphabet.length)]).join('');
export const runtime = 'nodejs';

export async function POST(request: Request) {
  try {
    const input = schema.parse(await request.json()); const auth = verifySignedRequest(input, 'invite.create'); if (auth.wallet.toBase58() !== input.wallet) return jsonError('UNAUTHORIZED', 'Wallet mismatch.', 401); if (!PROGRAM_ID) return jsonError('INTERNAL', 'Program is not configured.', 500);
    const circleKey = new PublicKey(input.circle); const circle = await fetchCircle(createConnection(), circleKey); if (!circle || circle.status !== 'Forming') return jsonError('FORBIDDEN', 'Invites are only available for forming circles.', 403); const members = await fetchMembers(createConnection(), circleKey, PROGRAM_ID); if (circle.organizer.toBase58() !== input.wallet && !members.some((member) => member.wallet.toBase58() === input.wallet)) return jsonError('FORBIDDEN', 'Only circle members can create invites.', 403);
    const supabase = createServiceSupabase(); const existing = await supabase.from('invite_links').select('code').eq('circle_pda', input.circle); if (existing.data && existing.data.length >= 5) return jsonError('RATE_LIMITED', 'This circle already has five active invite links.', 429);
    const inviteCode = code(); const created = await supabase.from('invite_links').insert({ code: inviteCode, circle_pda: input.circle, created_by: input.wallet, expires_at: new Date(Date.now() + 7 * 86_400_000).toISOString() }); if (created.error) return jsonError('UPSTREAM_ERROR', 'Could not create invite.', 502); return NextResponse.json({ code: inviteCode, url: `${env.NEXT_PUBLIC_APP_URL}/j/${inviteCode}` }, { status: 201 });
  } catch (error) { return jsonError('BAD_REQUEST', error instanceof Error ? error.message : 'Invalid request.', 400); }
}
