//! Position account definition and utilities for the CLMM program.
//!
//! Each `Position` represents a user’s liquidity allocation across a contiguous
//! range of price bins within a pool. This module defines the on-chain
//! `Position` struct, plus helper methods and trait implementations for safe
//! loading and validation.

use super::{CLMMAccountType, Initializable, RawType};
use crate::error::CLMMError;
use pinocchio::pubkey::Pubkey;
use pinocchio::ProgramResult;

/// On-chain representation of a liquidity position.
///
/// Stored with `#[repr(C)]` to guarantee a stable memory layout.
/// The first field (`account_type`) is used as a discriminator
/// to identify the account as a `Position`.
#[derive(shank::ShankAccount)]
#[repr(C)]
pub struct Position {
    /// Account discriminator: must equal `CLMMAccountType::Position as u64`.
    pub account_type: u64,

    /// The pool PDA this position belongs to.
    pub pool: [u8; 32],

    /// Owner public key for this position.
    pub owner: [u8; 32],

    /// Lower bound bin index of this position’s range.
    pub bin_id_lower: i32,

    /// Number of consecutive bins in this position (bin_id_upper = bin_id_lower + bin_num).
    pub bin_num: i32,

    /// Liquidity allocated per bin within this position.
    ///
    /// Length is currently fixed at 50.
    /// TODO do this dynamically together with IX params (num of bins == upper - lower);
    pub liquidity: [u64; 50],

    /// Snapshot of the cumulative fee-per-liquidity for token A at last update.
    ///
    /// Length is fixed at 50, matching `liquidity`.
    pub last_fee_per_liquidity_a: [u64; 50],

    /// Snapshot of the cumulative fee-per-liquidity for token B at last update.
    ///
    /// Length is fixed at 50, matching `liquidity`.
    pub last_fee_per_liquidity_b: [u64; 50],
}

impl Position {
    /// Returns the pool address as a `Pubkey` reference.
    #[inline(always)]
    pub fn pool(&self) -> &Pubkey {
        &self.pool
    }

    /// Verifies that this account’s discriminator matches `Position`.
    ///
    /// # Errors
    /// Returns `CLMMError::InvalidPositionAccount` if `account_type`
    /// is not `CLMMAccountType::Position as u64`.
    #[inline(always)]
    pub fn check_position_account(&self) -> ProgramResult {
        match self.account_type == CLMMAccountType::Position as u64 {
            true => Ok(()),
            false => Err(CLMMError::InvalidPositionAccount.into()),
        }
    }

    /// Checks that the provided `pool` key matches this position’s pool PDA.
    ///
    /// # Errors
    /// Returns `CLMMError::InvalidPositionAccount` if not equal.
    #[inline(always)]
    pub fn check_pool(&self, pool: &Pubkey) -> ProgramResult {
        if self.pool.eq(pool) {
            return Ok(());
        }
        Err(CLMMError::InvalidPositionAccount.into())
    }

    /// Checks that the provided `user` key matches this position’s owner Pubkey.
    ///
    /// # Errors
    /// Returns `CLMMError::InvalidPositionAccount` if not equal.
    #[inline(always)]
    pub fn check_owner(&self, user: &Pubkey) -> ProgramResult {
        if self.owner.eq(user) {
            return Ok(());
        }
        Err(CLMMError::InvalidPositionAccount.into())
    }
}

impl RawType for Position {
    /// Byte length of the `Position` struct, used to validate account data size.
    const LEN: usize = core::mem::size_of::<Position>();
}

impl Initializable for Position {
    /// Returns `true` if this account has been initialized (`account_type != 0`).
    #[inline(always)]
    fn is_initialized(&self) -> bool {
        self.account_type != 0
    }
}
