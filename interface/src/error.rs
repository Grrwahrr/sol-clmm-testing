//! Error types for the CLMM (Concentrated Liquidity Market Maker) program.
//!
//! Defines all custom errors that the CLMM program can return and provides
//! a conversion into `ProgramError` for use in on‐chain error handling.

use pinocchio::program_error::ProgramError;

/// All errors returned by the CLMM program.
///
/// Each variant is assigned a unique numeric code (0…16) which is used
/// when converting into a `ProgramError::Custom`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CLMMError {
    // 0–4
    /// Total allocation across bins exceeds 100% (i.e., sum of weights > 10_000 bps).
    AllocationExceeds100 = 0,
    /// A per‐token allocation (for A or B) exceeds the user‐provided maximum.
    AllocationExceedsMaxTokenAmounts = 1,
    /// Attempted to initialize an account that is already in use.
    AlreadyInUse = 2,
    /// Input tokens are not in the expected order: token A must precede token B.
    BadTokenOrder = 3,
    /// Provided `BinSpan` account is not the correct program‐derived address.
    BinSpanNotExpectedPDA = 4,

    // 5–9
    /// The given `bin_id` does not align with the start of its span (modulo `BINS_PER_SPAN`).
    BinIdIsUnaligned = 5,
    /// Token decimal difference between A and B is greater than 12, cannot scale safely.
    DecimalScalingTooLarge = 6,
    /// The provided distribution vector is invalid (e.g., sums to != 10_000 bps).
    InvalidDistribution = 7,
    /// The specified mint address is not a valid SPL Token mint.
    InvalidMint = 8,
    /// The pool PDA derived from the two mints does not match the expected address.
    InvalidPoolPDA = 9,

    // 10–14
    /// The vault token account is not the expected PDA for this pool and token.
    InvalidVault = 10,
    /// Account lamports are below the rent-exempt threshold.
    NotRentExempt = 11,
    /// Arithmetic operation overflowed or underflowed.
    Overflow = 12,
    /// Calculated slippage exceeds the user‐specified slippage tolerance.
    SlippageExceeded = 13,
    /// SPL Token 2022 mint provided, but not yet supported by the Pinocchio library.
    Token2022NotSupportedPinocchio = 14,

    // 15–19
    /// Not enough liquidity available to satisfy the requested operation.
    InsufficientLiquidity = 15,
    /// Provided max slippage value is too large (exceeds program‐defined limit).
    MaxSlippageTooLarge = 16,
    /// Invalid `BinSpan` account
    InvalidBinSpanAccount = 17,
    /// Invalid `Pool` account
    InvalidPoolAccount = 18,
    /// Invalid `Position` account
    InvalidPositionAccount = 19,

    // 20-24
    /// Invalid liquidity amount specified
    InvalidLiquidityAmount = 20,
    /// Can not close a Position that is not empty
    PositionNotEmpty = 21,
    /// Given `BinSpan` accounts are not the required ones
    IncompleteBinCoverage = 22,
    /// No need to rebalance
    NoRebalanceNeeded = 23,
    /// Incomplete Compounding
    IncompleteFeeCompounding = 24,
}

impl From<CLMMError> for ProgramError {
    /// Converts a `CLMMError` into a `ProgramError::Custom` using its numeric code.
    ///
    /// This allows returning high‐level CLMM errors in a form understood by the Solana runtime.
    fn from(e: CLMMError) -> Self {
        ProgramError::Custom(e as u32)
    }
}
