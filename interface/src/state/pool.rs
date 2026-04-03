//! Pool account definition and validation utilities for the CLMM program.
//!
//! This module defines the on-chain `Pool` account structure, PDA seeds,
//! and helper methods to read and validate pool fields such as mints and vaults.

use super::{CLMMAccountType, Initializable, RawType};
use crate::error::CLMMError;
use pinocchio::account_info::AccountInfo;
use pinocchio::pubkey::Pubkey;
use pinocchio::ProgramResult;

/// Seed for deriving the Pool PDA:
/// ```text
/// Pubkey::find_program_address(&[POOL_SEED, token_mint_a, token_mint_b], program_id)
/// ```
pub const POOL_SEED: &[u8] = b"POOL";

/// Seed for deriving each pool’s vault PDA:
/// ```text
/// Pubkey::find_program_address(&[POOL_VAULT_SEED, pool, token_index], program_id)
/// ```
pub const POOL_VAULT_SEED: &[u8] = b"POOL_VAULT";

/// On-chain representation of a liquidity pool.
///
/// Stored with `#[repr(C, packed)]` to guarantee a stable byte layout
/// and no padding. The first field is a discriminator matching
/// `CLMMAccountType::Pool as u64`.
#[derive(shank::ShankAccount)]
#[repr(C)]
pub struct Pool {
    /// Account discriminator: must equal `CLMMAccountType::Pool as u64`.
    pub account_type: u64,

    /// SPL Token mint address for token A.
    pub token_mint_a: [u8; 32],

    /// SPL Token mint address for token B.
    pub token_mint_b: [u8; 32],

    /// Token A vault PDA address.
    pub token_vault_a: [u8; 32],

    /// Token B vault PDA address.
    pub token_vault_b: [u8; 32],

    /// Accumulated protocol fees in token A.
    pub protocol_fees_token_a: u64,

    /// Accumulated protocol fees in token B.
    pub protocol_fees_token_b: u64,

    /// Total number of active positions in this pool.
    pub total_positions: u32,

    /// Currently active bin index (price range).
    pub active_bin_id: i32,

    /// Price increment per bin, in basis points (e.g., `25` = 0.25%).
    pub bin_step: u16,

    /// Current trading fee for this pool, in basis points.
    pub fee: u16,

    /// Share of each fee paid to the protocol, in basis points.
    pub protocol_fee_share: u16,

    /// Decimal places for token A.
    pub token_a_decimals: u8,

    /// Decimal places for token B.
    pub token_b_decimals: u8,

    /// Bump seed for the token A vault PDA.
    pub vault_a_bump: u8,

    /// Bump seed for the token B vault PDA.
    pub vault_b_bump: u8,
}

impl Pool {
    /// Overwrites the stored token A mint address.
    #[inline(always)]
    pub fn set_token_a(&mut self, token_a: &Pubkey) {
        self.token_mint_a = *token_a;
    }

    /// Overwrites the stored token B mint address.
    #[inline(always)]
    pub fn set_token_b(&mut self, token_b: &Pubkey) {
        self.token_mint_b = *token_b;
    }

    /// Returns the token A mint as a `Pubkey` reference.
    #[inline(always)]
    pub fn token_a(&self) -> &Pubkey {
        &self.token_mint_a
    }

    /// Returns the token B mint as a `Pubkey` reference.
    #[inline(always)]
    pub fn token_b(&self) -> &Pubkey {
        &self.token_mint_b
    }

    /// Overwrites the stored token A vault address.
    #[inline(always)]
    pub fn set_vault_a(&mut self, vault_a: &Pubkey) {
        self.token_vault_a = *vault_a;
    }

    /// Overwrites the stored token B vault address.
    #[inline(always)]
    pub fn set_vault_b(&mut self, vault_b: &Pubkey) {
        self.token_vault_b = *vault_b;
    }

    /// Returns the token A vault as a `Pubkey` reference.
    #[inline(always)]
    pub fn vault_a(&self) -> &Pubkey {
        &self.token_vault_a
    }

    /// Returns the token B vault as a `Pubkey` reference.
    #[inline(always)]
    pub fn vault_b(&self) -> &Pubkey {
        &self.token_vault_b
    }

    /// Verifies the account discriminator matches `Pool`.
    ///
    /// # Errors
    /// Returns `ProgramError::InvalidAccountData` if mismatched.
    #[inline(always)]
    pub fn check_pool_account(&self) -> ProgramResult {
        match self.account_type == CLMMAccountType::Pool as u64 {
            true => Ok(()),
            false => Err(CLMMError::InvalidPoolAccount.into()),
        }
    }

    /// Verifies that the provided mint accounts match the pool’s mints.
    ///
    /// # Parameters
    /// - `mint_a`: AccountInfo for the expected token A mint.
    /// - `mint_b`: AccountInfo for the expected token B mint.
    ///
    /// # Errors
    /// Returns `CLMMError::InvalidMint` if either mint does not match.
    #[inline(always)]
    pub fn check_mint_accounts(&self, mint_a: &AccountInfo, mint_b: &AccountInfo) -> ProgramResult {
        match self.token_mint_a.eq(mint_a.key()) && self.token_mint_b.eq(mint_b.key()) {
            true => Ok(()),
            false => Err(CLMMError::InvalidMint.into()),
        }
    }

    /// Verifies that the provided vault accounts match the pool’s vaults.
    ///
    /// # Parameters
    /// - `vault_a`: AccountInfo for the expected token A vault.
    /// - `vault_b`: AccountInfo for the expected token B vault.
    ///
    /// # Errors
    /// Returns `CLMMError::InvalidVault` if either vault does not match.
    #[inline(always)]
    pub fn check_token_vaults(&self, vault_a: &AccountInfo, vault_b: &AccountInfo) -> ProgramResult {
        match self.token_vault_a.eq(vault_a.key()) && self.token_vault_b.eq(vault_b.key()) {
            true => Ok(()),
            false => Err(CLMMError::InvalidVault.into()),
        }
    }
}

impl RawType for Pool {
    /// Byte length of the `Pool` struct, used to validate account data size.
    const LEN: usize = core::mem::size_of::<Pool>(); // core::mem::size_of::<Pool>(); sometimes breaks with #[repr(C,packed)] - probably due to extra padding bytes to align with u64
}

impl Initializable for Pool {
    /// Returns `true` if the account has been initialized (`account_type != 0`).
    #[inline(always)]
    fn is_initialized(&self) -> bool {
        self.account_type != 0
    }
}
