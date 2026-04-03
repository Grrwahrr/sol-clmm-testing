use crate::get_validated_config_mut;
use core::marker::PhantomData;
use pinocchio::pubkey::Pubkey;
use pinocchio::{account_info::AccountInfo, program_error::ProgramError, ProgramResult};

#[inline(always)]
pub fn process_propose_admin(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {
    // Decode instruction data
    let args = ProposeAdminData::try_from_bytes(instruction_data)?;

    // Accounts: [ payer, config, ... ]
    let [payer, config, _remaining @ ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Validate: config is the correct account
    let config_data = get_validated_config_mut(config)?;

    // Validate: signer is the admin
    if !payer.is_signer() || !config_data.admin_authority.eq(payer.key()) {
        return Err(ProgramError::IncorrectAuthority);
    }

    // Update proposed admin in the config
    config_data.proposed_admin_authority = *args.proposed_admin();

    Ok(())
}

/// Instruction data for the `ProposeAdmin` instruction.
pub struct ProposeAdminData<'a> {
    raw: *const u8,
    _pd: PhantomData<&'a [u8]>,
}
impl ProposeAdminData<'_> {
    pub fn try_from_bytes(bytes: &[u8]) -> Result<ProposeAdminData, ProgramError> {
        // [proposed_admin: Pubkey]
        if bytes.len() != 32 {
            return Err(ProgramError::InvalidInstructionData);
        }

        Ok(ProposeAdminData {
            raw: bytes.as_ptr(),
            _pd: PhantomData,
        })
    }

    #[inline]
    pub fn proposed_admin(&self) -> &Pubkey {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe { &*(self.raw as *const Pubkey) }
    }
}
