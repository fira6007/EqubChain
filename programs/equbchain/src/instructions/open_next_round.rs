use crate::constants::{NO_WINNER, SEED_CIRCLE, SEED_ROUND};
use crate::errors::EqubError;
use crate::events::RoundOpened;
use crate::state::{Circle, CircleStatus, DrawMethod, Round, RoundStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct OpenNextRound<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_CIRCLE, circle.organizer.as_ref(), &circle.circle_id.to_le_bytes()],
        bump = circle.bump,
    )]
    pub circle: Account<'info, Circle>,

    #[account(
        seeds = [SEED_ROUND, circle.key().as_ref(), &[circle.current_round]],
        bump = prev_round.bump,
        has_one = circle,
        constraint = prev_round.number == circle.current_round @ EqubError::WrongRound,
    )]
    pub prev_round: Account<'info, Round>,

    #[account(
        init,
        payer = payer,
        space = 8 + Round::INIT_SPACE,
        seeds = [SEED_ROUND, circle.key().as_ref(), &[circle.current_round.checked_add(1).ok_or(EqubError::MathOverflow)?]],
        bump
    )]
    pub next_round: Account<'info, Round>,

    pub system_program: Program<'info, System>,
}

pub fn open_next_round(ctx: Context<OpenNextRound>) -> Result<()> {
    let circle = &mut ctx.accounts.circle;
    require!(
        circle.status == CircleStatus::Active,
        EqubError::CircleNotActive
    );

    let prev_round = &ctx.accounts.prev_round;
    require!(
        prev_round.status == RoundStatus::PaidOut,
        EqubError::RoundNotPaidOut
    );

    let now = Clock::get()?.unix_timestamp;
    require!(now >= prev_round.deadline, EqubError::TooEarlyForNextRound);

    let next_number = circle
        .current_round
        .checked_add(1)
        .ok_or(EqubError::MathOverflow)?;
    circle.current_round = next_number;

    let deadline = now
        .checked_add(circle.period_secs as i64)
        .ok_or(EqubError::MathOverflow)?;

    let expected_mask = circle.joined_mask & !circle.defaulted_mask;

    let next_round = &mut ctx.accounts.next_round;
    next_round.bump = ctx.bumps.next_round;
    next_round.circle = circle.key();
    next_round.number = next_number;
    next_round.status = RoundStatus::Collecting;
    next_round.opens_at = now;
    next_round.deadline = deadline;
    next_round.expected_mask = expected_mask;
    next_round.paid_mask = 0;
    next_round.covered_mask = 0;
    next_round.collected = 0;
    next_round.eligible_mask = 0;
    next_round.draw_method = DrawMethod::Lottery;
    next_round.draw_attempts = 0;
    next_round.request_slot = 0;
    next_round.commit_slot = 0;
    next_round.entropy_slot = 0;
    next_round.entropy = [0u8; 32];
    next_round.winner_index = NO_WINNER;
    next_round.pot = 0;
    next_round.settled_at = 0;
    next_round.paid_at = 0;

    emit!(RoundOpened {
        circle: circle.key(),
        round_number: next_number,
        opens_at: now,
        deadline,
        expected_mask,
    });

    Ok(())
}
