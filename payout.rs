use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer, Mint};
use crate::state::{Lottery, WalletLock};

#[derive(Accounts)]
pub struct Payout<'info> {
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
    mut,
    seeds = [b"prize_pool", lottery.key().as_ref()],
    bump
)]
pub prize_pool: Account<'info, TokenAccount>,

#[account(mut)]
pub winner_token_account: Account<'info, TokenAccount>,

#[account(
    seeds = [b"lock", winner_token_account.owner.as_ref()],
    bump = wallet_lock.bump_seed
)]
pub wallet_lock: Account<'info, WalletLock>,

pub token_program: Program<'info, Token>,
pub mint: Account<'info, Mint>,
}

pub fn handler(
ctx: Context<Payout>,
amount: u64
) -> Result<()> {

let lottery = &ctx.accounts.lottery;

require!(!lottery.is_active, CustomError::LotteryStillActive);
require!(ctx.accounts.wallet_lock.is_locked == false, CustomError::WalletLocked);

// Transfer tokens to the winner
let cpi_program = ctx.accounts.token_program.to_account_info();
let cpi_accounts = Transfer {
    from: ctx.accounts.prize_pool.to_account_info(),
    to: ctx.accounts.winner_token_account.to_account_info(),
    authority: ctx.accounts.lottery.to_account_info(),
};

let seeds = &[
    b"lottery",
    lottery.admin.as_ref(),
    &[lottery.bump],
];

let signer = &[&seeds[..]];

token::transfer(
    CpiContext::new_with_signer(
        cpi_program,
        cpi_accounts,
        signer,
    ),
    amount,
)?;

Ok(())
}

#[error_code]
pub enum CustomError {
#[msg("Unauthorized")]
Unauthorized,
#[msg("Lottery is still active.")]
LotteryStillActive,
#[msg("Winner wallet is locked.")]
WalletLocked,
}

