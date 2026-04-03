//! State definitions and utilities for CLMM program accounts.
//!
//! This module defines the on-chain account types, raw loading utilities,
//! and initialization traits used to safely cast Solana account data
//! into Rust structs.

use pinocchio::program_error::ProgramError;

pub mod bin_span;
pub mod config;
pub mod pool;
pub mod position;

/// Account type discriminator for CLMM program accounts.
///
/// Stored as the first byte in each account’s data to identify its variant.
#[repr(u8)]
pub enum CLMMAccountType {
    /// Account is uninitialized.
    Uninitialized = 0,
    /// Global configuration account.
    Config,
    /// Liquidity pool account.
    Pool,
    /// Liquidity position account.
    Position,
    /// Bin span account (price span data).
    BinSpan,
}

/// Marker trait for types that can be safely cast from raw account bytes.
///
/// Implementors must ensure that the type’s layout has no unexpected padding
/// and that `LEN` matches the exact byte length of the type.
pub trait RawType {
    /// Exact byte length of the type.
    const LEN: usize;
}

/// Trait for account data types that include an “initialized” flag.
///
/// Used by loading utilities to verify that an account has been properly
/// initialized before use.
pub trait Initializable {
    /// Returns `true` if this account’s data indicates initialization.
    fn is_initialized(&self) -> bool;
}

/// Safely load an immutable reference to a `T` from raw account bytes.
///
/// This checks both that:
/// 1. The byte slice length equals `T::LEN`.
/// 2. The `is_initialized()` method returns `true`.
///
/// # Safety
/// - Caller must ensure `bytes` contains a valid bit-pattern for `T`.
/// - `T` must implement `RawType + Initializable`.
///
/// # Errors
/// - `ProgramError::InvalidAccountData` if `bytes.len() != T::LEN`.
/// - `ProgramError::UninitializedAccount` if `T::is_initialized()` is `false`.
///
/// # Examples
/// ```ignore
/// // Assume `data` is a &[u8] fetched from an account.
/// let cfg: &Config = unsafe { load::<Config>(data)? };
/// ```
#[inline(always)]
pub unsafe fn load<T: Initializable + RawType>(bytes: &[u8]) -> Result<&T, ProgramError> {
    load_unchecked(bytes).and_then(|t: &T| {
        if t.is_initialized() {
            Ok(t)
        } else {
            Err(ProgramError::UninitializedAccount)
        }
    })
}

/// Load an immutable reference to a `T` from raw bytes without initialization check.
///
/// Only verifies that `bytes.len() == T::LEN`.
///
/// # Safety
/// - Caller must ensure `bytes` contains a valid bit-pattern for `T`.
/// - `T` must implement `RawType`.
///
/// # Errors
/// - `ProgramError::InvalidAccountData` if `bytes.len() != T::LEN`.
#[inline(always)]
pub unsafe fn load_unchecked<T: RawType>(bytes: &[u8]) -> Result<&T, ProgramError> {
    if bytes.len() != T::LEN {
        return Err(ProgramError::InvalidAccountData);
    }
    Ok(&*(bytes.as_ptr() as *const T))
}

/// Safely load a mutable reference to a `T` from raw account bytes.
///
/// This checks both that:
/// 1. The byte slice length equals `T::LEN`.
/// 2. The `is_initialized()` method returns `true`.
///
/// # Safety
/// - Caller must ensure `bytes` contains a valid bit-pattern for `T`.
/// - `T` must implement `RawType + Initializable`.
///
/// # Errors
/// - `ProgramError::InvalidAccountData` if `bytes.len() != T::LEN`.
/// - `ProgramError::UninitializedAccount` if `T::is_initialized()` is `false`.
#[inline(always)]
pub unsafe fn load_mut<T: Initializable + RawType>(bytes: &mut [u8]) -> Result<&mut T, ProgramError> {
    load_mut_unchecked(bytes).and_then(|t: &mut T| {
        if t.is_initialized() {
            Ok(t)
        } else {
            Err(ProgramError::UninitializedAccount)
        }
    })
}

/// Load a mutable reference to a `T` from raw bytes without initialization check.
///
/// Only verifies that `bytes.len() == T::LEN`.
///
/// # Safety
/// - Caller must ensure `bytes` contains a valid bit-pattern for `T`.
/// - `T` must implement `RawType`.
///
/// # Errors
/// - `ProgramError::InvalidAccountData` if `bytes.len() != T::LEN`.
#[inline(always)]
pub unsafe fn load_mut_unchecked<T: RawType>(bytes: &mut [u8]) -> Result<&mut T, ProgramError> {
    if bytes.len() != T::LEN {
        return Err(ProgramError::InvalidAccountData);
    }
    Ok(&mut *(bytes.as_mut_ptr() as *mut T))
}
