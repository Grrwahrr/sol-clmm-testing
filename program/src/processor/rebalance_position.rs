use crate::{get_validated_pool, get_validated_position_mut};
use pinocchio::{account_info::AccountInfo, program_error::ProgramError, ProgramResult};

#[inline(always)]
pub fn process_rebalance_position(accounts: &[AccountInfo], _instruction_data: &[u8]) -> ProgramResult {
    // Accounts: [ payer, pool, position, bin_spans... ]
    let [payer, pool, position, bin_spans @ ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Validate: check ownership, data length, account type
    let pool_data = get_validated_pool(pool)?;

    // Validate: check ownership, data length, account type
    let position_data = get_validated_position_mut(position)?;

    // Validate: position belongs to pool
    position_data.check_pool(pool.key())?;

    // Validate: position belongs to the IX signer
    // TODO add limitations (time, out of rangeness: active bin vs position lower -> upper bin ids)
    // TODO should this be restricted to platform signer or public crank
    position_data.check_owner(payer.key())?;

    //TODO remove liquidity from the far end, swap it, attach to other end

    Ok(())
}
