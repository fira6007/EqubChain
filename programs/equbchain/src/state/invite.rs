use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace, Debug)]
pub struct Invite {
    pub bump: u8,
    pub circle: Pubkey,
    pub invitee: Pubkey,
    pub created_at: i64,
}
