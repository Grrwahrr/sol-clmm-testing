//! Bin span account and individual bin definition for the CLMM program.
//!
//! A `BinSpan` groups a contiguous range of price bins (of size [`BINS_PER_SPAN`]),
//! storing reserves, liquidity, and fee accumulators for each bin.  
//! Each `BinSpan` is a PDA derived from the pool and span index.

use super::{CLMMAccountType, Initializable, RawType};
use crate::error::CLMMError;
use crate::utils::BINS_PER_SPAN;
use pinocchio::pubkey::Pubkey;
use pinocchio::ProgramResult;

/// Seed for deriving a `BinSpan` PDA:
/// ```text
/// Pubkey::find_program_address(&[BIN_SEED, pool, start_bin_id], program_id)
/// ```
pub const BIN_SEED: &[u8] = b"BIN";

/// On-chain representation of a span of `BINS_PER_SPAN` price bins.
///
/// Stored with `#[repr(C, packed)]` to guarantee a stable memory layout.
/// The first field (`account_type`) is the discriminator identifying this
/// account as a `BinSpan`.
#[repr(C, packed)]
pub struct BinSpan {
    /// Account discriminator: must equal `CLMMAccountType::BinSpan as u64`.
    pub account_type: u64, //TODO benchmark CU impact if this is 1,2,4 byte, memory alignment Q

    /// Pool PDA to which this span belongs.
    pub pool: [u8; 32],

    /// Starting bin index (must be a multiple of `BINS_PER_SPAN`).
    pub start_bin_id: i32,

    /// Fixed‐length array of `Bin` entries, one per price step.
    pub bins: [Bin; BINS_PER_SPAN],
}

impl BinSpan {
    /// Returns the pool address as a `Pubkey` reference.
    #[inline(always)]
    pub fn pool(&self) -> &Pubkey {
        &self.pool
    }

    /// Verifies that this account’s discriminator matches `BinSpan`.
    ///
    /// # Errors
    /// Returns `CLMMError::InvalidBinSpanAccount` if mismatched.
    #[inline(always)]
    pub fn check_bin_span_account(&self) -> ProgramResult {
        match self.account_type == CLMMAccountType::BinSpan as u64 {
            true => Ok(()),
            false => Err(CLMMError::InvalidBinSpanAccount.into()),
        }
    }

    /// Checks that the provided `pool` key matches this span’s pool PDA.
    ///
    /// # Errors
    /// Returns `CLMMError::InvalidBinSpanAccount` if not equal.
    #[inline(always)]
    pub fn check_pool(&self, pool: &Pubkey) -> ProgramResult {
        if self.pool.eq(pool) {
            return Ok(());
        }
        Err(CLMMError::InvalidBinSpanAccount.into())
    }

    /// Returns a mutable reference to the `Bin` corresponding to `bin_id`, if within span.
    ///
    /// # Parameters
    /// - `bin_id`: Global bin index.
    ///
    /// # Returns
    /// - `Some(&mut Bin)` if `start_bin_id <= bin_id < start_bin_id + BINS_PER_SPAN`.
    /// - `None` otherwise.
    pub fn bin_mut(&mut self, bin_id: i32) -> Option<&mut Bin> {
        let offset = bin_id - self.start_bin_id;
        if (0..BINS_PER_SPAN as i32).contains(&offset) {
            Some(&mut self.bins[offset as usize])
        } else {
            None
        }
    }
}

impl RawType for BinSpan {
    /// Byte length of the `BinSpan` struct, used to validate account data size.
    const LEN: usize = core::mem::size_of::<BinSpan>();
}

impl Initializable for BinSpan {
    /// Returns `true` if this account has been initialized (`account_type != 0`).
    #[inline(always)]
    fn is_initialized(&self) -> bool {
        self.account_type != 0
    }
}

/// Individual bin entry within a `BinSpan`.
///
/// Stores reserves, total liquidity, and fee accumulators for one price step.
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct Bin {
    /// Token A reserve amount.
    pub reserve_a: u64,

    /// Token B reserve amount.
    pub reserve_b: u64,

    /// Total liquidity shares in this bin.
    pub liquidity: u64,

    /// Cumulative fee-per-liquidity for token A at last update.
    pub fee_per_liquidity_a: u64,

    /// Cumulative fee-per-liquidity for token B at last update.
    pub fee_per_liquidity_b: u64,
}

impl Bin {
    /// Returns a default, zero-initialized `Bin`.
    ///
    /// All reserves, liquidity, and fee accumulators start at zero.
    pub fn default() -> Bin {
        Bin {
            reserve_a: 0,
            reserve_b: 0,
            liquidity: 0,
            fee_per_liquidity_a: 0,
            fee_per_liquidity_b: 0,
        }
    }
}
