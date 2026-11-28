use crate::constants::SEED_CIRCLE;
use crate::errors::EqubError;
use crate::events::CircleCancelled;
use crate::state::{Circle, CircleStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct CancelCircle<'info> {
    pub organizer: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_CIRCLE, circle.organizer.as_ref(), &circle.circle_id.to_le_bytes()],
        bump = circle.bump,
        has_one = organizer @ EqubError::NotOrganizer,
    )]
    pub circle: Account<'info, Circle>,
}

pub fn cancel_circle(ctx: Context<CancelCircle>) -> Result<()> {
    let circle = &mut ctx.accounts.circle;
    require!(
        circle.status == CircleStatus::Forming,
        EqubError::CircleNotForming
    );

    circle.status = CircleStatus::Cancelled;
    emit!(CircleCancelled {
        circle: circle.key(),
    });

    Ok(())
}
