//! Utility math functions for the CLMM program.

use crate::get_validated_bin_span_mut;
use clmm_interface::error::CLMMError;
use clmm_interface::state::position::Position;
use clmm_interface::utils::BPS_DENOMINATOR;
use pinocchio::account_info::AccountInfo;
use pinocchio::program_error::ProgramError;
use pinocchio::pubkey::Pubkey;

/// Computes a scaling factor to normalize two tokens with different decimals.
///
/// When performing arithmetic between token A and token B amounts, we often
/// need to align their decimal places. This function returns a multiplier
/// and a flag indicating whether to divide instead of multiply.
///
/// # Parameters
/// - `token_a_decimals`: Number of decimal places for token A (0–255).
/// - `token_b_decimals`: Number of decimal places for token B (0–255).
///
/// # Returns
/// A tuple `(scale: u64, invert: bool)`:
/// - If `invert == false`, multiply token A amounts by `scale` to match token B.
/// - If `invert == true`, divide token A amounts by `scale` to match token B.
///
/// # Examples
/// ```
/// // Token A has 6 decimals, Token B has 8 decimals:
/// let (scale, invert) = compute_decimal_scaling(6, 8);
/// assert_eq!((scale, invert), (100, false)); // multiply by 10²
///
/// // Token A has 9 decimals, Token B has 6 decimals:
/// let (scale, invert) = compute_decimal_scaling(9, 6);
/// assert_eq!((scale, invert), (1000, true)); // divide by 10³
/// ```
#[inline(always)]
pub fn compute_decimal_scaling(token_a_decimals: u8, token_b_decimals: u8) -> (u64, bool) {
    let exponent = token_b_decimals as i32 - token_a_decimals as i32;
    if exponent >= 0 {
        // token B has equal or more decimals: multiply A by 10^exponent
        (10u64.pow(exponent as u32), false)
    } else {
        // token A has more decimals: divide A by 10^(-exponent)
        (10u64.pow((-exponent) as u32), true)
    }
}

pub struct AccruedFees {
    pub token_a: u64,
    pub token_b: u64,
}

pub fn calculate_accrued_fees(
    position: &Position,
    pool_key: &Pubkey,
    bin_spans: &[AccountInfo],
) -> Result<AccruedFees, ProgramError> {
    let mut total_a = 0u64;
    let mut total_b = 0u64;

    for i in 0..position.bin_num as usize {
        let bin_id = position.bin_id_lower + i as i32;
        let position_liquidity = position.liquidity[i];

        if position_liquidity == 0 {
            continue;
        }

        // Find bin in pool
        for span_info in bin_spans {
            let span = get_validated_bin_span_mut(span_info)?;
            if span.check_pool(pool_key).is_err() {
                continue;
            }

            if let Some(bin) = span.bin_mut(bin_id) {
                // Calculate fee deltas
                let fee_delta_a = bin
                    .fee_per_liquidity_a
                    .checked_sub(position.last_fee_per_liquidity_a[i])
                    .ok_or(CLMMError::Overflow)?;

                let fee_delta_b = bin
                    .fee_per_liquidity_b
                    .checked_sub(position.last_fee_per_liquidity_b[i])
                    .ok_or(CLMMError::Overflow)?;

                // Calculate accrued fees
                let accrued_a = fee_delta_a
                    .checked_mul(position_liquidity)
                    .ok_or(CLMMError::Overflow)?;

                let accrued_b = fee_delta_b
                    .checked_mul(position_liquidity)
                    .ok_or(CLMMError::Overflow)?;

                total_a = total_a
                    .checked_add(accrued_a / BPS_DENOMINATOR)
                    .ok_or(CLMMError::Overflow)?;

                total_b = total_b
                    .checked_add(accrued_b / BPS_DENOMINATOR)
                    .ok_or(CLMMError::Overflow)?;

                break;
            }
        }
    }

    Ok(AccruedFees {
        token_a: total_a,
        token_b: total_b,
    })
}
