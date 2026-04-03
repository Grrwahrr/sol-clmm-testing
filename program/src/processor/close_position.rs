use crate::{get_validated_pool_mut, get_validated_position};
use clmm_interface::error::CLMMError;
use pinocchio::{account_info::AccountInfo, program_error::ProgramError, ProgramResult};

#[inline(always)]
pub fn process_close_position(accounts: &[AccountInfo], _instruction_data: &[u8]) -> ProgramResult {
    // Accounts: [ payer, pool, position ]
    let [payer, pool, position, _unused @ ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Validate: check ownership, data length, account type
    let pool_data = get_validated_pool_mut(pool)?;

    // Validate: check ownership, data length, account type
    let position_data = get_validated_position(position)?;

    // Validate: position belongs to pool
    position_data.check_pool(pool.key())?;

    // Validate: position belongs to the IX signer; This will NOT check that payer signed (it's public)
    position_data.check_owner(payer.key())?;

    // Check all liquidity is removed
    if position_data.liquidity.iter().any(|&l| l != 0) {
        return Err(CLMMError::PositionNotEmpty.into());
    }

    // Decrement number of positions in the pool
    pool_data.total_positions -= 1;

    // Transfer rent exemption balance back to owner
    let refund = position.lamports();
    *position.try_borrow_mut_lamports()? = 0u64;
    *payer.try_borrow_mut_lamports()? += refund;

    // Zero data length, owner
    position.close()?;

    Ok(())
}
