use anchor_lang::prelude::*;

#[account]
pub struct Lottery {
pub admin: Pubkey,
pub entry_fee: u64,
pub max_entries: u32,
pub total_entries: u32,
pub is_active: bool,
pub prize_pool: Pubkey,
pub bump: u8,
}

#[account]
pub struct Entrants {
pub lottery: Pubkey,
pub entrants: Vec<Pubkey>,
pub bump: u8,
}

#[account]
pub struct WalletLock {
pub wallet: Pubkey,
pub is_locked: bool,
pub bump_seed: u8,
}