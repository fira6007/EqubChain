import { NextResponse } from 'next/server';
import { ChainEqubClient } from '@/lib/equb/chain-client';
import { keeperSigner, nextKeeperAction } from '@/lib/server/keeper';
import { env } from '@/lib/server/env';
import { jsonError } from '@/lib/server/json';

export const runtime = 'nodejs';
export async function POST(request: Request) { const authorization = request.headers.get('authorization'); if (!env.CRON_SECRET || authorization !== `Bearer ${env.CRON_SECRET}`) return jsonError('UNAUTHORIZED', 'Cron authorization required.', 401); try { const client = new ChainEqubClient(); const signer = keeperSigner(); const circles = await client.getOpenCircles(); const txs: { circle: string; action: string; signature: string }[] = []; const errors: string[] = []; for (const item of circles.slice(0, 20)) { try { const result = await nextKeeperAction(client, signer, item.circle.pda); if (result.signature) txs.push({ circle: item.circle.pda.toBase58(), action: result.action, signature: result.signature }); } catch (error) { errors.push(error instanceof Error ? error.message : 'keeper error'); } } return NextResponse.json({ circles: circles.length, txs, notifications: 0, errors }); } catch (error) { return jsonError('INTERNAL', error instanceof Error ? error.message : 'Keeper failed.', 500); } }

