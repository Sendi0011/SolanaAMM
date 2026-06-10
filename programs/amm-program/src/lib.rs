//! Custom AMM (Automated Market Maker) Program
//! A decentralized exchange program for Solana blockchain

#![cfg_attr(not(feature = "no-idl"), allow(unused))]
use anchor_lang::prelude::*;

pub mod state;
pub mod error;
pub mod contexts;

pub use contexts::*;

declare_id!("55BojNNzGWVBDJcLuiPWBdWb4kvhbJQXyygKWpVT9J5w");

#[program]
pub mod amm_program {
    use super::*;

    /// Initialize a new AMM pool with specified parameters
    pub fn initialize(
        ctx: Context<Initialize>,
        seed: u64,
        fee: u16,
        authority: Option<Pubkey>,
    ) -> Result<()> {
        ctx.accounts.init(seed, fee, authority, &ctx.bumps)?;
        Ok(())
    }

    /// Add liquidity to the pool and receive LP tokens
    pub fn deposit(
        ctx: Context<Deposit>,
        lp_amount: u64,
        max_x: u64,
        max_y: u64,
    ) -> Result<()> {
        ctx.accounts.deposit(lp_amount, max_x, max_y)?;
        Ok(())
    }

    /// Remove liquidity from the pool by burning LP tokens
    pub fn withdraw(
        ctx: Context<Withdraw>,
        lp_amount: u64,
        min_x: u64,
        min_y: u64,
    ) -> Result<()> {
        ctx.accounts.withdraw(lp_amount, min_x, min_y)?;
        Ok(())
    }

    /// Execute a token swap through the AMM pool
    pub fn swap(ctx: Context<Swap>, args: SwapArgs) -> Result<()> {
        ctx.accounts.swap(args)?;
        Ok(())
    }
}
