use anchor_lang::prelude::*;

pub mod state;
pub mod instructions;

use crate::instructions::CreateLottery;

declare_id!("Fg6PaFpoGXkYsidMpWxqSWfK7s8y7FZCj6tXJN5si3cJ");

#[program]
pub mod winterwoof_lottery {
    use super::*;

    pub fn ping(_ctx: Context<Ping>) -> Result<()> {
        Ok(())
    }

    pub fn create_lottery(
        ctx: Context<CreateLottery>,
        entry_fee: u64,
        max_entries: u32,
    ) -> Result<()> {
        crate::instructions::create_lottery::handler(ctx, entry_fee, max_entries)
    }
}

#[derive(Accounts)]
pub struct Ping {}