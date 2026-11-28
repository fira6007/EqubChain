#[cfg(feature = "demo")]
use crate::constants::DEMO_MIN_PERIOD_SECS;
use crate::constants::{MAX_MEMBERS, MIN_MEMBERS, SEED_CIRCLE, SEED_VAULT};
#[cfg(not(feature = "demo"))]
use crate::constants::{MONTH_SECS, WEEK_SECS};
use crate::errors::EqubError;
use crate::events::CircleCreated;
use crate::state::{Circle, CircleStatus, DrawMode, JoinMode};
use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

#[derive(Accounts)]
#[instruction(circle_id: u64)]
pub struct CreateCircle<'info> {
    #[account(mut)]
    pub organizer: Signer<'info>,

    #[account(
        init,
        payer = organizer,
        space = 8 + Circle::INIT_SPACE,
        seeds = [SEED_CIRCLE, organizer.key().as_ref(), &circle_id.to_le_bytes()],
        bump
    )]
    pub circle: Account<'info, Circle>,

    #[account(
        init,
        payer = organizer,
        seeds = [SEED_VAULT, circle.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = circle,
    )]
    pub vault: Account<'info, TokenAccount>,

    pub mint: Account<'info, Mint>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[allow(clippy::too_many_arguments)]
pub fn create_circle(
    ctx: Context<CreateCircle>,
    circle_id: u64,
    max_members: u8,
    contribution: u64,
    bond: u64,
    period_secs: u32,
    grace_secs: u32,
    draw_mode: DrawMode,
    join_mode: JoinMode,
    metadata_hash: [u8; 32],
) -> Result<()> {
    require!(
        (MIN_MEMBERS..=MAX_MEMBERS).contains(&max_members),
        EqubError::InvalidMemberCount
    );
    require!(contribution > 0, EqubError::InvalidContribution);

    #[cfg(feature = "demo")]
    {
        require!(
            period_secs >= DEMO_MIN_PERIOD_SECS,
            EqubError::InvalidPeriod
        );
    }
    #[cfg(not(feature = "demo"))]
    {
        require!(
            period_secs == WEEK_SECS || period_secs == MONTH_SECS,
            EqubError::InvalidPeriod
        );
    }

    require!(grace_secs <= period_secs, EqubError::InvalidGrace);

    let max_pot = (max_members as u64)
        .checked_mul(contribution)
        .ok_or(EqubError::MathOverflow)?;
    require!(bond <= max_pot, EqubError::InvalidBond);

    let circle = &mut ctx.accounts.circle;
    let now = Clock::get()?.unix_timestamp;

    circle.version = 1;
    circle.bump = ctx.bumps.circle;
    circle.vault_bump = ctx.bumps.vault;
    circle.organizer = ctx.accounts.organizer.key();
    circle.circle_id = circle_id;
    circle.mint = ctx.accounts.mint.key();
    circle.vault = ctx.accounts.vault.key();
    circle.metadata_hash = metadata_hash;
    circle.max_members = max_members;
    circle.contribution = contribution;
    circle.bond = bond;
    circle.period_secs = period_secs;
    circle.grace_secs = grace_secs;
    circle.draw_mode = draw_mode;
    circle.join_mode = join_mode;
    circle.status = CircleStatus::Forming;
    circle.current_round = 0;
    circle.joined_mask = 0;
    circle.won_mask = 0;
    circle.defaulted_mask = 0;
    circle.bonds_held = 0;
    circle.pot_held = 0;
    circle.created_at = now;
    circle.activated_at = 0;

    emit!(CircleCreated {
        circle: circle.key(),
        organizer: circle.organizer,
        mint: circle.mint,
        max_members,
        contribution,
        bond,
        period_secs,
        grace_secs,
        draw_mode,
        join_mode,
        metadata_hash,
    });

    Ok(())
}
