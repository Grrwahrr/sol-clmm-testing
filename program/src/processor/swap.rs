use crate::util::math::compute_decimal_scaling;
use crate::util::token::{transfer_user_tokens, transfer_vault_tokens};
use crate::{get_validated_bin_span_mut, get_validated_pool_mut};
use clmm_interface::error::CLMMError;
use clmm_interface::state::pool::Pool;
use clmm_interface::utils::calculate_price_from_bin_id;
use clmm_interface::utils::BPS_DENOMINATOR;
use core::marker::PhantomData;
use pinocchio::pubkey::Pubkey;
use pinocchio::{account_info::AccountInfo, program_error::ProgramError, ProgramResult};

#[inline(always)]
pub fn process_swap(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {
    // Decode instruction data
    let args = SwapData::try_from_bytes(instruction_data)?;

    // Get the relevant accounts
    let [payer, pool, mint_token_in, mint_token_out, vault_token_in, vault_token_out, user_token_in, user_token_out, token_program_in, token_program_out, bin_spans @ ..] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Validate: account ownership, account size, account type
    let pool_data = get_validated_pool_mut(pool)?;

    // Determine direction of the swap
    let a_to_b = pool_data.token_mint_a.eq(mint_token_in.key());

    // Verify token mints and vaults depending on swap direction
    if a_to_b {
        // Validate: given mint accounts match the pool
        pool_data.check_mint_accounts(mint_token_in, mint_token_out)?;

        // Validate: given vault accounts match the pool
        pool_data.check_token_vaults(vault_token_in, vault_token_out)?;
    } else {
        // Validate: given mint accounts match the pool
        pool_data.check_mint_accounts(mint_token_out, mint_token_in)?;

        // Validate: given vault accounts match the pool
        pool_data.check_token_vaults(vault_token_out, vault_token_in)?;
    }

    // Compute output amount and check slippage
    let (amount_in, amount_out) = swap(args, pool_data, pool.key(), bin_spans, a_to_b)?;

    // Transfer user tokens to vault
    transfer_user_tokens(
        mint_token_in,
        token_program_in,
        user_token_in,
        vault_token_in,
        payer,
        amount_in,
    )?;

    // Determine the bump for the out vault
    let vault_bump = match a_to_b {
        true => pool_data.vault_b_bump,
        false => pool_data.vault_a_bump,
    };

    // Transfer vault tokens to user
    transfer_vault_tokens(
        mint_token_out,
        token_program_out,
        vault_token_out,
        user_token_out,
        amount_out,
        vault_bump,
    )?;

    Ok(())
}

/// Instruction data for the `Swap` instruction.
pub struct SwapData<'a> {
    raw: *const u8,
    _pd: PhantomData<&'a [u8]>,
}
impl SwapData<'_> {
    pub fn try_from_bytes(bytes: &[u8]) -> Result<SwapData, ProgramError> {
        // [amount_in: u64, amount_out_min: u64]
        if bytes.len() != 16 {
            return Err(ProgramError::InvalidInstructionData);
        }

        Ok(SwapData {
            raw: bytes.as_ptr(),
            _pd: PhantomData,
        })
    }

    pub fn amount_in(&self) -> u64 {
        unsafe { u64::from_le_bytes(*(self.raw as *const [u8; 8])) }
    }

    pub fn amount_out_min(&self) -> u64 {
        unsafe { u64::from_le_bytes(*(self.raw.add(8) as *const [u8; 8])) }
    }
}

pub fn swap(
    args: SwapData,
    pool: &mut Pool,
    pool_key: &Pubkey,
    bin_spans: &[AccountInfo],
    a_to_b: bool,
) -> Result<(u64, u64), ProgramError> {
    let amount_in = args.amount_in();
    let min_amount_out = args.amount_out_min();
    let mut remaining: u64 = amount_in;
    let mut total_out: u64 = 0;

    // Determine factor between Token A & Token B decimals
    let (decimals_factor, is_inverted) =
        compute_decimal_scaling(pool.token_a_decimals, pool.token_b_decimals);

    // Go through all the bins
    for span_info in bin_spans.iter() {
        // Break out of the loop if the swap is complete
        if remaining == 0 {
            break;
        }

        // Validate: account ownership, account size, account type
        let span = get_validated_bin_span_mut(span_info)?;

        // Validate: BinSpan must belong to the current pool
        span.check_pool(pool_key)?;

        // While the amount is not filled
        while remaining > 0 {
            // Validate: BinSpan must contain the pool.active_bin_id; Otherwise break the inner loop to try the next BinSpan
            let Some(bin) = span.bin_mut(pool.active_bin_id) else {
                break;
            };

            // Determine reserves in the active Bin
            let (reserve_in, reserve_out) = if a_to_b {
                (bin.reserve_a, bin.reserve_b)
            } else {
                (bin.reserve_b, bin.reserve_a)
            };

            // Skip empty bins and move active bin
            if bin.liquidity == 0 || reserve_in == 0 || reserve_out == 0 {
                pool.active_bin_id = pool
                    .active_bin_id
                    .checked_add(if a_to_b { 1 } else { -1 })
                    .ok_or(CLMMError::Overflow)?;
                continue;
            }

            // Calculate maximum possible swap considering remaining amount and reserves
            let mut swap_in = remaining.min(reserve_in);
            let mut swap_out = calculate_swap_out(
                swap_in,
                pool.fee,
                pool.bin_step,
                pool.active_bin_id,
                decimals_factor,
                is_inverted,
                a_to_b,
            )?;

            // Cap swap_out to available reserves and recalculate swap_in
            if swap_out > reserve_out {
                swap_out = reserve_out;
                swap_in = reverse_calculate_swap_in(
                    swap_out,
                    pool.fee,
                    pool.bin_step,
                    pool.active_bin_id,
                    decimals_factor,
                    is_inverted,
                )?
                .min(remaining)
                .min(reserve_in);

                // Recalculate with capped swap_in
                swap_out = calculate_swap_out(
                    swap_in,
                    pool.fee,
                    pool.bin_step,
                    pool.active_bin_id,
                    decimals_factor,
                    is_inverted,
                    a_to_b,
                )?;
            }

            // Update reserves with checked arithmetic
            if a_to_b {
                bin.reserve_a = bin.reserve_a.checked_add(swap_in).ok_or(CLMMError::Overflow)?;
                bin.reserve_b = bin.reserve_b.checked_sub(swap_out).ok_or(CLMMError::Overflow)?;
            } else {
                bin.reserve_b = bin.reserve_b.checked_add(swap_in).ok_or(CLMMError::Overflow)?;
                bin.reserve_a = bin.reserve_a.checked_sub(swap_out).ok_or(CLMMError::Overflow)?;
            }

            // Calculate fees for the pool and protocol
            let fee_amount =
                swap_in.checked_mul(pool.fee.into()).ok_or(CLMMError::Overflow)? / BPS_DENOMINATOR;

            let protocol_fee = fee_amount
                .checked_mul(pool.protocol_fee_share.into())
                .ok_or(CLMMError::Overflow)?
                / BPS_DENOMINATOR;

            let lp_fee = fee_amount.checked_sub(protocol_fee).ok_or(CLMMError::Overflow)?;

            // Update protocol fees
            if a_to_b {
                pool.protocol_fees_token_a = pool
                    .protocol_fees_token_a
                    .checked_add(protocol_fee)
                    .ok_or(CLMMError::Overflow)?;
            } else {
                pool.protocol_fees_token_b = pool
                    .protocol_fees_token_b
                    .checked_add(protocol_fee)
                    .ok_or(CLMMError::Overflow)?;
            }

            // Update bin fee accumulators (Q64 format)
            if bin.liquidity > 0 {
                let delta = (lp_fee as u128)
                    .checked_shl(64)
                    .ok_or(CLMMError::Overflow)?
                    .checked_div(bin.liquidity as u128)
                    .ok_or(CLMMError::Overflow)?;

                if a_to_b {
                    bin.fee_per_liquidity_a = bin
                        .fee_per_liquidity_a
                        .checked_add(delta as u64)
                        .ok_or(CLMMError::Overflow)?;
                } else {
                    bin.fee_per_liquidity_b = bin
                        .fee_per_liquidity_b
                        .checked_add(delta as u64)
                        .ok_or(CLMMError::Overflow)?;
                }
            }

            // Update tracking variables
            remaining = remaining.checked_sub(swap_in).ok_or(CLMMError::Overflow)?;
            total_out = total_out.checked_add(swap_out).ok_or(CLMMError::Overflow)?;

            // Move active bin if depleted
            if (a_to_b && bin.reserve_b == 0) || (!a_to_b && bin.reserve_a == 0) {
                pool.active_bin_id = pool
                    .active_bin_id
                    .checked_add(if a_to_b { -1 } else { 1 }) // wrong direction: a_to_b should move right (+1), not left
                    .ok_or(CLMMError::Overflow)?;
            }
        }
    }

    if remaining > 0 {
        Err(CLMMError::InsufficientLiquidity.into())
    } else if total_out < min_amount_out {
        Err(CLMMError::SlippageExceeded.into())
    } else {
        Ok((amount_in - remaining, total_out))
    }
}

/// Helper function to calculate swap output with fee deduction
fn calculate_swap_out(
    swap_in: u64,
    fee_bps: u16,
    bin_step: u16,
    active_bin_id: i32,
    decimals_factor: u64,
    is_inverted: bool,
    a_to_b: bool,
) -> Result<u64, ProgramError> {
    let price = calculate_price_from_bin_id(active_bin_id, bin_step)?;
    let effective_price = if a_to_b { price } else { 1.0 / price };

    // Apply fee and convert to f64
    let amount = (swap_in as f64) * (1.0 - fee_bps as f64 / BPS_DENOMINATOR as f64);

    // Apply price and decimal scaling
    let scaled_amount = amount
        * effective_price
        * (if is_inverted {
            1.0 / decimals_factor as f64
        } else {
            decimals_factor as f64
        });

    // Cconvert to u64
    if scaled_amount.is_nan() || scaled_amount < 0.0 {
        Err(CLMMError::Overflow.into())
    } else {
        Ok(scaled_amount.round() as u64)
    }
}

/// Helper function to reverse calculate swap input from desired output
fn reverse_calculate_swap_in(
    swap_out: u64,
    fee_bps: u16,
    bin_step: u16,
    active_bin_id: i32,
    decimals_factor: u64,
    is_inverted: bool,
) -> Result<u64, ProgramError> {
    let price = calculate_price_from_bin_id(active_bin_id, bin_step)?;
    let fee_factor = 1.0 - (fee_bps as f64 / BPS_DENOMINATOR as f64);

    // Reverse calculation
    let base = (swap_out as f64) / fee_factor / price
        * (if is_inverted {
            decimals_factor as f64
        } else {
            1.0 / decimals_factor as f64
        });

    // Convert to u64
    if base.is_nan() || base < 0.0 {
        Err(CLMMError::Overflow.into())
    } else {
        Ok(base.ceil() as u64)
    }
}
