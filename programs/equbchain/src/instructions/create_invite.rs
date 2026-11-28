use crate::constants::{SEED_CIRCLE, SEED_INVITE};
use crate::errors::EqubError;
use crate::events::InviteCreated;
use crate::state::{Circle, CircleStatus, Invite, JoinMode};
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(invitee: Pubkey)]
pub struct CreateInvite<'info> {
    #[account(mut)]
    pub organizer: Signer<'info>,

    #[account(
        seeds = [SEED_CIRCLE, circle.organizer.as_ref(), &circle.circle_id.to_le_bytes()],
        bump = circle.bump,
        has_one = organizer @ EqubError::NotOrganizer,
    )]
    pub circle: Account<'info, Circle>,

    #[account(
        init,
        payer = organizer,
        space = 8 + Invite::INIT_SPACE,
        seeds = [SEED_INVITE, circle.key().as_ref(), invitee.as_ref()],
        bump
    )]
    pub invite: Account<'info, Invite>,

    pub system_program: Program<'info, System>,
}

pub fn create_invite(ctx: Context<CreateInvite>, invitee: Pubkey) -> Result<()> {
    let circle = &ctx.accounts.circle;
    require!(
        circle.status == CircleStatus::Forming,
        EqubError::CircleNotForming
    );
    require!(
        circle.join_mode == JoinMode::InviteOnly,
        EqubError::NotInvited
    );

    let invite = &mut ctx.accounts.invite;
    invite.bump = ctx.bumps.invite;
    invite.circle = circle.key();
    invite.invitee = invitee;
    invite.created_at = Clock::get()?.unix_timestamp;

    emit!(InviteCreated {
        circle: circle.key(),
        invitee,
    });

    Ok(())
}
