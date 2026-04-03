use arrayref::{array_ref, array_refs};
use clmm_interface::state::position::Position;
use clmm_interface::state::RawType;
use solana_program::pubkey::Pubkey;

/// SDK representation of a position account
pub struct PositionData {
    /// Pool address
    pub pool: Pubkey,

    /// Owner address
    pub owner: Pubkey,

    /// The bin id this position starts at
    pub bin_id_lower: i32,

    /// The number of bins allocated to in this position
    pub bin_num: i32,

    /// The liquidity per bin
    pub liquidity: [u64; 50],

    /// The last fee snapshot per bin
    pub last_fee_per_liquidity_a: [u64; 50],
    pub last_fee_per_liquidity_b: [u64; 50],
}

/// Unpacks the position account data and returns it in an SDK friendly format
pub fn unpack(data: &Vec<u8>) -> Option<PositionData> {
    let src = array_ref![data, 0, Position::LEN];
    let (
        _account_type,
        pool,
        owner,
        bin_id_lower,
        bin_num,
        liquidity,
        last_fee_per_liquidity_a,
        last_fee_per_liquidity_b,
    ) = array_refs![src, 8, 32, 32, 4, 4, 400, 400, 400];

    let pool = PositionData {
        pool: Pubkey::new_from_array(*pool),
        owner: Pubkey::new_from_array(*owner),
        bin_id_lower: i32::from_le_bytes(*bin_id_lower),
        bin_num: i32::from_le_bytes(*bin_num),
        liquidity: unpack_u64_array(liquidity),
        last_fee_per_liquidity_a: unpack_u64_array(last_fee_per_liquidity_a),
        last_fee_per_liquidity_b: unpack_u64_array(last_fee_per_liquidity_b),
    };

    Some(pool)
}

fn unpack_u64_array(bytes: &[u8; 400]) -> [u64; 50] {
    //TODO generic
    let mut arr = [0u64; 50];
    for (i, chunk) in bytes.chunks_exact(8).enumerate() {
        // chunk is &[u8] of length 8
        arr[i] = u64::from_le_bytes(chunk.try_into().unwrap());
    }
    arr
}
