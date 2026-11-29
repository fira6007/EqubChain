import 'server-only';
import type { VoiceRequest, VoiceTemplate } from '../api-types';

type Template = (vars: VoiceRequest['vars']) => string;
const clean = (value: string | undefined, max: number, fallback: string): string => (value ?? fallback).replace(/[^\p{L}\p{N} .,\-\u1200-\u137F]/gu, '').slice(0, max);
const templates: Record<VoiceTemplate, { en: Template; am: Template }> = {
  round_open: { en: (v) => `Round ${v.round ?? 1} of ${clean(v.circle, 40, 'your circle')} is open. Please pay ${clean(v.amount, 12, 'the contribution')} USDC.`, am: (v) => `የ${clean(v.circle, 40, 'እቁብ')} ዙር ${v.round ?? 1} ተከፍቷል። ${clean(v.amount, 12, 'የክፍያ')} USDC ይክፈሉ።` },
  payment_due: { en: (v) => `Reminder: ${clean(v.amount, 12, 'the contribution')} USDC is due in ${v.hours ?? 24} hours for ${clean(v.circle, 40, 'your circle')}.`, am: (v) => `ማስታወሻ፦ ${clean(v.circle, 40, 'እቁብ')} ውስጥ ${clean(v.amount, 12, 'የክፍያ')} USDC በ${v.hours ?? 24} ሰዓት ውስጥ ይከፈላል።` },
  draw_result: { en: (v) => `${clean(v.name, 24, 'A member')} won round ${v.round ?? 1} of ${clean(v.circle, 40, 'your circle')}. You can verify the draw in the app.`, am: (v) => `${clean(v.name, 24, 'አባል')} የ${clean(v.circle, 40, 'እቁብ')} ዙር ${v.round ?? 1} አሸነፈ።` },
  payout_sent: { en: (v) => `${clean(v.amount, 12, 'Your payout')} USDC has been sent to ${clean(v.name, 24, 'the winner')}.`, am: (v) => `${clean(v.amount, 12, 'ክፍያ')} USDC ለ${clean(v.name, 24, 'አሸናፊው')} ተልኳል።` },
  circle_complete: { en: (v) => `${clean(v.circle, 40, 'Your circle')} is complete. You can claim your security deposit now.`, am: (v) => `${clean(v.circle, 40, 'እቁብ')} ተጠናቋል። የዋስትና ገንዘብዎን መጠየቅ ይችላሉ።` },
  bond_covered: { en: (v) => `A missed payment from ${clean(v.name, 24, 'a member')} was covered from their deposit: ${clean(v.amount, 12, 'the covered amount')} USDC.`, am: (v) => `የ${clean(v.name, 24, 'አባል')} ያልተከፈለ ክፍያ ከዋስትናው ተሸፍኗል፦ ${clean(v.amount, 12, 'መጠን')} USDC።` },
};
export function renderVoiceText(request: VoiceRequest): string { return templates[request.template][request.locale](request.vars); }

