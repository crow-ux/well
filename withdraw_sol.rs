use anchor_lang::prelude::*;
use crate::state::Lottery;

#[derive(Accounts)]
pub struct WithdrawSol<'info> {
#[account(mut)]
pub admin: Signer<'info>,

#[account(
    mut,
    seeds = [b"lottery", lottery.admin.as_ref()],
    bump = lottery.bump,
    constraint = admin.key() == lottery.admin @ CustomError::Unauthorized
)]
pub lottery: Account<'info, Lottery>,

/// CHECK: admin receives SOL
#[account(mut)]
pub admin_sol_account: UncheckedAccount<'info>,
}

pub fn handler(ctx: Context<WithdrawSol>) -> Result<()> {
let lottery_lamports = ctx.accounts.lottery.to_account_info().lamports();
let rent_exempt = Rent::get()?.minimum_balance(ctx.accounts.lottery.to_account_info().data_len());

let withdraw_amount = lottery_lamports
    .checked_sub(rent_exempt)
    .ok_or(CustomError::NothingToWithdraw)?;

**ctx.accounts.lottery.to_account_info().try_borrow_mut_lamports()? -= withdraw_amount;
**ctx.accounts.admin_sol_account.try_borrow_mut_lamports()? += withdraw_amount;

Ok(())
}

#[error_code]
pub enum CustomError {
#[msg("Unauthorized.")]
Unauthorized,
#[msg("No SOL available to withdraw.")]
NothingToWithdraw,
}

