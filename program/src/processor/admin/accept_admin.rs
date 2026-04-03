use crate::get_validated_config_mut;
use pinocchio::pubkey::Pubkey;
use pinocchio::{account_info::AccountInfo, program_error::ProgramError, ProgramResult};

#[inline(always)]
pub fn process_accept_admin(accounts: &[AccountInfo], _instruction_data: &[u8]) -> ProgramResult {
    // Accounts: [ payer, config, ... ]
    let [payer, config, _remaining @ ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Validate: config is the correct account
    let config_data = get_validated_config_mut(config)?;

    // Validate: signer is proposed admin
    if !payer.is_signer() || !config_data.proposed_admin_authority.eq(payer.key()) {
        return Err(ProgramError::IncorrectAuthority);
    }

    // Update admin & proposed admin in the config
    config_data.admin_authority = config_data.proposed_admin_authority;
    config_data.proposed_admin_authority = Pubkey::default();

    Ok(())
}
