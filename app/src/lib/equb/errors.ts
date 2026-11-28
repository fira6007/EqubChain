// SHARED CONTRACT — EqubError catalogue (SRS §9). Order is normative: code = 6000 + index.
export const EQUB_ERRORS = [
  'InvalidMemberCount', 'InvalidContribution', 'InvalidPeriod', 'InvalidGrace', 'InvalidBond',
  'MathOverflow', 'NotOrganizer', 'CircleNotForming', 'CircleNotActive', 'CircleFull',
  'NotInvited', 'InvalidTokenAccount', 'NotReadyToActivate', 'NotExpectedThisRound', 'AlreadyResolved',
  'RoundNotCollecting', 'GraceNotOver', 'RoundNotReady', 'DrawNotRequested', 'DrawTooEarly',
  'DrawWindowExpired', 'DrawWindowStillOpen', 'SlotHashUnavailable', 'RoundNotDrawn', 'NoEligibleMembers',
  'RoundNotPaidOut', 'TooEarlyForNextRound', 'NotClaimable', 'WrongRound', 'CoverOutOfOrder',
] as const;

export type EqubErrorName = (typeof EQUB_ERRORS)[number];
export const EQUB_ERROR_BASE = 6000;

export interface ParsedEqubError { code: number; name: EqubErrorName; i18nKey: string }

const lowerFirst = (s: string) => s.charAt(0).toLowerCase() + s.slice(1);

export function equbErrorByCode(code: number): ParsedEqubError | null {
  const name = EQUB_ERRORS[code - EQUB_ERROR_BASE];
  return name ? { code, name, i18nKey: `errors.${lowerFirst(name)}` } : null;
}

/** Extracts an EqubError from an Anchor error object or from transaction logs (API_SPEC §1.7). */
export function parseEqubError(e: unknown): ParsedEqubError | null {
  if (typeof e === 'object' && e !== null) {
    const anchorCode = (e as { error?: { errorCode?: { number?: unknown } } }).error?.errorCode?.number;
    if (typeof anchorCode === 'number') return equbErrorByCode(anchorCode);
    const logs = (e as { logs?: unknown }).logs;
    if (Array.isArray(logs)) {
      const parsed = parseEqubError(logs.join('\n'));
      if (parsed) return parsed;
    }
  }
  const text = typeof e === 'string' ? e : e instanceof Error ? e.message : '';
  const m = /custom program error: 0x([0-9a-f]+)/i.exec(text);
  return m?.[1] ? equbErrorByCode(parseInt(m[1], 16)) : null;
}
