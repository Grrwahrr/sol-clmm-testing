//! The CLMM (Concentrated Liquidity Market Maker) on Solana.
//!
//! This crate provides the on-chain program for a CLMM-style DEX. It includes:
//! - Instruction layouts (`instruction` module)  
//! - Program state types (`state` module)  
//! - Utility math functions (`utils` module)  
//! - Custom error definitions (`error` module)  
//! - Program entrypoint and ID declaration  
//!
//! # Usage
//! Clients will construct and serialize `CLMMInstruction` variants,
//! then invoke the program using its declared ID.
//!

use pinocchio::pubkey::Pubkey;
use pinocchio_pubkey::from_str;

pub mod error;
pub mod instruction;
pub mod state;
pub mod utils;

/// Contains the program ID for the CLMM on Solana.
///
/// The `declare_id!` macro defines:
/// - `program::id()` which returns this `Pubkey`.
/// - `program::check_id(&Pubkey)` which asserts a match or panics.
///
/// Use `program::id()` when building CPI calls or verifying accounts.
pub mod program {
    pinocchio_pubkey::declare_id!("GrrdqcmcaJC5j7wv3S6nxyZdFCDDV7ESqyF8J3BW1GJB");
}

/// The canonical SPL Token program on Solana.
pub const TOKEN_KEG: Pubkey = from_str("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");

/// The canonical SPL Token2022 program on Solana.
pub const TOKEN_ZQD: Pubkey = from_str("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");
