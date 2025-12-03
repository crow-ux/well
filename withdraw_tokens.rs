use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer, Mint};
use crate::state::{Lottery};

#[derive(Accounts)]
pub struct WithdrawTokens<'info> {
#[account(mut)]                                                                                                                                                                                                                                                                                            
pub admin: Signer<'info>,

#[account(
    seeds = [b"lottery", lottery.admin.as_ref()],
    bump = lottery.bump,
    constraint = admin.key() == lottery.admin @ CustomError::Unauthorized
)]
pub lottery: Account<'info, Lottery>,

#[account(
    mut,
    seeds = [b"prize_pool", lottery.key().as_ref()],
    bump
)]
pub prize_pool: Account<'info, TokenAccount>,

#[account(mut)]
pub admin_token_account: Account<'info, TokenAccount>,

pub token_program: Program<'info, Token>,
pub mint: Account<'info, Mint>,
}

pub fn handler(ctx: Context<WithdrawTokens>, amount: u64) -> Result<()> {
require!(!ctx.accounts.lottery.is_active, CustomError::LotteryStillActive);

let seeds = &[
    b"lottery",
    ctx.accounts.lottery.admin.as_ref(),
    &[ctx.accounts.lottery.bump],
];
let signer = &[&seeds[..]];

token::transfer(
    CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.prize_pool.to_account_info(),
            to: ctx.accounts.admin_token_account.to_account_info(),
            authority: ctx.accounts.lottery.to_account_info(),
        },
        signer,
    ),
    amount,
)?;

Ok(())
}

#[error_code]
pub enum CustomError {
#[msg("Unauthorized.")]
Unauthorized,
#[msg("Lottery is still active.")]
LotteryStillActive,
}

