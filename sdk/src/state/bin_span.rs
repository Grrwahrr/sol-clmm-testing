use arrayref::{array_ref, array_refs};
use clmm_interface::state::bin_span::{Bin, BinSpan};
use clmm_interface::state::RawType;
use clmm_interface::utils::BINS_PER_SPAN;
use solana_program::pubkey::Pubkey;

/// SDK representation of the `BinSpan` account
pub struct BinSpanData {
    /// The pool address this `BinSpan` is part of
    pub pool: Pubkey,

    /// Starting bin ID (multiple of BINS_PER_SPAN)
    pub start_bin_id: i32,

    /// The span of `Bin` objects
    pub bins: [Bin; BINS_PER_SPAN],
}

/// Unpacks the `BinSpan` account data and returns it in an SDK friendly format
pub fn unpack(data: &Vec<u8>) -> Option<BinSpanData> {
    const SIZE_OF_BIN: usize = std::mem::size_of::<Bin>();
    let src = array_ref![data, 0, BinSpan::LEN];

    let (_account_type, pool, start_bin_id, bins_data) =
        array_refs![src, 8, 32, 4, SIZE_OF_BIN * BINS_PER_SPAN];

    let mut bins = [Bin::default(); BINS_PER_SPAN];
    for i in 0..BINS_PER_SPAN {
        let offset = i * SIZE_OF_BIN;
        let bin_bytes = array_ref![bins_data, offset, SIZE_OF_BIN];
        bins[i] = unpack_bin(bin_bytes);
    }

    Some(BinSpanData {
        pool: Pubkey::new_from_array(*pool),
        start_bin_id: i32::from_le_bytes(*start_bin_id),
        bins,
    })
}

pub fn unpack_bin(data: &[u8; 40]) -> Bin {
    let (reserve_a, reserve_b, liquidity, fee_per_liquidity_a, fee_per_liquidity_b) =
        array_refs![data, 8, 8, 8, 8, 8];

    Bin {
        reserve_a: u64::from_le_bytes(*reserve_a),
        reserve_b: u64::from_le_bytes(*reserve_b),
        liquidity: u64::from_le_bytes(*liquidity),
        fee_per_liquidity_a: u64::from_le_bytes(*fee_per_liquidity_a),
        fee_per_liquidity_b: u64::from_le_bytes(*fee_per_liquidity_b),
    }
}
