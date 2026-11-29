import 'server-only';
import { NextResponse } from 'next/server';
import type { ApiErrorCode } from '../api-types';
export function jsonError(code: ApiErrorCode, message: string, status: number, retryAfterSec?: number): NextResponse { return NextResponse.json({ error: { code, message, ...(retryAfterSec === undefined ? {} : { retryAfterSec }) } }, { status }); }
export function parseJson<T>(request: Request, schema: { parse(input: unknown): T }): Promise<T> { return request.json().then((value) => schema.parse(value)); }

