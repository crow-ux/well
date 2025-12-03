use anchor_lang::prelude::*;
use crate::state::{Lottery, Entrants};

#[derive(Accounts)]
pub struct PickWinner<'info> {
#[account(mut)]
pub admin: Signer<'info>,

#[account(
    mut,
    seeds = [b"lottery", lottery.admin.as_ref()],
    bump = lottery.bump,
    constraint = lottery.admin == admin.key() @ CustomError::Unauthorized
)]
pub lottery: Account<'info, Lottery>,

#[account(
    seeds = [b"entrants", lottery.key().as_ref()],
    bump = entrants.bump
)]
pub entrants: Account<'info, Entrants>,
}

pub fn handler(ctx: Context<PickWinner>) -> Result<Pubkey> {
let clock = Clock::get()?;
let lottery = &ctx.accounts.lottery;
let entrants = &ctx.accounts.entrants;

require!(!lottery.is_active, CustomError::LotteryStillActive);
require!(lottery.total_entries > 0, CustomError::NoEntries);

// Simple pseudo-random seed
let seed: u64 = clock.slot;
let index = (seed as usize) % (lottery.total_entries as usize);

let winner = entrants.entrants[index];

Ok(winner)
}

#[error_code]
pub enum CustomError {
#[msg("Unauthorized")]
Unauthorized,
#[msg("Lottery is still active.")]
LotteryStillActive,
#[msg("No one entered the lottery.")]
NoEntries,
}