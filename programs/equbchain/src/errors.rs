use anchor_lang::prelude::*;

#[error_code]
pub enum EqubError {
    #[msg("N outside 2..=32")]
    InvalidMemberCount, // 6000
    #[msg("C == 0")]
    InvalidContribution, // 6001
    #[msg("period not allowed in this build")]
    InvalidPeriod, // 6002
    #[msg("grace_secs > period_secs")]
    InvalidGrace, // 6003
    #[msg("bond > N×C")]
    InvalidBond, // 6004
    #[msg("checked arithmetic failed")]
    MathOverflow, // 6005
    #[msg("signer is not circle.organizer")]
    NotOrganizer, // 6006
    #[msg("action requires Forming")]
    CircleNotForming, // 6007
    #[msg("action requires Active")]
    CircleNotActive, // 6008
    #[msg("no free seat")]
    CircleFull, // 6009
    #[msg("InviteOnly without invite")]
    NotInvited, // 6010
    #[msg("wrong mint/owner or frozen")]
    InvalidTokenAccount, // 6011
    #[msg("joined_mask != full(N)")]
    NotReadyToActivate, // 6012
    #[msg("member not in expected_mask")]
    NotExpectedThisRound, // 6013
    #[msg("paid/covered/defaulted already")]
    AlreadyResolved, // 6014
    #[msg("round status != Collecting")]
    RoundNotCollecting, // 6015
    #[msg("now <= deadline + grace")]
    GraceNotOver, // 6016
    #[msg("unresolved expected members remain")]
    RoundNotReady, // 6017
    #[msg("settle_draw without request")]
    DrawNotRequested, // 6018
    #[msg("slot <= commit_slot")]
    DrawTooEarly, // 6019
    #[msg("slot > commit_slot + window")]
    DrawWindowExpired, // 6020
    #[msg("re-request before expiry")]
    DrawWindowStillOpen, // 6021
    #[msg("no entry with slot >= commit_slot")]
    SlotHashUnavailable, // 6022
    #[msg("payout before a winner exists")]
    RoundNotDrawn, // 6023
    #[msg("eligible set empty")]
    NoEligibleMembers, // 6024
    #[msg("open_next_round before payout")]
    RoundNotPaidOut, // 6025
    #[msg("now < prev.deadline")]
    TooEarlyForNextRound, // 6026
    #[msg("circle not Completed/Cancelled")]
    NotClaimable, // 6027
    #[msg("round account != circle.current_round")]
    WrongRound, // 6028
    #[msg("cover_missed target is not the lowest-index unresolved member")]
    CoverOutOfOrder, // 6029
}
