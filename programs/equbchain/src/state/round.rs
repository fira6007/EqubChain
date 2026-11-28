use crate::state::enums::{DrawMethod, RoundStatus};
use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace, Debug)]
pub struct Round {
    pub bump: u8,
    pub circle: Pubkey,
    pub number: u8,
    pub status: RoundStatus,
    pub opens_at: i64,
    pub deadline: i64,
    pub expected_mask: u64,
    pub paid_mask: u64,
    pub covered_mask: u64,
    pub collected: u64,
    pub eligible_mask: u64,
    pub draw_method: DrawMethod,
    pub draw_attempts: u8,
    pub request_slot: u64,
    pub commit_slot: u64,
    pub entropy_slot: u64,
    pub entropy: [u8; 32],
    pub winner_index: u8,
    pub pot: u64,
    pub settled_at: i64,
    pub paid_at: i64,
}
