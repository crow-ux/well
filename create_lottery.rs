use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount}; // no `self` needed
use crate::state::{Lottery, Entrants};

#[derive(Accounts)]
pub struct CreateLottery<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = 8 + 32 + 8 + 4 + 4 + 1 + 32 + 1, // discriminator + fields
        seeds = [b"lottery", admin.key().as_ref()],
        bump,
    )]
    pub lottery: Account<'info, Lottery>,

    #[account(
        init,
        payer = admin,
        // discriminator + lottery pubkey + entrants vec (2000 max) + bump
        space = 8 + 32 + (32 * 2000) + 1,
        seeds = [b"entrants", lottery.key().as_ref()],
        bump,
    )]
    pub entrants: Account<'info, Entrants>,

    #[account(
        init,
        payer = admin,
        token::mint = mint,
        token::authority = lottery,
        seeds = [b"prize_pool", lottery.key().as_ref()],
        bump,
    )]
    pub prize_pool: Account<'info, TokenAccount>,

    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(
    mut ctx: Context<CreateLottery>,
    entry_fee: u64,
    max_entries: u32,
) -> Result<()> {
    let accounts = &mut ctx.accounts;

    let lottery = &mut accounts.lottery;
    let entrants = &mut accounts.entrants;

    lottery.admin = accounts.admin.key();
    lottery.entry_fee = entry_fee;
    lottery.max_entries = max_entries;
    lottery.total_entries = 0;
    lottery.is_active = true;
    lottery.prize_pool = accounts.prize_pool.key();

    // if your state structs still use `bump: u8`:
    lottery.bump = lottery.bump;
    entrants.bump = entrants.bump;

    // or if you renamed to bump_seed, use:
    // lottery.bump_seed = lottery.bump;
    // entrants.bump_seed = entrants.bump;

    Ok(())
}
