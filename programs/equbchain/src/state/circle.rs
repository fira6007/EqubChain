use crate::state::enums::{CircleStatus, DrawMode, JoinMode};
use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace, Debug)]
pub struct Circle {
    pub version: u8,
    pub bump: u8,
    pub vault_bump: u8,
    pub organizer: Pubkey,
    pub circle_id: u64,
    pub mint: Pubkey,
    pub vault: Pubkey,
    pub metadata_hash: [u8; 32],
    pub max_members: u8,
    pub contribution: u64,
    pub bond: u64,
    pub period_secs: u32,
    pub grace_secs: u32,
    pub draw_mode: DrawMode,
    pub join_mode: JoinMode,
    pub status: CircleStatus,
    pub current_round: u8,
    pub joined_mask: u64,
    pub won_mask: u64,
    pub defaulted_mask: u64,
    pub bonds_held: u64,
    pub pot_held: u64,
    pub created_at: i64,
    pub activated_at: i64,
}
