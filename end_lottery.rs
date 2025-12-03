use anchor_lang::prelude::*;
use crate::state::Lottery;

#[derive(Accounts)]
pub struct EndLottery<'info> {
#[account(mut)]
pub admin: Signer<'info>,

#[account(
    mut,
    seeds = [b"lottery", lottery.admin.as_ref()],
    bump = lottery.bump,
    constraint = lottery.admin == admin.key() @ CustomError::Unauthorized
)]
pub lottery: Account<'info, Lottery>,
}

pub fn handler(ctx: Context<EndLottery>) -> Result<()> {
let lottery = &mut ctx.accounts.lottery;

require!(lottery.is_active, CustomError::AlreadyEnded);

// End lottery
lottery.is_active = false;

Ok(())
}

#[error_code]
pub enum CustomError {
#[msg("You are not authorized to end this lottery.")]
Unauthorized,

#[msg("Lottery already ended.")]
AlreadyEnded,
}