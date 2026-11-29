import { sha256 } from '@noble/hashes/sha256';
import { NextResponse } from 'next/server';
import { z } from 'zod';
import { env } from '@/lib/server/env';
import { jsonError } from '@/lib/server/json';
import { renderVoiceText } from '@/lib/server/templates';
import { createServiceSupabase } from '@/lib/supabase/server';

const schema = z.object({
  template: z.enum(['round_open', 'payment_due', 'draw_result', 'payout_sent', 'circle_complete', 'bond_covered']),
  locale: z.enum(['en', 'am']),
  vars: z.object({ name: z.string().max(24).optional(), amount: z.string().max(12).optional(), circle: z.string().max(40).optional(), round: z.number().int().optional(), hours: z.number().int().optional() }).strict(),
}).strict();
const hex = (value: Uint8Array) => Array.from(value, (byte) => byte.toString(16).padStart(2, '0')).join('');
export const runtime = 'nodejs';

export async function POST(request: Request) {
  try {
    const input = schema.parse(await request.json()); const text = renderVoiceText(input); const voiceId = input.locale === 'am' ? env.ELEVENLABS_VOICE_ID_AM : env.ELEVENLABS_VOICE_ID_EN;
    if (!voiceId || !env.ELEVENLABS_API_KEY) return jsonError('UPSTREAM_ERROR', 'Voice service is not configured.', 502);
    const model = env.ELEVENLABS_MODEL_ID; const hash = hex(sha256(new TextEncoder().encode(`${input.locale}|${voiceId}|${model}|${text}`))); const supabase = createServiceSupabase();
    const cached = await supabase.from('voice_clips').select('storage_path').eq('hash', hash).maybeSingle();
    if (cached.data?.storage_path) { const url = supabase.storage.from('voice-clips').getPublicUrl(String(cached.data.storage_path)).data.publicUrl; return NextResponse.json({ url, cached: true, text }); }
    const response = await fetch(`https://api.elevenlabs.io/v1/text-to-speech/${encodeURIComponent(voiceId)}?output_format=mp3_22050_32`, { method: 'POST', headers: { 'xi-api-key': env.ELEVENLABS_API_KEY, 'content-type': 'application/json' }, body: JSON.stringify({ text, model_id: model }) });
    if (!response.ok) return jsonError('UPSTREAM_ERROR', 'Voice provider failed.', 502);
    const audio = Buffer.from(await response.arrayBuffer()); const storagePath = `${hash}.mp3`; const upload = await supabase.storage.from('voice-clips').upload(storagePath, audio, { contentType: 'audio/mpeg', upsert: true }); if (upload.error) return jsonError('UPSTREAM_ERROR', 'Voice storage failed.', 502);
    const inserted = await supabase.from('voice_clips').insert({ hash, locale: input.locale, template: input.template, text, voice_id: voiceId, model_id: model, storage_path: storagePath, bytes: audio.byteLength }); if (inserted.error) return jsonError('UPSTREAM_ERROR', 'Voice metadata storage failed.', 502);
    const url = supabase.storage.from('voice-clips').getPublicUrl(storagePath).data.publicUrl; return NextResponse.json({ url, cached: false, text });
  } catch (error) { return jsonError('BAD_REQUEST', error instanceof Error ? error.message : 'Invalid request.', 400); }
}

