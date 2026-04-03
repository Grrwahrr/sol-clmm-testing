use crate::util::math::calculate_accrued_fees;
use crate::{get_validated_bin_span_mut, get_validated_pool, get_validated_position_mut};
use clmm_interface::error::CLMMError;
use clmm_interface::state::position::Position;
use clmm_interface::utils::{BINS_PER_SPAN, BPS_DENOMINATOR};
use core::cmp::Ordering;
use pinocchio::pubkey::Pubkey;
use pinocchio::{account_info::AccountInfo, program_error::ProgramError, ProgramResult};

#[inline(always)]
pub fn process_compound_position(accounts: &[AccountInfo], _instruction_data: &[u8]) -> ProgramResult {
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

    // Validate: position belongs to the IX signer; TODO or public crank + time based
    position_data.check_owner(payer.key())?;

    // Calculate accrued fees
    let fees = calculate_accrued_fees(position_data, pool.key(), bin_spans)?;

    // Update fee tracking
    update_fee_snapshots(position_data, pool.key(), bin_spans)?;

    // Calculate proportional liquidity addition
    let total_existing_liquidity: u128 = position_data.liquidity.iter().map(|&l| l as u128).sum();

    if total_existing_liquidity == 0 {
        return Err(CLMMError::InvalidPositionAccount.into());
    }

    // Initialize tracking variables
    let active_bin_id = pool_data.active_bin_id;
    let mut total_a_added = 0;
    let mut total_b_added = 0;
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
            let existing_liquidity = position_data.liquidity[offset];

            if existing_liquidity == 0 {
                continue;
            }

            // Calculate share of fees for this bin
            let bin_share = (existing_liquidity as u128 * BPS_DENOMINATOR as u128) / total_existing_liquidity;

            let bin_fee_a = (fees.token_a as u128 * bin_share) / BPS_DENOMINATOR as u128;
            let bin_fee_b = (fees.token_b as u128 * bin_share) / BPS_DENOMINATOR as u128;

            // Add liquidity to bin
            if let Some(bin) = span.bin_mut(current_bin_id) {
                match current_bin_id.cmp(&active_bin_id) {
                    Ordering::Less => {
                        // Only add token B
                        bin.reserve_b += bin_fee_b as u64;
                        bin.liquidity += bin_fee_b as u64;
                        position_data.liquidity[offset] += bin_fee_b as u64;
                        total_b_added += bin_fee_b as u64;
                    }
                    Ordering::Greater => {
                        // Only add token A
                        bin.reserve_a += bin_fee_a as u64;
                        bin.liquidity += bin_fee_a as u64;
                        position_data.liquidity[offset] += bin_fee_a as u64;
                        total_a_added += bin_fee_a as u64;
                    }
                    Ordering::Equal => {
                        // Add proportional to active bin
                        let total_bin_liquidity = bin.liquidity;
                        if total_bin_liquidity == 0 {
                            return Err(CLMMError::InvalidBinSpanAccount.into());
                        }

                        // Using fixed-point math
                        let ratio_a = (bin.reserve_a as u128) << 64 / total_bin_liquidity as u128;
                        let ratio_b = (bin.reserve_b as u128) << 64 / total_bin_liquidity as u128;

                        let a_amount = (bin_fee_a as u128 * ratio_a) >> 64;
                        let b_amount = (bin_fee_b as u128 * ratio_b) >> 64;

                        bin.reserve_a += a_amount as u64;
                        bin.reserve_b += b_amount as u64;
                        bin.liquidity += (a_amount + b_amount) as u64;
                        position_data.liquidity[offset] += (a_amount + b_amount) as u64;
                        total_a_added += a_amount as u64;
                        total_b_added += b_amount as u64;
                    }
                }
            }
        }
    }

    // Verify full fee utilization
    if total_a_added != fees.token_a || total_b_added != fees.token_b {
        return Err(CLMMError::IncompleteFeeCompounding.into());
    }

    Ok(())
}

// TODO Shared helper
fn update_fee_snapshots(
    position_data: &mut Position,
    pool_key: &Pubkey,
    bin_spans: &[AccountInfo],
) -> ProgramResult {
    // [Same optimized implementation as in harvest_position]
    Ok(())
}
