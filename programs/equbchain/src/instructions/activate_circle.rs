use crate::constants::{NO_WINNER, SEED_CIRCLE, SEED_ROUND};
use crate::errors::EqubError;
use crate::events::{CircleActivated, RoundOpened};
use crate::masks::full_mask;
use crate::state::{Circle, CircleStatus, DrawMethod, Round, RoundStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct ActivateCircle<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_CIRCLE, circle.organizer.as_ref(), &circle.circle_id.to_le_bytes()],
        bump = circle.bump,
    )]
    pub circle: Account<'info, Circle>,

    #[account(
        init,
        payer = payer,
        space = 8 + Round::INIT_SPACE,
        seeds = [SEED_ROUND, circle.key().as_ref(), &[1u8]],
        bump
    )]
    pub round: Account<'info, Round>,

    pub system_program: Program<'info, System>,
}

pub fn activate_circle(ctx: Context<ActivateCircle>) -> Result<()> {
    let circle = &mut ctx.accounts.circle;
    require!(
        circle.status == CircleStatus::Forming,
        EqubError::CircleNotForming
    );

    let full = full_mask(circle.max_members);
    require!(circle.joined_mask == full, EqubError::NotReadyToActivate);

    let now = Clock::get()?.unix_timestamp;
    circle.status = CircleStatus::Active;
    circle.activated_at = now;
    circle.current_round = 1;

    let deadline = now
        .checked_add(circle.period_secs as i64)
        .ok_or(EqubError::MathOverflow)?;

    let round = &mut ctx.accounts.round;
    round.bump = ctx.bumps.round;
    round.circle = circle.key();
    round.number = 1;
    round.status = RoundStatus::Collecting;
    round.opens_at = now;
    round.deadline = deadline;
    round.expected_mask = full;
    round.paid_mask = 0;
    round.covered_mask = 0;
    round.collected = 0;
    round.eligible_mask = 0;
    round.draw_method = DrawMethod::Lottery;
    round.draw_attempts = 0;
    round.request_slot = 0;
    round.commit_slot = 0;
    round.entropy_slot = 0;
    round.entropy = [0u8; 32];
    round.winner_index = NO_WINNER;
    round.pot = 0;
    round.settled_at = 0;
    round.paid_at = 0;

    emit!(CircleActivated {
        circle: circle.key(),
        activated_at: now,
    });

    emit!(RoundOpened {
        circle: circle.key(),
        round_number: 1,
        opens_at: now,
        deadline,
        expected_mask: full,
    });

    Ok(())
}
