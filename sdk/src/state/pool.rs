use arrayref::{array_ref, array_refs};
use clmm_interface::state::pool::Pool;
use clmm_interface::state::RawType;
use solana_program::pubkey::Pubkey;

/// SDK representation of a pool account
pub struct PoolData {
    /// Token A mint pubkey
    pub token_mint_a: Pubkey,

    /// Token B mint pubkey
    pub token_mint_b: Pubkey,

    /// Token A vault pubkey
    pub token_vault_a: Pubkey,

    /// Token B vault pubkey
    pub token_vault_b: Pubkey,

    /// Accumulated fees
    pub protocol_fees_token_a: u64,
    pub protocol_fees_token_b: u64,

    /// Number of open positions
    pub total_positions: u32,

    /// Currently active bin
    pub active_bin_id: i32,

    /// Price change per bin - in basis points (e.g., 25 = 0.25%)
    pub bin_step: u16,

    /// Current fee for this token pair
    pub fee: u16,

    /// Current protocol fee share for this token pair
    pub protocol_fee_share: u16,

    /// Token A decimals
    pub token_a_decimals: u8,

    /// Token B decimals
    pub token_b_decimals: u8,
}

/// Unpacks the pool account data and returns it in an SDK friendly format
pub fn unpack(data: &Vec<u8>) -> Option<PoolData> {
    let src = array_ref![data, 0, Pool::LEN];
    let (
        _account_type,
        token_a,
        token_b,
        vault_a,
        vault_b,
        protocol_fees_token_a,
        protocol_fees_token_b,
        total_positions,
        active_bin_id,
        bin_step,
        fee,
        protocol_fee_share,
        token_a_decimals,
        token_b_decimals,
        _vault_a_bump,
        _vault_b_bump,
        _alignment,
    ) = array_refs![src, 8, 32, 32, 32, 32, 8, 8, 4, 4, 2, 2, 2, 1, 1, 1, 1, 6];

    let pool = PoolData {
        token_mint_a: Pubkey::new_from_array(*token_a),
        token_mint_b: Pubkey::new_from_array(*token_b),
        token_vault_a: Pubkey::new_from_array(*vault_a),
        token_vault_b: Pubkey::new_from_array(*vault_b),
        protocol_fees_token_a: u64::from_le_bytes(*protocol_fees_token_a),
        protocol_fees_token_b: u64::from_le_bytes(*protocol_fees_token_b),
        total_positions: u32::from_le_bytes(*total_positions),
        active_bin_id: i32::from_le_bytes(*active_bin_id),
        bin_step: u16::from_le_bytes(*bin_step),
        fee: u16::from_le_bytes(*fee),
        protocol_fee_share: u16::from_le_bytes(*protocol_fee_share),
        token_a_decimals: u8::from_le_bytes(*token_a_decimals),
        token_b_decimals: u8::from_le_bytes(*token_b_decimals),
    };

    Some(pool)
}
