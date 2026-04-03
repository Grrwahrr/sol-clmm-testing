use crate::{get_validated_config_mut, get_validated_pool_mut};
use core::marker::PhantomData;
use pinocchio::account_info::AccountInfo;
use pinocchio::program_error::ProgramError;
use pinocchio::ProgramResult;

#[inline(always)]
pub fn process_set_fee(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {
    // Decode instruction data
    let args = SetFeeData::try_from_bytes(instruction_data)?;

    // Accounts: [ payer, config, pool, ... ]
    let [payer, config, pool, _remaining @ ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Validate: config is the correct account
    let config_data = get_validated_config_mut(config)?;

    // Validate: signer is the fee authority
    if !payer.is_signer() || !config_data.fee_authority.eq(payer.key()) {
        return Err(ProgramError::IncorrectAuthority);
    }

    // Validate: pool is the correct account
    let pool_data = get_validated_pool_mut(pool)?;

    // Update pool fee
    pool_data.fee = args.fee_bps();

    Ok(())
}

/// Instruction data for the `ProposeAdmin` instruction.
pub struct SetFeeData<'a> {
    raw: *const u8,
    _pd: PhantomData<&'a [u8]>,
}
impl SetFeeData<'_> {
    pub fn try_from_bytes(bytes: &[u8]) -> Result<SetFeeData, ProgramError> {
        // [fee_bps: u16]
        if bytes.len() != 2 {
            return Err(ProgramError::InvalidInstructionData);
        }

        Ok(SetFeeData {
            raw: bytes.as_ptr(),
            _pd: PhantomData,
        })
    }

    #[inline]
    pub fn fee_bps(&self) -> u16 {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        u16::from_le_bytes(unsafe { *(self.raw as *const [u8; 2]) })
    }
}
