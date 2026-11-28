use crate::constants::{SEED_CIRCLE, SEED_ROUND};
use crate::errors::EqubError;
use crate::events::{MemberDefaulted, MissedCovered};
use crate::state::{Circle, CircleStatus, Member, MemberStatus, Round, RoundStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct CoverMissed<'info> {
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
    )]
    pub member: Account<'info, Member>,
}

pub fn cover_missed(ctx: Context<CoverMissed>) -> Result<()> {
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

    let now = Clock::get()?.unix_timestamp;
    let grace_end = round
        .deadline
        .checked_add(circle.grace_secs as i64)
        .ok_or(EqubError::MathOverflow)?;
    require!(now > grace_end, EqubError::GraceNotOver);

    let member = &mut ctx.accounts.member;
    let bit = 1u64 << member.index;
    require!(
        round.expected_mask & bit != 0,
        EqubError::NotExpectedThisRound
    );

    let resolved = round.paid_mask | round.covered_mask | circle.defaulted_mask;
    require!(resolved & bit == 0, EqubError::AlreadyResolved);

    let unresolved = round.expected_mask & !resolved;
    let lowest_unresolved = unresolved & unresolved.wrapping_neg();
    require!(bit == lowest_unresolved, EqubError::CoverOutOfOrder);

    if member.bond_remaining >= circle.contribution {
        let c = circle.contribution;
        circle.bonds_held = circle
            .bonds_held
            .checked_sub(c)
            .ok_or(EqubError::MathOverflow)?;
        circle.pot_held = circle
            .pot_held
            .checked_add(c)
            .ok_or(EqubError::MathOverflow)?;
        round.collected = round
            .collected
            .checked_add(c)
            .ok_or(EqubError::MathOverflow)?;
        member.bond_remaining = member
            .bond_remaining
            .checked_sub(c)
            .ok_or(EqubError::MathOverflow)?;

        round.covered_mask |= bit;
        member.covered_count = member
            .covered_count
            .checked_add(1)
            .ok_or(EqubError::MathOverflow)?;

        emit!(MissedCovered {
            circle: circle.key(),
            round_number: round.number,
            wallet: member.wallet,
            index: member.index,
            amount: c,
            partial: false,
        });
    } else {
        let r = member.bond_remaining;
        circle.bonds_held = circle
            .bonds_held
            .checked_sub(r)
            .ok_or(EqubError::MathOverflow)?;
        circle.pot_held = circle
            .pot_held
            .checked_add(r)
            .ok_or(EqubError::MathOverflow)?;
        round.collected = round
            .collected
            .checked_add(r)
            .ok_or(EqubError::MathOverflow)?;
        member.bond_remaining = 0;

        let eligible_after = circle.joined_mask & !circle.won_mask & !circle.defaulted_mask & !bit;
        if circle.won_mask & bit == 0 && eligible_after == 0 {
            // Last-eligible rule
            round.covered_mask |= bit;
            emit!(MissedCovered {
                circle: circle.key(),
                round_number: round.number,
                wallet: member.wallet,
                index: member.index,
                amount: r,
                partial: true,
            });
        } else {
            circle.defaulted_mask |= bit;
            member.status = MemberStatus::Defaulted;
            emit!(MemberDefaulted {
                circle: circle.key(),
                round_number: round.number,
                wallet: member.wallet,
                index: member.index,
                forfeited: r,
            });
        }
    }

    Ok(())
}
