import { NextResponse } from 'next/server';
import { z } from 'zod';
import { createServiceSupabase } from '@/lib/supabase/server';
import { jsonError } from '@/lib/server/json';
import { verifySignedRequest } from '@/lib/server/signed-auth';

const schema = z.object({ wallet: z.string().min(32).max(44), message: z.string(), signature: z.string(), displayName: z.string().min(1).max(24).optional(), avatar: z.string().max(500).optional(), locale: z.enum(['en', 'am']).optional() }).strict();
export const runtime = 'nodejs';
export async function POST(request: Request) {
  try { const input = schema.parse(await request.json()); const token = request.headers.get('authorization')?.replace(/^Bearer\s+/i, ''); if (!token) return jsonError('UNAUTHORIZED', 'A Supabase session is required.', 401); const supabase = createServiceSupabase(); const session = await supabase.auth.getUser(token); if (session.error || !session.data.user) return jsonError('UNAUTHORIZED', 'Invalid Supabase session.', 401); const auth = verifySignedRequest(input, 'profile.upsert'); if (auth.wallet.toBase58() !== input.wallet) return jsonError('UNAUTHORIZED', 'Wallet mismatch.', 401); const result = await supabase.from('profiles').upsert({ user_id: session.data.user.id, wallet: input.wallet, ...(input.displayName === undefined ? {} : { display_name: input.displayName }), ...(input.avatar === undefined ? {} : { avatar: input.avatar }), ...(input.locale === undefined ? {} : { locale: input.locale }) }); if (result.error) return jsonError('UPSTREAM_ERROR', 'Could not save profile.', 502); return NextResponse.json({ ok: true }); } catch (error) { return jsonError('BAD_REQUEST', error instanceof Error ? error.message : 'Invalid profile request.', 400); }
}

