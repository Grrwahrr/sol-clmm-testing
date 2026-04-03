use crate::util::token::transfer_vault_tokens;
use crate::{get_validated_bin_span_mut, get_validated_pool, get_validated_position_mut};
use clmm_interface::error::CLMMError;
use clmm_interface::utils::BINS_PER_SPAN;
use core::cmp::Ordering;
use core::marker::PhantomData;
use pinocchio::{account_info::AccountInfo, program_error::ProgramError, ProgramResult};

#[inline(always)]
pub fn process_remove_liquidity(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {
    // Decode instruction data
    let args = RemoveLiquidityData::try_from_bytes(instruction_data)?;
    let liquidity_to_remove = args.liquidity();
    let amount_a_min = args.amount_a_min();
    let amount_b_min = args.amount_b_min();

    // Accounts: [ payer, pool, position, mint_a, mint_b, vault_a, vault_b, user_a, user_b, token_program_a, token_program_b, bin_spans, ... ]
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

    // Calculate total liquidity
    let total_liquidity: u128 = position_data.liquidity.iter().map(|&v| v as u128).sum();

    // Validate: liquidity to remove is within bounds
    if liquidity_to_remove == 0 || liquidity_to_remove > total_liquidity {
        return Err(CLMMError::InvalidLiquidityAmount.into());
    }

    // Initialize tracking variables
    let active_bin_id = pool_data.active_bin_id;
    let pool_key = pool.key();
    let bin_id_lower = position_data.bin_id_lower;
    let bin_id_upper = bin_id_lower + position_data.bin_num; // off-by-one: should be bin_num - 1
    let mut total_a = 0u64;
    let mut total_b = 0u64;
    let mut last_bin_start = i32::MAX;
    let mut bins_found = 0;

    // Iterate over all given BinSpans
    for span_info in bin_spans.iter() {
        // Validate: account ownership, account size, account type
        let span = get_validated_bin_span_mut(span_info)?;

        // Validate: BinSpan must belong to the current Pool
        span.check_pool(pool_key)?;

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

            // Get the Position's liquidity for that Bin
            let existing_liquidity = position_data.liquidity[offset];

            if existing_liquidity == 0 {
                continue;
            }

            // Calculate proportional liquidity to remove
            let removed = ((existing_liquidity as u128 * liquidity_to_remove) / total_liquidity) as u64;
            if removed == 0 {
                continue;
            }

            // Pick the right Bin out of the BinSpan. If it isn't found we need to go to the next BinSpan account
            let Some(bin) = span.bin_mut(current_bin_id) else {
                break;
            };

            // Increment number of Bin's found
            bins_found += 1;

            // Update position liquidity
            position_data.liquidity[offset] = existing_liquidity
                .checked_sub(removed)
                .ok_or(CLMMError::Overflow)?;

            match current_bin_id.cmp(&active_bin_id) {
                Ordering::Less => {
                    bin.reserve_b = bin.reserve_b.checked_sub(removed).ok_or(CLMMError::Overflow)?;
                    bin.liquidity = bin.liquidity.checked_sub(removed).ok_or(CLMMError::Overflow)?;
                    total_b = total_b.checked_add(removed).ok_or(CLMMError::Overflow)?;
                }
                Ordering::Greater => {
                    bin.reserve_a = bin.reserve_a.checked_sub(removed).ok_or(CLMMError::Overflow)?;
                    bin.liquidity = bin.liquidity.checked_sub(removed).ok_or(CLMMError::Overflow)?;
                    total_a = total_a.checked_add(removed).ok_or(CLMMError::Overflow)?;
                }
                Ordering::Equal => {
                    let total_bin_liquidity = bin.liquidity;
                    if total_bin_liquidity == 0 {
                        return Err(CLMMError::InvalidBinSpanAccount.into());
                    }

                    let a_removed = (bin.reserve_a as u128)
                        .checked_mul(removed as u128)
                        .ok_or(CLMMError::Overflow)?
                        / total_bin_liquidity as u128;

                    let b_removed = (bin.reserve_b as u128)
                        .checked_mul(removed as u128)
                        .ok_or(CLMMError::Overflow)?
                        / total_bin_liquidity as u128;

                    bin.reserve_a = bin
                        .reserve_a
                        .checked_sub(a_removed as u64)
                        .ok_or(CLMMError::Overflow)?;
                    bin.reserve_b = bin
                        .reserve_b
                        .checked_sub(b_removed as u64)
                        .ok_or(CLMMError::Overflow)?;
                    bin.liquidity = bin.liquidity.checked_sub(removed).ok_or(CLMMError::Overflow)?;

                    total_a = total_a.checked_add(a_removed as u64).ok_or(CLMMError::Overflow)?;
                    total_b = total_b.checked_add(b_removed as u64).ok_or(CLMMError::Overflow)?;
                }
            }
        }
    }

    // Number of Bin's found must match number of Bin's with liquidity
    let bins_with_liquidity = position_data.liquidity.iter().filter(|&l| *l > 0).count();
    if bins_with_liquidity != bins_found {
        return Err(CLMMError::IncompleteBinCoverage.into());
    }

    // Slippage check
    if total_a < amount_a_min || total_b < amount_b_min {
        return Err(CLMMError::SlippageExceeded.into());
    }

    // Transfer tokens from vaults to user
    transfer_vault_tokens(
        mint_a,
        token_program_a,
        vault_a,
        user_a,
        total_a,
        pool_data.vault_a_bump,
    )?;
    transfer_vault_tokens(
        mint_b,
        token_program_b,
        vault_b,
        user_b,
        total_b,
        pool_data.vault_b_bump,
    )?;

    Ok(())
}

/// Instruction data for the `RemoveLiquidity` instruction.
pub struct RemoveLiquidityData<'a> {
    raw: *const u8,
    _pd: PhantomData<&'a [u8]>,
}
impl RemoveLiquidityData<'_> {
    pub fn try_from_bytes(bytes: &[u8]) -> Result<RemoveLiquidityData, ProgramError> {
        // [liquidity: u128, amount_a_max: u64, amount_b_max: u64]
        if bytes.len() != 32 {
            return Err(ProgramError::InvalidInstructionData);
        }

        Ok(RemoveLiquidityData {
            raw: bytes.as_ptr(),
            _pd: PhantomData,
        })
    }

    pub fn liquidity(&self) -> u128 {
        unsafe { u128::from_le_bytes(*(self.raw as *const [u8; 16])) }
    }

    pub fn amount_a_min(&self) -> u64 {
        unsafe { u64::from_le_bytes(*(self.raw.add(16) as *const [u8; 8])) }
    }

    pub fn amount_b_min(&self) -> u64 {
        unsafe { u64::from_le_bytes(*(self.raw.add(24) as *const [u8; 8])) }
    }
}
