use crate::constants::{
    COMMIT_DELAY_SLOTS, MAX_DRAW_ATTEMPTS, SEED_CIRCLE, SEED_ROUND, SETTLE_WINDOW_SLOTS,
};
use crate::errors::EqubError;
use crate::events::DrawRequested;
use crate::masks::round_is_ready;
use crate::state::{Circle, CircleStatus, DrawMethod, DrawMode, Round, RoundStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct RequestDraw<'info> {
    pub caller: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_CIRCLE, circle.organizer.as_ref(), &circle.circle_id.to_le_bytes()],
        bump = circle.bump,
    )]
    pub circle: Account<'info, Circle>,

    #[account(
        mut,
        seeds = [SEED_ROUND, circle.key().as_ref(), &[round.number]],
        bump = round.bump,
        has_one = circle,
        constraint = round.number == circle.current_round @ EqubError::WrongRound,
    )]
    pub round: Account<'info, Round>,
}

pub fn request_draw(ctx: Context<RequestDraw>) -> Result<()> {
    let circle = &mut ctx.accounts.circle;
    require!(
        circle.status == CircleStatus::Active,
        EqubError::CircleNotActive
    );

    let round = &mut ctx.accounts.round;
    let current_slot = Clock::get()?.slot;

    match round.status {
        RoundStatus::Collecting => {
            require!(round_is_ready(round, circle), EqubError::RoundNotReady);
        }
        RoundStatus::DrawRequested => {
            require!(
                current_slot > round.commit_slot + SETTLE_WINDOW_SLOTS,
                EqubError::DrawWindowStillOpen
            );
        }
        _ => return Err(EqubError::RoundNotCollecting.into()),
    }

    let eligible = circle.joined_mask & !circle.won_mask & !circle.defaulted_mask;
    require!(eligible != 0, EqubError::NoEligibleMembers);
    round.eligible_mask = eligible;

    let (w, method) = if eligible.count_ones() == 1 {
        (eligible.trailing_zeros() as u8, DrawMethod::Sole)
    } else if circle.draw_mode == DrawMode::Rotation {
        (eligible.trailing_zeros() as u8, DrawMethod::Rotation)
    } else if round.draw_attempts >= MAX_DRAW_ATTEMPTS {
        (eligible.trailing_zeros() as u8, DrawMethod::Fallback)
    } else {
        round.draw_attempts = round
            .draw_attempts
            .checked_add(1)
            .ok_or(EqubError::MathOverflow)?;
        round.request_slot = current_slot;
        round.commit_slot = current_slot
            .checked_add(COMMIT_DELAY_SLOTS)
            .ok_or(EqubError::MathOverflow)?;
        round.status = RoundStatus::DrawRequested;

        emit!(DrawRequested {
            circle: circle.key(),
            round_number: round.number,
            eligible_mask: eligible,
            request_slot: round.request_slot,
            commit_slot: round.commit_slot,
            attempt: round.draw_attempts,
        });

        return Ok(());
    };

    let circle_key = circle.key();
    crate::instructions::settle_draw::finish_draw(
        circle_key, circle, round, w, method, [0u8; 32], 0, [0u8; 32],
    )?;

    Ok(())
}
