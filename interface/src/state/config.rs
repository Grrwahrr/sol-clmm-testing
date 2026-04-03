//! Configuration account for the CLMM program.
//!
//! This module defines the `Config` account, which holds program-wide settings
//! and authority public keys. It also provides helper methods to validate
//! permissions for pool creation and fee updates.

use pinocchio::account_info::AccountInfo;
use pinocchio::program_error::ProgramError;
use pinocchio::pubkey::Pubkey;
use pinocchio::ProgramResult;

use super::{CLMMAccountType, Initializable, RawType};

/// Seed used to derive the program’s Config PDA.
///
/// The full PDA is derived as:
/// ```text
/// Pubkey::find_program_address(&[CONFIG_SEED], program_id)
/// ```
pub const CONFIG_SEED: &[u8] = b"CONFIG";

/// On‐chain representation of the global configuration account.
///
/// This struct is marked `#[repr(C, packed)]` to ensure a stable memory layout
/// with no padding. The first field (`account_type`) acts as a discriminator
/// to identify the account as a `Config`. Other fields store authority keys
/// and default fee parameters.
#[derive(shank::ShankAccount)]
#[repr(C, packed)]
pub struct Config {
    /// Account discriminator: must equal `CLMMAccountType::Config as u64`.
    pub account_type: u64,

    /// Current admin authority public key.
    pub admin_authority: [u8; 32],

    /// Proposed new admin authority public key (set via `ProposeAdmin`).
    pub proposed_admin_authority: [u8; 32],

    /// Public key allowed to create new pools.
    /// If set to `Pubkey::default()`, pool creation is open to anyone.
    pub pool_creation_authority: [u8; 32],

    /// Public key allowed to update pool fees.
    pub fee_authority: [u8; 32],

    /// Default trading fee for newly created pools, in basis points.
    pub default_fee: u16,

    /// Default protocol fee share for newly created pools, in basis points.
    pub default_protocol_fee_share: u16,
}

impl Config {
    /// Returns a reference to the admin authority as a `Pubkey`.
    #[inline(always)]
    pub fn admin_authority(&self) -> &Pubkey {
        &self.admin_authority
    }

    /// Verifies that this account’s discriminator matches `Config`.
    ///
    /// # Errors
    /// Returns `ProgramError::InvalidAccountData` if `account_type`
    /// is not `CLMMAccountType::Config as u64`.
    #[inline(always)]
    pub fn check_config_account(&self) -> ProgramResult {
        match self.account_type == CLMMAccountType::Config as u64 {
            true => Ok(()),
            false => Err(ProgramError::InvalidAccountData),
        }
    }

    /// Checks whether the given signer is authorized to create pools.
    ///
    /// This does not verify that the signer actually signed the transaction;
    /// it only compares public keys. The payer for the `CreateAccount`
    /// instruction must also be a signer.
    ///
    /// # Parameters
    /// - `signer`: The account info of the caller attempting to create a pool.
    ///
    /// # Errors
    /// Returns `ProgramError::InvalidInstructionData` if `signer.key()`
    /// does not match `pool_creation_authority` and `pool_creation_authority`
    /// is not the default (public) key.
    #[inline(always)]
    pub fn check_can_create_pool(&self, signer: &AccountInfo) -> ProgramResult {
        if self.pool_creation_authority == *signer.key() || self.pool_creation_authority == Pubkey::default()
        {
            return Ok(());
        }
        Err(ProgramError::InvalidInstructionData)
    }

    /// Checks whether the given signer is authorized to update fees.
    ///
    /// Verifies both that `signer` is a signer and that its public key
    /// matches `fee_authority`.
    ///
    /// # Parameters
    /// - `signer`: The account info of the caller attempting to update a fee.
    ///
    /// # Errors
    /// Returns `ProgramError::InvalidInstructionData` if either:
    /// - `signer` is not a signer, or
    /// - `signer.key()` does not match `fee_authority`.
    #[inline(always)]
    pub fn check_can_update_fee(&self, signer: &AccountInfo) -> ProgramResult {
        if signer.is_signer() && self.fee_authority == *signer.key() {
            return Ok(());
        }
        Err(ProgramError::InvalidInstructionData)
    }
}

impl RawType for Config {
    /// Byte length of the `Config` struct, used to validate account data size.
    const LEN: usize = core::mem::size_of::<Config>();
}

impl Initializable for Config {
    /// Returns `true` if `account_type` is non-zero (i.e., has been initialized).
    #[inline(always)]
    fn is_initialized(&self) -> bool {
        self.account_type != 0
    }
}
