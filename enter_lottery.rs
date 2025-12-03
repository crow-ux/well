use anchor_lang::prelude::*;
use crate::state::{Lottery, Entrants};

#[derive(Accounts)]
pub struct EnterLottery<'info> {
#[account(mut)]
pub user: Signer<'info>,

#[account(mut,
    seeds = [b"lottery", lottery.admin.as_ref()],
    bump = lottery.bump
)]
pub lottery: Account<'info, Lottery>,

#[account(mut,
    seeds = [b"entrants", lottery.key().as_ref()],
    bump = entrants.bump
)]
pub entrants: Account<'info, Entrants>,

/// CHECK: SOL from user to lottery admin (safe)
#[account(mut)]
pub admin: SystemAccount<'info>,

pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<EnterLottery>) -> Result<()> {
let lottery = &mut ctx.accounts.lottery;
let entrants = &mut ctx.accounts.entrants;

require!(lottery.is_active, CustomError::LotteryClosed);

// Check capacity
require!(
    lottery.total_entries < lottery.max_entries,
    CustomError::MaxEntriesReached
);

// Transfer SOL entry fee
let ix = anchor_lang::solana_program::system_instruction::transfer(
    &ctx.accounts.user.key(),
    &ctx.accounts.admin.key(),
    lottery.entry_fee,
);

anchor_lang::solana_program::program::invoke(
    &ix,
    &[
        ctx.accounts.user.to_account_info(),
        ctx.accounts.admin.to_account_info(),
    ],
)?;

// Add entrant
entrants.entrants.push(ctx.accounts.user.key());
lottery.total_entries += 1;

Ok(())
}

#[error_code]
pub enum CustomError {
#[msg("The lottery is already closed.")]
LotteryClosed,

#[msg("Maximum number of entries reached.")]
MaxEntriesReached,
}