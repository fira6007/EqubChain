use crate::constants::{SEED_CIRCLE, SEED_ROUND, SEED_VAULT};
use crate::errors::EqubError;
use crate::events::{CircleCompleted, PayoutSent};
use crate::state::{Circle, CircleStatus, Member, Round, RoundStatus};
use anchor_lang::prelude::*;
use anchor_spl::token::{transfer_checked, Mint, Token, TokenAccount, TransferChecked};

#[derive(Accounts)]
pub struct Payout<'info> {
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

    #[account(
        mut,
        has_one = circle,
        constraint = winner_member.index == round.winner_index,
    )]
    pub winner_member: Account<'info, Member>,

    #[account(
        mut,
        seeds = [SEED_VAULT, circle.key().as_ref()],
        bump = circle.vault_bump,
    )]
    pub vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = destination.mint == circle.mint
            && destination.owner == winner_member.wallet @ EqubError::InvalidTokenAccount,
    )]
    pub destination: Account<'info, TokenAccount>,

    #[account(address = circle.mint)]
    pub mint: Account<'info, Mint>,

    pub token_program: Program<'info, Token>,
}

pub fn payout(ctx: Context<Payout>) -> Result<()> {
    let circle = &mut ctx.accounts.circle;
    let round = &mut ctx.accounts.round;
    require!(round.status == RoundStatus::Drawn, EqubError::RoundNotDrawn);

    let amount = round.collected;

    let seeds = &[
        SEED_CIRCLE,
        circle.organizer.as_ref(),
        &circle.circle_id.to_le_bytes(),
        &[circle.bump],
    ];
    let signer_seeds = &[&seeds[..]];

    let cpi_accounts = TransferChecked {
        from: ctx.accounts.vault.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.destination.to_account_info(),
        authority: circle.to_account_info(),
    };
    let cpi_ctx =
        CpiContext::new_with_signer(ctx.accounts.token_program.key(), cpi_accounts, signer_seeds);
    transfer_checked(cpi_ctx, amount, ctx.accounts.mint.decimals)?;

    circle.pot_held = circle
        .pot_held
        .checked_sub(amount)
        .ok_or(EqubError::MathOverflow)?;
    round.pot = amount;
    round.status = RoundStatus::PaidOut;
    round.paid_at = Clock::get()?.unix_timestamp;

    let winner_member = &mut ctx.accounts.winner_member;
    winner_member.won_round = round.number;

    emit!(PayoutSent {
        circle: circle.key(),
        round_number: round.number,
        winner: winner_member.wallet,
        amount,
        destination: ctx.accounts.destination.key(),
    });

    let remaining_eligible = circle.joined_mask & !circle.won_mask & !circle.defaulted_mask;
    if remaining_eligible == 0 {
        circle.status = CircleStatus::Completed;
        emit!(CircleCompleted {
            circle: circle.key(),
            rounds: round.number,
        });
    }

    Ok(())
}
