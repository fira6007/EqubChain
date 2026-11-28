use crate::constants::{SEED_CIRCLE, SEED_MEMBER, SEED_ROUND, SEED_VAULT};
use crate::errors::EqubError;
use crate::events::ContributionMade;
use crate::state::{Circle, CircleStatus, Member, Round, RoundStatus};
use anchor_lang::prelude::*;
use anchor_spl::token::{transfer_checked, Mint, Token, TokenAccount, TransferChecked};

#[derive(Accounts)]
pub struct Contribute<'info> {
    #[account(mut)]
    pub wallet: Signer<'info>,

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
        seeds = [SEED_MEMBER, circle.key().as_ref(), wallet.key().as_ref()],
        bump = member.bump,
        has_one = circle,
    )]
    pub member: Account<'info, Member>,

    #[account(
        mut,
        constraint = member_token.mint == circle.mint
            && member_token.owner == wallet.key()
            && !member_token.is_frozen() @ EqubError::InvalidTokenAccount
    )]
    pub member_token: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [SEED_VAULT, circle.key().as_ref()],
        bump = circle.vault_bump,
    )]
    pub vault: Account<'info, TokenAccount>,

    #[account(address = circle.mint)]
    pub mint: Account<'info, Mint>,

    pub token_program: Program<'info, Token>,
}

pub fn contribute(ctx: Context<Contribute>) -> Result<()> {
    let circle = &mut ctx.accounts.circle;
    require!(
        circle.status == CircleStatus::Active,
        EqubError::CircleNotActive
    );

    let round = &mut ctx.accounts.round;
    require!(
        round.status == RoundStatus::Collecting,
        EqubError::RoundNotCollecting
    );

    let member = &mut ctx.accounts.member;
    let bit = 1u64 << member.index;
    require!(
        round.expected_mask & bit != 0,
        EqubError::NotExpectedThisRound
    );

    let resolved = round.paid_mask | round.covered_mask | circle.defaulted_mask;
    require!(resolved & bit == 0, EqubError::AlreadyResolved);

    let cpi_accounts = TransferChecked {
        from: ctx.accounts.member_token.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.vault.to_account_info(),
        authority: ctx.accounts.wallet.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.key(), cpi_accounts);
    transfer_checked(cpi_ctx, circle.contribution, ctx.accounts.mint.decimals)?;

    round.paid_mask |= bit;
    round.collected = round
        .collected
        .checked_add(circle.contribution)
        .ok_or(EqubError::MathOverflow)?;
    circle.pot_held = circle
        .pot_held
        .checked_add(circle.contribution)
        .ok_or(EqubError::MathOverflow)?;

    member.contributions_paid = member
        .contributions_paid
        .checked_add(1)
        .ok_or(EqubError::MathOverflow)?;

    let now = Clock::get()?.unix_timestamp;
    let late = now > round.deadline;
    if late {
        member.late_count = member
            .late_count
            .checked_add(1)
            .ok_or(EqubError::MathOverflow)?;
    }

    emit!(ContributionMade {
        circle: circle.key(),
        round_number: round.number,
        wallet: member.wallet,
        index: member.index,
        amount: circle.contribution,
        late,
        collected: round.collected,
    });

    Ok(())
}
