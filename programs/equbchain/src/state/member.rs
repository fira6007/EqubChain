use crate::state::enums::MemberStatus;
use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace, Debug)]
pub struct Member {
    pub bump: u8,
    pub circle: Pubkey,
    pub wallet: Pubkey,
    pub index: u8,
    pub status: MemberStatus,
    pub bond_remaining: u64,
    pub contributions_paid: u8,
    pub covered_count: u8,
    pub late_count: u8,
    pub won_round: u8,
    pub joined_at: i64,
}
