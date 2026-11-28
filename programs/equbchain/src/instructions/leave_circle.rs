use crate::constants::{SEED_CIRCLE, SEED_MEMBER, SEED_VAULT};
use crate::errors::EqubError;
use crate::events::MemberLeft;
use crate::state::{Circle, CircleStatus, Member};
use anchor_lang::prelude::*;
use anchor_spl::token::{transfer_checked, Mint, Token, TokenAccount, TransferChecked};

#[derive(Accounts)]
pub struct LeaveCircle<'info> {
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
        close = wallet,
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

pub fn leave_circle(ctx: Context<LeaveCircle>) -> Result<()> {
    let circle = &mut ctx.accounts.circle;
    require!(
        circle.status == CircleStatus::Forming,
        EqubError::CircleNotForming
    );

    let member = &ctx.accounts.member;
    let bit = 1u64 << member.index;
    require!(circle.joined_mask & bit != 0, EqubError::CircleNotForming);

    let refund = member.bond_remaining;
    if refund > 0 {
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
            to: ctx.accounts.member_token.to_account_info(),
            authority: circle.to_account_info(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            cpi_accounts,
            signer_seeds,
        );
        transfer_checked(cpi_ctx, refund, ctx.accounts.mint.decimals)?;
    }

    circle.joined_mask &= !bit;
    circle.bonds_held = circle
        .bonds_held
        .checked_sub(refund)
        .ok_or(EqubError::MathOverflow)?;

    emit!(MemberLeft {
        circle: circle.key(),
        wallet: member.wallet,
        index: member.index,
        refunded: refund,
    });

    Ok(())
}
