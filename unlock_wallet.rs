use anchor_lang::prelude::*;
use crate::state::WalletLock;

#[derive(Accounts)]
pub struct UnlockWallet<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"lock", wallet.key().as_ref()],
        bump = wallet_lock.bump_seed,
    )]
    pub wallet_lock: Account<'info, WalletLock>,

    /// CHECK: the wallet being unlocked
    pub wallet: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(mut ctx: Context<UnlockWallet>) -> Result<()> {
    let accounts = &mut ctx.accounts;

    accounts.wallet_lock.is_locked = false;

    Ok(())
}
