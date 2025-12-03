use anchor_lang::prelude::*;
use crate::state::WalletLock;

#[derive(Accounts)]
pub struct LockWallet<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init_if_needed,
        payer = admin,
        space = 8 + 32 + 1 + 1,
        seeds = [b"lock", wallet_to_lock.key().as_ref()],
        bump,
    )]
    pub wallet_lock: Account<'info, WalletLock>,

    /// CHECK: the wallet being locked
    pub wallet_to_lock: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(mut ctx: Context<LockWallet>) -> Result<()> {
    let accounts = &mut ctx.accounts;

    accounts.wallet_lock.wallet = accounts.wallet_to_lock.key();
    accounts.wallet_lock.is_locked = true;

    // you actually don't need to store bump at all;
    // comment this out unless you really use bump_seed somewhere.
    // accounts.wallet_lock.bump_seed = accounts.wallet_lock.bump;

    Ok(())
}
