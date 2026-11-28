use crate::constants::{SEED_CIRCLE, SEED_MEMBER, SEED_VAULT};
use crate::errors::EqubError;
use crate::events::MemberJoined;
use crate::masks::full_mask;
use crate::state::{Circle, CircleStatus, Invite, JoinMode, Member, MemberStatus};
use anchor_lang::prelude::*;
use anchor_spl::token::{transfer_checked, Mint, Token, TokenAccount, TransferChecked};

#[derive(Accounts)]
pub struct JoinCircle<'info> {
    #[account(mut)]
    pub wallet: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_CIRCLE, circle.organizer.as_ref(), &circle.circle_id.to_le_bytes()],
        bump = circle.bump,
    )]
    pub circle: Account<'info, Circle>,

    #[account(
        init,
        payer = wallet,
        space = 8 + Member::INIT_SPACE,
        seeds = [SEED_MEMBER, circle.key().as_ref(), wallet.key().as_ref()],
        bump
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

    #[account(
        mut,
        close = wallet,
    )]
    pub invite: Option<Account<'info, Invite>>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn join_circle(ctx: Context<JoinCircle>) -> Result<()> {
    let circle = &mut ctx.accounts.circle;
    require!(
        circle.status == CircleStatus::Forming,
        EqubError::CircleNotForming
    );

    let full = full_mask(circle.max_members);
    let free = !circle.joined_mask & full;
    require!(free != 0, EqubError::CircleFull);
    let seat = free.trailing_zeros() as u8;

    if circle.join_mode == JoinMode::InviteOnly {
        let invite_account = ctx.accounts.invite.as_ref().ok_or(EqubError::NotInvited)?;
        require_keys_eq!(
            invite_account.invitee,
            ctx.accounts.wallet.key(),
            EqubError::NotInvited
        );
        require_keys_eq!(invite_account.circle, circle.key(), EqubError::NotInvited);
    }

    if circle.bond > 0 {
        let cpi_accounts = TransferChecked {
            from: ctx.accounts.member_token.to_account_info(),
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.vault.to_account_info(),
            authority: ctx.accounts.wallet.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.key(), cpi_accounts);
        transfer_checked(cpi_ctx, circle.bond, ctx.accounts.mint.decimals)?;
    }

    circle.joined_mask |= 1u64 << seat;
    circle.bonds_held = circle
        .bonds_held
        .checked_add(circle.bond)
        .ok_or(EqubError::MathOverflow)?;

    let member = &mut ctx.accounts.member;
    member.bump = ctx.bumps.member;
    member.circle = circle.key();
    member.wallet = ctx.accounts.wallet.key();
    member.index = seat;
    member.status = MemberStatus::Active;
    member.bond_remaining = circle.bond;
    member.contributions_paid = 0;
    member.covered_count = 0;
    member.late_count = 0;
    member.won_round = 0;
    member.joined_at = Clock::get()?.unix_timestamp;

    emit!(MemberJoined {
        circle: circle.key(),
        wallet: member.wallet,
        index: seat,
        bond: circle.bond,
        joined_count: circle.joined_mask.count_ones() as u8,
    });

    Ok(())
}
