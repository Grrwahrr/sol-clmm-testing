use crate::util::math::calculate_accrued_fees;
use crate::util::token::transfer_vault_tokens;
use crate::{get_validated_bin_span_mut, get_validated_pool, get_validated_position_mut};
use clmm_interface::error::CLMMError;
use clmm_interface::utils::BINS_PER_SPAN;
use pinocchio::{account_info::AccountInfo, program_error::ProgramError, ProgramResult};

#[inline(always)]
pub fn process_harvest_position(accounts: &[AccountInfo], _instruction_data: &[u8]) -> ProgramResult {
    // Accounts: [ payer, pool, position, mint_a, mint_b, vault_a, vault_b, user_a, user_b, token_program_a, token_program_b, bin_spans... ]
    let [payer, pool, position, mint_a, mint_b, vault_a, vault_b, user_a, user_b, token_program_a, token_program_b, bin_spans @ ..] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Validate: check ownership, data length, account type
    let pool_data = get_validated_pool(pool)?;

    // Validate: given vault accounts match the pool; this implies vault and user token accounts must be of the same mint
    pool_data.check_token_vaults(vault_a, vault_b)?;

    // Validate: check ownership, data length, account type
    let position_data = get_validated_position_mut(position)?;

    // Validate: position belongs to pool
    position_data.check_pool(pool.key())?;

    // Validate: position belongs to the IX signer
    position_data.check_owner(payer.key())?;

    // Validate: payer must sign the instruction
    if !payer.is_signer() {
        return Err(ProgramError::IncorrectAuthority);
    }

    // Calculate accrued fees
    let fees = calculate_accrued_fees(position_data, pool.key(), bin_spans)?;

    // Initialize tracking variables
    let bin_id_lower = position_data.bin_id_lower;
    let bin_id_upper = bin_id_lower + position_data.bin_num - 1;
    let mut last_bin_start = i32::MAX;

    // Iterate over all given BinSpans
    for span_info in bin_spans {
        // Validate: account ownership, account size, account type
        let span = get_validated_bin_span_mut(span_info)?;

        // Validate: BinSpan must belong to the current Pool
        span.check_pool(pool.key())?;

        // Validate: BinSpan is provided in the correct consecutive order
        if last_bin_start != i32::MAX && last_bin_start + BINS_PER_SPAN as i32 != span.start_bin_id {
            return Err(CLMMError::InvalidBinSpanAccount.into());
        }
        last_bin_start = span.start_bin_id;

        let span_start = span.start_bin_id;
        let span_end = span_start + BINS_PER_SPAN as i32 - 1;

        // Determine bins in this span that are part of the Position
        let bin_start = bin_id_lower.max(span_start);
        let bin_end = bin_id_upper.min(span_end);

        // Go through all Bins within the BinSpan
        for current_bin_id in bin_start..=bin_end {
            // Find the offset for Position
            let offset = (current_bin_id - bin_id_lower) as usize;

            if let Some(bin) = span.bin_mut(current_bin_id) {
                position_data.last_fee_per_liquidity_a[offset] = bin.fee_per_liquidity_a;
                position_data.last_fee_per_liquidity_b[offset] = bin.fee_per_liquidity_b;
            }
        }
    }

    // Transfer funds from vault to user
    transfer_vault_tokens(
        mint_a,
        token_program_a,
        vault_a,
        user_a,
        fees.token_a,
        pool_data.vault_a_bump,
    )?;
    transfer_vault_tokens(
        mint_b,
        token_program_b,
        vault_b,
        user_b,
        fees.token_b,
        pool_data.vault_b_bump,
    )?;

    Ok(())
}
