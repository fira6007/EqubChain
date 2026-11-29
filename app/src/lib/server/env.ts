import 'server-only';
import { z } from 'zod';

const optionalString = z.preprocess((value) => value === '' ? undefined : value, z.string().optional());
const optionalUrl = z.preprocess((value) => value === '' ? undefined : value, z.string().url().optional());
const schema = z.object({
  NEXT_PUBLIC_CLUSTER: z.string().default('devnet'), NEXT_PUBLIC_RPC_URL: z.string().url().default('https://api.devnet.solana.com'),
  NEXT_PUBLIC_PROGRAM_ID: z.preprocess((value) => value === '' ? undefined : value, z.string().min(32).optional()), NEXT_PUBLIC_USDC_MINT: z.preprocess((value) => value === '' ? undefined : value, z.string().min(32).optional()), NEXT_PUBLIC_APP_URL: z.preprocess((value) => value === '' ? undefined : value, z.string().url().default('http://localhost:3000')),
  NEXT_PUBLIC_SUPABASE_URL: optionalUrl, NEXT_PUBLIC_SUPABASE_ANON_KEY: optionalString, SUPABASE_SERVICE_ROLE_KEY: optionalString, CRON_SECRET: optionalString,
  FAUCET_SECRET_KEY: optionalString, KEEPER_SECRET_KEY: optionalString, ELEVENLABS_API_KEY: optionalString, ELEVENLABS_VOICE_ID_EN: optionalString, ELEVENLABS_VOICE_ID_AM: optionalString, ELEVENLABS_MODEL_ID: z.preprocess((value) => value === '' ? undefined : value, z.string().default('eleven_v4')),
});
export const env = schema.parse(process.env);

