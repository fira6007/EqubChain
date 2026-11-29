import { NextResponse } from 'next/server';
import { z } from 'zod';
import { createServiceSupabase } from '@/lib/supabase/server';
import { jsonError } from '@/lib/server/json';

export const runtime = 'nodejs';
export async function GET(_request: Request, context: { params: Promise<{ code: string }> }) {
  try { const { code } = await context.params; z.string().regex(/^[A-Za-z0-9]{8}$/).parse(code); const result = await createServiceSupabase().from('invite_links').select('circle_pda,expires_at').eq('code', code).maybeSingle(); if (result.error) return jsonError('UPSTREAM_ERROR', 'Invite lookup failed.', 502); if (!result.data || (result.data.expires_at && new Date(String(result.data.expires_at)).getTime() < Date.now())) return jsonError('NOT_FOUND', 'Invite not found.', 404); return NextResponse.json({ circle: String(result.data.circle_pda) }); } catch (error) { return jsonError('BAD_REQUEST', error instanceof Error ? error.message : 'Invalid invite code.', 400); }
}

