use crate::state::EMPTY_KEY;
use arrayref::{array_ref, array_refs};
use clmm_interface::state::config::Config;
use clmm_interface::state::RawType;
use solana_program::pubkey::Pubkey;

/// SDK representation of the config account
pub struct ConfigData {
    /// The admin address
    pub admin_authority: Pubkey,

    /// The proposed admin address
    pub proposed_admin_authority: Option<Pubkey>,

    /// The authority that can create pools
    pub pool_creation_authority: Option<Pubkey>,

    /// The fee updater
    pub fee_authority: Pubkey,

    /// Default fee level for new pools in bps
    pub default_fee: u16,

    /// Default protocol fee share in bps
    pub default_protocol_fee: u16,
}

/// Unpacks the config account data and returns it in an SDK friendly format
pub fn unpack(data: &Vec<u8>) -> Option<ConfigData> {
    let src = array_ref![data, 0, Config::LEN];
    let (
        _account_type,
        admin_authority,
        proposed_admin_authority,
        pool_creation_authority,
        fee_authority,
        default_fee,
        default_protocol_fee,
    ) = array_refs![src, 8, 32, 32, 32, 32, 2, 2];

    let proposed_admin_authority =
        (proposed_admin_authority != &EMPTY_KEY).then(|| Pubkey::new_from_array(*proposed_admin_authority));

    let pool_creation_authority =
        (pool_creation_authority != &EMPTY_KEY).then(|| Pubkey::new_from_array(*pool_creation_authority));

    Some(ConfigData {
        admin_authority: Pubkey::new_from_array(*admin_authority),
        proposed_admin_authority,
        pool_creation_authority,
        fee_authority: Pubkey::new_from_array(*fee_authority),
        default_fee: u16::from_le_bytes(*default_fee),
        default_protocol_fee: u16::from_le_bytes(*default_protocol_fee),
    })
}
