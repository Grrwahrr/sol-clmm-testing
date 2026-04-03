use crate::util::math::compute_decimal_scaling;
use crate::util::token::transfer_user_tokens;
use crate::{get_validated_bin_span_mut, get_validated_pool_mut};
use clmm_interface::state::pool::Pool;
use clmm_interface::state::position::Position;
use clmm_interface::state::{CLMMAccountType, RawType};
use clmm_interface::utils::{calculate_price_from_bin_id, BINS_PER_SPAN};
use clmm_interface::{
    error::CLMMError,
    state::{load_mut_unchecked, Initializable},
    utils::BPS_DENOMINATOR,
};
use core::cmp::Ordering;
use core::marker::PhantomData;
use pinocchio::pubkey::Pubkey;
use pinocchio::sysvars::rent::Rent;
use pinocchio::{account_info::AccountInfo, program_error::ProgramError, ProgramResult};

#[inline(always)]
pub fn process_initialize_position(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {
    // Validate: bin num bounds and IX data size; Decode the instruction data
    let args = InitializePositionData::try_from_bytes(instruction_data)?;

    // Get the relevant accounts
    let [payer, pool, position, mint_token_a, mint_token_b, user_token_a, user_token_b, vault_token_a, vault_token_b, token_program_a, token_program_b, _system, rent_sysvar, bin_spans @ ..] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Validate: check ownership, data length, account type
    let pool_data = get_validated_pool_mut(pool)?;

    // Validate: given mint accounts match the pool
    pool_data.check_mint_accounts(mint_token_a, mint_token_b)?;

    // Validate: given vault accounts match the pool
    pool_data.check_token_vaults(vault_token_a, vault_token_b)?;

    // Validate: Checks the given account key matches the rent sysvar
    let rent = unsafe { Rent::from_account_info_unchecked(rent_sysvar)? };

    // Validate: check `Position` is rent-exempt (~115 CU less with rent account provided in IX)
    if !rent.is_exempt(position.lamports(), Position::LEN) {
        return Err(CLMMError::NotRentExempt.into());
    }

    // SAFETY: single mutable borrow to `Position` account data
    let position = unsafe { load_mut_unchecked::<Position>(position.borrow_mut_data_unchecked())? };

    // Validate: position is an empty account
    if position.is_initialized() {
        return Err(CLMMError::AlreadyInUse.into());
    }

    // Variables
    let bin_num = args.bin_num();
    let bin_id_lower = args.bin_id_lower();
    let mut liquidity = [0u64; 50];
    let mut last_fee_per_liquidity_a = [0u64; 50];
    let mut last_fee_per_liquidity_b = [0u64; 50];

    // Validate: Verify slippage has not been exceeded
    let (required_a, required_b) = calculate_liquidity_allocation(
        args,
        pool.key(),
        pool_data,
        &mut liquidity,
        &mut last_fee_per_liquidity_a,
        &mut last_fee_per_liquidity_b,
        bin_spans,
    )?;

    // Transfer tokens to their vaults
    transfer_user_tokens(
        mint_token_a,
        token_program_a,
        user_token_a,
        vault_token_a,
        payer,
        required_a,
    )?;
    transfer_user_tokens(
        mint_token_b,
        token_program_b,
        user_token_b,
        vault_token_b,
        payer,
        required_b,
    )?;

    // Write data to the position account
    // Validate: requires position account ownership
    position.account_type = CLMMAccountType::Position as u64;
    position.pool = *pool.key();
    position.owner = *payer.key();
    position.bin_id_lower = bin_id_lower;
    position.bin_num = bin_num;
    position.liquidity = liquidity;
    position.last_fee_per_liquidity_a = last_fee_per_liquidity_a;
    position.last_fee_per_liquidity_b = last_fee_per_liquidity_b;

    // Increment number of positions on `Pool`
    pool_data.total_positions += 1;

    Ok(())
}

/// Instruction data for the `AddLiquidityData` instruction.
pub struct InitializePositionData<'a> {
    raw: *const u8,
    _data: PhantomData<&'a [u8]>,
}

impl InitializePositionData<'_> {
    #[inline]
    pub fn try_from_bytes(bytes: &[u8]) -> Result<InitializePositionData, ProgramError> {
        // The minimum expected size of the instruction data
        // - amount_a_max: u64,
        // - amount_b_max: u64,
        // - bin_id_lower: i32,
        // - bin_num: i32,
        // - slippage_bps; u16,
        // - distribution: [u16],
        let len = bytes.len();
        if len < 26 {
            return Err(ProgramError::InvalidInstructionData);
        }

        let data = InitializePositionData {
            raw: bytes.as_ptr(),
            _data: PhantomData,
        };

        // Get bin_num and calculate required total size
        let bin_num = data.bin_num();
        let required_len = 26 + bin_num as usize * 2;

        // Validate: total bin_num is legit
        if len != required_len || bin_num <= 0 || bin_num > 50 {
            return Err(ProgramError::InvalidInstructionData);
        }

        Ok(data)
    }

    #[inline]
    pub fn amount_a_max(&self) -> u64 {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe { u64::from_le_bytes(*(self.raw as *const [u8; 8])) }
    }

    #[inline]
    pub fn amount_b_max(&self) -> u64 {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe { u64::from_le_bytes(*(self.raw.add(8) as *const [u8; 8])) }
    }

    #[inline]
    pub fn bin_id_lower(&self) -> i32 {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe { i32::from_le_bytes(*(self.raw.add(16) as *const [u8; 4])) }
    }

    #[inline]
    pub fn bin_num(&self) -> i32 {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe { i32::from_le_bytes(*(self.raw.add(20) as *const [u8; 4])) }
    }

    #[inline]
    pub fn slippage_bps(&self) -> u16 {
        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe { u16::from_le_bytes(*(self.raw.add(24) as *const [u8; 2])) }
    }

    #[inline]
    pub fn distribution(&self, index: usize) -> Result<u16, ProgramError> {
        if index >= self.bin_num() as usize {
            return Err(CLMMError::InvalidDistribution.into());
        }

        // SAFETY: the `bytes` length was validated in `try_from_bytes`.
        unsafe {
            Ok(u16::from_le_bytes(
                *(self.raw.add(26 + index * 2) as *const [u8; 2]),
            ))
        }
    }
}

#[inline(always)]
fn calculate_liquidity_allocation(
    args: InitializePositionData,
    pool_key: &Pubkey,
    pool_data: &mut Pool,
    liquidity: &mut [u64; 50],
    last_fee_per_liquidity_a: &mut [u64; 50],
    last_fee_per_liquidity_b: &mut [u64; 50],
    bin_spans: &[AccountInfo],
) -> Result<(u64, u64), ProgramError> {
    // De-structure parameters
    let bin_num = args.bin_num();
    let bin_id_lower = args.bin_id_lower();
    let bin_id_upper = bin_id_lower + bin_num - 1;
    let token_a_max = args.amount_a_max();
    let token_b_max = args.amount_b_max();
    let max_slippage = args.slippage_bps();
    let active_bin = pool_data.active_bin_id;
    //TODO this doesn't guarantee all  50 array items for each data point is zero allocated, user may just allocate 5 bins or 1 or something

    // Validate: Max slippage must not exceed 100%
    if max_slippage as u64 > BPS_DENOMINATOR {
        return Err(CLMMError::MaxSlippageTooLarge.into());
    }

    // Allocate for accumulation
    let mut total_bps: u16 = 0;
    let mut total_token_a: u64 = 0;
    let mut total_token_b: u64 = 0;
    let mut last_bin_start = i32::MAX;

    // Iterate over all BinSpans
    for span_info in bin_spans.iter() {
        // Validate: account ownership, account size, account type
        let span = get_validated_bin_span_mut(span_info)?;

        // Validate: BinSpan must belong to the current pool
        span.check_pool(pool_key)?;

        // Validate: BinSpan is provided in the correct consecutive order
        if last_bin_start != i32::MAX && last_bin_start + BINS_PER_SPAN as i32 != span.start_bin_id {
            return Err(CLMMError::InvalidBinSpanAccount.into());
        }
        last_bin_start = span.start_bin_id;

        let span_start = span.start_bin_id;
        let span_end = span_start + BINS_PER_SPAN as i32 - 1;

        // Determine bins in this span that are part of the position
        let bin_start = bin_id_lower.max(span_start);
        let bin_end = bin_id_upper.min(span_end);

        // While not all Bins have been allocated
        for current_bin_id in bin_start..=bin_end {
            let offset = (current_bin_id - bin_id_lower) as usize;

            // Get the percentage allocation for the current bin
            let bin_bps = args.distribution(offset)?;

            // Validate: Bin allocation must not exceed 100%
            if bin_bps as u64 > BPS_DENOMINATOR {
                return Err(CLMMError::AllocationExceeds100.into());
            }

            // Skip empty allocations
            if bin_bps == 0 {
                liquidity[offset] = 0;
                last_fee_per_liquidity_a[offset] = 0;
                last_fee_per_liquidity_b[offset] = 0;
                continue;
            }

            // Validate: BinSpan must contain the current_bin_id; Otherwise break the inner loop to try the next BinSpan
            let Some(bin) = span.bin_mut(current_bin_id) else {
                break;
            };

            // Copy last fee info from each Bin
            last_fee_per_liquidity_a[offset] = bin.fee_per_liquidity_a;
            last_fee_per_liquidity_b[offset] = bin.fee_per_liquidity_b;

            // Increase total allocation basis points
            total_bps = total_bps.checked_add(bin_bps).ok_or(CLMMError::Overflow)?;

            // Calculate token amounts for this bin
            match current_bin_id.cmp(&active_bin) {
                Ordering::Less => {
                    // Bins below active only receive Token B
                    let delta_b = token_b_max
                        .checked_mul(bin_bps as u64)
                        .ok_or(CLMMError::Overflow)?
                        / BPS_DENOMINATOR;

                    // Update bin reserves and liquidity
                    bin.reserve_b = bin.reserve_b.checked_add(delta_b).ok_or(CLMMError::Overflow)?;

                    bin.liquidity = bin.liquidity.checked_add(delta_b).ok_or(CLMMError::Overflow)?;

                    liquidity[offset] = delta_b;
                    total_token_b = total_token_b.checked_add(delta_b).ok_or(CLMMError::Overflow)?;
                }
                Ordering::Greater => {
                    // Bins above active only receive Token A
                    let delta_a = token_a_max
                        .checked_mul(bin_bps as u64)
                        .ok_or(CLMMError::Overflow)?
                        / BPS_DENOMINATOR;

                    // Update bin reserves and liquidity
                    bin.reserve_a = bin.reserve_a.checked_add(delta_a).ok_or(CLMMError::Overflow)?;

                    bin.liquidity = bin.liquidity.checked_add(delta_a).ok_or(CLMMError::Overflow)?;

                    liquidity[offset] = delta_a;
                    total_token_a = total_token_a.checked_add(delta_a).ok_or(CLMMError::Overflow)?;
                }
                Ordering::Equal => {
                    // Handle initial empty bin case based on the Bin's price
                    let (ratio_a, ratio_b) = if bin.liquidity == 0 {
                        let price = calculate_price_from_bin_id(current_bin_id, pool_data.bin_step)?;
                        let (decimals_factor, is_inverted) =
                            compute_decimal_scaling(pool_data.token_a_decimals, pool_data.token_b_decimals);

                        // Apply decimal scaling to price
                        let scaled_price = if is_inverted {
                            price / decimals_factor as f64
                        } else {
                            price * decimals_factor as f64
                        };

                        // First depositor sets the ratio (1:scaled_price)
                        (1.0, scaled_price)
                    } else {
                        // Calculate ratios
                        (
                            bin.reserve_a as f64 / bin.liquidity as f64,
                            bin.reserve_b as f64 / bin.liquidity as f64,
                        )
                    };

                    // Calculate allocations using floating point math
                    let allocated_a =
                        (token_a_max as f64 * bin_bps as f64 / BPS_DENOMINATOR as f64) * ratio_a;
                    let allocated_b =
                        (token_b_max as f64 * bin_bps as f64 / BPS_DENOMINATOR as f64) * ratio_b;

                    // Convert to u64 with safety checks
                    let allocated_a = allocated_a.ceil() as u64;
                    let allocated_b = allocated_b.ceil() as u64;

                    // Check individual allocation doesn't exceed proportional max
                    let max_a_allocation =
                        (token_a_max as f64 * bin_bps as f64 / BPS_DENOMINATOR as f64).ceil() as u64;
                    let max_b_allocation =
                        (token_b_max as f64 * bin_bps as f64 / BPS_DENOMINATOR as f64).ceil() as u64;

                    if allocated_a > max_a_allocation || allocated_b > max_b_allocation {
                        return Err(CLMMError::Overflow.into());
                    }

                    // Update bin state
                    bin.reserve_a = bin
                        .reserve_a
                        .checked_add(allocated_a)
                        .ok_or(CLMMError::Overflow)?;

                    bin.reserve_b = bin
                        .reserve_b
                        .checked_add(allocated_b)
                        .ok_or(CLMMError::Overflow)?;

                    let alloc_a_plus_b = allocated_a.checked_add(allocated_b).ok_or(CLMMError::Overflow)?;

                    bin.liquidity = bin
                        .liquidity
                        .checked_add(alloc_a_plus_b)
                        .ok_or(CLMMError::Overflow)?;

                    // Track totals
                    liquidity[offset] = alloc_a_plus_b;
                    total_token_a = total_token_a
                        .checked_add(allocated_a)
                        .ok_or(CLMMError::Overflow)?;

                    total_token_b = total_token_b
                        .checked_add(allocated_b)
                        .ok_or(CLMMError::Overflow)?;
                }
            }
        }
    }

    // Validate: distribution did add up to 100%
    if total_bps != 10_000 {
        return Err(CLMMError::AllocationExceeds100.into());
    }

    // Validate: protect against slippage
    let slip_factor = 1.0 - (max_slippage as f64 / BPS_DENOMINATOR as f64);
    let min_a = (token_a_max as f64 * slip_factor).ceil() as u64;
    let min_b = (token_b_max as f64 * slip_factor).ceil() as u64;

    if total_token_a < min_a || total_token_b < min_b {
        return Err(CLMMError::SlippageExceeded.into());
    }

    // Validate total amounts don't exceed user's maximums
    if total_token_a > token_a_max || total_token_b > token_b_max {
        return Err(CLMMError::AllocationExceedsMaxTokenAmounts.into());
    }

    Ok((total_token_a, total_token_b))
}
