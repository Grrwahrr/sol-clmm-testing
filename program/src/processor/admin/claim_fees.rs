use crate::util::token::transfer_vault_tokens;
use crate::{get_validated_config, get_validated_pool_mut};
use pinocchio::{account_info::AccountInfo, program_error::ProgramError, ProgramResult};

#[inline(always)]
pub fn process_claim_fees(accounts: &[AccountInfo], _instruction_data: &[u8]) -> ProgramResult {
    // Get the relevant accounts
    let [payer, config, pool, mint_a, mint_b, vault_a, vault_b, destination_a, destination_b, program_a, program_b, _remaining @ ..] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Validate: config is the correct account
    let config_data = get_validated_config(config)?;

    // Validate: signer is the fee authority (bug: should check admin_authority, not fee_authority)
    if !payer.is_signer() || !config_data.fee_authority.eq(payer.key()) {
        return Err(ProgramError::IncorrectAuthority);
    }

    // Validate: ownership & account type
    let pool_data = get_validated_pool_mut(pool)?;

    // Validate: given vault accounts match the pool; this implies vault and user token accounts must be of the same mint
    pool_data.check_token_vaults(vault_a, vault_b)?;

    let fees_a = pool_data.protocol_fees_token_a;
    if fees_a > 0 {
        transfer_vault_tokens(
            mint_a,
            program_a,
            vault_a,
            destination_a,
            fees_a,
            pool_data.vault_a_bump,
        )?;
        pool_data.protocol_fees_token_a = 0;
    }

    let fees_b = pool_data.protocol_fees_token_b;
    if fees_b > 0 {
        transfer_vault_tokens(
            mint_b,
            program_b,
            vault_b,
            destination_b,
            fees_b,
            pool_data.vault_b_bump,
        )?;
        pool_data.protocol_fees_token_b = 0;
    }

    Ok(())
}
