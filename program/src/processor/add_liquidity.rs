use crate::util::token::transfer_user_tokens;
use crate::{get_validated_bin_span_mut, get_validated_pool, get_validated_position_mut};
use clmm_interface::error::CLMMError;
use clmm_interface::utils::BINS_PER_SPAN;
use core::cmp::Ordering;
use core::marker::PhantomData;
use pinocchio::{account_info::AccountInfo, program_error::ProgramError, ProgramResult};

#[inline(always)]
pub fn process_add_liquidity(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {
    // Decode instruction data
    let args = AddLiquidityData::try_from_bytes(instruction_data)?;
    let delta_liquidity = args.liquidity();
    let max_amount_a = args.amount_a_max();
    let max_amount_b = args.amount_b_max();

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

    // Validate: payer must sign the instruction;
    // While this would become a 'donation' if someone else signs and adds their token accounts that may not be desirable
    if !payer.is_signer() {
        return Err(ProgramError::IncorrectAuthority);
    }

    // Calculate total existing liquidity in position
    let total_existing_liquidity: u128 = position_data.liquidity.iter().map(|&l| l as u128).sum();

    if total_existing_liquidity == 0 {
        return Err(CLMMError::InvalidPositionAccount.into());
    }

    if delta_liquidity == 0 {
        return Err(CLMMError::InvalidLiquidityAmount.into());
    }

    // Initialize tracking variables
    let active_bin_id = pool_data.active_bin_id;
    let pool_key = pool.key();
    let bin_id_lower = position_data.bin_id_lower;
    let bin_id_upper = bin_id_lower + position_data.bin_num - 1;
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

            // Calculate proportional liquidity to add
            let numerator = existing_liquidity as u128 * delta_liquidity;
            let delta_for_bin = (numerator / total_existing_liquidity) as u64;

            if delta_for_bin == 0 {
                continue;
            }

            // Pick the right Bin out of the BinSpan. If it isn't found we need to go to the next BinSpan account
            let Some(bin) = span.bin_mut(current_bin_id) else {
                break;
            };

            // Increment number of Bin's found
            bins_found += 1;

            // Update fee tracking before modifying liquidity
            position_data.last_fee_per_liquidity_a[offset] = bin.fee_per_liquidity_a;
            position_data.last_fee_per_liquidity_b[offset] = bin.fee_per_liquidity_b;

            match current_bin_id.cmp(&active_bin_id) {
                Ordering::Less => {
                    // Below active bin - only add token B
                    bin.reserve_b = bin
                        .reserve_b
                        .checked_add(delta_for_bin)
                        .ok_or(CLMMError::Overflow)?;
                    bin.liquidity = bin
                        .liquidity
                        .checked_add(delta_for_bin)
                        .ok_or(CLMMError::Overflow)?;
                    total_b = total_b.checked_add(delta_for_bin).ok_or(CLMMError::Overflow)?;
                }
                Ordering::Greater => {
                    // Above active bin - only add token A
                    bin.reserve_a = bin
                        .reserve_a
                        .checked_add(delta_for_bin)
                        .ok_or(CLMMError::Overflow)?;
                    bin.liquidity = bin
                        .liquidity
                        .checked_add(delta_for_bin)
                        .ok_or(CLMMError::Overflow)?;
                    total_a = total_a.checked_add(delta_for_bin).ok_or(CLMMError::Overflow)?;
                }
                Ordering::Equal => {
                    // Active bin - proportional addition
                    let total_bin_liquidity = bin.liquidity;
                    if total_bin_liquidity == 0 {
                        return Err(CLMMError::InvalidBinSpanAccount.into());
                    }

                    let a_amount = (delta_for_bin as u128)
                        .checked_mul(bin.reserve_a as u128)
                        .ok_or(CLMMError::Overflow)?
                        / total_bin_liquidity as u128;

                    let b_amount = (delta_for_bin as u128)
                        .checked_mul(bin.reserve_b as u128)
                        .ok_or(CLMMError::Overflow)?
                        / total_bin_liquidity as u128;

                    bin.reserve_a = bin
                        .reserve_a
                        .checked_add(a_amount as u64)
                        .ok_or(CLMMError::Overflow)?;
                    bin.reserve_b = bin
                        .reserve_b
                        .checked_add(b_amount as u64)
                        .ok_or(CLMMError::Overflow)?;
                    bin.liquidity = bin
                        .liquidity
                        .checked_add(delta_for_bin)
                        .ok_or(CLMMError::Overflow)?;

                    total_a = total_a.checked_add(a_amount as u64).ok_or(CLMMError::Overflow)?;
                    total_b = total_b.checked_add(b_amount as u64).ok_or(CLMMError::Overflow)?;
                }
            }

            // Update position liquidity
            position_data.liquidity[offset] = position_data.liquidity[offset]
                .checked_add(delta_for_bin)
                .ok_or(CLMMError::Overflow)?;
        }
    }

    // Number of Bin's found must match number of Bin's with liquidity
    let bins_with_liquidity = position_data.liquidity.iter().filter(|&l| *l > 0).count();
    if bins_with_liquidity != bins_found {
        return Err(CLMMError::IncompleteBinCoverage.into());
    }

    // Slippage check
    if total_a > max_amount_a || total_b > max_amount_b {
        return Err(CLMMError::SlippageExceeded.into());
    }

    // Transfer tokens to their vaults
    transfer_user_tokens(mint_a, token_program_a, user_a, vault_a, payer, total_a)?;
    transfer_user_tokens(mint_b, token_program_b, user_b, vault_b, payer, total_b)?;

    Ok(())
}

/// Instruction data for the `AddLiquidity` instruction.
pub struct AddLiquidityData<'a> {
    raw: *const u8,
    _pd: PhantomData<&'a [u8]>,
}
impl AddLiquidityData<'_> {
    pub fn try_from_bytes(bytes: &[u8]) -> Result<AddLiquidityData, ProgramError> {
        // [liquidity: u128, amount_a_max: u64, amount_b_max: u64]
        if bytes.len() != 32 {
            return Err(ProgramError::InvalidInstructionData);
        }

        Ok(AddLiquidityData {
            raw: bytes.as_ptr(),
            _pd: PhantomData,
        })
    }

    pub fn liquidity(&self) -> u128 {
        unsafe { u128::from_le_bytes(*(self.raw as *const [u8; 16])) }
    }

    pub fn amount_a_max(&self) -> u64 {
        unsafe { u64::from_le_bytes(*(self.raw.add(16) as *const [u8; 8])) }
    }

    pub fn amount_b_max(&self) -> u64 {
        unsafe { u64::from_le_bytes(*(self.raw.add(24) as *const [u8; 8])) }
    }
}
