//! Token transfer helper utilities for the CLMM program.
//!
//! Provides functions to transfer SPL tokens between user accounts and vaults,
//! handling program-derived authority signing and token program compatibility.

use clmm_interface::error::CLMMError;
use clmm_interface::state::pool::POOL_VAULT_SEED;
use clmm_interface::TOKEN_ZQD;
use pinocchio::account_info::AccountInfo;
use pinocchio::instruction::Signer;
use pinocchio::{seeds, ProgramResult};
use pinocchio_token::instructions::Transfer;

/// Transfers tokens from a user’s token account to another account.
///
/// This performs a CPI to the SPL Token program. It rejects SPL Token 2022
/// mints until support is added to Pinocchio.
///
/// # Parameters
/// - `mint`: The mint account of the token being transferred.
/// - `token_program`: The SPL Token program account (must match the mint).
/// - `from`: Source token account (owned by the user).
/// - `to`: Destination token account.
/// - `authority`: The signer who has authority over `from`.
/// - `amount`: Number of tokens to transfer (in the token’s smallest units).
///
/// # Errors
/// - `CLMMError::Token2022NotSupportedPinocchio` if `token_program` is the
///   TOKEN_ZQD (SPL Token 2022) mint — support pending.
/// - Errors from the underlying SPL Token `Transfer` CPI.
///
/// # TODO
/// - need this PR merged https://github.com/anza-xyz/pinocchio/pull/36
pub fn transfer_user_tokens(
    _mint: &AccountInfo,
    token_program: &AccountInfo,
    from: &AccountInfo,
    to: &AccountInfo,
    authority: &AccountInfo,
    amount: u64,
) -> ProgramResult {
    if token_program.key().eq(&TOKEN_ZQD) {
        return Err(CLMMError::Token2022NotSupportedPinocchio.into());
    }

    Transfer {
        from,
        to,
        authority,
        amount,
    }
    .invoke()?;

    Ok(())
}

/// Transfers tokens from a pool vault to a user account, using PDA signing.
///
/// Derives the vault’s authority signer via the pool vault PDA seeds,
/// then performs a signed CPI to the SPL Token program. Rejects SPL Token 2022
/// mints until support is added to Pinocchio.
///
/// # Parameters
/// - `mint`: The mint account of the token in the vault.
/// - `token_program`: The SPL Token program account (must match the mint).
/// - `from_vault`: Source vault token account (PDA owned by this program).
/// - `to`: Destination user token account.
/// - `amount`: Number of tokens to transfer (in the token’s smallest units).
/// - `vault_bump`: Bump seed used for vault PDA derivation.
///
/// # Errors
/// - `CLMMError::Token2022NotSupportedPinocchio` if `token_program` is the
///   TOKEN_ZQD (SPL Token 2022) mint — support pending.
/// - Errors from the underlying SPL Token `Transfer` CPI.
///
/// # TODO
/// - need this PR merged https://github.com/anza-xyz/pinocchio/pull/36
pub fn transfer_vault_tokens(
    mint: &AccountInfo,
    token_program: &AccountInfo,
    from_vault: &AccountInfo,
    to: &AccountInfo,
    amount: u64,
    vault_bump: u8,
) -> ProgramResult {
    if token_program.key().eq(&TOKEN_ZQD) {
        return Err(CLMMError::Token2022NotSupportedPinocchio.into());
    }

    // Derive the vault PDA seeds for signing
    let vault_bump = &[vault_bump];
    let seeds = seeds!(POOL_VAULT_SEED, mint.key(), vault_bump);
    let signer = Signer::from(&seeds);

    Transfer {
        from: from_vault,
        to,
        authority: from_vault,
        amount,
    }
    .invoke_signed(&[signer])?;

    Ok(())
}
