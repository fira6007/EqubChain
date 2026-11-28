use crate::state::enums::{DrawMethod, DrawMode, JoinMode};
use anchor_lang::prelude::*;

#[event]
pub struct CircleCreated {
    pub circle: Pubkey,
    pub organizer: Pubkey,
    pub mint: Pubkey,
    pub max_members: u8,
    pub contribution: u64,
    pub bond: u64,
    pub period_secs: u32,
    pub grace_secs: u32,
    pub draw_mode: DrawMode,
    pub join_mode: JoinMode,
    pub metadata_hash: [u8; 32],
}

#[event]
pub struct InviteCreated {
    pub circle: Pubkey,
    pub invitee: Pubkey,
}

#[event]
pub struct MemberJoined {
    pub circle: Pubkey,
    pub wallet: Pubkey,
    pub index: u8,
    pub bond: u64,
    pub joined_count: u8,
}

#[event]
pub struct MemberLeft {
    pub circle: Pubkey,
    pub wallet: Pubkey,
    pub index: u8,
    pub refunded: u64,
}

#[event]
pub struct CircleCancelled {
    pub circle: Pubkey,
}

#[event]
pub struct CircleActivated {
    pub circle: Pubkey,
    pub activated_at: i64,
}

#[event]
pub struct RoundOpened {
    pub circle: Pubkey,
    pub round_number: u8,
    pub opens_at: i64,
    pub deadline: i64,
    pub expected_mask: u64,
}

#[event]
pub struct ContributionMade {
    pub circle: Pubkey,
    pub round_number: u8,
    pub wallet: Pubkey,
    pub index: u8,
    pub amount: u64,
    pub late: bool,
    pub collected: u64,
}

#[event]
pub struct MissedCovered {
    pub circle: Pubkey,
    pub round_number: u8,
    pub wallet: Pubkey,
    pub index: u8,
    pub amount: u64,
    pub partial: bool,
}

#[event]
pub struct MemberDefaulted {
    pub circle: Pubkey,
    pub round_number: u8,
    pub wallet: Pubkey,
    pub index: u8,
    pub forfeited: u64,
}

#[event]
pub struct DrawRequested {
    pub circle: Pubkey,
    pub round_number: u8,
    pub eligible_mask: u64,
    pub request_slot: u64,
    pub commit_slot: u64,
    pub attempt: u8,
}

#[event]
pub struct DrawSettled {
    pub circle: Pubkey,
    pub round_number: u8,
    pub winner_index: u8,
    pub method: DrawMethod,
    pub eligible_mask: u64,
    pub entropy_slot: u64,
    pub entropy: [u8; 32],
    pub randomness: [u8; 32],
}

#[event]
pub struct PayoutSent {
    pub circle: Pubkey,
    pub round_number: u8,
    pub winner: Pubkey,
    pub amount: u64,
    pub destination: Pubkey,
}

#[event]
pub struct CircleCompleted {
    pub circle: Pubkey,
    pub rounds: u8,
}

#[event]
pub struct BondClaimed {
    pub circle: Pubkey,
    pub wallet: Pubkey,
    pub amount: u64,
}
