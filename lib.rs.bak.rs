use anchor_lang::prelude::*;

pub mod state;
pub mod instructions;

use instructions::{
    CreateLottery,
    EnterLottery,
    EndLottery,
    PickWinner,
    Payout,
    LockWallet,
    UnlockWallet,
    WithdrawSol,
    WithdrawTokens,
};

declare_id!("Fg6PaFpoGXkYsidMpWxqSWfK7s8y7FZCj6tXJN5si3cJ");

#[program]
pub mod winterwoof_lottery {
    use super::*;

    pub fn create_lottery(
        ctx: Context<CreateLottery>,
        entry_fee: u64,
        max_entries: u32,
    ) -> Result<()> {
        instructions::create_lottery::handler(ctx, entry_fee, max_entries)
    }

    pub fn enter_lottery(
        ctx: Context<EnterLottery>,
    ) -> Result<()> {
        instructions::enter_lottery::handler(ctx)
    }

    pub fn end_lottery(
        ctx: Context<EndLottery>,
    ) -> Result<()> {
        instructions::end_lottery::handler(ctx)
    }

    pub fn pick_winner(
        ctx: Context<PickWinner>,
    ) -> Result<Pubkey> {
        instructions::pick_winner::handler(ctx)
    }

    pub fn payout(
        ctx: Context<Payout>,
        amount: u64,
    ) -> Result<()> {
        instructions::payout::handler(ctx, amount)
    }

    pub fn lock_wallet(
        ctx: Context<LockWallet>,
    ) -> Result<()> {
        instructions::lock_wallet::handler(ctx)
    }

    pub fn unlock_wallet(
        ctx: Context<UnlockWallet>,
    ) -> Result<()> {
        instructions::unlock_wallet::handler(ctx)
    }

    pub fn withdraw_sol(
        ctx: Context<WithdrawSol>,
    ) -> Result<()> {
        instructions::withdraw_sol::handler(ctx)
    }

    pub fn withdraw_tokens(
        ctx: Context<WithdrawTokens>,
        amount: u64,
    ) -> Result<()> {
        instructions::withdraw_tokens::handler(ctx, amount)
    }
}