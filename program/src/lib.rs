#![no_std]
extern crate alloc;

/// CLMM program entrypoint and common account validation utilities.
///
/// This crate re-exports the on-chain entrypoint, processor logic, and
/// provides helper functions to validate account ownership and load
/// typed state (`Config`, `Pool`, `Position`, `BinSpan`) from account data.
use clmm_interface::state::bin_span::BinSpan;
use clmm_interface::state::config::Config;
use clmm_interface::state::pool::Pool;
use clmm_interface::state::position::Position;
use clmm_interface::state::{load_mut_unchecked, load_unchecked};
use clmm_interface::{program::ID as PROGRAM_ID, TOKEN_KEG, TOKEN_ZQD};
use pinocchio::account_info::AccountInfo;
use pinocchio::program_error::ProgramError;
use pinocchio::ProgramResult;

mod entrypoint;
mod processor;
mod util;

/// Ensures the given account is owned by this CLMM program.
///
/// # Errors
/// Returns `ProgramError::IncorrectProgramId` if `account_info.owner` does not
/// match `PROGRAM_ID`.
#[inline(always)]
fn check_account_owner(account_info: &AccountInfo) -> ProgramResult {
    if !account_info.is_owned_by(&PROGRAM_ID) {
        Err(ProgramError::IncorrectProgramId)
    } else {
        Ok(())
    }
}

/// Ensures the given account is owned by either the SPL Token program or ZQD token program.
///
/// # Errors
/// Returns `ProgramError::IncorrectProgramId` if `account_info.owner` is neither
/// `TOKEN_KEG` nor `TOKEN_ZQD`.
#[inline(always)]
fn check_owned_by_token_program(account_info: &AccountInfo) -> ProgramResult {
    if account_info.is_owned_by(&TOKEN_KEG) || account_info.is_owned_by(&TOKEN_ZQD) {
        Ok(())
    } else {
        Err(ProgramError::IncorrectProgramId)
    }
}

/// Loads and validates an immutable `Config` reference from the given `AccountInfo`.
///
/// Performs:
/// 1. Ownership check against this program.
/// 2. Data length check (`Config::LEN`).
/// 3. Discriminator check for `Config`.
///
/// # Errors
/// - `IncorrectProgramId` if the account is not owned by this program.
/// - `InvalidAccountData` if the discriminator is invalid.
#[inline(always)]
fn get_validated_config(config: &AccountInfo) -> Result<&Config, ProgramError> {
    // Validate: config account ownership
    check_account_owner(config)?;

    // Validate: Checks data length matches type
    let config_data = unsafe { load_unchecked::<Config>(config.borrow_data_unchecked())? };

    // Validate: config account is the correct type
    config_data.check_config_account()?;

    Ok(config_data)
}

/// Loads and validates a mutable `Config` reference from the given `AccountInfo`.
///
/// Same checks as [`get_validated_config`], but returns a mutable borrow.
///
/// # Errors
/// See [`get_validated_config`].
#[inline(always)]
fn get_validated_config_mut(config: &AccountInfo) -> Result<&mut Config, ProgramError> {
    // Validate: config account ownership
    check_account_owner(config)?;

    // Validate: Checks data length matches type
    let config_data = unsafe { load_mut_unchecked::<Config>(config.borrow_mut_data_unchecked())? };

    // Validate: config account is the correct type
    config_data.check_config_account()?;

    Ok(config_data)
}

/// Loads and validates an immutable `Pool` reference from the given `AccountInfo`.
///
/// # Errors
/// - `IncorrectProgramId` if not owned by this program.
/// - `InvalidPoolAccount` if the discriminator is invalid.
#[inline(always)]
fn get_validated_pool(pool: &AccountInfo) -> Result<&Pool, ProgramError> {
    // Validate: pool account ownership
    check_account_owner(pool)?;

    // Validate: Checks data length matches type
    let pool_data = unsafe { load_unchecked::<Pool>(pool.borrow_data_unchecked())? };

    // Validate: pool account is the correct type
    pool_data.check_pool_account()?;

    Ok(pool_data)
}

/// Loads and validates a mutable `Pool` reference from the given `AccountInfo`.
///
/// # Errors
/// See [`get_validated_pool`].
#[inline(always)]
fn get_validated_pool_mut(pool: &AccountInfo) -> Result<&mut Pool, ProgramError> {
    // Validate: pool account ownership
    check_account_owner(pool)?;

    // Validate: Checks data length matches type
    let pool_data = unsafe { load_mut_unchecked::<Pool>(pool.borrow_mut_data_unchecked())? };

    // Validate: pool account is the correct type
    pool_data.check_pool_account()?;

    Ok(pool_data)
}

/// Loads and validates an immutable `Position` reference from the given `AccountInfo`.
///
/// # Errors
/// - `IncorrectProgramId` if not owned by this program.
/// - `InvalidPositionAccount` if the discriminator is invalid.
#[inline(always)]
fn get_validated_position(position: &AccountInfo) -> Result<&Position, ProgramError> {
    // Validate: Position account ownership
    check_account_owner(position)?;

    // Validate: Checks data length matches type
    let position_data = unsafe { load_unchecked::<Position>(position.borrow_data_unchecked())? };

    // Validate: Position account is the correct type
    position_data.check_position_account()?;

    Ok(position_data)
}

/// Loads and validates a mutable `Position` reference from the given `AccountInfo`.
///
/// # Errors
/// See [`get_validated_position`].
#[inline(always)]
fn get_validated_position_mut(position: &AccountInfo) -> Result<&mut Position, ProgramError> {
    // Validate: Position account ownership
    check_account_owner(position)?;

    // Validate: Checks data length matches type
    let position_data = unsafe { load_mut_unchecked::<Position>(position.borrow_mut_data_unchecked())? };

    // Validate: Position account is the correct type
    position_data.check_position_account()?;

    Ok(position_data)
}

/// Loads and validates an immutable `BinSpan` reference from the given `AccountInfo`.
///
/// # Errors
/// - `IncorrectProgramId` if not owned by this program.
/// - `InvalidBinSpanAccount` if the discriminator is invalid.
#[inline(always)]
fn get_validated_bin_span(bin_span: &AccountInfo) -> Result<&BinSpan, ProgramError> {
    // Validate: BinSpan account ownership
    check_account_owner(bin_span)?;

    // Validate: Checks data length matches type
    let bin_span_data = unsafe { load_unchecked::<BinSpan>(bin_span.borrow_data_unchecked())? };

    // Validate: BinSpan account is the correct type
    bin_span_data.check_bin_span_account()?;

    Ok(bin_span_data)
}

/// Loads and validates a mutable `BinSpan` reference from the given `AccountInfo`.
///
/// # Errors
/// See [`get_validated_bin_span`].
#[inline(always)]
fn get_validated_bin_span_mut(bin_span: &AccountInfo) -> Result<&mut BinSpan, ProgramError> {
    // Validate: BinSpan account ownership
    check_account_owner(bin_span)?;

    // Validate: Checks data length matches type
    let bin_span_data = unsafe { load_mut_unchecked::<BinSpan>(bin_span.borrow_mut_data_unchecked())? };

    // Validate: BinSpan account is the correct type
    bin_span_data.check_bin_span_account()?;

    Ok(bin_span_data)
}
