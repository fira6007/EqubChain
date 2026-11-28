use crate::constants::{SEED_CIRCLE, SEED_ROUND, SETTLE_WINDOW_SLOTS};
use crate::draw::{derive_randomness, find_entropy, select_winner};
use crate::errors::EqubError;
use crate::events::DrawSettled;
use crate::state::{Circle, DrawMethod, Round, RoundStatus};
use anchor_lang::prelude::*;

pub const SYSVAR_SLOT_HASHES: Pubkey = pubkey!("SysvarS1otHashes111111111111111111111111111");

#[derive(Accounts)]
pub struct SettleDraw<'info> {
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

    /// CHECK: Validated against SysvarS1otHashes address constraint. Data read as raw bytes per ARCHITECTURE §5.4.
    #[account(address = SYSVAR_SLOT_HASHES)]
    pub slot_hashes: UncheckedAccount<'info>,
}

pub fn settle_draw(ctx: Context<SettleDraw>) -> Result<()> {
    let circle = &mut ctx.accounts.circle;
    let round = &mut ctx.accounts.round;
    require!(
        round.status == RoundStatus::DrawRequested,
        EqubError::DrawNotRequested
    );

    let current_slot = Clock::get()?.slot;
    require!(current_slot > round.commit_slot, EqubError::DrawTooEarly);
    require!(
        current_slot <= round.commit_slot + SETTLE_WINDOW_SLOTS,
        EqubError::DrawWindowExpired
    );

    let data = ctx.accounts.slot_hashes.try_borrow_data()?;
    let (entropy_slot, entropy) =
        find_entropy(&data, round.commit_slot).ok_or(EqubError::SlotHashUnavailable)?;

    let rnd = derive_randomness(&entropy, &circle.key(), round.number, round.eligible_mask);
    let (winner, _k, _n) =
        select_winner(round.eligible_mask, &rnd).ok_or(EqubError::NoEligibleMembers)?;

    let circle_key = circle.key();
    finish_draw(
        circle_key,
        circle,
        round,
        winner,
        DrawMethod::Lottery,
        entropy,
        entropy_slot,
        rnd,
    )?;

    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn finish_draw(
    circle_key: Pubkey,
    circle: &mut Circle,
    round: &mut Round,
    winner: u8,
    method: DrawMethod,
    entropy: [u8; 32],
    entropy_slot: u64,
    randomness: [u8; 32],
) -> Result<()> {
    round.winner_index = winner;
    round.draw_method = method;
    round.entropy = entropy;
    round.entropy_slot = entropy_slot;
    round.status = RoundStatus::Drawn;
    round.settled_at = Clock::get()?.unix_timestamp;

    circle.won_mask |= 1u64 << winner;

    emit!(DrawSettled {
        circle: circle_key,
        round_number: round.number,
        winner_index: winner,
        method,
        eligible_mask: round.eligible_mask,
        entropy_slot,
        entropy,
        randomness,
    });

    Ok(())
}
