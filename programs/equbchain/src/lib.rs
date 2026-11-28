use anchor_lang::prelude::*;

pub mod constants;
pub mod draw;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod masks;
pub mod state;

use instructions::*;
use state::{DrawMode, JoinMode};

declare_id!("F5hhkkWtKaoCe2DbPaRsqFEmHiHRNbcqVs7nYt77gE3u");

#[program]
pub mod equbchain {
    use super::*;

    #[allow(clippy::too_many_arguments)]
    pub fn create_circle(
        ctx: Context<CreateCircle>,
        circle_id: u64,
        max_members: u8,
        contribution: u64,
        bond: u64,
        period_secs: u32,
        grace_secs: u32,
        draw_mode: DrawMode,
        join_mode: JoinMode,
        metadata_hash: [u8; 32],
    ) -> Result<()> {
        instructions::create_circle::create_circle(
            ctx,
            circle_id,
            max_members,
            contribution,
            bond,
            period_secs,
            grace_secs,
            draw_mode,
            join_mode,
            metadata_hash,
        )
    }

    pub fn create_invite(ctx: Context<CreateInvite>, invitee: Pubkey) -> Result<()> {
        instructions::create_invite::create_invite(ctx, invitee)
    }

    pub fn join_circle(ctx: Context<JoinCircle>) -> Result<()> {
        instructions::join_circle::join_circle(ctx)
    }

    pub fn leave_circle(ctx: Context<LeaveCircle>) -> Result<()> {
        instructions::leave_circle::leave_circle(ctx)
    }

    pub fn cancel_circle(ctx: Context<CancelCircle>) -> Result<()> {
        instructions::cancel_circle::cancel_circle(ctx)
    }

    pub fn activate_circle(ctx: Context<ActivateCircle>) -> Result<()> {
        instructions::activate_circle::activate_circle(ctx)
    }

    pub fn contribute(ctx: Context<Contribute>) -> Result<()> {
        instructions::contribute::contribute(ctx)
    }

    pub fn cover_missed(ctx: Context<CoverMissed>) -> Result<()> {
        instructions::cover_missed::cover_missed(ctx)
    }

    pub fn request_draw(ctx: Context<RequestDraw>) -> Result<()> {
        instructions::request_draw::request_draw(ctx)
    }

    pub fn settle_draw(ctx: Context<SettleDraw>) -> Result<()> {
        instructions::settle_draw::settle_draw(ctx)
    }

    pub fn payout(ctx: Context<Payout>) -> Result<()> {
        instructions::payout::payout(ctx)
    }

    pub fn open_next_round(ctx: Context<OpenNextRound>) -> Result<()> {
        instructions::open_next_round::open_next_round(ctx)
    }

    pub fn claim_bond(ctx: Context<ClaimBond>) -> Result<()> {
        instructions::claim_bond::claim_bond(ctx)
    }
}
